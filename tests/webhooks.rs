//! Public webhook pipeline contracts against Laravel and SQLite.
use async_trait::async_trait;
use axum::body::Body;
use laravel::{
    Application, db,
    foundation::ApplicationBuilder,
    http::{Json, Request, Response},
    testing::MakesConsoleRequests,
};
use serde_json::{Value, json};
use spatie_laravel_webhook_client::*;
use std::sync::{Arc, Mutex};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env(
            "DATABASE_URL",
            "sqlite:////laravel-testing/memory?mode=memory&cache=private",
        )
        .refresh_database()
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.queue.add_connection(
                "webhooks",
                laravel::config::queue::ConnectionConfig::Discard,
            );
        })
}

fn app() -> Application {
    configure().create()
}

fn request(body: &str, signature: Option<&str>) -> Request {
    let mut builder = http::Request::builder()
        .method("POST")
        .uri("https://example.com/hooks?source=payments")
        .header("content-type", "application/json")
        .header("x-event", "first")
        .header("x-event", "second")
        .header("authorization", "not-for-storage");
    if let Some(signature) = signature {
        builder = builder.header("Signature", signature);
    }
    Request::from_http(builder.body(Body::from(body.to_owned())).unwrap())
}

#[derive(Clone, Default)]
struct Collect(Arc<Mutex<Vec<WebhookCall>>>);
#[async_trait]
impl ProcessWebhookJob<WebhookCall> for Collect {
    async fn dispatch(&self, call: WebhookCall) -> Result<(), Error> {
        self.0.lock().unwrap().push(call);
        Ok(())
    }
}

#[tokio::test]
async fn persists_selected_headers_payload_attachments_and_dispatches() {
    let app = app();
    app.scope(async || {
        let mut config = WebhookConfig::new("payments", "secret");
        config.store_headers = StoreHeaders::Only(vec!["X-EVENT".into()]);
        let jobs = Collect::default();
        let processor = WebhookProcessor::new(config, DatabaseWebhookCallModel, jobs.clone());
        let attachment = Attachment {
            original_name: "receipt.txt".into(),
            mime_type: Some("text/plain".into()),
            size: 3,
            content: "YWJj".into(),
        };
        // Literal signature generated independently with Python's hmac over these exact bytes.
        let response = processor
            .process_with_attachments(
                request(
                    r#"{"amount":42,"attachments":"ordinary-input"}"#,
                    Some("f11ef3c8844d043fd2f74675a46e6eebb8dc5d4c36ce7394ddbeede270550284"),
                ),
                std::slice::from_ref(&attachment),
            )
            .await
            .unwrap();
        assert_eq!(response.into_http().status(), 200);
        let id = jobs.0.lock().unwrap()[0].id;
        let call = WebhookCall::find(id).await.unwrap().unwrap();
        assert_eq!(call.name, "payments");
        assert_eq!(call.url, "https://example.com/hooks?source=payments");
        assert_eq!(
            call.payload,
            json!({"amount":42,"attachments":"ordinary-input"})
        );
        assert_eq!(call.header("X-Event").unwrap(), ["first", "second"]);
        assert_eq!(call.headers.len(), 1);
        assert_eq!(call.attachments, Some(vec![attachment]));
        assert_eq!(jobs.0.lock().unwrap()[0].id, call.id);
        assert!(call.exception.is_none());
    })
    .await;
}

#[tokio::test]
async fn invalid_signatures_emit_event_without_storing_or_dispatching() {
    let app = app();
    app.scope(async || {
        let events = laravel::event::fake().only::<InvalidWebhookSignatureEvent>();
        let jobs = Collect::default();
        let processor = WebhookProcessor::new(
            WebhookConfig::new("payments", "secret"),
            DatabaseWebhookCallModel,
            jobs.clone(),
        );
        for signature in [
            None,
            Some("invalid"),
            Some("0000000000000000000000000000000000000000000000000000000000000000"),
        ] {
            assert!(matches!(
                processor.process(request("{}", signature)).await,
                Err(Error::InvalidWebhookSignature)
            ));
        }
        assert_eq!(events.dispatched::<InvalidWebhookSignatureEvent>().len(), 3);
        assert_eq!(db::table("webhook_calls").count().await.unwrap(), 0);
        assert!(jobs.0.lock().unwrap().is_empty());
    })
    .await;
}

