#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

echo "[1/4] Frontend Biome check..."
(cd frontend && pnpm check)

echo "[2/4] Frontend typecheck..."
(cd frontend && pnpm typecheck)

echo "[3/4] Frontend build..."
(cd frontend && pnpm build)

echo "[4/4] Rust tests..."
cargo test --workspace

echo "All checks passed."
