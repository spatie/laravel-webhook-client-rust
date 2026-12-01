use std::{collections::BTreeMap, fmt, sync::Arc};

use crate::{
    DefaultRespondsTo, DefaultSignatureValidator, Error, ProcessEverythingWebhookProfile,
    RespondsToWebhook, SignatureValidator, WebhookProfile,
};

/// Headers retained on a stored webhook. No headers are stored by default.
#[derive(Clone, Debug, Default)]
pub enum StoreHeaders {
    /// Keep no headers.
    #[default]
    None,
    /// Keep all headers, including sensitive values.
    All,
    /// Keep the named headers, compared case-insensitively.
    Only(Vec<String>),
}

/// Settings for one named webhook endpoint.
#[derive(Clone)]
pub struct WebhookConfig {
    /// Endpoint name stored with each call.
    pub name: String,
    /// Secret used by the signature validator. Redacted in Debug output.
    pub signing_secret: String,
    /// Header containing the signature. Defaults to `Signature`.
    pub signature_header_name: String,
    /// Replace to implement another authentication protocol.
    pub signature_validator: Arc<dyn SignatureValidator>,
    /// Replace to decide which authenticated requests are stored and dispatched.
    pub webhook_profile: Arc<dyn WebhookProfile>,
    /// Replace to customize successful and ignored-request responses.
    pub webhook_response: Arc<dyn RespondsToWebhook>,
    /// Which headers to persist.
    pub store_headers: StoreHeaders,
    /// Whether supplied uploads are persisted. Defaults to true.
    pub store_attachments: bool,
}

impl WebhookConfig {
    /// Configure an endpoint with HMAC-SHA256 validation and a JSON `ok` response.
    pub fn new(name: impl Into<String>, signing_secret: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            signing_secret: signing_secret.into(),
            signature_header_name: "Signature".into(),
            signature_validator: Arc::new(DefaultSignatureValidator),
            webhook_profile: Arc::new(ProcessEverythingWebhookProfile),
            webhook_response: Arc::new(DefaultRespondsTo),
            store_headers: StoreHeaders::None,
            store_attachments: true,
        }
    }
}

impl fmt::Debug for WebhookConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebhookConfig")
            .field("name", &self.name)
            .field("signing_secret", &"[redacted]")
            .field("signature_header_name", &self.signature_header_name)
            .field("store_headers", &self.store_headers)
            .field("store_attachments", &self.store_attachments)
            .finish_non_exhaustive()
    }
}

/// Named configurations for applications receiving webhooks from multiple senders.
#[derive(Clone, Debug, Default)]
pub struct WebhookConfigRepository(BTreeMap<String, WebhookConfig>);

impl WebhookConfigRepository {
    /// Insert or replace a configuration by name.
    pub fn add_config(&mut self, config: WebhookConfig) {
        self.0.insert(config.name.clone(), config);
    }
    /// Look up a configuration without inferring its name from a route suffix.
    pub fn get_config(&self, name: &str) -> Result<&WebhookConfig, Error> {
        self.0
            .get(name)
            .ok_or_else(|| Error::ConfigNotFound(name.into()))
    }
}

/// Application-wide defaults registered through package-tools.
#[derive(Clone, Debug)]
pub struct Config {
    /// Named endpoint configurations.
    pub configs: WebhookConfigRepository,
    /// Retention in days. `None` disables pruning.
    pub delete_after_days: Option<u32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            configs: WebhookConfigRepository::default(),
            delete_after_days: Some(30),
        }
    }
}
