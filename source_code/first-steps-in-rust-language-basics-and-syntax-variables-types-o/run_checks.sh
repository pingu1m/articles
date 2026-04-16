#!/bin/bash
export PATH="$HOME/.cargo/bin:$PATH"
echo "=== cargo check ==="
cargo check 2>&1
echo ""
echo "=== cargo test ==="
cargo test 2>&1
