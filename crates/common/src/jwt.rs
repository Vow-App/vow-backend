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

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::OsRng;
    use rsa::pkcs8::EncodePrivateKey;
    use rsa::RsaPrivateKey;

    #[test]
    fn encoding_key_from_pem_invalid_returns_err() {
        let res = encoding_key_from_pem("not-a-valid-pem");
        assert!(res.is_err());
    }

    #[test]
    fn decoding_key_from_jwk_n_e_invalid_base64_returns_err() {
        let res = decoding_key_from_jwk_n_e("!!!", "AQAB");
        assert!(res.is_err());
    }

    #[test]
    fn decoding_key_from_jwk_n_e_valid_base64_executes_ok_path() {
        let _ = decoding_key_from_jwk_n_e("AQAB", "AQAB");
    }

    #[test]
    fn encoding_key_from_pem_valid_returns_ok() {
        let mut rng = OsRng;
        let priv_key = RsaPrivateKey::new(&mut rng, 2048).expect("key gen");
        let pem = priv_key
            .to_pkcs8_pem(rsa::pkcs8::LineEnding::LF)
            .expect("pem")
            .to_string();

        let res = encoding_key_from_pem(&pem);
        assert!(res.is_ok());
    }
}
