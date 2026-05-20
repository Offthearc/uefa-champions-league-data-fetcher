#!/bin/bash
set -e
echo "=== Building ==="
cargo build

echo "=== Running tests ==="
cargo test

echo "=== Lint check ==="
cargo clippy -- -D warnings

echo "=== Environment ready ==="
