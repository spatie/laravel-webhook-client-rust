---
title: Testing
weight: 7
---

Run the package checks:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo package --locked --features database-sqlite
```

README and guide examples compile as rustdoc tests. Examples marked `no_run` require an application database or worker and compile without running those services.

Use Laravel's HTTP, queue and event fakes when testing your application. Test signatures over literal body bytes, not re-serialized JSON. Include missing and incorrect signatures, ignored events, custom model/job types and dispatch failures.

Build package test applications with Laravel's native test defaults and database isolation:

```rust
use laravel::{Application, foundation::ApplicationBuilder};
use spatie_laravel_webhook_client::service_provider;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env(
            "DATABASE_URL",
            "sqlite:////laravel-testing/memory?mode=memory&cache=private",
        )
        .refresh_database()
        .with_providers(|providers| { providers.add(service_provider()); })
}

fn create() -> Application { configure().create() }
# let _ = create();
```

Use `#[laravel::test(app = create)]` for tests that take an `Application`. Migrations run when the application boots, so do not run `migrate` in each test. Keep SQLite in the package's dev-dependencies rather than enabling it for every consumer.

The URL above uses a private, memory-only database. Its absolute forward-slash name avoids Laravel Rust 0.1.0 prepending a Windows drive path before SQLx inspects the URL during refresh. `mode=memory` prevents filesystem access and `cache=private` keeps test applications isolated.

Webhook storage, exception updates and retention use `laravel::now()`. Freeze a non-current date with `app.travel_to(timestamp)`, then assert the stored `YYYY-MM-DD HH:MM:SS.ffffff` UTC values. Pruning keeps a call exactly at the retention cutoff and deletes it only once it is older. Use `queue::fake()` while processing a signed request to assert your native job receives the persisted call.

CI checks Linux, macOS, Windows, Rust 1.99, and RustSec advisories. The SQLite integration tests exercise real migrations and persistence.

CI also compiles isolated PostgreSQL-only and MySQL-only consumers and checks that SQLite is absent from their normal dependencies. These are compilation checks, not live server tests. Laravel Rust 0.1.0's generic database layer cannot compile without a concrete driver, so select a driver for package verification too.
