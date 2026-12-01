---
title: Installation and setup
weight: 3
---

Requires Rust 1.99 or newer and Laravel Rust 0.1.0. SQLite is enabled by default. For another database, disable default features and enable `database-postgres` or `database-mysql`. The framework requires at least one database driver.

```sh
cargo add spatie-laravel-webhook-client --features database-sqlite
```

## Configuring the package

The package uses `spatie-laravel-package-tools` from crates.io. Register its native service provider to add typed configuration, the database migration and package commands. Application configuration overrides package defaults.

```rust
# #[tokio::main]
# async fn main() {
use laravel::{Application, config::Env};
use spatie_laravel_webhook_client::{Config, service_provider};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        config.set(Config { delete_after_days: Some(14), ..Config::default() });
    })
    .create();
# assert_eq!(app.config().section::<Config>().delete_after_days, Some(14));
# }
```

Real applications can use their normal environment loading instead of `replace_env`. Load signing secrets from your environment or secret manager, not source control. Debug output redacts the signing secret.

## Preparing the database

Run the application's `migrate` command after registering the provider. Registration never executes migrations. The migration creates `webhook_calls` with endpoint name, full URL, selected headers, payload, attachments, exception details, and timestamps. Configure a custom storage model if you need another table or extra columns.

## Taking care of routing

Register a normal Laravel route whose handler calls `WebhookProcessor::process`. Use an API route, or explicitly exclude only the webhook endpoint from CSRF checks. A signature is not a CSRF token. Keep request-size limits enabled.

See [usage](usage.md) for the complete handler and queue job.
