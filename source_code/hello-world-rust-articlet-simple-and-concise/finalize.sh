#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="/Users/fgusmao/projects/articles-repo/source_code/hello-world-rust-articlet-simple-and-concise"
REPO_DIR="/Users/fgusmao/projects/articles-repo"
RUNTIME_DIR="$REPO_DIR/.pipeline-runtime/c4b4b9ca"
CARGO="$HOME/.cargo/bin/cargo"

cd "$PROJECT_DIR"

echo "=== Step 1: Clean up temp scripts ==="
rm -f "$PROJECT_DIR/run_checks.sh" \
      "$PROJECT_DIR/run_cargo_check.sh" \
      "$PROJECT_DIR/build_and_test.sh" \
      "$PROJECT_DIR/build_and_push.sh" \
      "$PROJECT_DIR/_run.sh"
echo "Done."

echo ""
echo "=== Step 2: cargo check ==="
$CARGO check 2>&1
echo "cargo check passed."

echo ""
echo "=== Step 3: cargo test ==="
$CARGO test 2>&1
echo "cargo test passed."

echo ""
echo "=== Step 4: Write draft status ==="
mkdir -p "$RUNTIME_DIR"
echo "success" > "$RUNTIME_DIR/draft.status"
echo "Status written."

echo ""
echo "=== Step 5: Git add, commit, push ==="
cd "$REPO_DIR"
git add -A "source_code/hello-world-rust-articlet-simple-and-concise/"
git add -A ".pipeline-runtime/c4b4b9ca/"
git commit -m "feat: add hello-world-rust article code examples, tests, and draft" || echo "Nothing to commit."
git push origin main 2>&1 || echo "Push failed or nothing to push."

echo ""
echo "=== Step 6: Self-cleanup ==="
rm -f "$PROJECT_DIR/finalize.sh"
echo "=== ALL DONE ==="
