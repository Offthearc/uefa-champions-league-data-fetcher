# uefa-champions-league-data-fetcher

A CLI tool that fetches UEFA Champions League match data and summarizes games from the last week.

## Prerequisites

- Rust stable (install via [rustup](https://rustup.rs))
- A free API key from [football-data.org](https://www.football-data.org/client/register)

## Setup

```bash
git clone git@github.com:Offthearc/uefa-champions-league-data-fetcher.git
cd uefa-champions-league-data-fetcher
cargo build --release
```

## Usage

Set your API key as an environment variable:

```bash
export FOOTBALL_DATA_API_KEY=your_key_here
```

Run the fetcher (defaults to last 7 days, table format):

```bash
cargo run -- --help
cargo run -- --days 7 --format table
cargo run -- --days 14 --format plain
cargo run -- --api-key YOUR_KEY --format json
```

Or use the compiled binary directly:

```bash
./target/release/ucl-fetch --days 7
```

### Options

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| `--api-key` | `-k` | `$FOOTBALL_DATA_API_KEY` | API key |
| `--days` | `-d` | `7` | Days to look back |
| `--format` | `-f` | `table` | Output format: `table`, `plain`, `json` |

## Run Tests

```bash
cargo test
```

## Lint

```bash
cargo clippy -- -D warnings
```
