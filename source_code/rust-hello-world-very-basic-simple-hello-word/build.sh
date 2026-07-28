#!/bin/bash
CARGO=/Users/fgusmao/.rustup/toolchains/stable-aarch64-apple-darwin/bin/cargo
cd /Users/fgusmao/projects/articles-repo/source_code/rust-hello-world-very-basic-simple-hello-word
echo "=== CHECK ==="
$CARGO check -p hello-world 2>&1
echo "CHECK_EXIT=$?"
echo "=== TEST ==="
$CARGO test -p hello-world 2>&1
echo "TEST_EXIT=$?"
