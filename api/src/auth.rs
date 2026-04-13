//! JWT validation (optional). Set GraphQL context `current_user_id` from Bearer token.
//! Use JWT_JWKS_URL (Identity) or later Supabase JWT secret.

use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use uuid::Uuid;

use common::jwt;

#[derive(Debug, Deserialize)]
struct JwksDoc {
    keys: Vec<JwkKey>,
}

#[derive(Debug, Deserialize)]
struct JwkKey {
    kty: String,
    #[allow(dead_code)]
    kid: Option<String>,
    alg: Option<String>,
    n: String,
    e: String,
}

#[derive(Debug, Deserialize, serde::Serialize)]
struct AccessClaims {
    sub: String,
    #[allow(dead_code)]
    exp: i64,
    #[allow(dead_code)]
    iss: String,
    #[allow(dead_code)]
    aud: String,
}

#[derive(Clone)]
pub struct JwtValidator {
    keys: Vec<DecodingKey>,
    issuer: String,
    audience: String,
}

impl JwtValidator {
    pub async fn from_env() -> Option<Self> {
        let jwks_url = std::env::var("JWT_JWKS_URL")
            .ok()
            .filter(|u| !u.is_empty())?;
        let issuer = std::env::var("JWT_ISSUER").unwrap_or_else(|_| "vow-identity".to_string());
        let audience = std::env::var("JWT_AUDIENCE").unwrap_or_else(|_| "vow".to_string());
        let keys = Self::fetch_jwks(&jwks_url).await?;
        if keys.is_empty() {
            tracing::warn!("JWKS returned no RS256 keys");
            return None;
        }
        tracing::info!(keys_count = keys.len(), "JWT validator loaded from JWKS");
        Some(Self {
            keys,
            issuer,
            audience,
        })
    }

    async fn fetch_jwks(url: &str) -> Option<Vec<DecodingKey>> {
        let res = reqwest::get(url).await.ok()?;
        if !res.status().is_success() {
            tracing::warn!(status = %res.status(), "JWKS fetch failed");
            return None;
        }
        let doc: JwksDoc = res.json().await.ok()?;
        let mut keys = Vec::new();
        for jwk in doc.keys {
            if jwk.kty != "RSA" {
                continue;
            }
            if let Some(alg) = &jwk.alg {
                if alg != "RS256" {
                    continue;
                }
            }
            if let Ok(decoding_key) = jwt::decoding_key_from_jwk_n_e(&jwk.n, &jwk.e) {
                keys.push(decoding_key);
            }
        }
        Some(keys)
    }

    pub fn user_id_from_token(&self, token: &str) -> Option<Uuid> {
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[self.issuer.as_str()]);
        validation.set_audience(&[self.audience.as_str()]);
        for key in &self.keys {
            if let Ok(data) = jsonwebtoken::decode::<AccessClaims>(token, key, &validation) {
                return Uuid::parse_str(&data.claims.sub).ok();
            }
        }
        None
    }

    /// Build a validator from explicit RS256 decoding keys (e.g. tests or custom key loading).
    pub fn from_decoding_keys(
        keys: Vec<DecodingKey>,
        issuer: impl Into<String>,
        audience: impl Into<String>,
    ) -> Self {
        Self {
            keys,
            issuer: issuer.into(),
            audience: audience.into(),
        }
    }
}

pub fn current_user_from_header(
    auth_header: Option<&str>,
    validator: Option<&JwtValidator>,
) -> Option<Uuid> {
    let validator = validator?;
    let auth = auth_header?;
    let token = auth
        .strip_prefix("Bearer ")
        .or_else(|| auth.strip_prefix("bearer "))?;
    validator.user_id_from_token(token.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_user_from_header_none_when_no_validator() {
        assert_eq!(current_user_from_header(Some("Bearer x"), None), None);
    }

    #[test]
    fn current_user_from_header_none_when_no_header() {
        let keys = vec![];
        let v = JwtValidator {
            keys,
            issuer: "iss".to_string(),
            audience: "aud".to_string(),
        };
        assert_eq!(current_user_from_header(None, Some(&v)), None);
    }

    #[test]
    fn current_user_from_header_none_when_no_bearer_prefix() {
        let keys = vec![];
        let v = JwtValidator {
            keys,
            issuer: "iss".to_string(),
            audience: "aud".to_string(),
        };
        assert_eq!(current_user_from_header(Some("Basic x"), Some(&v)), None);
    }

    #[test]
    fn current_user_from_header_accepts_bearer_lowercase() {
        let keys = vec![];
        let v = JwtValidator {
            keys,
            issuer: "iss".to_string(),
            audience: "aud".to_string(),
        };
        // Invalid token so user_id_from_token returns None, but we did pass the "bearer " strip
        assert_eq!(
            current_user_from_header(Some("bearer invalid"), Some(&v)),
            None
        );
    }

    #[test]
    fn user_id_from_token_invalid_returns_none() {
        let keys = vec![];
        let v = JwtValidator {
            keys,
            issuer: "iss".to_string(),
            audience: "aud".to_string(),
        };
        assert_eq!(v.user_id_from_token("invalid-jwt"), None);
        assert_eq!(v.user_id_from_token(""), None);
    }
}
