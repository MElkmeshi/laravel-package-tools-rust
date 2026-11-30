---
title: Introduction
weight: 1
---

Package tools gives package authors one place to register their package's resources. A `Package` implements the framework's `ServiceProvider` trait, so applications add it with `with_providers`.

- Set typed defaults before application configuration.
- Register embedded migrations without running them.
- Add typed commands, namespaced views and routes.
- Use the native registrar for services, events, schedules and discovery.
- Run installation steps only when the application's operator invokes the install command.

The application owns its configuration overrides, service replacements, authentication and route choices. Packages with no bootstrap work do not need a provider.

Continue with [installation](installation-and-setup.md) and [usage](usage.md).
