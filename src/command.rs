use crate::{Config, WebhookCall};
use laravel::console::Console;

/// Delete stored calls older than the configured retention period.
#[derive(Debug, clap::Parser)]
#[command(name = "webhook-client:prune")]
pub struct PruneWebhookCalls;

#[laravel::console::command]
impl PruneWebhookCalls {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let days = laravel::config().section::<Config>().delete_after_days;
        let count = WebhookCall::prune(days)
            .await
            .map_err(|error| laravel::abort_with(500, error.to_string()))?;
        console.info(format!("Deleted {count} webhook calls."));
        Ok(())
    }
}
