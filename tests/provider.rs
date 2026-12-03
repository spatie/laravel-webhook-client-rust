//! Package registration through the native application lifecycle.
use laravel::{Application, config::Env, db, testing::MakesConsoleRequests};
use spatie_laravel_webhook_client::{Config, service_provider};

#[tokio::test]
async fn application_configuration_overrides_package_defaults() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(Config {
                delete_after_days: None,
                ..Config::default()
            });
        })
        .create();
    assert_eq!(app.config().section::<Config>().delete_after_days, None);
}

#[tokio::test]
async fn package_migrations_are_optional_without_disabling_commands() -> laravel::Result<()> {
    for skip in [false, true] {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("DB_CONNECTION", "sqlite")
            .with_env("DATABASE_URL", "sqlite::memory:")
            .with_providers(|providers| {
                let provider = service_provider();
                providers.add(if skip {
                    provider.without_migrations()
                } else {
                    provider
                });
            })
            .create();
        app.command("migrate --force --no-interaction")
            .await
            .assert_successful();
        app.scope(async || {
            assert_eq!(
                db::connection("sqlite")?
                    .schema()
                    .has_table("webhook_calls")
                    .await?,
                !skip
            );
            Ok::<_, laravel::Error>(())
        })
        .await?;
        app.command("list")
            .await
            .assert_successful()
            .assert_output_contains("webhook-client:prune");
        assert_eq!(app.config().section::<Config>().delete_after_days, Some(30));
    }
    Ok(())
}
