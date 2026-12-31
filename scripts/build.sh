#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

echo "[1/2] Building frontend..."
(
  cd frontend
  pnpm install --frozen-lockfile
  pnpm build
)

echo "[2/2] Building Rust backend (release, embedded SPA)..."
cargo build --release -p gcbot-app
echo "Done: target/release/gcbot"
