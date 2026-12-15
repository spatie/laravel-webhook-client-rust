use crate::{Attachment, Error, StoreHeaders, WebhookConfig};
use async_trait::async_trait;
use laravel::{db, http::Request};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Stored webhook, queryable through Laravel's native query builder.
#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
pub struct WebhookCall {
    /// Database identifier.
    pub id: i64,
    /// Endpoint configuration name.
    pub name: String,
    /// Full incoming URL, including query string.
    pub url: String,
    /// Selected headers, retaining repeated values.
    #[db(json)]
    pub headers: BTreeMap<String, Vec<String>>,
    /// Parsed request input.
    #[db(json)]
    pub payload: Value,
    /// Persisted file contents and metadata.
    #[db(json)]
    pub attachments: Option<Vec<Attachment>>,
    /// Last dispatch error, cleared before retrying.
    #[db(json)]
    pub exception: Option<Value>,
    /// UTC creation time.
    pub created_at: String,
    /// UTC last modification time.
    pub updated_at: String,
}

impl WebhookCall {
    /// Find a call by its identifier.
    pub async fn find(id: i64) -> Result<Option<Self>, Error> {
        Ok(db::table("webhook_calls").find(id).await?)
    }
    /// Retrieve a stored header case-insensitively, including all repeated values.
    pub fn header(&self, name: &str) -> Option<&[String]> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(Vec::as_slice)
    }
    /// Delete calls older than the configured number of days. `None` disables deletion.
    pub async fn prune(delete_after_days: Option<u32>) -> Result<u64, Error> {
        let Some(days) = delete_after_days else {
            return Ok(0);
        };
        let cutoff = laravel::now()
            .timestamp()
            .checked_sub(std::time::Duration::from_secs(u64::from(days) * 86_400))
            .map_err(|error| Error::Custom(Box::new(error)))?
            .strftime("%Y-%m-%d %H:%M:%S%.6f")
            .to_string();
        Ok(db::table("webhook_calls")
            .filter(db::col("created_at").lt(cutoff))
            .delete()
            .await?)
    }
}

/// Query the same storage that receives incoming webhook calls.
#[async_trait]
pub trait WebhookCallLookup: Send + Sync {
    /// Match a webhook name and a string field in its stored JSON payload.
    /// `payload_key` is relative to the payload, for example `id`.
    async fn exists(&self, name: &str, payload_key: &str, value: &str) -> Result<bool, Error>;
}

/// Replace storage, duplicate lookups, payload extraction, and exception persistence together.
#[async_trait]
pub trait WebhookCallModel: WebhookCallLookup {
    /// An application's own model, passed unchanged to its job dispatcher.
    type Call: Clone + Send + Sync + 'static;
    /// Persist an authenticated request before dispatching it.
    async fn store_webhook(
        &self,
        config: &WebhookConfig,
        request: &Request,
        attachments: &[Attachment],
    ) -> Result<Self::Call, Error>;
    /// Persist or clear the call's last dispatch exception.
    async fn save_exception(
        &self,
        call: &mut Self::Call,
        exception: Option<Value>,
    ) -> Result<(), Error>;
}

/// Default persistent storage using Laravel's configured database connection.
#[derive(Clone, Copy, Debug, Default)]
pub struct DatabaseWebhookCallModel;

#[async_trait]
impl WebhookCallLookup for DatabaseWebhookCallModel {
    async fn exists(&self, name: &str, payload_key: &str, value: &str) -> Result<bool, Error> {
        Ok(db::table("webhook_calls")
            .filter(db::col("name").eq(name))
            .filter(db::col(format!("payload->{payload_key}")).eq(value))
            .exists()
            .await?)
    }
}

#[async_trait]
impl WebhookCallModel for DatabaseWebhookCallModel {
    type Call = WebhookCall;
    async fn store_webhook(
        &self,
        config: &WebhookConfig,
        request: &Request,
        attachments: &[Attachment],
    ) -> Result<WebhookCall, Error> {
        let mut headers = BTreeMap::new();
        for name in request.headers().keys() {
            let keep = match &config.store_headers {
                StoreHeaders::None => false,
                StoreHeaders::All => true,
                StoreHeaders::Only(names) => {
                    names.iter().any(|n| n.eq_ignore_ascii_case(name.as_str()))
                }
            };
            if keep {
                let values = request
                    .headers()
                    .get_all(name)
                    .iter()
                    .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
                    .collect::<Vec<_>>();
                headers.insert(name.to_string(), values);
            }
        }
        let payload: Value = request.parse()?;
        let attachments =
            (config.store_attachments && !attachments.is_empty()).then(|| attachments.to_vec());
        let now = laravel::now().strftime("%Y-%m-%d %H:%M:%S%.6f").to_string();
        let id = db::table("webhook_calls").insert_get_id(db::values! {
            name: config.name.clone(), url: request.full_url(),
            headers: db::Json(&headers), payload: db::Json(&payload), attachments: db::Json(&attachments),
            exception: Option::<String>::None, created_at: now.clone(), updated_at: now.clone(),
        }, "id").await?;
        Ok(WebhookCall {
            id,
            name: config.name.clone(),
            url: request.full_url(),
            headers,
            payload,
            attachments,
            exception: None,
            created_at: now.clone(),
            updated_at: now,
        })
    }
    async fn save_exception(
        &self,
        call: &mut WebhookCall,
        exception: Option<Value>,
    ) -> Result<(), Error> {
        let now = laravel::now().strftime("%Y-%m-%d %H:%M:%S%.6f").to_string();
        db::table("webhook_calls")
            .filter(db::col("id").eq(call.id))
            .update(db::values! {
                exception: exception.as_ref().map(db::Json), updated_at: now.clone(),
            })
            .await?;
        call.exception = exception;
        call.updated_at = now;
        Ok(())
    }
}
