# Adding a module

## Create the boundary

Choose a domain noun and create `src/<module>/mod.rs`. Put domain-specific contracts and actions in that module rather than adding them to `src/foundation/`. Foundation code is reserved for capabilities shared across modules.

Declare the module publicly in `src/lib.rs` when tests or other modules need its API:

```rust
pub mod verification;
```

Laravel discovers attributed jobs, workflows, commands, listeners, and services only in modules compiled by Rust. Remember to declare nested files in the module's `mod.rs`.

## Connect framework adapters

Follow the existing application conventions:

- Add models, policies, and factories together under `src/models/`.
- Add resource handlers under `src/http/handlers/`.
- Register web, API, or channel routes in `src/routes/`.
- Add migrations under `database/migrations/` and use forward-only changes.
- Add queued work under `src/jobs/` and durable work under `src/workflows/`.
- Read environment settings through a typed configuration section, not ad hoc environment reads in handlers.

Depend on foundation contracts where they clarify a real boundary. Do not add repository traits, generic managers, or service wrappers solely for symmetry.

## Add tests and documentation

Place HTTP feature tests in `tests/<module>.rs`. Test authentication, authorization, invalid input, the valid path, persisted changes, and relevant side effects. Test jobs and workflows directly with the framework's application helpers and subsystem fakes.

Document any new environment variables in `.env.example` and `docs/configuration.md`. Record compatibility limitations in `docs/framework-compatibility.md` when framework behavior forces a design choice.

A new module should not require changes to `src/foundation/` unless it introduces a contract needed by at least one other module. Extract a Cargo crate only when independent reuse or publication is required.
