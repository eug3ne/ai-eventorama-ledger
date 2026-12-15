# Operations

## Health

`GET /up` is the dependency-free liveness probe. It returns success after application boot and does not query infrastructure.

`GET /ready` checks PostgreSQL, the configured cache, and the configured storage with bounded requests. It returns `200` with individual check values when ready and `503` otherwise. Tracing and Reverb availability do not block readiness.

## Logs and traces

Use structured fields with `tracing` macros. Laravel attaches request, command, job, and workflow context and returns the request ID in `X-Request-Id`. Containers should use `LOG_FORMAT=json`; production log aggregation should use the same format.

Compose enables native OTLP export to Jaeger at http://localhost:16686. Request, database, queue, workflow, cache, and storage spans use Laravel's instrumentation. Never log passwords, bearer tokens, secret keys, authorization headers, or private payload contents.

## Queues and workflows

Compose runs a worker using Redis queues and the database workflow store. Start a worker on the host with:

```sh
cargo run -- queue:work
```

Run `cargo run -- foundation:verify` to check database, cache, and storage connectivity and a storage write/read/delete cycle. Supply a user ID to also queue a verification job, start a durable workflow, and publish a private user event:

```sh
cargo run -- foundation:verify <user-id>
```

Jobs and workflows use the stable name `foundation.verify`. Give future production jobs and workflows stable names before deploying queued work.

## Bearer tokens

Issue a token for an existing user:

```sh
cargo run -- tokens:create <user-id> "Integration name"
```

The default expiry comes from `API_TOKEN_TTL_DAYS`. Override it with `--expires-in-days=<days>`. Copy the displayed plaintext immediately; it is shown only once.

Revoke a token by its database ID:

```sh
cargo run -- tokens:revoke <token-id>
```

Use the credential as `Authorization: Bearer <token>`. `GET /api/me` returns the owning safe user summary. Revoked, expired, malformed, and unknown tokens receive a `401` response in the shared API error format. Successful authentication updates `last_used_at`.

## Storage and broadcasting

Host development uses local private storage. Compose uses the `agentledger` MinIO bucket. The foundation verification writes and removes `foundation/verification.txt`.

Private channels use `users.{user}` and accept only the matching authenticated user. The dashboard listens for `FoundationVerified` when Reverb is configured. Production should replace local Reverb with managed infrastructure.
