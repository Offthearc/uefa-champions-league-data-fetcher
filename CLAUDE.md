# CLAUDE.md — Rust CLI

## Project type: Rust CLI tool

## Setup
- Rust stable (via rustup)
- Entry point: src/main.rs

## Commands
- Build: `cargo build`
- Run: `cargo run`
- Test: `cargo test`
- Lint: `cargo clippy`
- Format: `cargo fmt`

## Rules
- No unwrap() in library code — use proper error propagation with `?`
- Use clap for CLI argument parsing
- Tests required before marking any feature done
- Update feature_list.json status after each feature is complete
