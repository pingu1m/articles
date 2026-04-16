#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="/Users/fgusmao/projects/articles-repo/source_code/first-steps-in-rust-language-basics-and-syntax-variables-types-o"
REPO_DIR="/Users/fgusmao/projects/articles-repo"
CARGO="/Users/fgusmao/.cargo/bin/cargo"

echo "=== Step 1: Remove old unused files ==="
rm -f "$PROJECT_DIR/src/basics.rs"
rm -f "$PROJECT_DIR/src/task.rs"
rm -f "$PROJECT_DIR/src/parser.rs"
rm -f "$PROJECT_DIR/run_checks.sh"
rm -f "$PROJECT_DIR/delete_old_files.sh"
rm -f "$PROJECT_DIR/delete_files.py"
rm -f "$PROJECT_DIR/run_build.sh"
echo "Done."

echo ""
echo "=== Step 2: cargo check ==="
cd "$PROJECT_DIR"
$CARGO check 2>&1

echo ""
echo "=== Step 3: cargo test ==="
$CARGO test 2>&1

echo ""
echo "=== Step 4: Git commit and push ==="
cd "$REPO_DIR"
git add -A source_code/first-steps-in-rust-language-basics-and-syntax-variables-types-o/
git commit -m "feat: rewrite first-steps-in-rust examples to match article outline"
git push origin main
