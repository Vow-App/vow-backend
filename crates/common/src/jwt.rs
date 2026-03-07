use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use jsonwebtoken::{DecodingKey, EncodingKey};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessClaims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
    pub iss: String,
    pub aud: String,
    pub jti: String,
}

pub fn encoding_key_from_pem(pem: &str) -> anyhow::Result<EncodingKey> {
    Ok(EncodingKey::from_rsa_pem(pem.as_bytes())?)
}

pub fn decoding_key_from_jwk_n_e(n: &str, e: &str) -> anyhow::Result<DecodingKey> {
    let n = URL_SAFE_NO_PAD.decode(n.as_bytes())?;
    let e = URL_SAFE_NO_PAD.decode(e.as_bytes())?;
    Ok(DecodingKey::from_rsa_components(
        &base64::engine::general_purpose::STANDARD.encode(n),
        &base64::engine::general_purpose::STANDARD.encode(e),
    )?)
}
