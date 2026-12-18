# Changelog

All notable changes to `spatie-laravel-webhook-client` will be documented in this file.

## 0.1.9 - 2026-12-18

- Require Package Tools 0.1.10 so nested providers retain Webhook Client alongside other packages.
- `service_provider()` now returns `Package<Config>`; migration opt-outs remain available.

## 0.1.8 - 2026-12-17

- Support Laravel Rust 0.4 migrations through Package Tools 0.1.9 while retaining Laravel Rust 0.3 support.

## 0.1.7 - 2026-12-15

- Pass the processor's selected storage lookup to webhook profiles. Custom models must implement `WebhookCallLookup`; custom profiles must accept the lookup parameter.
- Keep webhook name and payload-field matching in the selected store, including custom tables and connections.

## 0.1.6 - 2026-12-09

- Support Laravel Rust 0.3 migrations and require Package Tools 0.1.8.
- Require Laravel Rust 0.3 or later and update yanked lockfile dependencies.

## 0.1.5 - 2026-12-07

- Require serde_json 1.0.157 or later to address RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.1.4

- Register bundled migrations on Laravel Rust 0.1 and 0.2 through Package Tools 0.1.6. Laravel 0.1.0 remains supported.
- Test the newest published Laravel release in CI alongside the oldest supported version.

## 0.1.3

- Add `service_provider().without_migrations()` through Package Tools 0.1.5 without changing public configuration structs. Auto-registration remains enabled by default.
- Keep configuration and commands when applications own `webhook_calls`. Opting out skips all bundled migrations, including future additions; applications must supply missing schema.

## 0.1.2 - Unreleased

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## 0.1.1 - 2026-12-01

- Make database drivers opt-in. When upgrading from 0.1.0 to 0.1.1, enable a `database-*` feature here or on your application's Laravel dependency.
- Use Laravel's clock for stored timestamps, dispatch exception updates and pruning, preserving the existing UTC microsecond format.
- Watch the migration directory for additions and renames during development.
- Use native isolated test applications and cover frozen-clock retention boundaries and queued processing.

## 0.1.0 - 2026-12-01

- Receive signed webhooks with customizable validators, async profiles and responses.
- Store calls, selected headers, attachments and dispatch exceptions through replaceable models.
- Dispatch native Laravel jobs with configurable queue connections and retry existing calls.
- Register configuration, migrations and pruning through Laravel package-tools.
