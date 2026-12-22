use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::time::Duration;
use jiff::Timestamp;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use crate::auth::{Claims, CurrentUser, MyAdditionalClaims};
use crate::auth::json_web_key::{JsonWebKey, JwkCacheValue, OidcJsonWebKeySet};
use url::Url;
use crate::auth::in_memory_cache::CustomInMemoryCache;

pub const GIVEN_ISSUER_JWK_URL: &str = "protocol/openid-connect/certs";

#[derive(thiserror::Error, Debug, Clone, Deserialize, Serialize)]
pub enum ValidationError {
    #[error("Configuration Error: {0}")]
    Configuration(String),
    #[error("Invalid algorithm: {0}")]
    InvalidAlgorithm(String),
    #[error("Fatal validation Error: {0}")]
    Failed(String),
    #[error("Failed to process cache: {0}")]
    Cache(String),
}

#[derive(Debug, Clone)]
pub struct TokenValidationConfig {
    pub issuer_url: Url,
    pub issuer_remote_url: Url,
    pub validation_leeway: Duration,
    pub jwk_cache_ttl: Duration,
}

/// Allowed range for the clock-skew leeway applied to token expiration.
/// Larger values would effectively defeat expiration checks.
pub const VALIDATION_LEEWAY_RANGE_SECS: RangeInclusive<u64> = 0..=300;
/// Allowed range for the JWK cache TTL.
/// Too low causes an IdP request on (nearly) every call, too high delays key rotation/revocation.
pub const JWK_CACHE_TTL_RANGE_SECS: RangeInclusive<u64> = 10..=86_400;

impl TokenValidationConfig {
    /// Validates the configured values against the allowed ranges and converts them to durations.
    /// Returns `(validation_leeway, jwk_cache_ttl)`.
    pub fn validated_durations(leeway_secs: u64, jwk_cache_ttl_secs: u64) -> Result<(Duration, Duration), ValidationError> {
        if !VALIDATION_LEEWAY_RANGE_SECS.contains(&leeway_secs) {
            return Err(ValidationError::Configuration(format!(
                "Invalid 'network.oidc.validation.leeway.seconds' = {leeway_secs}: must be between {} and {} seconds.",
                VALIDATION_LEEWAY_RANGE_SECS.start(), VALIDATION_LEEWAY_RANGE_SECS.end()
            )));
        }
        if !JWK_CACHE_TTL_RANGE_SECS.contains(&jwk_cache_ttl_secs) {
            return Err(ValidationError::Configuration(format!(
                "Invalid 'network.oidc.jwk.cache.ttl.seconds' = {jwk_cache_ttl_secs}: must be between {} and {} seconds.",
                JWK_CACHE_TTL_RANGE_SECS.start(), JWK_CACHE_TTL_RANGE_SECS.end()
            )));
        }
        Ok((Duration::from_secs(leeway_secs), Duration::from_secs(jwk_cache_ttl_secs)))
    }
}

pub fn validate_token(
    issuer_remote_url: &Url,
    access_token: &str,
    jwk: &JsonWebKey,
    validation_leeway: Duration,
) -> Result<CurrentUser, ValidationError> {
    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_issuer(&[issuer_remote_url.as_str().trim_end_matches('/')]);
    // TODO: evaluate if account audience is appropriate
    validation.set_audience(&["account".to_string()]);
    validation.validate_exp = true;
    validation.leeway = validation_leeway.as_secs();

    let decoding_key = DecodingKey::from_rsa_components(&jwk.modulus, &jwk.exponent).expect("failed to create decoding key");

    let token = jsonwebtoken::decode::<Claims<MyAdditionalClaims>>(access_token, &decoding_key, &validation)
        .map_err(|err| ValidationError::Failed(format!("failed to decode token: {err}")))?;

    let username = match token.claims.preferred_username() {
        None => { return Err(ValidationError::Configuration("Missing preferred username".to_string())); }
        Some(username) => { username.to_string() }
    };

    Ok(CurrentUser {
        name: username,
        claims: token.claims,
    })
}

