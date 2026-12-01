/// Errors returned while accepting, persisting, or dispatching a webhook.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The signature is absent, malformed, or doesn't match the original body.
    #[error("The webhook signature is invalid")]
    InvalidWebhookSignature,
    /// The default validator requires a nonempty secret.
    #[error("The signing secret is not configured")]
    SigningSecretNotSet,
    /// Read the body before calling a validator; multipart has no raw content in Laravel.
    #[error("The original request body is unavailable")]
    BodyUnavailable,
    /// A named endpoint has not been registered.
    #[error("Webhook configuration `{0}` was not found")]
    ConfigNotFound(String),
    /// The framework rejected a request or failed an operation.
    #[error("{0}")]
    Framework(laravel::Error),
    /// An attachment couldn't be read.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// Stored attachment content isn't base64.
    #[error(transparent)]
    InvalidAttachment(#[from] base64::DecodeError),
    /// Application-defined storage, validator, or dispatch failure.
    #[error(transparent)]
    Custom(Box<dyn std::error::Error + Send + Sync>),
}

impl From<laravel::Error> for Error {
    fn from(error: laravel::Error) -> Self {
        Self::Framework(error)
    }
}

impl laravel::http::IntoResponse for Error {
    fn into_response(self) -> laravel::http::Response {
        use laravel::http::{Json, Response};
        match self {
            Self::InvalidWebhookSignature => {
                Response::new(Json(serde_json::json!({"message": self.to_string()})))
                    .with_status(400)
            }
            Self::Framework(error) => error.into_response(),
            _ => Response::new(Json(
                serde_json::json!({"message": "Unable to process webhook"}),
            ))
            .with_status(500),
        }
    }
}
