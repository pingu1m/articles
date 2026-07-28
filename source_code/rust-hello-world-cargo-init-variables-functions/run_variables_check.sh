#!/bin/bash
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")"
echo "=== cargo check ==="
cargo check -p variables_intro 2>&1
echo "CHECK_EXIT=$?"
echo "=== cargo test ==="
cargo test -p variables_intro 2>&1
echo "TEST_EXIT=$?"
