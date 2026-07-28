#!/bin/bash
export PATH="/Users/fgusmao/.cargo/bin:$PATH"
echo "=== cargo check -p hello_cargo ==="
cargo check -p hello_cargo 2>&1
echo "CHECK_EXIT_CODE: $?"
echo ""
echo "=== cargo test -p hello_cargo ==="
cargo test -p hello_cargo 2>&1
echo "TEST_EXIT_CODE: $?"
