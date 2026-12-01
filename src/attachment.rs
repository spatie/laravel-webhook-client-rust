use crate::Error;
use base64::{Engine, engine::general_purpose::STANDARD};
use laravel::http::UploadedFile;
use serde::{Deserialize, Serialize};

/// Durable upload contents and metadata, independent of the request's temporary file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    /// Sender's original filename. Never use it as a trusted filesystem path.
    pub original_name: String,
    /// Detected MIME type.
    pub mime_type: Option<String>,
    /// Content length in bytes.
    pub size: u64,
    /// Base64-encoded file contents.
    pub content: String,
}
impl Attachment {
    /// Read a Laravel upload before its temporary file is removed.
    pub async fn from_upload(file: &UploadedFile) -> Result<Self, Error> {
        let bytes = file.bytes().await?;
        Ok(Self {
            original_name: file.client_name().into(),
            mime_type: file.content_type().map(str::to_owned),
            size: bytes.len() as u64,
            content: STANDARD.encode(bytes),
        })
    }
    /// Recover bytes without creating an unmanaged temporary file.
    pub fn bytes(&self) -> Result<Vec<u8>, Error> {
        Ok(STANDARD.decode(&self.content)?)
    }
}
