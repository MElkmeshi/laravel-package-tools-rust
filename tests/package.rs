//! Package behavior through the native application lifecycle.

use laravel::{
    Application,
    config::Env,
    console::{Console, clap},
    container::Inject,
    testing::MakesConsoleRequests,
};
use spatie_package_tools::{InstallCommand, Package};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Options(&'static str);
struct Service(&'static str);

#[derive(clap::Parser)]
#[command(name = "package:inspect")]
struct Inspect;

#[laravel::console::command]
impl Inspect {
    async fn handle(self, service: Inject<Service>, console: &mut Console) {
        console.line(service.0);
    }
}

#[tokio::test]
async fn application_overrides_defaults_and_lazy_services_see_final_config() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(
                Package::new("first")
                    .config_defaults(Options("first"))
                    .config_defaults(Options("package"))
                    .command::<Inspect>()
                    .register(|app| {
                        app.singleton(|app| async move {
                            Ok(Service(app.config().section::<Options>().0))
                        });
                    }),
            );
            providers.add(Package::new("second").config_defaults(17_u32));
        })
        .with_config(|config, _| {
            assert_eq!(config.section::<Options>().0, "package");
            config.set(Options("application"));
        })
        .create();
    assert_eq!(*app.config().section::<u32>(), 17);
    app.command("package:inspect")
        .await
        .assert_successful()
        .assert_output_contains("application");

    let overridden = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(
                Package::new("override")
                    .command::<Inspect>()
                    .register(|app| {
                        app.instance(Service("package"));
                    }),
            );
        })
        .with_services(|app| {
            app.instance(Service("application binding"));
        })
        .create();
    overridden
        .command("package:inspect")
        .await
        .assert_successful()
        .assert_output_contains("application binding");
}

#[tokio::test]
async fn config_reads_environment_and_repeated_boot_hooks_run_before_application_boot() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let first = Arc::clone(&events);
    let second = Arc::clone(&events);
    let last = Arc::clone(&events);
    let app = Application::configure()
        .replace_env(Env::default())
        .with_env("PACKAGE_LABEL", "environment")
        .with_providers(|providers| {
            providers.add(
                Package::new("hooks")
                    .config(|config, env| {
                        config.set(env.get::<String>("PACKAGE_LABEL").unwrap());
                    })
                    .boot(move |app| {
                        let events = Arc::clone(&first);
                        async move {
                            assert_eq!(app.config().section::<String>(), "environment");
                            events.lock().unwrap().push("first");
                            Ok(())
                        }
                    })
                    .boot(move |_| {
                        let events = Arc::clone(&second);
                        async move {
                            events.lock().unwrap().push("second");
                            Ok(())
                        }
                    }),
            );
        })
        .booted(move |_| async move {
            last.lock().unwrap().push("application");
            Ok(())
        })
        .create();
    app.command("list").await.assert_successful();
    assert_eq!(*events.lock().unwrap(), ["first", "second", "application"]);
}

#[tokio::test]
async fn boot_error_prevents_later_hooks_and_commands() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(
                Package::new("failing")
                    .boot(|_| async { Err(std::io::Error::other("broken boot").into()) })
                    .boot(|_| async { panic!("later hook must not execute") }),
            );
        })
        .create();
    app.command("list")
        .await
        .assert_failed()
        .assert_error_output_contains("broken boot");
}

#[tokio::test]
async fn routes_accumulate_and_views_allow_application_overrides() -> laravel::Result<()> {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(
                Package::new("resources")
                    .config_defaults(Options("/from-config"))
                    .views("package", laravel::embed!("tests/views"))
                    .routes(|routing, config| {
                        let path = config.section::<Options>().0;
                        routing.routes(move |route| {
                            route.get(path, || async { "package" });
                        });
                    })
                    .routes(|routing, _| {
                        routing.routes(|route| {
                            route.get("/second", || async { "second" });
                        });
                    }),
            );
        })
        .create();
    app.command("route:list")
        .await
        .assert_successful()
        .assert_output_contains("from-config")
        .assert_output_contains("second");
    app.scope(async || {
        let html = laravel::view::view(
            "package::greeting",
            laravel::view::data! { name => "Spatie" },
        )
        .render()?;
        assert_eq!(html.to_string().trim(), "Hello Spatie");
        Ok::<_, laravel::Error>(())
    })
    .await?;

    let overridden = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers
                .add(Package::new("resources").views("package", laravel::embed!("tests/views")));
        })
        .with_views(|views, _| {
            views.namespace("package", laravel::embed!("tests/overrides"));
        })
        .create();
    overridden
        .scope(async || {
            let html = laravel::view::view(
                "package::greeting",
                laravel::view::data! { name => "Spatie" },
            )
            .render()?;
            assert_eq!(html.to_string().trim(), "Override Spatie");
            Ok(())
        })
        .await
}

#[derive(clap::Parser)]
#[command(name = "package:install")]
struct Install {
    #[arg(long)]
    fail: bool,
}

#[laravel::console::command]
impl Install {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        InstallCommand::new("package")
            .step("Prepare", |console| {
                Box::pin(async move {
                    console.line("prepared");
                    Ok(())
                })
            })
            .step("Configure", move |console| {
                Box::pin(async move {
                    if self.fail {
                        return Err(std::io::Error::other("installation rejected").into());
                    }
                    console.line("configured");
                    Ok(())
                })
            })
            .step("Finish", |console| {
                Box::pin(async move {
                    console.line("finished");
                    Ok(())
                })
            })
            .run(console)
            .await
    }
}

#[tokio::test]
async fn installer_is_explicit_ordered_and_stops_on_error() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(Package::new("package").install_command::<Install>());
        })
        .create();
    app.command("list")
        .await
        .assert_successful()
        .assert_output_missing("prepared");
    let success = app.command("package:install").await;
    success.assert_successful();
    assert_eq!(
        success.output().trim(),
        "Prepare\nprepared\nConfigure\nconfigured\nFinish\nfinished\npackage has been installed!"
    );
    app.command("package:install --fail")
        .await
        .assert_failed()
        .assert_output_contains("prepared")
        .assert_error_output_contains("installation rejected")
        .assert_output_missing("Finish")
        .assert_output_missing("has been installed");
}

#[cfg(feature = "database")]
#[tokio::test]
async fn embedded_migrations_only_execute_when_requested_and_run_once() -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;
    let url = format!(
        "sqlite://{}?mode=rwc",
        directory.path().join("package.sqlite").display()
    );
    let app = Application::configure()
        .for_testing(directory.path())
        .with_config(move |config, _| {
            config.database.default = "sqlite".into();
            config.database.add_connection(
                "sqlite",
                laravel::config::database::ConnectionConfig::new(url),
            );
        })
        .with_providers(|providers| {
            providers.add(
                Package::new("database").migrations(laravel::db::migrations!("tests/migrations")),
            );
        })
        .create();
    app.scope(async || {
        assert!(
            !laravel::db::connection("sqlite")?
                .schema()
                .has_table("package_records")
                .await?
        );
        Ok::<_, laravel::Error>(())
    })
    .await?;
    app.command("migrate --force").await.assert_successful();
    app.scope(async || {
        assert!(
            laravel::db::connection("sqlite")?
                .schema()
                .has_table("package_records")
                .await?
        );
        Ok::<_, laravel::Error>(())
    })
    .await?;
    app.command("migrate --force").await.assert_successful();
    Ok(())
}
