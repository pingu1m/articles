#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")"

echo "=== cargo check ==="
cargo check 2>&1

echo "=== cargo test ==="
cargo test 2>&1

echo "=== cargo run ==="
cargo run 2>&1

echo "=== ALL PASSED ==="

cd "$(git rev-parse --show-toplevel)"
git add source_code/rust-hello-world/
git commit -m "Add rust-hello-world article code examples

Implements variables, greeting, ownership modules with unit tests.
Companion code for 'Your First Rust Program: A Backend Engineer's Hello World'."
git push origin main
echo "=== PUSHED ==="
