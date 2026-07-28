#!/bin/bash
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")"
echo "=== cargo check -p temp_converter ==="
cargo check -p temp_converter 2>&1
echo "CHECK_EXIT=$?"
echo ""
echo "=== cargo test -p temp_converter ==="
cargo test -p temp_converter 2>&1
echo "TEST_EXIT=$?"
