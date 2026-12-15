# AgentLedger application

This is a Laravel Rust 0.3 application with an Inertia, Vue 3, TypeScript, and Tailwind CSS frontend. Phase 1 contains the application foundation, not the AgentLedger business domain.

## Project layout

- `src/app.rs`: application configuration, migrations, authentication, routing, middleware, and error handling.
- `src/foundation/`: shared API, configuration, event, cryptographic, error, health, and type contracts.
- `src/adapters/`: implementations of foundation contracts.
- `src/auth/`: bearer-token issuance and request authentication.
- `src/routes/`: web, API, readiness, and broadcast channel registration.
- `src/http/handlers/`: resource-oriented request handlers.
- `src/http/middleware/`: application middleware, including safe shared Inertia props.
- `src/models/`: models, factories, and policies in the same model file.
- `src/jobs/` and `src/workflows/`: operational background verification.
- `src/console/`: token and foundation commands.
- `database/migrations/`: forward-only Rust migrations.
- `resources/js/pages/`: Inertia Vue page components.
- `resources/js/layouts/`, `components/`, `lib/`, and `types/`: reusable frontend code.
- `tests/`: backend feature tests and frontend Vitest configuration/tests.
- `infrastructure/`: local and production container configuration.
- `docs/`: setup, architecture, compatibility, and operations documentation.

## Commands

- Run backend tests: `cargo test --workspace --locked`.
- Lint Rust: `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- Format Rust: `cargo fmt --all`.
- Run application commands: `cargo run -- <command>`, or `laravel <command>` with the CLI installed.
- Run migrations: `cargo run -- migrate`.
- Verify dependencies: `cargo run -- foundation:verify`.
- Issue or revoke a token: `cargo run -- tokens:create <user-id> "Name"` and `cargo run -- tokens:revoke <token-id>`.
- Start host development: `npm run dev`.
- Start container development: `docker compose up --build`.
- Typecheck frontend: `npm run types:check`.
- Lint and format frontend: `npm run check` or `npm run check:fix`.
- Test frontend: `npm test`.
- Build frontend assets: `npm run build`. SSR is disabled.

## Conventions

- Check the installed framework docs first. Never guess Laravel Rust APIs from Laravel PHP or another Rust framework. Use `writing-laravel-rust-apps` to locate version-matched documentation.
- Check sibling files before adding code and follow existing patterns. Keep models, model-specific policies, and factories together.
- Keep handlers lean and resource-oriented. Use typed `Valid<T>` request input, native policies, and explicit authorization.
- Write direct, idiomatic Rust with visible control flow. Do not add speculative repositories, generic managers, or duplicate runtime abstractions.
- Keep foundation contracts independent of HTTP, routes, jobs, and future business modules. Put new business behavior in a focused `src/<module>/` boundary.
- Use Inertia Vue pages and forms. Type page props explicitly and share only safe user data from the backend.
- Write focused application tests with the real test database and subsystem fakes. Do not test framework behavior itself or use throwaway verification scripts.
- Read `docs/adding-a-module.md` before adding a business package and update relevant documentation with configuration changes.

## Skills

Load the relevant skill under `.agents/skills/`:

- `writing-laravel-rust-apps`: version-matched docs, structure, handlers, and Rust style.
- `database-and-models`: models, typed queries, relationships, migrations, and factories.
- `validation-and-input`: typed request validation and custom rules.
- `auth-and-authorization`: session/request guards, auth pages, and policies.
- `queues-and-workflows`: jobs, durable workflows, events, and listeners.
- `testing-laravel-rust-apps`: application tests, database setup, and fakes.
- `inertia-frontend`: server-side Inertia integration, Vue pages, forms, shared props, and frontend checks.
- `upgrading-laravel-rust`: deliberate framework upgrades and upgrade-guide migration steps.
