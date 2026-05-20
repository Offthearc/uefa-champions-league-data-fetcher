use anyhow::{Context, Result};
use chrono::NaiveDate;
use reqwest::blocking::Client;

use crate::models::{Match, MatchesResponse};

const BASE_URL: &str = "https://api.football-data.org/v4";

pub struct ApiClient {
    client: Client,
    api_key: String,
}

impl ApiClient {
    pub fn new(api_key: String) -> Result<Self> {
        let client = Client::new();
        Ok(Self { client, api_key })
    }

    pub fn fetch_matches(&self, date_from: NaiveDate, date_to: NaiveDate) -> Result<Vec<Match>> {
        let url = build_matches_url(date_from, date_to);

        let response = self
            .client
            .get(&url)
            .header("X-Auth-Token", &self.api_key)
            .send()
            .context("Failed to connect to football-data.org API")?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().unwrap_or_default();
            match status.as_u16() {
                403 => anyhow::bail!(
                    "Authentication failed (403). Verify your API key is correct.\nDetails: {}",
                    body
                ),
                429 => anyhow::bail!("Rate limit exceeded (429). Wait a moment and retry."),
                _ => anyhow::bail!("API request failed with status {}: {}", status, body),
            }
        }

        let data: MatchesResponse = response
            .json()
            .context("Failed to parse API response as JSON")?;

        Ok(data.matches)
    }
}

pub fn build_matches_url(date_from: NaiveDate, date_to: NaiveDate) -> String {
    format!(
        "{}/competitions/CL/matches?dateFrom={}&dateTo={}",
        BASE_URL,
        date_from.format("%Y-%m-%d"),
        date_to.format("%Y-%m-%d")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_build_matches_url() {
        let from = NaiveDate::from_ymd_opt(2024, 4, 3).unwrap();
        let to = NaiveDate::from_ymd_opt(2024, 4, 10).unwrap();
        assert_eq!(
            build_matches_url(from, to),
            "https://api.football-data.org/v4/competitions/CL/matches?dateFrom=2024-04-03&dateTo=2024-04-10"
        );
    }

    #[test]
    fn test_build_matches_url_zero_pads_month_and_day() {
        let from = NaiveDate::from_ymd_opt(2025, 1, 5).unwrap();
        let to = NaiveDate::from_ymd_opt(2025, 1, 9).unwrap();
        let url = build_matches_url(from, to);
        assert!(url.contains("dateFrom=2025-01-05"));
        assert!(url.contains("dateTo=2025-01-09"));
    }

    #[test]
    fn test_build_matches_url_contains_competition_code() {
        let from = NaiveDate::from_ymd_opt(2024, 4, 3).unwrap();
        let to = NaiveDate::from_ymd_opt(2024, 4, 10).unwrap();
        let url = build_matches_url(from, to);
        assert!(url.contains("/competitions/CL/matches"));
    }
}
