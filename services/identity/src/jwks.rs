use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rsa::{pkcs8::DecodePrivateKey, traits::PublicKeyParts, RsaPrivateKey, RsaPublicKey};

use crate::{
    config::IdentityConfig,
    models::{Jwk, Jwks},
};

#[derive(Clone)]
pub struct JwtKeys {
    pub encoding: jsonwebtoken::EncodingKey,
    pub decoding: jsonwebtoken::DecodingKey,
    #[allow(dead_code)]
    pub kid: String,
    pub jwks: Jwks,
}

pub fn load_jwt_keys(cfg: &IdentityConfig) -> anyhow::Result<JwtKeys> {
    let priv_key = RsaPrivateKey::from_pkcs8_pem(&cfg.jwt_private_key_pem)?;
    let pub_key: RsaPublicKey = priv_key.to_public_key();

    let n = URL_SAFE_NO_PAD.encode(pub_key.n().to_bytes_be());
    let e = URL_SAFE_NO_PAD.encode(pub_key.e().to_bytes_be());

    let kid = format!("{}-v1", cfg.jwt_issuer);

    let jwk = Jwk {
        kty: "RSA".to_string(),
        kid: kid.clone(),
        alg: "RS256".to_string(),
        use_: "sig".to_string(),
        n: n.clone(),
        e: e.clone(),
    };

    // Sign with private key; verify with public key (n, e). from_rsa_components expects base64url (no / or +).
    let encoding = jsonwebtoken::EncodingKey::from_rsa_pem(cfg.jwt_private_key_pem.as_bytes())?;
    let decoding = jsonwebtoken::DecodingKey::from_rsa_components(&n, &e)?;

    Ok(JwtKeys {
        encoding,
        decoding,
        kid,
        jwks: Jwks { keys: vec![jwk] },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::IdentityConfig;
    use rsa::pkcs8::EncodePrivateKey;
    use rsa::RsaPrivateKey;
    use std::net::SocketAddr;

    fn cfg_with_key(pem: String) -> IdentityConfig {
        IdentityConfig {
            service_name: "test".to_string(),
            http_addr: "127.0.0.1:0".parse::<SocketAddr>().unwrap(),
            database_url: "postgres://localhost/test".to_string(),
            redis_url: "redis://localhost/0".to_string(),
            jwt_private_key_pem: pem,
            jwt_issuer: "iss".to_string(),
            jwt_audience: "aud".to_string(),
            access_token_ttl_seconds: 60,
            refresh_token_ttl_seconds: 120,
            argon2_secret_salt: "salt".to_string(),
            refresh_token_pepper: "pepper".to_string(),
            otel_exporter_url: None,
            rust_log: None,
        }
    }

    #[test]
    fn load_jwt_keys_with_valid_rsa_key_succeeds() {
        let mut rng = rand::rngs::OsRng;
        let priv_key = RsaPrivateKey::new(&mut rng, 2048).expect("key gen");
        let pem = priv_key
            .to_pkcs8_pem(rsa::pkcs8::LineEnding::LF)
            .expect("pem")
            .to_string();

        let cfg = cfg_with_key(pem);
        let keys = load_jwt_keys(&cfg).expect("keys");

        assert_eq!(keys.jwks.keys.len(), 1);
        let jwk = &keys.jwks.keys[0];
        assert_eq!(jwk.kty, "RSA");
        assert_eq!(jwk.alg, "RS256");
        assert_eq!(jwk.use_, "sig");
        assert!(keys.kid.starts_with(&cfg.jwt_issuer));
    }

    #[test]
    fn load_jwt_keys_invalid_pem_errors() {
        let cfg = cfg_with_key("not-a-valid-pem".to_string());
        let res = load_jwt_keys(&cfg);
        assert!(res.is_err());
    }
}
