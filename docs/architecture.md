# Architecture

## Framework layout

AgentLedger follows the Laravel Rust 0.3 application layout. `src/app.rs` owns application configuration, `src/routes/` owns route registration, `src/http/handlers/` owns HTTP exchanges, and `src/models/` contains models, policies, and factories. Migrations live in `database/migrations/` and compile into the application binary.

The root Cargo package is also a one-member workspace. The library name remains `app`, as required by Laravel's testing macros and imports.

## Foundation boundaries

`src/foundation/` contains stable contracts that are independent of HTTP handlers:

- `api.rs`: success and error response types and centralized error rendering
- `config.rs`: typed application configuration sections
- `crypto.rs`: signing and verification interfaces
- `errors.rs`: shared infrastructure errors
- `events.rs`: event metadata and version contracts
- `health.rs`: dependency and storage verification
- `types.rs`: small shared value types

`src/adapters/` contains implementations of foundation contracts. The current Ed25519 adapter is the only external cryptographic implementation. It does not manage keys or implement AgentLedger identity behavior.

Handlers, models, commands, jobs, and workflows may depend on foundation contracts and adapters. Foundation modules do not depend on handlers, routes, jobs, or future business modules.

## Native capabilities

Use Laravel's routing, middleware, typed validation, models, migrations, authentication, policies, queues, workflows, broadcasting, storage, logging, tracing, and test helpers. Do not add parallel abstractions for these capabilities without documenting a compatibility limitation.

Redis backs cache and queues in Compose, while PostgreSQL remains the system of record and workflow store. Storage uses local files on the host and S3-compatible storage in Compose. Reverb and Jaeger are development services, not production deployment requirements.

## Business modules

Future business behavior belongs in focused modules such as `src/identity/` or `src/verification/`. A module may own domain actions, contracts, events, jobs, and workflows while HTTP adapters remain under `src/http/` and models remain under `src/models/`, following framework conventions.

Keep shared modules inside the application until independent reuse or publication justifies extraction. A future extracted package should be a path crate in the Cargo workspace, depend on `laravel-rust` with default features disabled when appropriate, and register any Laravel service provider explicitly in `src/app.rs`.
