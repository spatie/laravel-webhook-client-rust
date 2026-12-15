---
title: Customizing the package
weight: 5
---

## Creating your own signature validator

Implement `SignatureValidator` and assign it to `config.signature_validator`. The validator receives the original Laravel request and the endpoint configuration. Return `Ok(false)` for invalid credentials, and an error for operational failures.

```rust
use laravel::http::Request;
use spatie_laravel_webhook_client::{Error, SignatureValidator, WebhookConfig};

struct MyValidator;
impl SignatureValidator for MyValidator {
    fn is_valid(&self, request: &Request, config: &WebhookConfig) -> Result<bool, Error> {
        // Replace with your sender's constant-time signature verification.
        spatie_laravel_webhook_client::DefaultSignatureValidator.is_valid(request, config)
    }
}
let mut config = WebhookConfig::new("payments", "secret");
config.signature_validator = std::sync::Arc::new(MyValidator);
```

## Creating your own webhook profile

Implement the async `WebhookProfile::should_process(&self, &Request, &dyn WebhookCallLookup) -> Result<bool, Error>` method using `#[async_trait::async_trait]`. The processor passes its selected model as the lookup, so a profile can call `store.exists(name, "id", event_id).await?` without assuming a table or database connection. Read the payload with `request.json` or `request.parse` to decide which event types to process. Assign the profile to `config.webhook_profile`. Authenticate in the signature validator; the profile decides whether to do work after authentication.

## Creating your own webhook response

Implement `RespondsToWebhook::respond_to_valid_webhook(&self, &Request, &WebhookConfig) -> Result<Response, Error>` and assign it to `config.webhook_response`. Return Laravel's native `Response`, including your status, body and headers. The response applies both to processed calls and profile-ignored calls. Errors bypass it.

## Using your own WebhookCall model

Implement `WebhookCallLookup` and `WebhookCallModel` for your storage type. Its associated `Call` can be your own Laravel model, including extra columns and methods. It does not have to be the package's `WebhookCall`.

- `exists(name, payload_key, value)` queries the same storage as `store_webhook`, matching both the webhook name and the string payload field. The key is relative to the payload, such as `id`. Propagate lookup failures rather than treating them as missing calls.
- `store_webhook` receives the request, endpoint settings and attachments. It owns payload extraction, header selection and persistence.
- `save_exception` persists or clears dispatch errors on your call type.
- `Call` is passed unchanged to `ProcessWebhookJob<Call>`.

Pass your model to `WebhookProcessor::new`. Implement your own pruning alongside your storage model. The supplied migration and pruning command apply only to the default `webhook_calls` table.

When upgrading from 0.1.6, add the lookup implementation to custom models and the `&dyn WebhookCallLookup` parameter to custom profiles. Profiles that do not query stored calls can ignore the parameter. The default profile still accepts every authenticated webhook.

The default `DatabaseWebhookCallModel` uses Laravel's database connection and query builder. Read stored calls with `WebhookCall::find` or `laravel::db::table("webhook_calls").get::<WebhookCall>()`. Header names are case-insensitive; repeated values remain separate. `StoreHeaders::None` is the default, `Only(vec![...])` selects names, and `All` retains every header. Avoid persisting authorization credentials unnecessarily.

## Creating your own ProcessWebhookJob

Implement the async `ProcessWebhookJob<YourCall>` trait with `async_trait`, or wrap a function that creates your native Laravel job in `QueuedJob::new`. The trait's `dispatch` method enqueues work; it is not a replacement worker loop. Your job controls business logic, retry limits, timeouts and middleware. Use `.on_connection("webhooks").on_queue("payments")` on `QueuedJob` to override the native job defaults, or implement a dispatcher that uses Laravel's pending dispatch builder directly.

Use database constraints and transactions for idempotent business updates. Webhook providers and queues can deliver an event more than once; a profile lookup alone cannot make duplicate processing atomic.
