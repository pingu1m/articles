#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

echo "=== Removing old files ==="
rm -f src/basics.rs src/task.rs src/parser.rs run_checks.sh

echo "=== cargo check ==="
cargo check

echo "=== cargo test ==="
cargo test

echo "=== git commit and push ==="
cd ../..
git add source_code/first-steps-in-rust-language-basics-and-syntax-variables-types-o/
git commit -m "feat: rewrite first-steps-in-rust examples to match article outline

- Replace old module structure (basics, task, parser, ownership) with 7
  focused modules matching the article sections
- Each module has pub fn run() entry point and unit tests
- Covers: variables/types, functions/control flow, ownership, borrowing,
  structs/methods, enums/matching, error handling"
git push origin main

echo "=== Done ==="
