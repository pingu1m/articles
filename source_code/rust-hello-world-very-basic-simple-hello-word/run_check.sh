#!/bin/bash
cd /Users/fgusmao/projects/articles-repo/source_code/rust-hello-world-very-basic-simple-hello-word
/Users/fgusmao/.cargo/bin/cargo check -p greeter-cli 2>&1
echo "EXIT_CODE=$?"
echo "---"
/Users/fgusmao/.cargo/bin/cargo test -p greeter-cli 2>&1
echo "EXIT_CODE=$?"
