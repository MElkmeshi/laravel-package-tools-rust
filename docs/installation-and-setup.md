---
title: Installation
weight: 3
---

- Requires Rust 1.99 or newer and `laravel-rust` 0.1.0. Install Rust using [rustup](https://rustup.rs/).
- This crate is not published to crates.io. Pin the Git dependency to a reviewed commit with `rev`.
- Commit `Cargo.lock` so applications and CI use the same resolved dependencies.

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false }
spatie-laravel-package-tools = { git = "https://github.com/spatie/laravel-package-tools-rust", rev = "f5a00d0986f79b9270a9269739f67baa942b23e1" }
```

- The default features do not select a database driver.
- Enable `database` for `.migrations(...)`. The application must select a native database driver on its `laravel` dependency.
- Enable `sqlite` to select the native SQLite driver and migration support together.
- Register providers explicitly with `Application::configure().with_providers(...)`.

For local development, replace the Git dependency with `{ path = "../laravel-package-tools-rust" }`.