pub async fn authorize_user(
    config: &TokenValidationConfig,
    access_token: &str,
    cache: CustomInMemoryCache<String, JwkCacheValue>,
    jwk_requester: impl JwkRequester,
) -> Result<CurrentUser, ValidationError> {
    
    // TODO:  additional DDOS prevention? token contains unknown kid -> refetch jwk, kid still unknown, malicious DDOS?, blacklist kid?

    let key_id = get_key_id(access_token)?;
    let jwk_cache_ttl_secs = i64::try_from(config.jwk_cache_ttl.as_secs()).unwrap_or(i64::MAX);

    let jwk = match cache.get(&key_id) {
        Ok(Some(jwk_cache_value)) => {
            let timestamp_now = Timestamp::now().as_second();
            if timestamp_now - jwk_cache_value.last_cached >= jwk_cache_ttl_secs {
                fetch_and_cache_jwk_from_idp(&config.issuer_url, key_id, jwk_requester, cache).await?
            } else {
                jwk_cache_value.jwk
            }
        }
        Ok(None) => {
            fetch_and_cache_jwk_from_idp(&config.issuer_url, key_id, jwk_requester, cache).await?
        }
        Err(error) => {
            return Err(ValidationError::Cache(format!("Failed to get cache entry: {error}")));
        }
    };

    let validate_with_remote_issuer = validate_token(&config.issuer_remote_url, access_token, &jwk, config.validation_leeway);
    match validate_with_remote_issuer {
        Ok(user) => {
            Ok(user)
        }
        Err(error) => {
            // Fallback for dev/test environment
            if error.to_string().contains("InvalidIssuer") {
                validate_token(&config.issuer_url, access_token, &jwk, config.validation_leeway)
            } else {
                Err(error)
            }
        }
    }
}

async fn fetch_and_cache_jwk_from_idp(issuer_url: &Url, key_id: String, jwk_requester: impl JwkRequester, cache: CustomInMemoryCache<String, JwkCacheValue>) -> Result<JsonWebKey, ValidationError> {
    let issuer_jwk_url = issuer_url.join(GIVEN_ISSUER_JWK_URL)
        .map_err(|cause| ValidationError::Configuration(format!("Issuer JWK error: {cause}")))?;

    let jwk_map = fetch_jwk_custom(issuer_jwk_url, jwk_requester).await?;

    let last_cached = Timestamp::now().as_second();
    let entries = jwk_map.iter().map(|(kid, jwk)| {
        (kid.clone(), JwkCacheValue { jwk: jwk.clone(), last_cached })
    }).collect();
    cache.replace_all(entries)
        .map_err(|error| ValidationError::Cache(format!("Failed to replace cached jwks: {error}")))?;

    let json_web_key = match jwk_map.get(&key_id) {
        None => { return Err(ValidationError::InvalidAlgorithm(format!("Could not find key id: {key_id}"))); }
        Some(jwk) => { jwk.clone() }
    };
    Ok(json_web_key)
}

fn get_key_id(access_token: &str) -> Result<String, ValidationError> {
    let header = jsonwebtoken::decode_header(access_token)
        .map_err(|error| ValidationError::Configuration(format!("Failed to decode header: {error}")))?;

    // TODO: valid algorithms are determined by the issuer (fetch keycloak certificates / jwk)
    match header.alg {
        Algorithm::RS256 => {}
        _ => { return Err(ValidationError::InvalidAlgorithm(format!("Could not handle algorithm: {:?}", header.alg))); }
    }

    match header.kid {
        None => { Err(ValidationError::InvalidAlgorithm("Missing key id".to_string())) }
        Some(kid) => { Ok(kid) }
    }
}

async fn fetch_jwk_custom(issuer_jwk_url: Url, jwk_requester: impl JwkRequester) -> Result<BTreeMap<String, JsonWebKey>, ValidationError> {
    let result = jwk_requester.fetch_jwk(issuer_jwk_url).await?;
    OidcJsonWebKeySet::parse(result.as_str())
}

pub trait JwkRequester {
    async fn fetch_jwk(&self, issuer_jwk_url: Url) -> Result<String, ValidationError>;
}

pub struct Jwk(pub reqwest::Client);

impl JwkRequester for Jwk {
    async fn fetch_jwk(&self, issuer_jwk_url: Url) -> Result<String, ValidationError> {
        let response = self.0.get(issuer_jwk_url.clone())
            .send()
            .await
            .map_err(|cause| ValidationError::Configuration(format!("Failed to fetch IDP jwk URL from '{issuer_jwk_url}': {cause}")))?;
        let result = response.text().await
            .map_err(|cause| ValidationError::Configuration(format!("Failed to read IDP configuration URL from '{issuer_jwk_url}': {cause}")))?;
        Ok(result)
    }
}


