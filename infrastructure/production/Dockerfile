# syntax=docker/dockerfile:1.7

FROM node:24.22.2-bookworm-slim AS frontend-build
WORKDIR /app

COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci

COPY tsconfig.json vite.config.ts ./
COPY resources ./resources
COPY public ./public

ARG VITE_REVERB_APP_KEY=""
ARG VITE_REVERB_HOST="localhost"
ARG VITE_REVERB_PORT="8080"
ARG VITE_REVERB_SCHEME="http"
ENV VITE_REVERB_APP_KEY=${VITE_REVERB_APP_KEY} \
    VITE_REVERB_HOST=${VITE_REVERB_HOST} \
    VITE_REVERB_PORT=${VITE_REVERB_PORT} \
    VITE_REVERB_SCHEME=${VITE_REVERB_SCHEME}
RUN npm run build

FROM rust:1.99.0-bookworm AS rust-build
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends libssl-dev pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs rust-toolchain.toml ./
COPY src ./src
COPY database ./database
COPY resources ./resources
COPY public ./public
COPY --from=frontend-build /app/public/build ./public/build

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/agentledger /usr/local/bin/agentledger

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl libpq5 libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 agentledger \
    && useradd --uid 10001 --gid agentledger --create-home agentledger

WORKDIR /app

COPY --from=rust-build /usr/local/bin/agentledger /usr/local/bin/agentledger
COPY public ./public
COPY --from=frontend-build /app/public/build ./public/build
COPY resources ./resources
COPY storage ./storage

RUN mkdir -p storage/app/private storage/app/public \
        storage/framework/cache storage/framework/sessions storage/framework/views storage/logs \
    && chown -R agentledger:agentledger storage

ENV APP_BASE_PATH=/app \
    APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    LOG_FORMAT=json \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000

USER agentledger
EXPOSE 8000
STOPSIGNAL SIGTERM

HEALTHCHECK --interval=10s --timeout=5s --start-period=30s --retries=6 \
    CMD curl --fail --silent --show-error http://127.0.0.1:8000/up || exit 1

ENTRYPOINT ["/usr/local/bin/agentledger"]
CMD []
