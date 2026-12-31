# ---------- Frontend build ----------
FROM node:22-alpine AS frontend
WORKDIR /app/frontend
RUN npm install -g pnpm@12.31.0
COPY frontend/package.json frontend/pnpm-lock.yaml frontend/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY frontend/ ./
RUN pnpm build

# ---------- Rust build ----------
FROM rust:1.96-slim-bookworm AS backend
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY migrations ./migrations
COPY --from=frontend /app/frontend/dist ./frontend/dist
RUN cargo build --release -p gcbot-app

# ---------- Runtime ----------
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
RUN mkdir -p /app/data /app/logs && chown -R 10001:10001 /app
COPY --from=backend /app/target/release/gcbot /usr/local/bin/gcbot
ENV HOST=0.0.0.0 PORT=18427 DATA_DIR=/app/data DB_PATH=/app/data/app.db LOG_DIR=/app/logs NODE_ENV=production
VOLUME ["/app/data", "/app/logs"]
EXPOSE 18427
USER 10001:10001
CMD ["gcbot"]
