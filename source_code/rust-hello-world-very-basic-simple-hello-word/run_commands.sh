#!/bin/bash
export PATH="/Users/fgusmao/.cargo/bin:$PATH"

echo "=== cargo check -p hello-world ==="
cargo check -p hello-world 2>&1
CHECK_EXIT=$?
echo "=== cargo check exit code: $CHECK_EXIT ==="

echo ""
echo "=== cargo test -p hello-world ==="
cargo test -p hello-world 2>&1
TEST_EXIT=$?
echo "=== cargo test exit code: $TEST_EXIT ==="
