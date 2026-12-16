use std::time::Duration;
use crate::auth::grpc_auth_layer::GrpcAuthenticationLayer::GrpcAuthLayerEnabled;
use crate::auth::json_web_key::JwkCacheValue;
use crate::auth::validation::{authorize_user, Jwk, ValidationError};
use crate::auth::CurrentUser;
use crate::auth::in_memory_cache::CustomInMemoryCache;
use tonic::Status;
use tracing::debug;
use url::Url;

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum GrpcAuthenticationLayer {
    AuthDisabled,
    GrpcAuthLayerEnabled {
        issuer_url: Url,
        issuer_remote_url: Url,
        cache: CustomInMemoryCache<String, JwkCacheValue>,
        validation_leeway: Duration,
    },
}

impl GrpcAuthenticationLayer {
    pub async fn auth_interceptor(self, mut request: tonic::Request<()>, reqwest_client: reqwest::Client, accepted_scopes: &'static [&'static str]) -> anyhow::Result<tonic::Request<()>, Status> {

        match self {
            GrpcAuthenticationLayer::AuthDisabled => {
                Ok(request)
            }
            GrpcAuthLayerEnabled { issuer_url, issuer_remote_url, cache, validation_leeway } => {
                let auth_header = match request.metadata().get("authorization") {
                    None => {
                        return Err(Status::unauthenticated("CARL says, you did not provide credentials!"))
                    }
                    Some(token) => {
                        token.to_str()
                            .map_err(|_| Status::unauthenticated("CARL says, your credentials are malformed!"))?
                    }
                };

                match authorize_current_user(auth_header, issuer_url, issuer_remote_url, cache, reqwest_client, validation_leeway).await {
                    Ok(user) => {
                        let has_required_scope = accepted_scopes
                            .iter()
                            .any(|scope| user.claims.additional_claims().has_scope(scope));

                        if !has_required_scope {
                            debug!("Blocking request: none of the required scopes {accepted_scopes:?} were present");
                            return Err(Status::permission_denied(
                                format!("CARL says, missing one of the required scopes: {}", accepted_scopes.join(", "))
                            ));
                        }

                        request.extensions_mut().insert(user);
                        Ok(request)
                    }
                    Err(cause) => {
                        debug!("Blocking authentication attempt due to error while validating credentials: {cause}");
                        Err(Status::unauthenticated("CARL says, invalid credentials!"))
                    }
                }
            }
        }
    }
}

async fn authorize_current_user(
    auth_token: &str,
    issuer_url: Url,
    issuer_remote_url: Url,
    cache: CustomInMemoryCache<String, JwkCacheValue>,
    reqwest_client: reqwest::Client,
    validation_leeway: Duration,
) -> Result<CurrentUser, ValidationError> {
    let token_part = extract_bearer_token(auth_token)?;

    let jwk_requester = Jwk(reqwest_client);
    authorize_user(issuer_url, issuer_remote_url, token_part, cache, jwk_requester, validation_leeway).await
}

