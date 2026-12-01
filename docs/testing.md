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
cargo package --locked
```

README and guide examples compile as rustdoc tests. Examples marked `no_run` require an application database or worker and compile without running those services.

Use Laravel's HTTP, queue and event fakes when testing your application. Test signatures over literal body bytes, not re-serialized JSON. Include missing and incorrect signatures, ignored events, custom model/job types and dispatch failures.

CI checks Linux, macOS, Windows, Rust 1.99, and RustSec advisories. The SQLite integration tests exercise real migrations and persistence.
