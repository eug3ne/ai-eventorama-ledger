#!/usr/bin/env bash
set -euo pipefail

project_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$project_root"

compose=(docker compose --project-name agentledger-ci -f compose.yaml)

cleanup() {
    local status=$?
    trap - EXIT

    if [[ $status -ne 0 ]]; then
        "${compose[@]}" logs --no-color app postgres redis minio minio-init jaeger || true
    fi
    "${compose[@]}" down --volumes --remove-orphans || true

    exit "$status"
}
trap cleanup EXIT

"${compose[@]}" build app minio
"${compose[@]}" up -d --wait

curl --fail --silent --show-error --retry 10 --retry-delay 2 --retry-connrefused http://127.0.0.1:8000/up
curl --fail --silent --show-error --retry 10 --retry-delay 2 --retry-connrefused http://127.0.0.1:8000/ready
"${compose[@]}" exec -T app cargo run --locked -- foundation:verify
