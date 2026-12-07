#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CORPUS="$ROOT_DIR/corpus/expert_easy.txt"

if [ ! -f "$CORPUS" ]; then
    echo "Generating corpus..."
    (cd "$ROOT_DIR/harnesses/rust" && cargo run --release -- generate "$CORPUS" 5000)
fi

echo "Running Rust harness..."
(cd "$ROOT_DIR/harnesses/rust" && cargo run --release -- bench "$CORPUS")
