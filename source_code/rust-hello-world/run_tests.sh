#!/usr/bin/env zsh
set -euo pipefail
cd /Users/fgusmao/projects/articles-repo/source_code/rust-hello-world
/Users/fgusmao/.rustup/toolchains/stable-aarch64-apple-darwin/bin/cargo check 2>&1
echo "---CHECK DONE---"
/Users/fgusmao/.rustup/toolchains/stable-aarch64-apple-darwin/bin/cargo test 2>&1
echo "---TEST DONE---"
/Users/fgusmao/.rustup/toolchains/stable-aarch64-apple-darwin/bin/cargo run 2>&1
echo "---RUN DONE---"