struct Ignore;
#[async_trait]
impl WebhookProfile for Ignore {
    async fn should_process(&self, _: &Request, _: &dyn WebhookCallLookup) -> Result<bool, Error> {
        assert_eq!(db::table("webhook_calls").count().await?, 0);
        Ok(false)
    }
}
struct Accepted;
impl RespondsToWebhook for Accepted {
    fn respond_to_valid_webhook(&self, _: &Request, _: &WebhookConfig) -> Result<Response, Error> {
        Ok(Response::new(Json(json!({"accepted":true}))).with_status(202))
    }
}

#[tokio::test]
async fn async_profile_can_skip_storage_and_use_custom_response() {
    let app = app();
    app.scope(async || {
        let mut config = WebhookConfig::new("payments", "secret");
        config.webhook_profile = Arc::new(Ignore);
        config.webhook_response = Arc::new(Accepted);
        let processor = WebhookProcessor::new(config, DatabaseWebhookCallModel, Collect::default());
        let response = processor
            .process(request(
                "{}",
                Some("77325902caca812dc259733aacd046b73817372c777b8d95b402647474516e13"),
            ))
            .await
            .unwrap();
        assert_eq!(response.into_http().status(), 202);
        assert_eq!(db::table("webhook_calls").count().await.unwrap(), 0);
    })
    .await;
}

struct Fail;
#[async_trait]
impl ProcessWebhookJob<WebhookCall> for Fail {
    async fn dispatch(&self, _: WebhookCall) -> Result<(), Error> {
        Err(Error::Custom("queue unavailable".into()))
    }
}

#[tokio::test]
async fn dispatch_failure_is_persisted_and_successful_retry_clears_it() {
    let app = app();
    app.scope(async || {
        let config = WebhookConfig::new("payments", "secret");
        let processor = WebhookProcessor::new(config.clone(), DatabaseWebhookCallModel, Fail);
        assert!(
            processor
                .process(request(
                    "{}",
                    Some("77325902caca812dc259733aacd046b73817372c777b8d95b402647474516e13")
                ))
                .await
                .is_err()
        );
        let mut call = db::table("webhook_calls")
            .first::<WebhookCall>()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            call.exception.as_ref().unwrap()["message"],
            "queue unavailable"
        );
        WebhookProcessor::new(config, DatabaseWebhookCallModel, Collect::default())
            .dispatch(&mut call)
            .await
            .unwrap();
        assert!(
            WebhookCall::find(call.id)
                .await
                .unwrap()
                .unwrap()
                .exception
                .is_none()
        );
    })
    .await;
}

#[derive(Clone)]
struct CustomCall {
    tenant: String,
    payload: Value,
    exception: Option<Value>,
}
#[derive(Default)]
struct CustomModel(Mutex<Vec<CustomCall>>);
#[async_trait]
impl WebhookCallLookup for CustomModel {
    async fn exists(&self, name: &str, payload_key: &str, value: &str) -> Result<bool, Error> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|call| call.tenant == name && call.payload[payload_key].as_str() == Some(value)))
    }
}
#[async_trait]
impl WebhookCallModel for CustomModel {
    type Call = CustomCall;
    async fn store_webhook(
        &self,
        config: &WebhookConfig,
        request: &Request,
        _: &[Attachment],
    ) -> Result<CustomCall, Error> {
        let call = CustomCall {
            tenant: config.name.clone(),
            payload: request.parse()?,
            exception: None,
        };
        self.0.lock().unwrap().push(call.clone());
        Ok(call)
    }
    async fn save_exception(
        &self,
        call: &mut CustomCall,
        exception: Option<Value>,
    ) -> Result<(), Error> {
        call.exception = exception;
        Ok(())
    }
}
struct CustomJob(Arc<Mutex<Option<String>>>);
#[async_trait]
impl ProcessWebhookJob<CustomCall> for CustomJob {
    async fn dispatch(&self, call: CustomCall) -> Result<(), Error> {
        *self.0.lock().unwrap() = Some(call.tenant);
        Ok(())
    }
}

