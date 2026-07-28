#!/bin/bash
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")"
echo "=== cargo check ==="
cargo check -p greeter_cli 2>&1
echo "EXIT_CODE=$?"
echo "=== cargo test ==="
cargo test -p greeter_cli 2>&1
echo "EXIT_CODE=$?"
