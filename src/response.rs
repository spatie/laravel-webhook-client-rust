use crate::{Error, WebhookConfig};
use laravel::http::{Json, Request, Response};

/// Customize responses for authenticated webhooks, including those the profile ignores.
pub trait RespondsToWebhook: Send + Sync {
    /// Create the response after successful storage and dispatch, or after a profile rejection.
    fn respond_to_valid_webhook(
        &self,
        request: &Request,
        config: &WebhookConfig,
    ) -> Result<Response, Error>;
}

/// Respond with HTTP 200 and `{"message":"ok"}`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultRespondsTo;
impl RespondsToWebhook for DefaultRespondsTo {
    fn respond_to_valid_webhook(&self, _: &Request, _: &WebhookConfig) -> Result<Response, Error> {
        Ok(Response::new(Json(serde_json::json!({"message": "ok"}))))
    }
}
