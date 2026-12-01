use crate::Error;
use laravel::http::Request;

/// Decide whether an authenticated webhook should be stored and processed.
#[async_trait::async_trait]
pub trait WebhookProfile: Send + Sync {
    /// False acknowledges the webhook without storing or dispatching it.
    async fn should_process(&self, request: &Request) -> Result<bool, Error>;
}

/// Accept every authenticated webhook.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessEverythingWebhookProfile;
#[async_trait::async_trait]
impl WebhookProfile for ProcessEverythingWebhookProfile {
    async fn should_process(&self, _: &Request) -> Result<bool, Error> {
        Ok(true)
    }
}
