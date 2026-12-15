#!/usr/bin/env bash
set -euo pipefail

project_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$project_root"

if ! command -v docker >/dev/null 2>&1; then
    echo "Docker is required. Install Docker Desktop or a Docker Engine with Compose." >&2
    exit 1
fi

if ! docker compose version >/dev/null 2>&1; then
    echo "The Docker Compose plugin is required." >&2
    exit 1
fi

if [[ ! -f .env ]]; then
    cp .env.example .env
    echo "Created .env from .env.example. Existing files are never replaced."
fi

echo "Building local images..."
docker compose build app minio

echo "Starting AgentLedger and its local services..."
docker compose up -d --wait

echo "Checking the application foundation..."
docker compose exec -T app cargo run --locked -- foundation:verify

cat <<'EOF'

AgentLedger is ready:
  App:           http://localhost:8000
  Reverb:        ws://localhost:8080
  Vite:          http://localhost:5173
  MinIO console: http://localhost:9001
  Jaeger:        http://localhost:16686

The default MinIO credentials are agentledger / agentledger-local-only.
They are disposable local credentials, not production secrets.

Useful commands:
  docker compose logs -f app
  docker compose down
  docker compose down --volumes  # Also deletes all local data.
EOF
