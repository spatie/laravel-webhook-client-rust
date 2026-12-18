---
title: Installation and setup
weight: 3
---

Requires Rust 1.99 or newer and Laravel Rust 0.3.0 or newer. Version 0.1.6 uses Laravel Rust 0.3's concrete transaction type; applications staying on Laravel Rust 0.1 or 0.2 must use Webhook Client 0.1.5 or earlier. No database driver is enabled by default. Enable `database-sqlite`, `database-postgres` or `database-mysql`, matching your application. You may instead enable the driver directly on your application's Laravel dependency; Cargo unifies those features.

```sh
cargo add spatie-laravel-webhook-client --features database-sqlite
```

When upgrading from 0.1.0 to 0.1.1, explicitly select a driver if your application previously relied on this package's SQLite default. Stored timestamps, payloads and attachments keep their existing formats; no database migration is needed for the upgrade.

## Configuring the package

The package uses `spatie-laravel-package-tools` from crates.io. Register its native service provider to add typed configuration, the database migration and package commands. Application configuration overrides package defaults.

Version 0.1.9 requires Package Tools 0.1.10. The provider returns `Package<spatie_laravel_webhook_client::Config>` so Laravel Rust 0.4 retains it alongside other nested packages. Update explicit `Package` type annotations to include that marker; `.without_migrations()` remains available.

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

If the application owns the schema, register `service_provider().without_migrations()`.
This skips all bundled migrations, including future additions, but keeps configuration and
commands. Auto-registration stays enabled by default. Rust embeds migrations rather than
publishing PHP files. The application must supply any missing tables and columns;
opting out does not validate or upgrade an existing schema.

## Taking care of routing

Register a normal Laravel route whose handler calls `WebhookProcessor::process`. Use an API route, or explicitly exclude only the webhook endpoint from CSRF checks. A signature is not a CSRF token. Keep request-size limits enabled.

See [usage](usage.md) for the complete handler and queue job.
