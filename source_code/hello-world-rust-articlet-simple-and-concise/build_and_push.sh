#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="/Users/fgusmao/projects/articles-repo/source_code/hello-world-rust-articlet-simple-and-concise"
REPO_DIR="/Users/fgusmao/projects/articles-repo"
RUNTIME_DIR="$REPO_DIR/.pipeline-runtime/c4b4b9ca"
CARGO="$HOME/.cargo/bin/cargo"

echo "=== Step 1: Clean up temp scripts ==="
rm -f "$PROJECT_DIR/run_checks.sh"
rm -f "$PROJECT_DIR/run_cargo_check.sh"
echo "Done."

echo ""
echo "=== Step 2: cargo check ==="
cd "$PROJECT_DIR"
$CARGO check 2>&1

echo ""
echo "=== Step 3: cargo test ==="
$CARGO test 2>&1

echo ""
echo "=== Step 4: Write draft status ==="
mkdir -p "$RUNTIME_DIR"
echo "success" > "$RUNTIME_DIR/draft.status"
echo "Done."

echo ""
echo "=== Step 5: Git commit and push ==="
cd "$REPO_DIR"
git add -A source_code/hello-world-rust-articlet-simple-and-concise/
git add -A .pipeline-runtime/c4b4b9ca/
git commit -m "feat: add hello-world-rust article code examples with tests and draft" || echo "Nothing to commit"
git push origin main

echo ""
echo "=== ALL DONE ==="
