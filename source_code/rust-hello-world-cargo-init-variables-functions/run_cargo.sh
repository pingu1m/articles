#!/bin/bash
export PATH="/Users/fgusmao/.cargo/bin:$PATH"
echo "=== cargo check -p variables_intro ==="
cargo check -p variables_intro 2>&1
echo "CHECK_EXIT_CODE: $?"
echo ""
echo "=== cargo test -p variables_intro ==="
cargo test -p variables_intro 2>&1
echo "TEST_EXIT_CODE: $?"