#[cfg(test)]
pub(crate) mod tests {
    use std::ops::Sub;
    use std::sync::LazyLock;
    use std::time::Duration;
    use googletest::assert_that;
    use googletest::matchers::{contains_substring, eq};
    use jiff::{SignedDuration, Timestamp};
    use jsonwebtoken::jwk::AlgorithmParameters;
    use jsonwebtoken::{Algorithm, EncodingKey, Header};
    use opendut_auth::types::SCOPE_ADMIN_API;
    use repo_path::repo_path;
    use url::Url;
    use crate::auth::in_memory_cache::CustomInMemoryCache;
    use crate::auth::json_web_key::{JsonWebKey, JwkCacheValue, OidcJsonWebKeySet};
    use crate::auth::validation::{authorize_user, JwkRequester, TokenValidationConfig, validate_token, ValidationError};

    const KEY_ID: &str = "test-signing-key-id";
    const ISSUER_URL: &str = "https://keycloak/realms/opendut/";
    pub(crate) const DEFAULT_LEEWAY: Duration = Duration::from_secs(60);
    pub(crate) const DEFAULT_JWK_CACHE_TTL: Duration = Duration::from_secs(600);

    struct TestSigningKey {
        encoding_key: EncodingKey,
        jwk_set_json: String,
    }

    static TEST_SIGNING_KEY: LazyLock<TestSigningKey> = LazyLock::new(|| {
        let key_pem = std::fs::read(repo_path!("resources/development/tls/insecure-development-carl.key"))
            .expect("Failed to read development RSA key");
        let encoding_key = EncodingKey::from_rsa_pem(&key_pem)
            .expect("Failed to parse development RSA key");
        let derived_jwk = jsonwebtoken::jwk::Jwk::from_encoding_key(&encoding_key, Algorithm::RS256)
            .expect("Failed to derive JWK from RSA key");

        let AlgorithmParameters::RSA(rsa_params) = derived_jwk.algorithm else {
            panic!("Expected RSA key parameters");
        };

        let jwk = JsonWebKey {
            alg: String::from("RS256"),
            kty: String::from("RSA"),
            r#use: String::from("sig"),
            modulus: rsa_params.n,
            exponent: rsa_params.e,
            key_identifier: String::from(KEY_ID),
            x5t: String::new(),
            x5c: Vec::new(),
        };

        let jwk_set_json = serde_json::to_string(&OidcJsonWebKeySet {
            keys: vec![jwk],
        }).expect("Failed to serialize JWK set");

        TestSigningKey {
            encoding_key,
            jwk_set_json,
        }
    });

    #[test]
    fn test_config_bounds() {
        assert!(TokenValidationConfig::validated_durations(60, 600).is_ok());
        assert!(TokenValidationConfig::validated_durations(0, 10).is_ok());
        assert!(TokenValidationConfig::validated_durations(300, 86_400).is_ok());
        assert!(TokenValidationConfig::validated_durations(301, 600).is_err());
        assert!(TokenValidationConfig::validated_durations(60, 9).is_err());
        assert!(TokenValidationConfig::validated_durations(60, 0).is_err());
        assert!(TokenValidationConfig::validated_durations(60, 86_401).is_err());
    }

    #[test]
    fn test_validate_token() {
        let fixture = Fixture::new();
        let token = fixture.valid_token();
        let user = validate_token(&fixture.issuer_url, &token, &fixture.jwk, DEFAULT_LEEWAY)
            .expect("valid token should pass validation");
        assert_that!(user.name, eq("opendut"));
    }

    #[test]
    fn test_validate_expired_token() {
        let fixture = Fixture::new();
        let expired_token = fixture.expired_token();
        let result = validate_token(&fixture.issuer_url, &expired_token, &fixture.jwk, DEFAULT_LEEWAY);
        assert!(result.is_err());
        assert_that!(result.err().unwrap().to_string(), contains_substring("ExpiredSignature"));
    }

    #[test]
    fn test_validate_token_clock_skew_leeway() {
        let fixture = Fixture::new();
        let recently_expired = fixture.sign_token(
            Timestamp::now() - SignedDuration::from_secs(30),
            &[SCOPE_ADMIN_API],
        );

        let within_leeway = validate_token(
            &fixture.issuer_url,
            &recently_expired,
            &fixture.jwk,
            Duration::from_secs(60),
        );
        assert!(within_leeway.is_ok());

        let beyond_leeway = validate_token(
            &fixture.issuer_url,
            &recently_expired,
            &fixture.jwk,
            Duration::from_secs(10),
        );
        assert!(beyond_leeway.is_err());
        assert_that!(beyond_leeway.err().unwrap().to_string(), contains_substring("ExpiredSignature"));
    }

