#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")"
echo "=== cargo check ==="
cargo check 2>&1
echo ""
echo "=== cargo test ==="
cargo test 2>&1
echo ""
echo "=== ALL PASSED ==="
