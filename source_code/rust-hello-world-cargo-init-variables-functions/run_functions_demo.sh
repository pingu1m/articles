#!/bin/bash
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")"
echo "=== cargo check -p functions_demo ==="
cargo check -p functions_demo 2>&1
echo "CHECK_EXIT=$?"
echo "=== cargo test -p functions_demo ==="
cargo test -p functions_demo 2>&1
echo "TEST_EXIT=$?"
