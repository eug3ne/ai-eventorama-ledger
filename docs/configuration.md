# Configuration

## Environment profiles

`.env.example` documents safe host-development defaults. `.env.testing.example` documents isolated test settings. Real `.env` and `.env.*` files are ignored except for those two examples.

Host development uses PostgreSQL sessions, cache, queues, and workflows, local file storage, text logs, and log broadcasting. Compose overrides connection hosts and enables Redis cache and queues, the database workflow store, MinIO, Reverb, and Jaeger tracing.

Production must set `APP_ENV=production`, `APP_DEBUG=false`, a unique `APP_KEY`, the public `APP_URL`, and production service credentials. Use JSON logs and managed or shared storage. Do not run the development Reverb server as a production scaling solution.

## Secrets

Never commit real application keys, database passwords, bearer tokens, AWS secret keys, Reverb secrets, or OTLP headers. The local MinIO and Reverb credentials in Compose and `.env.example` are explicitly disposable development values.

Only plaintext bearer tokens returned by `tokens:create` need to be copied by a person. They are shown once and are not recoverable later. The database stores only a SHA-256 digest.

## Core settings

- `DATABASE_URL`: PostgreSQL connection string
- `REDIS_URL`, `REDIS_DB`, `REDIS_CACHE_DB`: Redis connection and logical database selection
- `CACHE_STORE`, `QUEUE_CONNECTION`, `WORKFLOW_STORE`: native subsystem drivers
- `FILESYSTEM_DISK`, `AWS_ENDPOINT`, `AWS_BUCKET`, `AWS_USE_PATH_STYLE_ENDPOINT`: local or S3-compatible storage
- `BROADCAST_CONNECTION`, `REVERB_*`, `VITE_REVERB_*`: broadcast publishing, server binding, and browser connection settings
- `OTEL_SERVICE_NAME`, `OTEL_EXPORTER_OTLP_ENDPOINT`, `OTEL_SDK_DISABLED`: tracing configuration
- `API_VERSION`: reported API contract version, currently `v1`
- `API_TOKEN_TTL_DAYS`: default bearer-token lifetime, currently 30 days

Keep the queue and cache in separate logical Redis databases. Queue keys are not application-prefixed, so separate applications should not share a Redis queue server.

## Tests

`src/testing.rs` overrides external systems with memory sessions and cache, synchronous queues, memory workflows, discarded broadcasts, local storage, and disabled telemetry. PostgreSQL remains real so models and migrations are exercised. CI sets `DATABASE_URL` explicitly and copies `.env.testing.example` to `.env.testing`.
