# Dependencies

## Framework features

Laravel Rust is pinned to `=0.3.0`. These native features are enabled:

- `database-postgres`: PostgreSQL models, queries, migrations, sessions, and workflows
- `redis`: Redis cache and queue connections
- `s3`: S3-compatible object storage, including MinIO
- `sqs`: the native Amazon SQS integration for later deployment choices
- `reverb`: the local Reverb WebSocket server
- `opentelemetry`: native OTLP trace export

The application uses Laravel's Tokio runtime, tracing, database APIs, Redis integration, storage drivers, and OpenTelemetry exporter.

## Direct Rust dependencies

Direct cryptographic dependencies are deliberately small:

- `ed25519-dalek` 3: the Ed25519 signing adapter, using the patched Curve25519 5.1 release
- `sha2`: SHA-256 hashing, including bearer-token digests
- `hex`: stable hexadecimal representations

The skeleton also provides Serde, Serde JSON, Thiserror, Tokio, Tracing, and Mimalloc. Use Laravel's UUID, time, string, and numeric types before adding duplicate utility crates.

## Avoid duplicate abstractions

Do not add a direct SQLx dependency for ordinary raw SQL. Use `laravel::db::query!` and models. Do not create another Tokio runtime, Redis client, AWS SDK configuration, or OpenTelemetry exporter for capabilities already covered by enabled framework features.

When adding a dependency, check the Laravel Rust 0.3 documentation and `cargo tree --duplicates`. Record the reason in this file if a competing abstraction is unavoidable.

## Reproducibility

Commit `Cargo.lock`, `package-lock.json`, `rust-toolchain.toml`, and `.nvmrc`. Use `cargo ... --locked` and `npm ci` in automation. CI runs Rust and npm dependency audits, Clippy with warnings denied, and secret scanning. Update dependencies deliberately and rerun the full acceptance suite.
