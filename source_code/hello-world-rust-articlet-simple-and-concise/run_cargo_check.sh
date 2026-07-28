#!/usr/bin/env zsh
set -euo pipefail
cd /Users/fgusmao/projects/articles-repo/source_code/hello-world-rust-articlet-simple-and-concise
/Users/fgusmao/.rustup/toolchains/stable-aarch64-apple-darwin/bin/cargo check 2>&1
echo "---CHECK DONE---"
/Users/fgusmao/.rustup/toolchains/stable-aarch64-apple-darwin/bin/cargo test 2>&1
echo "---TEST DONE---"
