---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer and `laravel-rust` 0.1.0. Install Rust using [rustup](https://rustup.rs/).

This private crate is not published. Add a Git dependency and pin `rev` to the commit you have reviewed. Cargo records the resolved commit in `Cargo.lock`:

```toml
[dependencies]
spatie-laravel-package-tools = { git = "https://github.com/spatie/laravel-package-tools-rust" }
```

- The default features do not select a database driver.
- Enable `database` for `.migrations(...)`. The application must select a native database driver on its `laravel` dependency.
- Enable `sqlite` to select the native SQLite driver and migration support together.
- Register providers explicitly with `Application::configure().with_providers(...)`.
- For private Git dependencies in CI, use a repository secret named `SPATIE_GITHUB_TOKEN` with read access to the dependency repository. Never put a token in the dependency URL or lockfile.

For local development, replace the Git dependency with `{ path = "../laravel-package-tools-rust" }`.
