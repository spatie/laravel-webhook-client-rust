use crate::Error;
use async_trait::async_trait;

/// Replaceable job dispatch, parameterized by the application's stored call type.
#[async_trait]
pub trait ProcessWebhookJob<C>: Send + Sync {
    /// Enqueue processing. Return an error to persist dispatch failure on the webhook call.
    async fn dispatch(&self, webhook_call: C) -> Result<(), Error>;
}

/// Convert a stored call into an application's native Laravel queue job.
#[derive(Clone, Debug)]
pub struct QueuedJob<F> {
    factory: F,
    connection: Option<String>,
    queue: Option<String>,
}

impl<F> QueuedJob<F> {
    /// Create a dispatcher using the job's configured queue and connection.
    pub fn new(factory: F) -> Self {
        Self {
            factory,
            connection: None,
            queue: None,
        }
    }
    /// Override the native queue connection.
    #[must_use]
    pub fn on_connection(mut self, connection: impl Into<String>) -> Self {
        self.connection = Some(connection.into());
        self
    }
    /// Override the native queue name.
    #[must_use]
    pub fn on_queue(mut self, queue: impl Into<String>) -> Self {
        self.queue = Some(queue.into());
        self
    }
}

#[async_trait]
impl<C, F, J> ProcessWebhookJob<C> for QueuedJob<F>
where
    C: Send + 'static,
    F: Fn(C) -> J + Send + Sync,
    J: laravel::queue::Job,
{
    async fn dispatch(&self, webhook_call: C) -> Result<(), Error> {
        let mut pending = laravel::queue::dispatch((self.factory)(webhook_call));
        if let Some(connection) = &self.connection {
            pending = pending.on_connection(connection.clone());
        }
        if let Some(queue) = &self.queue {
            pending = pending.on_queue(queue.clone());
        }
        pending.await?;
        Ok(())
    }
}