    #[tokio::test]
    async fn test_authorize_user() {
        let fixture = Fixture::new();
        let token = fixture.valid_token();
        let cache: CustomInMemoryCache<String, JwkCacheValue> = CustomInMemoryCache::new();
        let jwk_requester = MockJwk { jwk: fixture.jwk_set_json.clone() };

        let result = authorize_user(
            &fixture.validation_config(),
            &token,
            cache.clone(),
            jwk_requester,
        ).await;

        assert!(result.is_ok());
        assert!(cache.get(&fixture.key_id).unwrap().is_some());
    }

    #[tokio::test]
    async fn test_authorize_user_rejects_expired_token() {
        let fixture = Fixture::new();
        let expired_token = fixture.expired_token();
        let cache: CustomInMemoryCache<String, JwkCacheValue> = CustomInMemoryCache::new();
        let jwk_requester = MockJwk { jwk: fixture.jwk_set_json.clone() };

        let result = authorize_user(
            &fixture.validation_config(),
            &expired_token,
            cache,
            jwk_requester,
        ).await;

        assert!(result.is_err());
        assert_that!(result.err().unwrap().to_string(), contains_substring("ExpiredSignature"));
    }

    #[tokio::test]
    async fn test_authorize_user_jwk_already_cached() {
        let fixture = Fixture::new();
        let token = fixture.valid_token();
        let jwk_requester = MockJwkError {};

        let result = authorize_user(
            &fixture.validation_config(),
            &token,
            fixture.up_to_date_cache.clone(),
            jwk_requester,
        ).await;

        assert!(result.is_ok());
        assert!(fixture.up_to_date_cache.get(&fixture.key_id).unwrap().is_some());
    }

    #[tokio::test]
    async fn test_authorize_user_with_jwk_cached_two_days_ago() {
        let fixture = Fixture::new();
        let config = fixture.validation_config();
        let token = fixture.valid_token();
        let jwk_requester = MockJwk { jwk: fixture.jwk_set_json.clone() };
        let old_key_id = String::from("old-key");
        let old_entry = fixture.two_day_old_cache.get(&fixture.key_id).unwrap().unwrap();
        fixture.two_day_old_cache.insert(old_key_id.clone(), old_entry.clone()).unwrap();

        let result = authorize_user(
            &config,
            &token,
            fixture.two_day_old_cache.clone(),
            jwk_requester,
        ).await;

        assert!(result.is_ok());
        let refreshed = fixture.two_day_old_cache.get(&fixture.key_id).unwrap().unwrap();
        assert!(refreshed.last_cached > old_entry.last_cached);
        assert!(fixture.two_day_old_cache.get(&old_key_id).unwrap().is_none());
        let cached_result = authorize_user(
            &config,
            &token,
            fixture.two_day_old_cache.clone(),
            MockJwkError {},
        ).await;
        assert!(cached_result.is_ok(), "refreshed cache should be reused");
    }

    #[tokio::test]
    async fn test_authorize_user_respects_configured_jwk_cache_ttl() {
        let fixture = Fixture::new();
        let token = fixture.valid_token();
        let cache: CustomInMemoryCache<String, JwkCacheValue> = CustomInMemoryCache::new();
        let cached_two_minutes_ago = Timestamp::now().sub(SignedDuration::from_mins(2)).as_second();
        cache.insert(
            fixture.key_id.clone(),
            JwkCacheValue { jwk: fixture.jwk.clone(), last_cached: cached_two_minutes_ago },
        ).unwrap();

        let long_ttl_config = TokenValidationConfig {
            jwk_cache_ttl: Duration::from_secs(600),
            ..fixture.validation_config()
        };
        let reused_result = authorize_user(
            &long_ttl_config,
            &token,
            cache.clone(),
            MockJwkError {},
        ).await;
        assert!(reused_result.is_ok(), "entry within TTL should be reused without refetching");

        let short_ttl_config = TokenValidationConfig {
            jwk_cache_ttl: Duration::from_secs(60),
            ..fixture.validation_config()
        };
        let refreshed_result = authorize_user(
            &short_ttl_config,
            &token,
            cache.clone(),
            MockJwk { jwk: fixture.jwk_set_json.clone() },
        ).await;
        assert!(refreshed_result.is_ok(), "entry past TTL should be refreshed");
        let refreshed = cache.get(&fixture.key_id).unwrap().unwrap();
        assert!(refreshed.last_cached > cached_two_minutes_ago);
    }

    struct MockJwk {
        jwk: String,
    }

