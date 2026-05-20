mod api;
mod formatter;
mod models;

use anyhow::Result;
use chrono::{Duration, Local};
use clap::Parser;

/// Fetch and summarize UEFA Champions League matches from the past N days.
///
/// Requires a free API key from https://www.football-data.org/client/register
#[derive(Parser)]
#[command(name = "ucl-fetch", version, about, long_about = None)]
struct Cli {
    /// API key for football-data.org (or set FOOTBALL_DATA_API_KEY env var)
    #[arg(short = 'k', long, env = "FOOTBALL_DATA_API_KEY")]
    api_key: String,

    /// Number of past days to include
    #[arg(short = 'd', long, default_value = "7")]
    days: u64,

    /// Output format: table, plain, or json
    #[arg(short = 'f', long, default_value = "table")]
    format: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let output_format: formatter::OutputFormat = cli.format.parse()?;

    let today = Local::now().date_naive();
    let date_from = today - Duration::days(cli.days as i64);

    eprintln!(
        "Fetching UEFA Champions League matches ({} to {})...",
        date_from, today
    );

    let client = api::ApiClient::new(cli.api_key)?;
    let matches = client.fetch_matches(date_from, today)?;

    let output = formatter::format_matches(&matches, &output_format)?;
    println!("{}", output);

    Ok(())
}
