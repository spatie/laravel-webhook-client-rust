# Receive webhooks in Laravel Rust

Validate incoming webhook signatures, store calls in your database, and dispatch your own Laravel queue jobs. Replace the signature validator, profile, response, model, or job without replacing the request pipeline.

```rust
use spatie_laravel_webhook_client::WebhookConfig;

let config = WebhookConfig::new("payments", "your-signing-secret");
assert_eq!(config.signature_header_name, "Signature");
```

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-webhook-client-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-webhook-client-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

See the [documentation](https://spatie.be/docs/laravel-webhook-client-rust/v1/introduction) for installation, routing, custom models and jobs, attachments, and pruning.

## Installation

```sh
cargo add spatie-laravel-webhook-client --features database-sqlite
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-webhook-client-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
