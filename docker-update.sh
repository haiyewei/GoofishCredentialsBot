#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

COMPOSE_FILE="docker-compose.yml"
CONTAINER_NAME="goofishcbot"
IMAGE_NAME="goofishcbot:latest"

has_compose() {
  docker compose version >/dev/null 2>&1
}

has_docker_compose() {
  docker-compose version >/dev/null 2>&1
}

compose() {
  if has_compose; then
    docker compose -f "$COMPOSE_FILE" "$@"
  else
    docker-compose -f "$COMPOSE_FILE" "$@"
  fi
}

echo "[1/4] Removing old container (keep volumes)..."
compose down --remove-orphans >/dev/null 2>&1 || true
docker rm -f "$CONTAINER_NAME" >/dev/null 2>&1 || true

echo "[2/4] Removing old image..."
docker image rm -f "$IMAGE_NAME" >/dev/null 2>&1 || true

echo "[3/4] Building new image..."
docker build --pull -t "$IMAGE_NAME" -f Dockerfile .

echo "[4/4] Starting new container..."
if has_compose || has_docker_compose; then
  # Use compose for run/lifecycle, but NEVER for build (avoid buildx via compose).
  compose up -d --force-recreate --no-build
  compose ps
else
  # Fallback to plain docker run (no compose installed).
  docker run -d \
    --name "$CONTAINER_NAME" \
    --restart unless-stopped \
    --network bridge \
    -p 8793:3000 \
    -e NODE_ENV=production \
    -e TZ=Asia/Shanghai \
    -v goofishcbot_data:/data \
    -v goofishcbot_logs:/logs \
    "$IMAGE_NAME"
  docker ps --filter "name=^/${CONTAINER_NAME}$"
fi
