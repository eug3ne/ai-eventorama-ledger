#!/usr/bin/env bash
set -Eeuo pipefail

cd /app

printf '\n==> Building the application and running migrations\n'
cargo run --locked -- migrate

pids=()

start_process() {
    local name=$1
    shift

    printf '==> Starting %s\n' "$name"
    "$@" > >(sed -u "s/^/[${name}] /") 2>&1 &
    pids+=("$!")
}

shutdown() {
    local status=$?
    trap - EXIT INT TERM

    if ((${#pids[@]})); then
        printf '\n==> Stopping development processes\n'
        for pid in "${pids[@]}"; do
            kill -TERM "$pid" 2>/dev/null || true
        done
        for pid in "${pids[@]}"; do
            wait "$pid" 2>/dev/null || true
        done
    fi

    exit "$status"
}

trap shutdown EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

start_process server ./target/debug/agentledger
start_process queue ./target/debug/agentledger queue:work
start_process reverb ./target/debug/agentledger reverb:start
start_process vite npm run dev:vite -- --host 0.0.0.0

set +e
wait -n "${pids[@]}"
status=$?
set -e

printf '\n==> A development process exited with status %s\n' "$status" >&2
exit "$status"
