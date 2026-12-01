---
title: Usage
weight: 4
---

## Configuration and services

Return a provider from a function. Configuration is typed, and the application can replace defaults before services register:

```rust
use laravel::foundation::ServiceProvider;
use spatie_package_tools::Package;

#[derive(Clone)]
struct Options { enabled: bool }

fn service_provider() -> impl ServiceProvider {
    Package::new("my-package")
        .config_defaults(Options { enabled: true })
        .register(|app| {
            app.singleton(|app| async move {
                Ok(app.config().section::<Options>().clone())
            });
        })
}

let app = laravel::Application::configure()
    .replace_env(laravel::config::Env::default())
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| { config.set(Options { enabled: false }); })
    .create();
assert!(!app.config().section::<Options>().enabled);
```

- Config sections passed to `.config_defaults(...)` must implement `Clone + Send + Sync + 'static`.
- Each call adds a config hook. Later values of the same type replace earlier ones.
- The application can override package sections in `with_config` and bindings in `with_services`.
- There is no configuration file to publish.

Read environment-dependent defaults in `.config(...)`:

```rust
use spatie_package_tools::Package;

#[derive(Clone)]
struct Options { enabled: bool }

let provider = Package::new("my-package")
    .config(|config, env| {
        config.set(Options { enabled: env.get("PACKAGE_ENABLED").unwrap_or(true) });
    });
# let app = laravel::Application::configure()
#     .replace_env(laravel::config::Env::default())
#     .with_env("PACKAGE_ENABLED", "false")
#     .with_providers(|providers| { providers.add(provider); })
#     .create();
# assert!(!app.config().section::<Options>().enabled);
```

## Commands

- Register commands by type with `.command::<YourCommand>()`.
- Define names and arguments using the native `#[console::command]` macro and clap.
- Add `clap = { version = "4", features = ["derive"] }` to the package's dependencies when defining commands.
- Repeated registrations follow the framework's last-registration-wins behavior.

```rust
use laravel::console::{Console, clap};
use spatie_package_tools::Package;

#[derive(clap::Parser)]
#[command(name = "package:greet")]
struct Greet { name: String }

#[laravel::console::command]
impl Greet {
    async fn handle(self, console: &mut Console) {
        console.line(format!("Hello {}", self.name));
    }
}

let provider = Package::new("my-package").command::<Greet>();
# use laravel::testing::MakesConsoleRequests;
# let app = laravel::Application::configure()
#     .replace_env(laravel::config::Env::default())
#     .with_providers(|providers| { providers.add(provider); })
#     .create();
# tokio::runtime::Runtime::new().unwrap().block_on(async {
#     app.command("package:greet Rust").await.assert_successful().assert_output_contains("Hello Rust");
# });
```

## Migrations

- Enable the `database` feature and select a driver in your application's `laravel` dependency, or enable `sqlite` for SQLite.
- Pass `laravel::db::migrations!("migrations")` to `.migrations(...)`. The macro resolves the directory in the calling package and embeds its migrations in the binary.
- Migrations register with the application in native name order.
- Registration does not execute SQL.
- The operator runs the application's `migrate` command explicitly.
- Migration names must be unique across all packages and the application.

## Views and routes

- Pass `laravel::embed!("resources/views")` to `.views("my-package", ...)`.
- Render with the native name `my-package::view-name`.
- The application can replace that namespace in `with_views`.
- Directory sources are also accepted, but relative paths resolve against the application, not the package's source tree.

Use the native routing builder inside `.routes(...)`:

```rust
use spatie_package_tools::Package;

let provider = Package::new("status")
    .routes(|routing, _config| {
        routing.api(|route| { route.get("/package-status", || async { "ok" }); });
    });
# use laravel::testing::MakesHttpRequests;
# let app = laravel::Application::configure()
#     .replace_env(laravel::config::Env::default())
#     .with_providers(|providers| { providers.add(provider); })
#     .create();
# tokio::runtime::Runtime::new().unwrap().block_on(async {
#     app.get("/api/package-status").await.assert_ok().assert_see("ok");
# });
```

- Routes see final configuration. Each routes call adds registrations.
- Authentication and middleware remain explicit native routing decisions.

## Lifecycle hooks

- All provider config hooks run before application configuration.
- All registration hooks run after configuration and before application registration callbacks.
- `.register(...)` accepts the native registrar. Use it for lazy bindings, events, schedules, assets or `app.discover(env!("CARGO_CRATE_NAME"))`.
- `.boot(|app| async move { ... })` receives a shared container handle after registration. An error stops startup and later boot hooks.
- Repeated hooks accumulate in declaration order within each phase, even when builder calls from different phases are interleaved.
- Resolve dependencies in service factories rather than during registration.
- Boot hooks and install steps return `laravel::Result<()>`. Package tools propagates the original error without wrapping it, so callers retain the framework's error reporting and downcasting.

See [install commands](install-commands.md) for explicit setup workflows.