#[tokio::test]
async fn custom_model_type_is_passed_to_custom_job_without_conversion() {
    let recorded = Arc::new(Mutex::new(None));
    let processor = WebhookProcessor::new(
        WebhookConfig::new("tenant-a", "secret"),
        CustomModel::default(),
        CustomJob(recorded.clone()),
    );
    let response = processor
        .process(request(
            "{}",
            Some("77325902caca812dc259733aacd046b73817372c777b8d95b402647474516e13"),
        ))
        .await
        .unwrap();
    assert_eq!(response.into_http().status(), 200);
    assert_eq!(*recorded.lock().unwrap(), Some("tenant-a".into()));
}

struct OnlyNew;
#[async_trait]
impl WebhookProfile for OnlyNew {
    async fn should_process(
        &self,
        request: &Request,
        store: &dyn WebhookCallLookup,
    ) -> Result<bool, Error> {
        let payload: Value = request.parse()?;
        Ok(!store
            .exists("tenant-a", "id", payload["id"].as_str().unwrap())
            .await?)
    }
}

#[tokio::test]
async fn profiles_query_the_selected_store_without_a_default_database() {
    let mut config = WebhookConfig::new("tenant-a", "secret");
    config.webhook_profile = Arc::new(OnlyNew);
    let processor = WebhookProcessor::new(
        config,
        CustomModel::default(),
        CustomJob(Arc::new(Mutex::new(None))),
    );
    for (body, signature) in [
        (
            r#"{"id":"evt_one"}"#,
            "a8ce0cc75e10f0ced3a7ea5f862e1a869813424219aad755b977aa659071fff2",
        ),
        (
            r#"{"id":"evt_one"}"#,
            "a8ce0cc75e10f0ced3a7ea5f862e1a869813424219aad755b977aa659071fff2",
        ),
        (
            r#"{"id":"evt_two"}"#,
            "7bf93f8d8d65b9395714af123ddba8ee68ca89503bbeba398eab692d8fbdbfa1",
        ),
    ] {
        let response = processor
            .process(request(body, Some(signature)))
            .await
            .unwrap();
        assert_eq!(response.into_http().status(), 200);
    }
    let calls = processor.model.0.lock().unwrap();
    assert_eq!(
        calls
            .iter()
            .map(|call| call.payload["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["evt_one", "evt_two"]
    );
}

#[laravel::test(app = app)]
async fn stored_payload_lookup_matches_name_key_and_value(_: Application) {
    let mut request = request(r#"{"id":"evt_one","other":"evt_two"}"#, None);
    request.load_input().await.unwrap();
    DatabaseWebhookCallModel
        .store_webhook(&WebhookConfig::new("payments", "secret"), &request, &[])
        .await
        .unwrap();

    for (name, key, value, expected) in [
        ("payments", "id", "evt_one", true),
        ("other-provider", "id", "evt_one", false),
        ("payments", "id", "evt_two", false),
        ("payments", "other", "evt_two", true),
        ("payments", "missing", "evt_one", false),
    ] {
        assert_eq!(
            DatabaseWebhookCallModel
                .exists(name, key, value)
                .await
                .unwrap(),
            expected,
            "{name}/{key}/{value}",
        );
    }
}

#[derive(laravel::queue::Queueable)]
struct NativeJob {
    id: i64,
}
#[laravel::queue::job(name = "webhook-client-test")]
impl NativeJob {
    async fn handle(self) {}
}

#[laravel::test(app = app)]
async fn stored_times_updates_and_retention_follow_the_application_clock(app: Application) {
    let queue = laravel::queue::fake();
    app.travel_to(
        "2001-02-03T04:05:06.123456Z"
            .parse::<laravel::time::Timestamp>()
            .unwrap(),
    );
    let processor = WebhookProcessor::new(
        WebhookConfig::new("payments", "secret"),
        DatabaseWebhookCallModel,
        QueuedJob::new(|call: WebhookCall| NativeJob { id: call.id }),
    );
    let response = processor
        .process(request(
            "{}",
            Some("77325902caca812dc259733aacd046b73817372c777b8d95b402647474516e13"),
        ))
        .await
        .unwrap();
    assert_eq!(response.into_http().status(), 200);
    let id = queue.pushed::<NativeJob>()[0].id;
    let mut call = WebhookCall::find(id).await.unwrap().unwrap();
    assert_eq!(call.created_at, "2001-02-03 04:05:06.123456");
    assert_eq!(call.updated_at, call.created_at);

    app.travel_to(
        "2001-02-04T05:06:07.654321Z"
            .parse::<laravel::time::Timestamp>()
            .unwrap(),
    );
    DatabaseWebhookCallModel
        .save_exception(&mut call, Some(json!({"message":"retry"})))
        .await
        .unwrap();
    let stored = WebhookCall::find(id).await.unwrap().unwrap();
    assert_eq!(stored.created_at, "2001-02-03 04:05:06.123456");
    assert_eq!(stored.updated_at, "2001-02-04 05:06:07.654321");
    assert_eq!(stored.exception, Some(json!({"message":"retry"})));

    app.travel_to(
        "2001-03-05T04:05:06.123456Z"
            .parse::<laravel::time::Timestamp>()
            .unwrap(),
    );
    assert_eq!(WebhookCall::prune(None).await.unwrap(), 0);
    assert_eq!(WebhookCall::prune(Some(30)).await.unwrap(), 0);
    app.travel_to(
        "2001-03-05T04:05:06.123457Z"
            .parse::<laravel::time::Timestamp>()
            .unwrap(),
    );
    assert_eq!(WebhookCall::prune(Some(30)).await.unwrap(), 1);
    assert!(WebhookCall::find(id).await.unwrap().is_none());
}

#[tokio::test]
async fn dispatches_native_job_with_selected_queue_and_connection() {
    app()
        .scope(async || {
            let queue = laravel::queue::fake();
            QueuedJob::new(|id| NativeJob { id })
                .on_connection("webhooks")
                .on_queue("payments")
                .dispatch(42)
                .await
                .unwrap();
            queue.assert_pushed_where::<NativeJob>(|job| {
                job.id == 42 && job.queue() == "payments" && job.connection() == "webhooks"
            });
        })
        .await;
}

#[tokio::test]
async fn pruning_respects_retention_and_can_be_disabled() {
    let app = app();
    app.scope(async || {
        let mut request = request("{}", None);
        request.load_input().await.unwrap();
        let call = DatabaseWebhookCallModel
            .store_webhook(&WebhookConfig::new("old", "secret"), &request, &[])
            .await
            .unwrap();
        db::table("webhook_calls")
            .filter(db::col("id").eq(call.id))
            .update(db::values! { created_at: "2000-01-01 00:00:00.000000" })
            .await
            .unwrap();
        DatabaseWebhookCallModel
            .store_webhook(&WebhookConfig::new("recent", "secret"), &request, &[])
            .await
            .unwrap();
        assert_eq!(WebhookCall::prune(None).await.unwrap(), 0);
    })
    .await;
    app.command("webhook-client:prune")
        .await
        .assert_successful();
    app.scope(async || {
        let calls = db::table("webhook_calls")
            .get::<WebhookCall>()
            .await
            .unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "recent");
    })
    .await;
}

#[tokio::test]
async fn signature_is_bound_to_original_bytes_and_secret() {
    let config = WebhookConfig::new("payments", "secret");
    for (body, secret) in [("{ }", "secret"), ("{}", "different-secret")] {
        let mut request = request(
            body,
            Some("77325902caca812dc259733aacd046b73817372c777b8d95b402647474516e13"),
        );
        request.load_input().await.unwrap();
        let changed = WebhookConfig::new("payments", secret);
        assert!(
            !config
                .signature_validator
                .is_valid(&request, &changed)
                .unwrap()
        );
    }
    let mut request = request(
        "{}",
        Some("77325902caca812dc259733aacd046b73817372c777b8d95b402647474516e13"),
    );
    request.load_input().await.unwrap();
    assert!(matches!(
        config
            .signature_validator
            .is_valid(&request, &WebhookConfig::new("payments", "")),
        Err(Error::SigningSecretNotSet)
    ));
}
