use std::fmt::Debug;
use cfg_if::cfg_if;
use serde::{Deserialize, Serialize};

/// OAuth scope required to access the management API (ClusterManager, PeerManager, etc.)
pub const SCOPE_ADMIN_API: &str = "opendut-admin-api";
/// OAuth scope required to access the edge API (PeerMessagingBroker)
pub const SCOPE_EDGE_API: &str = "opendut-edge-api";
/// Built-in Keycloak OAuth scope required to access the Keycloak Admin REST API (Keycloak 26.8.2+)
pub const SCOPE_KC_ADMIN_API: &str = "kc-admin-api";

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum Audience {
    SingleAudience(String),
    MultipleAudiences(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// Audience
    #[serde(rename = "aud")]
    pub audience: Audience,
    /// Issued at (as UTC timestamp)
    #[serde(rename = "iat")]
    pub issued_at: usize,
    /// Issuer
    #[serde(rename = "iss")]
    pub issuer: String,
    /// Expiration time (as UTC timestamp)
    #[serde(rename = "exp")]
    pub expiration_utc: usize,
    /// Subject (whom token refers to)
    #[serde(rename = "sub")]
    pub subject: String,
    // Name of the user
    pub name: String,
    // Email address of the user
    pub email: String,
    // Username of the user
    pub preferred_username: String,
    #[serde(flatten)]
    pub additional_claims: MyAdditionalClaims
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MyAdditionalClaims {
    /// Roles the user belongs to (custom claim)
    #[serde(default = "MyAdditionalClaims::empty_vector")]
    pub roles: Vec<String>,
    /// Groups of the user (custom claim) may be omitted by identity provider, so we need a default value
    #[serde(default = "MyAdditionalClaims::empty_vector")]
    pub groups: Vec<String>,
    /// OAuth scopes (space-separated list transmitted as "scope" claim in JWT)
    #[serde(default, rename = "scope")]
    pub scopes: String,
}

impl MyAdditionalClaims {
    fn empty_vector() -> Vec<String> { Vec::new() }
    pub fn has_group(&self, group: &str) -> bool {
        self.groups.contains(&format!("/{group}"))
    }
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(&role.to_string())
    }
    pub fn has_scope(&self, required_scope: &str) -> bool {
        self.scopes.split_whitespace().any(|s| s == required_scope)
    }
}

cfg_if! {
    if #[cfg(feature = "registration_client")] {
        use openidconnect::AdditionalClaims;
        impl AdditionalClaims for MyAdditionalClaims {}
    }
}
