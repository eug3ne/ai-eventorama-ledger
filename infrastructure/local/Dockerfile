# syntax=docker/dockerfile:1.7

FROM node:24.22.2-bookworm-slim AS node

FROM rust:1.99.0-bookworm

RUN apt-get update \
    && apt-get install -y --no-install-recommends bash ca-certificates curl libssl-dev pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

WORKDIR /app

COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci

COPY infrastructure/local/entrypoint.sh /usr/local/bin/agentledger-development
RUN chmod +x /usr/local/bin/agentledger-development

ENV CARGO_TERM_COLOR=always

EXPOSE 8000 8080 5173
ENTRYPOINT ["/usr/local/bin/agentledger-development"]
CMD []
