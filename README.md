# Tools for creating Laravel packages

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-package-tools-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-package-tools-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/laravel-package-tools-rust/blob/main/LICENSE.md)

Define typed configuration defaults, migrations, console commands, views and routes in one native service provider. Add explicit installation steps when a package needs setup.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-package-tools-rust.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/laravel-package-tools-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99 and `laravel-rust` 0.1.0. This crate is private and is not published to crates.io. Use an authenticated Git dependency, pinned to a reviewed commit:

```toml
[dependencies]
spatie-laravel-package-tools = { git = "https://github.com/spatie/laravel-package-tools-rust" }
```

## Usage

```rust
use laravel::foundation::ServiceProvider;
use spatie_package_tools::Package;
# #[derive(Clone, Default)]
# struct PackageConfig { enabled: bool }

fn service_provider() -> impl ServiceProvider {
    Package::new("my-package")
        .config_defaults(PackageConfig::default())
        .register(|app| {
            app.singleton(|app| async move {
                Ok(app.config().section::<PackageConfig>().clone())
            });
        })
}

let app = laravel::Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .create();
# assert_eq!(app.providers().names().len(), 1);
```

See the [usage guide](https://github.com/spatie/laravel-package-tools-rust/blob/main/docs/usage.md).

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](https://github.com/spatie/laravel-package-tools-rust/blob/main/docs/testing.md). The README and Markdown guides are tested by rustdoc, including setup on hidden `# ` lines.

## Changelog

See [CHANGELOG.md](https://github.com/spatie/laravel-package-tools-rust/blob/main/CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](https://github.com/spatie/laravel-package-tools-rust/blob/main/CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](https://github.com/spatie/laravel-package-tools-rust/blob/main/SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [Original package contributors](https://github.com/spatie/laravel-package-tools/graphs/contributors)
- [All contributors](https://github.com/spatie/laravel-package-tools-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/laravel-package-tools-rust/blob/main/LICENSE.md).
