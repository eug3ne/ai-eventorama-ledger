# Framework compatibility

## Pinned baseline

- Laravel Rust crate: 0.3.0
- Application template commit: `fbfe5334914f8dcb3808d6ca4233a80dc5bbc2a2`
- Rust: 1.99.0, edition 2024
- Node.js: 24.22.2
- Frontend: Vue 3, Inertia 3.8, Vite Plus 1.8, Tailwind CSS 4

The crate is pinned with `=0.3.0`. Laravel Rust is beta and releases before 1.0 may change APIs and configuration.

## Verified capabilities

The application compiles with PostgreSQL, Redis, S3, SQS, Reverb, and OpenTelemetry features enabled. Compile-time checks cover native models and relationships, typed validation, session and request guards, policies, queue and workflow declarations, private channels, storage, and structured error responses.

The generated React frontend was converted to Vue because the Rust CLI does not provide a Vue selection flag. Inertia SSR is disabled to keep the initial frontend contract small. `vue-tsc` is required because Vite transpilation does not type-check Vue single-file components.

## Limitations

- Local Reverb is for development only. Production should use managed Reverb or another supported deployment.
- Local object storage is tied to one process. Shared or production deployments should use S3-compatible storage.
- The `/up` route reports application boot, not dependency health. `/ready` performs separate PostgreSQL, cache, and storage checks.
- Laravel's test workflow store is memory-backed. Real workflow durability requires the included workflow migration and the database store.
- No password reset, email verification, social login, SSR, or role system is included in Phase 1.
- Ed25519 support is an adapter and test boundary only. Key generation, storage, rotation, agent identity, ledgers, and anchoring are outside this phase.

## Upgrade process

Read the bundled upgrade guide for the target release before changing the version. Update the crate and application template deliberately, review renamed environment variables and migrations, then run the complete backend, frontend, production build, and Compose acceptance checks.

Use the `upgrading-laravel-rust` skill for release upgrades. Do not widen the version constraint to track beta releases automatically.