fn extract_bearer_token(auth_header: &str) -> Result<&str, ValidationError> {
    let (scheme, token) = auth_header
        .split_once(' ')
        .ok_or_else(|| ValidationError::Configuration(String::from("Missing token in authorization header")))?;

    if !scheme.eq_ignore_ascii_case("Bearer") {
        return Err(ValidationError::Configuration(String::from("Unsupported authorization scheme; expected Bearer")));
    }

    if token.is_empty() || token.contains(' ') {
        return Err(ValidationError::Configuration(String::from("Malformed bearer token in authorization header")));
    }

    Ok(token)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;
    use googletest::prelude::*;
    use jiff::{SignedDuration, Timestamp};
    use tonic::metadata::MetadataValue;
    use opendut_auth::types::{SCOPE_ADMIN_API, SCOPE_EDGE_API};
    use crate::auth::CurrentUser;
    use crate::auth::grpc_auth_layer::GrpcAuthenticationLayer;
    use crate::auth::validation::tests::{DEFAULT_LEEWAY, Fixture};

    fn request_with_token(token: &str) -> tonic::Request<()> {
        let mut request = tonic::Request::new(());
        let header_value = ["Bearer", token].join(" ");
        request.metadata_mut().insert(
            "authorization",
            MetadataValue::try_from(header_value).unwrap(),
        );
        request
    }

    #[tokio::test]
    async fn test_interceptor_accepts_valid_token() {
        let fixture = Fixture::new();
        let layer = GrpcAuthenticationLayer::GrpcAuthLayerEnabled {
            issuer_url: fixture.issuer_url.clone(),
            issuer_remote_url: fixture.issuer_remote_url.clone(),
            cache: fixture.up_to_date_cache.clone(),
            validation_leeway: DEFAULT_LEEWAY,
        };
        let token = fixture.valid_token_with_scopes(&[SCOPE_ADMIN_API]);
        let request = request_with_token(&token);

        let result = layer
            .auth_interceptor(request, reqwest::Client::new(), &[SCOPE_ADMIN_API])
            .await;

        let request = result.expect("valid non-expired token should be accepted");
        let current_user = request.extensions().get::<CurrentUser>().expect("CurrentUser extension should be set");
        assert_that!(current_user.name, eq("opendut"));
    }

    #[tokio::test]
    async fn test_interceptor_rejects_expired_token() {
        let fixture = Fixture::new();
        let layer = GrpcAuthenticationLayer::GrpcAuthLayerEnabled {
            issuer_url: fixture.issuer_url.clone(),
            issuer_remote_url: fixture.issuer_remote_url.clone(),
            cache: fixture.up_to_date_cache.clone(),
            validation_leeway: DEFAULT_LEEWAY,
        };
        let expired_token = fixture.expired_token_with_scopes(&[SCOPE_ADMIN_API]);
        let request = request_with_token(&expired_token);

        let result = layer
            .auth_interceptor(request, reqwest::Client::new(), &[SCOPE_ADMIN_API])
            .await;

        let status = result.expect_err("expired token must be rejected");
        assert_that!(status.code(), eq(tonic::Code::Unauthenticated));
    }

    #[tokio::test]
    async fn test_interceptor_respects_configured_leeway() {
        let fixture = Fixture::new();
        let recently_expired = fixture.sign_token(
            Timestamp::now() - SignedDuration::from_secs(30),
            &[SCOPE_ADMIN_API],
        );

        let lenient_layer = GrpcAuthenticationLayer::GrpcAuthLayerEnabled {
            issuer_url: fixture.issuer_url.clone(),
            issuer_remote_url: fixture.issuer_remote_url.clone(),
            cache: fixture.up_to_date_cache.clone(),
            validation_leeway: Duration::from_secs(60),
        };
        let lenient_result = lenient_layer
            .auth_interceptor(request_with_token(&recently_expired), reqwest::Client::new(), &[SCOPE_ADMIN_API])
            .await;
        assert!(lenient_result.is_ok());

        let strict_layer = GrpcAuthenticationLayer::GrpcAuthLayerEnabled {
            issuer_url: fixture.issuer_url.clone(),
            issuer_remote_url: fixture.issuer_remote_url.clone(),
            cache: fixture.up_to_date_cache.clone(),
            validation_leeway: Duration::from_secs(10),
        };
        let strict_result = strict_layer
            .auth_interceptor(request_with_token(&recently_expired), reqwest::Client::new(), &[SCOPE_ADMIN_API])
            .await;
        let status = strict_result.expect_err("token expired beyond configured leeway must be rejected");
        assert_that!(status.code(), eq(tonic::Code::Unauthenticated));
    }

    #[tokio::test]
    async fn test_interceptor_rejects_token_with_missing_scope() {
        let fixture = Fixture::new();
        let layer = GrpcAuthenticationLayer::GrpcAuthLayerEnabled {
            issuer_url: fixture.issuer_url.clone(),
            issuer_remote_url: fixture.issuer_remote_url.clone(),
            cache: fixture.up_to_date_cache.clone(),
            validation_leeway: DEFAULT_LEEWAY,
        };
        let edge_token = fixture.valid_token_with_scopes(&[SCOPE_EDGE_API]);
        let request = request_with_token(&edge_token);

        let result = layer
            .auth_interceptor(request, reqwest::Client::new(), &[SCOPE_ADMIN_API])
            .await;

        let status = result.expect_err("token missing required scope must be rejected");
        assert_that!(status.code(), eq(tonic::Code::PermissionDenied));
    }

    #[tokio::test]
    async fn test_interceptor_accepts_case_insensitive_bearer_scheme() {
        let fixture = Fixture::new();
        let layer = GrpcAuthenticationLayer::GrpcAuthLayerEnabled {
            issuer_url: fixture.issuer_url.clone(),
            issuer_remote_url: fixture.issuer_remote_url.clone(),
            cache: fixture.up_to_date_cache.clone(),
            validation_leeway: DEFAULT_LEEWAY,
        };
        let token = fixture.valid_token_with_scopes(&[SCOPE_ADMIN_API]);
        let mut request = tonic::Request::new(());
        request.metadata_mut().insert(
            "authorization",
            MetadataValue::try_from(["bearer", &token].join(" ")).unwrap(),
        );

        let result = layer
            .auth_interceptor(request, reqwest::Client::new(), &[SCOPE_ADMIN_API])
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_interceptor_rejects_malformed_authorization_headers() {
        let fixture = Fixture::new();
        let layer = GrpcAuthenticationLayer::GrpcAuthLayerEnabled {
            issuer_url: fixture.issuer_url.clone(),
            issuer_remote_url: fixture.issuer_remote_url.clone(),
            cache: fixture.up_to_date_cache.clone(),
            validation_leeway: DEFAULT_LEEWAY,
        };
        let valid_token = fixture.valid_token_with_scopes(&[SCOPE_ADMIN_API]);

        let invalid_headers = [
            String::from("MalformedHeaderWithoutSpace"),
            String::from("Bearer"),
            ["Bearer", ""].join(" "),
            ["Basic", &valid_token].join(" "),
            ["Bearer", "", &valid_token].join(" "),
            ["", "Bearer", &valid_token].join(" "),
            ["Bearer", &valid_token, ""].join(" "),
        ];

        for header_value in invalid_headers {
            let mut request = tonic::Request::new(());
            request.metadata_mut().insert(
                "authorization",
                MetadataValue::try_from(header_value.clone()).unwrap(),
            );

            let result = layer
                .clone()
                .auth_interceptor(request, reqwest::Client::new(), &[SCOPE_ADMIN_API])
                .await;

            let status = result.unwrap_err();
            assert_that!(status.code(), eq(tonic::Code::Unauthenticated));
        }
    }
}

