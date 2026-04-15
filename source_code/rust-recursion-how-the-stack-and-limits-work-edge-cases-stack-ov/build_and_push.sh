#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

cd "$SCRIPT_DIR"

echo "=== cargo check ==="
cargo check

echo "=== cargo test ==="
cargo test

echo "=== git commit and push ==="
cd "$REPO_ROOT"
git add source_code/rust-recursion-how-the-stack-and-limits-work-edge-cases-stack-ov/
git commit -m "Add Rust recursion demystified code examples with tests"
git push origin main

echo "=== done ==="
