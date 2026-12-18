#![doc = include_str!("../README.md")]

mod attachment;
mod command;
mod config;
mod error;
mod job;
mod model;
mod processor;
mod profile;
mod response;
mod signature;

pub use attachment::Attachment;
pub use command::PruneWebhookCalls;
pub use config::{Config, StoreHeaders, WebhookConfig, WebhookConfigRepository};
pub use error::Error;
pub use job::{ProcessWebhookJob, QueuedJob};
pub use model::{DatabaseWebhookCallModel, WebhookCall, WebhookCallLookup, WebhookCallModel};
pub use processor::{InvalidWebhookSignatureEvent, WebhookProcessor};
pub use profile::{ProcessEverythingWebhookProfile, WebhookProfile};
pub use response::{DefaultRespondsTo, RespondsToWebhook};
pub use signature::{DefaultSignatureValidator, SignatureValidator};

use spatie_package_tools::Package;

/// Register configuration and the webhook calls migration, without running it.
/// Call `.without_migrations()` when the application owns the schema.
pub fn service_provider() -> Package<Config> {
    Package::<Config>::new("webhook-client")
        .config_defaults(Config::default())
        .migrations(spatie_package_tools::migrations!("database/migrations"))
        .command::<PruneWebhookCalls>()
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
