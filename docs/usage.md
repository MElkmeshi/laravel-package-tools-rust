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

Use `.config(|config, env| { ... })` for environment-dependent defaults. Each call adds a config hook; later values of the same type replace earlier ones. There is no configuration file to publish.

## Commands

Register commands by type with `.command::<YourCommand>()`. Define their names and arguments using the native `#[console::command]` macro and clap. Repeated registrations follow the framework's last-registration-wins behavior.

## Migrations

Enable the `database` feature and select a database driver in your application's `laravel` dependency. Pass `laravel::db::migrations!("migrations")` to `.migrations(...)`. The macro resolves the directory in the calling package and embeds its migrations in the binary.

- Migrations register with the application in native name order.
- Registration does not execute SQL.
- The operator runs the application's `migrate` command explicitly.
- Migration names must be unique across all packages and the application.

## Views and routes

Pass `laravel::embed!("resources/views")` to `.views("my-package", ...)`. Render with the native name `my-package::view-name`. The application can replace that namespace in `with_views`. Directory sources are also accepted, but relative paths resolve against the application, not the package's source tree.

Use the native routing builder inside `.routes(...)`:

```rust
use spatie_package_tools::Package;

let provider = Package::new("status")
    .routes(|routing, _config| {
        routing.api(|route| { route.get("/package-status", || async { "ok" }); });
    });
# let app = laravel::Application::configure().with_providers(|p| { p.add(provider); }).create();
# assert!(app.routes().len() >= 1);
```

Routes see final configuration. Each routes call adds registrations. Authentication and middleware remain explicit native routing decisions.

## Lifecycle hooks

- All provider config hooks run before application configuration.
- All registration hooks run after configuration and before application registration callbacks.
- `.register(...)` accepts the native registrar. Use it for lazy bindings, events, schedules, assets or `app.discover(env!("CARGO_CRATE_NAME"))`.
- `.boot(|app| async move { ... })` receives a shared container handle after registration. An error stops startup and later boot hooks.
- Repeated hooks accumulate in declaration order within each phase, even when builder calls from different phases are interleaved.
- Resolve dependencies in service factories rather than during registration.

See [install commands](install-commands.md) for explicit setup workflows.
