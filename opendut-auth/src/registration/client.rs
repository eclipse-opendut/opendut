use std::ops::Not;
use std::sync::Arc;

use config::Config;
use http::HeaderValue;
use oauth2::{HttpRequest, HttpResponse};
use opendut_model::resources::Id;
use opendut_model::util::net::{ClientCredentials, ClientId, ClientSecret};
use openidconnect::core::{CoreClientRegistrationRequest, CoreGrantType};
use openidconnect::registration::EmptyAdditionalClientMetadata;
use openidconnect::{ClientName, ClientUrl};
use serde::Deserialize;
use tracing::error;
use url::Url;
use opendut_util::future::ExplicitSendFutureWrapper;
use crate::confidential::client::{ConfidentialClient, ConfidentialClientRef};
use crate::confidential::client::async_http_client;
use crate::registration::config::RegistrationClientConfig;
use crate::registration::error::WrappedClientRegistrationError;
use crate::registration::resources::{ResourceHomeUrl, UserId};

pub type RegistrationClientRef = Arc<RegistrationClient>;

pub const DEVICE_REDIRECT_URL: &str = "http://localhost:12345/device";

pub struct RegistrationClient {
    pub inner: ConfidentialClientRef,
    pub config: RegistrationClientConfig,
}

#[derive(thiserror::Error, Debug)]
pub enum RegistrationClientError {
    #[error("Invalid configuration:\n  {error}")]
    InvalidConfiguration {
        error: String,
    },
    #[error("Failed request: {error}")]
    RequestError {
        error: String,
        #[source] cause: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("Failed to register new client: {message}")]
    ClientParameter {
        message: String,
        #[source] cause: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("Failed to register new client: {cause}")]
    Registration {
        #[source] cause: WrappedClientRegistrationError,
    },
    #[error("Client could not be found")]
    ClientNotFound,
    #[error("Following clients could not be deleted: {client_ids}")]
    ClientDeletionError {
        client_ids: String
    },
}


impl RegistrationClient {
    pub async fn from_settings(settings: &Config) -> Result<Option<RegistrationClientRef>, RegistrationClientError> {
        let inner = ConfidentialClient::from_settings(settings).await
            .map_err(|error| RegistrationClientError::InvalidConfiguration { error: error.to_string() })?;
        match inner {
            None => {
                // Authentication is disabled, ergo no registration client is needed
                Ok(None)
            }
            Some(inner) => {
                let registration_config = RegistrationClientConfig::from_settings(settings, &inner)?;

                Ok(Some(Self::new(registration_config, inner)))
            }
        }
    }
    
    pub fn new(registration_client_config: RegistrationClientConfig, inner: ConfidentialClientRef) -> RegistrationClientRef {
        Arc::new(Self {
            inner,
            config: registration_client_config,
        })
    }

    pub async fn register_new_client_for_user(&self, resource_id: Id, user_id: UserId) -> Result<ClientCredentials, RegistrationClientError> {
        match self.config.peer_credentials.clone() {
            Some(peer_credentials) => {
                Ok(peer_credentials)
            }
            None => {
                let access_token = self.inner.get_token().await
                    .map_err(|error| RegistrationClientError::RequestError { error: error.to_string(), cause: Box::new(error) })?;
                let additional_metadata = EmptyAdditionalClientMetadata {};
                let redirect_uris = vec![self.config.device_redirect_url.clone()];
                let grant_types = vec![CoreGrantType::ClientCredentials];
                let request: CoreClientRegistrationRequest =
                    openidconnect::registration::ClientRegistrationRequest::new(redirect_uris, additional_metadata)
                        .set_grant_types(Some(grant_types));
                let registration_url = self.config.registration_url.clone();
                
                // delete client for given resource id if it exists
                self.delete_client_by_resource_id(resource_id).await?;

                let client_name: ClientName = ClientName::new(resource_id.to_string());
                let resource_uri = self.config.client_home_base_url.resource_url(resource_id, user_id)
                    .map_err(|error| RegistrationClientError::ClientParameter {
                        message: format!("Failed to create resource url for client: {error:?}"),
                        cause: Box::new(error),
                    })?;
                let client_home_uri = ClientUrl::new(String::from(resource_uri))
                    .map_err(|error| RegistrationClientError::ClientParameter {
                        message: format!("Failed to create client home url: {error:?}"),
                        cause: Box::new(error),
                    })?;
                let response = ExplicitSendFutureWrapper::from(
                    request
                        .set_initial_access_token(Some(access_token.oauth_token()))
                        .set_client_name(Some(
                            vec![(None, client_name)]
                                .into_iter()
                                .collect()
                        ))
                        .set_client_uri(Some(
                            vec![(None, client_home_uri)]
                                .into_iter()
                                .collect())
                        )
                        .register_async(&registration_url, &move |request| {
                            async_http_client(&self.inner.reqwest_client, request)
                        })
                ).await;

                match response {
                    Ok(response) => {
                        let client_id = response.client_id();
                        let client_secret = response.client_secret().expect("Confidential client required!");

                        Ok(ClientCredentials {
                            client_id: ClientId(client_id.to_string()),
                            client_secret: ClientSecret(client_secret.secret().to_string()),
                        })
                    }
                    Err(error) => {
                        Err(RegistrationClientError::Registration { cause: WrappedClientRegistrationError(error) })
                    }
                }
            }
        }
    }
    
    pub async fn list_clients(&self) -> Result<Clients, RegistrationClientError> {
        // Keycloak returns only 100 clients by default
        let enumerate_clients_uri = self.config.issuer_admin_url.value().join("clients/?max=2147483647")
            .map_err(|cause| RegistrationClientError::InvalidConfiguration { error: format!("Invalid admin api endpoint for issuer. {cause}") })?;
        let request = self.create_http_request_with_auth_token(&enumerate_clients_uri, http::Method::GET).await?;

        let response = async_http_client(&self.inner.reqwest_client, request).await
            .map_err(|error| RegistrationClientError::RequestError {
                error: "OIDC client list request failed!".to_string(),
                cause: Box::new(error),
            })?;
        let response = Self::ensure_success_status(response, "OIDC client list request failed")?;

        let clients: Clients = serde_json::from_slice(response.body())
            .map_err(|cause| {
                error!("Could not deserialize client list from keycloak: {:?}\nBody:\n{}", cause, String::from_utf8_lossy(response.body()));
                RegistrationClientError::InvalidConfiguration { error: format!("Could not deserialize response body. {cause}") }
            })?;
        Ok(clients)
    }

    pub async fn delete_client_by_resource_id(&self, resource_id: Id) -> Result<Clients, RegistrationClientError> {
        let clients = self.list_clients().await?;
        let filtered_clients = clients.filter_clients_by_resource_id(resource_id);

        let mut failed_deletion_clients = Vec::new();

        for client in filtered_clients {
            match self.delete_client(&client.client_id).await {
                Ok(response) => {
                    if response.status().is_success().not() {
                        error!(
                            "Failed to delete OIDC client '{}': HTTP {} - {}",
                            client.client_id,
                            response.status(),
                            String::from_utf8_lossy(response.body()).trim()
                        );
                        failed_deletion_clients.push(client.client_id)
                    }
                }
                Err(error) => {
                    error!("Failed to delete OIDC client '{}': {error}", client.client_id);
                    failed_deletion_clients.push(client.client_id)
                }
            };
        }

        if failed_deletion_clients.is_empty() {
            Ok(clients)
        } else {
            Err( RegistrationClientError::ClientDeletionError { client_ids: failed_deletion_clients.join(",") } )
        }
    }

    pub async fn delete_client(&self, client_id: &String) -> Result<HttpResponse, RegistrationClientError> {
        let client_uri = format!("clients/{client_id}");
        let delete_client_url = self.config.issuer_admin_url.value().join(&client_uri)
            .map_err(|cause| RegistrationClientError::InvalidConfiguration { error: format!("Invalid admin api endpoint for issuer. {cause}") })?;

        let request = self.create_http_request_with_auth_token(&delete_client_url, http::Method::DELETE).await?;

        async_http_client(&self.inner.reqwest_client, request).await
            .map_err(|error| RegistrationClientError::RequestError { error: error.to_string(), cause: error.into() })
    }

    pub async fn assign_scope_to_client(&self, keycloak_client_uuid: &str, scope_name: &str) -> Result<(), RegistrationClientError> {
        let scopes = self.list_client_scopes().await?;

        let scope_id = scopes.iter()
            .find(|s| s.name == scope_name)
            .map(|s| s.id.clone())
            .ok_or_else(|| RegistrationClientError::InvalidConfiguration {
                error: format!("Client scope '{scope_name}' not found in Keycloak")
            })?;

        let assign_uri = format!("clients/{keycloak_client_uuid}/default-client-scopes/{scope_id}");
        let assign_url = self.config.issuer_admin_url.value().join(&assign_uri)
            .map_err(|cause| RegistrationClientError::InvalidConfiguration {
                error: format!("Invalid admin api endpoint for scope assignment. {cause}")
            })?;

        let request = self.create_http_request_with_auth_token(&assign_url, http::Method::PUT).await?;
        let response = async_http_client(&self.inner.reqwest_client, request).await
            .map_err(|error| RegistrationClientError::RequestError {
                error: format!("Failed to assign scope '{scope_name}' to client '{keycloak_client_uuid}'"),
                cause: Box::new(error)
            })?;

        Self::ensure_success_status(
            response,
            &format!("Failed to assign scope '{scope_name}' to client '{keycloak_client_uuid}'"),
        )?;
        Ok(())
    }

    pub async fn list_client_scopes(&self) -> Result<Vec<KeycloakClientScope>, RegistrationClientError> {
        let scopes_url = self.config.issuer_admin_url.value().join("client-scopes/")
            .map_err(|cause| RegistrationClientError::InvalidConfiguration {
                error: format!("Invalid admin api endpoint for client scopes. {cause}")
            })?;

        let request = self.create_http_request_with_auth_token(&scopes_url, http::Method::GET).await?;
        let response = async_http_client(&self.inner.reqwest_client, request).await
            .map_err(|error| RegistrationClientError::RequestError {
                error: "Failed to list client scopes".to_string(),
                cause: Box::new(error)
            })?;
        let response = Self::ensure_success_status(response, "Failed to list client scopes")?;

        let scopes: Vec<KeycloakClientScope> = serde_json::from_slice(response.body())
            .map_err(|cause| {
                error!("Could not deserialize client scopes from keycloak: {:?}\nBody:\n{}", cause, String::from_utf8_lossy(response.body()));
                RegistrationClientError::InvalidConfiguration {
                    error: format!("Could not deserialize client scopes response. {cause}")
                }
            })?;

        Ok(scopes)
    }

    pub async fn find_client_uuid(&self, oauth_client_id: &str) -> Result<String, RegistrationClientError> {
        let uri = format!("clients/?clientId={oauth_client_id}");
        let url = self.config.issuer_admin_url.value().join(&uri)
            .map_err(|cause| RegistrationClientError::InvalidConfiguration {
                error: format!("Invalid admin api endpoint for client lookup. {cause}")
            })?;

        let request = self.create_http_request_with_auth_token(&url, http::Method::GET).await?;
        let response = async_http_client(&self.inner.reqwest_client, request).await
            .map_err(|error| RegistrationClientError::RequestError {
                error: format!("Failed to look up client '{oauth_client_id}'"),
                cause: Box::new(error)
            })?;
        let response = Self::ensure_success_status(response, &format!("Failed to look up client '{oauth_client_id}'"))?;

        let clients: Vec<Client> = serde_json::from_slice(response.body())
            .map_err(|cause| {
                error!("Could not deserialize client lookup from keycloak: {:?}\nBody:\n{}", cause, String::from_utf8_lossy(response.body()));
                RegistrationClientError::InvalidConfiguration {
                    error: format!("Could not deserialize client lookup response. {cause}")
                }
            })?;

        clients.into_iter()
            .find(|c| c.client_id == oauth_client_id)
            .map(|c| c.id)
            .ok_or(RegistrationClientError::ClientNotFound)
    }

    fn ensure_success_status(response: HttpResponse, context: &str) -> Result<HttpResponse, RegistrationClientError> {
        if response.status().is_success() {
            Ok(response)
        } else {
            let status = response.status();
            let body = String::from_utf8_lossy(response.body()).trim().to_string();
            let detail = if body.is_empty() {
                format!("HTTP {status}")
            } else {
                format!("HTTP {status} - {body}")
            };
            error!("{context}: {detail}");
            Err(RegistrationClientError::RequestError {
                error: format!("{context}: {detail}"),
                cause: detail.into(),
            })
        }
    }

    async fn create_http_request_with_auth_token(&self, issuer_remote_url: &Url, http_method: http::Method) -> Result<HttpRequest, RegistrationClientError> {
        let access_token = self.inner.get_token().await
            .map_err(|error| RegistrationClientError::RequestError { error: error.to_string(), cause: error.into() })?;
        let bearer_header = format!("Bearer {access_token}");
        let access_token_value = HeaderValue::from_str(&bearer_header)
            .map_err(|error| RegistrationClientError::InvalidConfiguration { error: error.to_string() })?;

        let issuer_remote_url = http::Uri::try_from(issuer_remote_url.to_string())
            .expect("A valid URL should also always be a valid URI, therefore this conversion should never fail.");

        let request = http::Request::builder()
            .method(http_method)
            .uri(issuer_remote_url)
            .header(http::header::AUTHORIZATION, access_token_value)
            .body(vec![])
            .map_err(|error| RegistrationClientError::RequestError { error: error.to_string(), cause: error.into() })?;

        Ok(request)
    }
}

#[derive(Deserialize, Clone)]
pub struct Clients(Vec<Client>);

impl Clients {
    pub fn value(&self) -> Vec<Client> {
        self.0.clone()
    }
    
    pub fn filter_clients_by_resource_id(&self, resource_id: Id) -> Vec<Client> {
        self.value()
            .into_iter()
            .filter(|client| client.base_url.clone().is_some_and(|url| url.contains(&resource_id.value().to_string())))
            .collect::<Vec<Client>>()
    }

    pub fn filter_carl_clients(&self, base_url: &ResourceHomeUrl) -> Vec<Client> {
        self.value()
            .into_iter()
            .filter(|client| client.base_url.clone().is_some_and(|url| url.contains(&base_url.value().to_string())))
            .collect::<Vec<Client>>()
    }
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    pub id: String,
    pub client_id: String,
    pub base_url: Option<String>,
    pub default_client_scopes: Option<Vec<String>>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct KeycloakClientScope {
    pub id: String,
    pub name: String,
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use oauth2::{ClientId, ClientSecret, RedirectUrl};
    use openidconnect::RegistrationUrl;
    use crate::confidential::client::ConfidentialClient;
    use crate::confidential::config::{OidcClientConfig, OidcConfidentialClientConfig};
    use crate::confidential::IssuerUrl;
    use super::*;

    struct MockKeycloakServer {
        base_url: String,
        stop: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl MockKeycloakServer {
        fn start<F>(handler: F) -> Self
        where
            F: Fn(&str, &str) -> (u16, &'static str, &'static str) + Send + Sync + 'static,
        {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
            listener.set_nonblocking(true).expect("set nonblocking");
            let addr = listener.local_addr().expect("local addr");
            let stop = Arc::new(AtomicBool::new(false));
            let stop_clone = Arc::clone(&stop);
            let handler = Arc::new(handler);

            let handle = std::thread::spawn(move || {
                while !stop_clone.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            stream.set_nonblocking(false).ok();
                            let mut buf = [0u8; 4096];
                            let n = stream.read(&mut buf).unwrap_or(0);
                            if n == 0 {
                                continue;
                            }
                            let req = String::from_utf8_lossy(&buf[..n]);
                            let first_line = req.lines().next().unwrap_or("");
                            let mut parts = first_line.split_whitespace();
                            let method = parts.next().unwrap_or("");
                            let path = parts.next().unwrap_or("");

                            let (status, reason, body) = if path.ends_with("/protocol/openid-connect/token") {
                                (
                                    200,
                                    "OK",
                                    r#"{"access_token":"mock-token","token_type":"Bearer","expires_in":300}"#,
                                )
                            } else {
                                handler(method, path)
                            };

                            let resp = format!(
                                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            );
                            let _ = stream.write_all(resp.as_bytes());
                        }
                        Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(std::time::Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
            });

            Self {
                base_url: format!("http://{addr}"),
                stop,
                handle: Some(handle),
            }
        }

        fn registration_client(&self) -> RegistrationClientRef {
            let issuer_url = IssuerUrl::try_from(format!("{}/realms/opendut/", self.base_url).as_str()).unwrap();
            let issuer_admin_url = IssuerUrl::try_from(format!("{}/admin/realms/opendut/", self.base_url).as_str()).unwrap();
            let reqwest_client = reqwest::Client::builder().no_proxy().build().unwrap();
            let client_config = OidcClientConfig::Confidential(OidcConfidentialClientConfig::new(
                ClientId::new("opendut-carl-client".to_string()),
                ClientSecret::new("secret".to_string()),
                issuer_url.clone(),
                vec![],
            ));
            let confidential = ConfidentialClient::from_client_config(client_config, reqwest_client).unwrap();
            let config = RegistrationClientConfig {
                issuer_url: issuer_url.clone(),
                issuer_remote_url: issuer_url.clone(),
                peer_credentials: None,
                device_redirect_url: RedirectUrl::new(DEVICE_REDIRECT_URL.to_string()).unwrap(),
                client_home_base_url: ResourceHomeUrl::new(Url::parse("https://opendut.local/resources/").unwrap()),
                registration_url: RegistrationUrl::from_url(issuer_url.value().join("clients-registrations/openid-connect").unwrap()),
                issuer_admin_url,
            };
            RegistrationClient::new(config, confidential)
        }
    }

    impl Drop for MockKeycloakServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    #[tokio::test]
    async fn admin_api_unauthorized_surfaces_http_status_error() {
        let server = MockKeycloakServer::start(|_method, _path| {
            (401, "Unauthorized", r#"{"error":"HTTP 401 Unauthorized"}"#)
        });
        let client = server.registration_client();

        let err = client.list_clients().await.err().expect("expected 401 error");
        assert!(
            matches!(&err, RegistrationClientError::RequestError { error, .. } if error.contains("401")),
            "unexpected error for list_clients: {err:?}"
        );

        let err = client.list_client_scopes().await.err().expect("expected 401 error");
        assert!(
            matches!(&err, RegistrationClientError::RequestError { error, .. } if error.contains("401")),
            "unexpected error for list_client_scopes: {err:?}"
        );

        let err = client.find_client_uuid("edgar-1").await.err().expect("expected 401 error");
        assert!(
            matches!(&err, RegistrationClientError::RequestError { error, .. } if error.contains("401")),
            "unexpected error for find_client_uuid: {err:?}"
        );
    }

    #[tokio::test]
    async fn assign_scope_surfaces_http_status_error_and_succeeds_on_2xx() {
        let server = MockKeycloakServer::start(|method, path| match (method, path) {
            ("GET", "/admin/realms/opendut/client-scopes/") => (
                200,
                "OK",
                r#"[{"id":"scope-uuid-1","name":"opendut-edge-api"}]"#,
            ),
            ("PUT", "/admin/realms/opendut/clients/ok-client/default-client-scopes/scope-uuid-1") => {
                (204, "No Content", "")
            }
            ("PUT", _) => (403, "Forbidden", r#"{"error":"HTTP 403 Forbidden"}"#),
            _ => (404, "Not Found", ""),
        });
        let client = server.registration_client();

        client
            .assign_scope_to_client("ok-client", "opendut-edge-api")
            .await
            .expect("204 No Content should succeed");

        let err = client
            .assign_scope_to_client("forbidden-client", "opendut-edge-api")
            .await
            .err()
            .expect("expected 403 error");
        assert!(
            matches!(&err, RegistrationClientError::RequestError { error, .. } if error.contains("403")),
            "unexpected error for assign_scope_to_client: {err:?}"
        );
    }
}
