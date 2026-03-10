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
