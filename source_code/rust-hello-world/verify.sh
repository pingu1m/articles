#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
cd "$(dirname "$0")"

echo "=== cargo check ==="
cargo check 2>&1
echo "CHECK_EXIT=$?"

echo "=== cargo test ==="
cargo test 2>&1
echo "TEST_EXIT=$?"

echo "=== cargo run ==="
cargo run 2>&1
echo "RUN_EXIT=$?"

echo "=== ALL COMPLETE ==="