    impl JwkRequester for MockJwk {
        async fn fetch_jwk(&self, _issuer_jwk_url: Url) -> Result<String, ValidationError> {
            Ok(self.jwk.clone())
        }
    }

    struct MockJwkError {}

    impl JwkRequester for MockJwkError {
        async fn fetch_jwk(&self, _issuer_jwk_url: Url) -> Result<String, ValidationError> {
            Err(ValidationError::Cache(String::from("Use cached value")))
        }
    }

    pub(crate) struct Fixture {
        pub key_id: String,
        pub issuer_url: Url,
        pub issuer_remote_url: Url,
        pub jwk: JsonWebKey,
        pub jwk_set_json: String,
        pub up_to_date_cache: CustomInMemoryCache<String, JwkCacheValue>,
        pub two_day_old_cache: CustomInMemoryCache<String, JwkCacheValue>,
    }
    impl Fixture {
        pub fn new() -> Self {
            let signing_key = &*TEST_SIGNING_KEY;
            let key_id = String::from(KEY_ID);
            let issuer_url: Url = Url::parse(ISSUER_URL).unwrap();
            let issuer_remote_url: Url = Url::parse(ISSUER_URL).unwrap();

            let jwk_map = OidcJsonWebKeySet::parse(&signing_key.jwk_set_json).unwrap();
            let jwk = jwk_map.get(KEY_ID).expect("test could not get key_id from jwk map");

            let up_to_date_cache: CustomInMemoryCache<String, JwkCacheValue> = CustomInMemoryCache::new();
            let jwk_cache_value = JwkCacheValue {
                jwk: Clone::clone(jwk),
                last_cached: Timestamp::now().as_second(),
            };
            up_to_date_cache.insert(key_id.clone(), jwk_cache_value).expect("Could not cache jwk");

            let two_day_old_cache: CustomInMemoryCache<String, JwkCacheValue> = CustomInMemoryCache::new();
            let utc_two_days_ago = Timestamp::now().sub(SignedDuration::from_hours(48));
            let jwk_two_day_old_cache_value = JwkCacheValue {
                jwk: Clone::clone(jwk),
                last_cached: utc_two_days_ago.as_second(),
            };
            two_day_old_cache.insert(key_id.clone(), jwk_two_day_old_cache_value).expect("Could not cache jwk");

            Fixture {
                key_id,
                issuer_url,
                issuer_remote_url,
                jwk: jwk.clone(),
                jwk_set_json: signing_key.jwk_set_json.clone(),
                up_to_date_cache,
                two_day_old_cache,
            }
        }

        pub fn validation_config(&self) -> TokenValidationConfig {
            TokenValidationConfig {
                issuer_url: self.issuer_url.clone(),
                issuer_remote_url: self.issuer_remote_url.clone(),
                validation_leeway: DEFAULT_LEEWAY,
                jwk_cache_ttl: DEFAULT_JWK_CACHE_TTL,
            }
        }

        pub fn valid_token(&self) -> String {
            self.valid_token_with_scopes(&[SCOPE_ADMIN_API])
        }

        pub fn valid_token_with_scopes(&self, scopes: &[&str]) -> String {
            self.sign_token(Timestamp::now() + SignedDuration::from_mins(5), scopes)
        }

        pub fn expired_token(&self) -> String {
            self.expired_token_with_scopes(&[SCOPE_ADMIN_API])
        }

        pub fn expired_token_with_scopes(&self, scopes: &[&str]) -> String {
            self.sign_token(Timestamp::now() - SignedDuration::from_mins(5), scopes)
        }

        pub fn sign_token(&self, expiration: Timestamp, scopes: &[&str]) -> String {
            let mut header = Header::new(Algorithm::RS256);
            header.kid = Some(self.key_id.clone());

            let issued_at = expiration - SignedDuration::from_mins(5);
            let claims = serde_json::json!({
                "iss": self.issuer_remote_url.as_str().trim_end_matches('/'),
                "sub": "9c50a8e9-4ef6-4a8f-8d6e-ad68bb984ba1",
                "aud": "account",
                "exp": expiration.as_second(),
                "iat": issued_at.as_second(),
                "preferred_username": "opendut",
                "name": "Firstname Lastname",
                "email": "opendut@example.com",
                "scope": scopes.join(" "),
                "roles": ["testrole"],
                "groups": ["/testgroup"],
            });

            jsonwebtoken::encode(&header, &claims, &TEST_SIGNING_KEY.encoding_key)
                .expect("Failed to sign test JWT")
        }
    }
}
