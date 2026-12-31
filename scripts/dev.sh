#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# 启动后端（cargo run），并在退出时清理
cargo run -p gcbot-app &
BACK_PID=$!
trap 'kill $BACK_PID 2>/dev/null || true' EXIT

cd frontend
pnpm install --frozen-lockfile
pnpm dev
