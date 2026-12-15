# Getting started

## Requirements

Use these pinned versions:

- Rust 1.99.0 with Rustfmt and Clippy, installed through `rustup`
- Node.js 24.22.2 and npm
- Docker with the Compose plugin
- Laravel CLI 0.5.x for framework commands

Run `rustup show`, `node --version`, and `docker compose version` to check the environment. Node can also be selected with `nvm use`.

## Container setup

For the automated path, run `bash infrastructure/local/setup.sh`. It builds the images, starts the stack, waits for health checks, and runs the foundation verification.

For the manual path, copy the environment example and set a unique application key:

```sh
cp .env.example .env
cargo run -- key:generate
```

Then run the complete development stack:

```sh
docker compose up --build
```

The application container runs migrations before starting the server, queue worker, Reverb server, and Vite. PostgreSQL, Redis, MinIO, bucket creation, and Jaeger start alongside it.

Open these services:

- Application: http://localhost:8000
- Vite: http://localhost:5173
- Reverb: ws://localhost:8080
- MinIO console: http://localhost:9001
- Jaeger: http://localhost:16686

MinIO uses the disposable local credentials `agentledger` and `agentledger-local-only`. Do not reuse them outside local development.

Run `docker compose down` to stop the stack. Add `--volumes` only when you intend to delete all local databases, objects, and build caches.

## Host setup

Install dependencies and prepare the environment:

```sh
cp .env.example .env
cargo run -- key:generate
npm ci
```

Set `DATABASE_URL` for your PostgreSQL server, then migrate:

```sh
cargo run -- migrate
```

Start the application, queue worker, Reverb server, and Vite:

```sh
npm run dev
```

The host profile defaults to PostgreSQL-backed sessions, cache, queues, and workflows, local file storage, and log broadcasting. The Compose profile overrides these to use Redis, MinIO, Reverb, and Jaeger.

## Verification

Run the backend checks:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Run the frontend checks:

```sh
npm run check
npm run types:check
npm test
npm run build
```

Check the running application and configured dependencies:

```sh
curl --fail http://localhost:8000/up
curl --fail http://localhost:8000/ready
cargo run -- foundation:verify
```

In Compose, run the last command as `docker compose exec app cargo run --locked -- foundation:verify`.
