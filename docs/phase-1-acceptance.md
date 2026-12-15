# Phase 1 acceptance

## Toolchain and dependencies

- Rust 1.99.0 and Node 24.22.2 are pinned.
- Laravel Rust is pinned to 0.3.0 and Cargo/npm lockfiles are committed.
- Framework-native capabilities are used instead of parallel runtimes.
- Beta limitations and the upgrade process are documented.

## Backend

- Web and API routes use native middleware and typed validation.
- PostgreSQL migrations include users, sessions, cache, queues, API tokens, and workflows.
- Registration, throttled login, logout, and a protected dashboard work.
- Bearer tokens are issued once, stored only as hashes, and support expiry and revocation.
- A policy allows users to view only their own API profile.
- Shared API success and error contracts include request IDs and safe error messages.
- `/up` provides liveness and `/ready` checks configured dependencies.
- Redis queues, database workflows, private broadcasting, local/S3 storage, JSON logs, and OTLP tracing have application-level verification.

## Frontend

- Vue 3, TypeScript, Inertia, Vite Plus, and Tailwind build successfully.
- Authentication pages, application and authentication layouts, reusable controls, and error handling are present.
- Shared props contain safe user data only.
- Type checking, formatting/linting, component tests, and production builds pass.

## Development and CI

- Host and full Compose setup are documented.
- Compose includes the app, worker, Vite, Reverb, PostgreSQL, Redis, MinIO, and Jaeger.
- CI runs backend and frontend checks, dependency audits, secret scanning, a production image build, and Compose smoke tests.
- No real environment files or secrets are committed.
- `docs/adding-a-module.md` explains module additions without restructuring the foundation.

## Final verification record

Backend formatting, Clippy, and all 20 tests pass against PostgreSQL. Frontend type checks, formatting/linting, five component tests, and production builds pass. Cargo and npm audits report no vulnerabilities, and the staged source secret scan reports no findings.

The complete Compose stack becomes healthy. `/up`, `/ready`, and `foundation:verify` pass with PostgreSQL, Redis, MinIO, Reverb, and OTLP enabled. JSON logs contain request, trace, and span IDs. Real HTTP registration, bearer issuance, authenticated `/api/me`, revocation, and the post-revocation `401` pass. The queued verification job drains and the database-backed workflow reaches `completed`.

The production Docker image builds successfully and runs as UID `10001` with JSON logging configured.
