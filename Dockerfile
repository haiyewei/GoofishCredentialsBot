# syntax=docker/dockerfile:1.7

# Fetch the pre-built release binary instead of rebuilding the frontend/Rust app in Docker.
FROM alpine:3.21 AS fetch

ARG TARGETARCH=amd64
ARG GCBOT_REPO_OWNER=haiyewei
ARG GCBOT_REPO_NAME=GoofishCredentialsBot
ARG GCBOT_VERSION=latest

RUN apk add --no-cache ca-certificates curl tar

RUN set -eux; \
    case "${TARGETARCH}" in \
      amd64) arch="x86_64" ;; \
      arm64) arch="aarch64" ;; \
      *) echo "unsupported TARGETARCH: ${TARGETARCH}" >&2; exit 1 ;; \
    esac; \
    asset="gcbot-${arch}-unknown-linux-musl.tar.gz"; \
    if [ "${GCBOT_VERSION}" = "latest" ]; then \
      url="https://github.com/${GCBOT_REPO_OWNER}/${GCBOT_REPO_NAME}/releases/latest/download/${asset}"; \
    else \
      url="https://github.com/${GCBOT_REPO_OWNER}/${GCBOT_REPO_NAME}/releases/download/${GCBOT_VERSION}/${asset}"; \
    fi; \
    mkdir -p /out /tmp/gcbot; \
    curl -fsSL --retry 10 --retry-delay 3 --retry-all-errors "$url" -o /tmp/gcbot.tar.gz; \
    tar -xzf /tmp/gcbot.tar.gz -C /tmp/gcbot; \
    install -Dm755 /tmp/gcbot/gcbot /out/gcbot

# Runtime
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
RUN mkdir -p /app/data /app/logs && chown -R 10001:10001 /app
COPY --from=fetch /out/gcbot /usr/local/bin/gcbot
ENV HOST=0.0.0.0 PORT=18427 DATA_DIR=/app/data DB_PATH=/app/data/app.db LOG_DIR=/app/logs NODE_ENV=production
VOLUME ["/app/data", "/app/logs"]
EXPOSE 18427
USER 10001:10001
CMD ["gcbot"]
