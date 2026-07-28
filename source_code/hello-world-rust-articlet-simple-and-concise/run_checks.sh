#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="/Users/fgusmao/projects/articles-repo/source_code/hello-world-rust-articlet-simple-and-concise"
REPO_DIR="/Users/fgusmao/projects/articles-repo"
CARGO="/Users/fgusmao/.cargo/bin/cargo"

echo "=== Step 1: cargo check ==="
cd "$PROJECT_DIR"
$CARGO check 2>&1

echo ""
echo "=== Step 2: cargo test ==="
$CARGO test 2>&1

echo ""
echo "=== Step 3: Git commit and push ==="
cd "$REPO_DIR"
git add -A source_code/hello-world-rust-articlet-simple-and-concise/
git add -A .pipeline-runtime/c4b4b9ca/
git commit -m "feat: add hello-world-rust article code examples with tests" || echo "Nothing to commit"
git push origin main

echo ""
echo "=== DONE ==="
