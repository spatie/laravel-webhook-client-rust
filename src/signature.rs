use hmac::{Hmac, KeyInit, Mac};
use laravel::http::Request;
use sha2::Sha256;

use crate::{Error, WebhookConfig};

/// Replaceable authentication for incoming webhooks.
pub trait SignatureValidator: Send + Sync {
    /// Check the unmodified body and sender credentials. A false result rejects the request.
    fn is_valid(&self, request: &Request, config: &WebhookConfig) -> Result<bool, Error>;
}

/// Verify a lowercase hexadecimal HMAC-SHA256 over the exact request body.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultSignatureValidator;

impl SignatureValidator for DefaultSignatureValidator {
    fn is_valid(&self, request: &Request, config: &WebhookConfig) -> Result<bool, Error> {
        let Some(signature) = request
            .header(config.signature_header_name.as_str())
            .filter(|s| !s.is_empty())
        else {
            return Ok(false);
        };
        if config.signing_secret.is_empty() {
            return Err(Error::SigningSecretNotSet);
        }
        let body = request.content().ok_or(Error::BodyUnavailable)?;
        if signature.len() != 64
            || signature
                .bytes()
                .any(|b| !b.is_ascii_digit() && !(b'a'..=b'f').contains(&b))
        {
            return Ok(false);
        }
        let Ok(signature) = hex::decode(signature) else {
            return Ok(false);
        };
        let mut mac = Hmac::<Sha256>::new_from_slice(config.signing_secret.as_bytes())
            .map_err(|e| Error::Custom(Box::new(e)))?;
        mac.update(body);
        Ok(mac.verify_slice(&signature).is_ok())
    }
}
