use crate::{Attachment, Error, ProcessWebhookJob, WebhookCallModel, WebhookConfig};
use laravel::http::{Request, Response};
use serde_json::json;

/// Emitted before rejecting a webhook with an invalid signature.
#[derive(Debug)]
pub struct InvalidWebhookSignatureEvent {
    /// Original request, available to Laravel event listeners.
    pub request: Request,
    /// Endpoint settings with redacted Debug output.
    pub config: WebhookConfig,
}

/// Validate, filter, store, dispatch, and respond using replaceable policies.
#[derive(Clone, Debug)]
pub struct WebhookProcessor<M, J> {
    /// Endpoint settings and policy implementations.
    pub config: WebhookConfig,
    /// Application-selected storage model.
    pub model: M,
    /// Application-selected processing job dispatcher.
    pub job: J,
}

impl<M, J> WebhookProcessor<M, J>
where
    M: WebhookCallModel,
    J: ProcessWebhookJob<M::Call>,
{
    /// Compose an endpoint without erasing custom model types.
    pub fn new(config: WebhookConfig, model: M, job: J) -> Self {
        Self { config, model, job }
    }
    /// Process a Laravel request. Body loading retains original signed bytes.
    pub async fn process(&self, request: Request) -> Result<Response, Error> {
        self.process_with_attachments(request, &[]).await
    }
    /// Process with files extracted using the application's native Laravel upload validation.
    pub async fn process_with_attachments(
        &self,
        mut request: Request,
        attachments: &[Attachment],
    ) -> Result<Response, Error> {
        request.load_input().await?;
        if !self
            .config
            .signature_validator
            .is_valid(&request, &self.config)?
        {
            laravel::event::dispatch(InvalidWebhookSignatureEvent {
                request,
                config: self.config.clone(),
            })
            .await?;
            return Err(Error::InvalidWebhookSignature);
        }
        if self
            .config
            .webhook_profile
            .should_process(&request, &self.model)
            .await?
        {
            let mut call = self
                .model
                .store_webhook(
                    &self.config,
                    &request,
                    if self.config.store_attachments {
                        attachments
                    } else {
                        &[]
                    },
                )
                .await?;
            self.dispatch(&mut call).await?;
        }
        self.config
            .webhook_response
            .respond_to_valid_webhook(&request, &self.config)
    }
    /// Re-dispatch an existing call, clearing any previous error first.
    pub async fn dispatch(&self, call: &mut M::Call) -> Result<(), Error> {
        self.model.save_exception(call, None).await?;
        if let Err(error) = self.job.dispatch(call.clone()).await {
            self.model.save_exception(call, Some(json!({"message": error.to_string(), "trace": std::backtrace::Backtrace::force_capture().to_string()}))).await?;
            return Err(error);
        }
        Ok(())
    }
}
