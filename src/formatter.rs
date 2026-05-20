use anyhow::Result;
use std::str::FromStr;

use crate::models::{Match, Team};

#[derive(Debug, Clone)]
pub enum OutputFormat {
    Table,
    Plain,
    Json,
}

impl FromStr for OutputFormat {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "table" => Ok(OutputFormat::Table),
            "plain" => Ok(OutputFormat::Plain),
            "json" => Ok(OutputFormat::Json),
            other => anyhow::bail!(
                "Unknown format '{}'. Valid options: table, plain, json",
                other
            ),
        }
    }
}

pub fn format_matches(matches: &[Match], format: &OutputFormat) -> Result<String> {
    match format {
        OutputFormat::Json => Ok(serde_json::to_string_pretty(matches)?),
        OutputFormat::Plain => Ok(format_plain(matches)),
        OutputFormat::Table => Ok(format_table(matches)),
    }
}

fn team_display(team: &Team) -> &str {
    team.short_name.as_deref().unwrap_or(&team.name)
}

fn score_str(m: &Match) -> String {
    match m.status.as_str() {
        "FINISHED" | "IN_PLAY" | "PAUSED" => {
            let h = m.score.full_time.home.unwrap_or(0);
            let a = m.score.full_time.away.unwrap_or(0);
            format!("{}-{}", h, a)
        }
        _ => "vs".to_string(),
    }
}

fn stage_label(stage: &str) -> String {
    stage
        .replace('_', " ")
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_plain(matches: &[Match]) -> String {
    if matches.is_empty() {
        return "No Champions League matches found in the selected period.".to_string();
    }

    let mut lines = vec![
        "UEFA Champions League — Weekly Summary".to_string(),
        "=".repeat(60),
    ];

    for m in matches {
        let date = m.utc_date.format("%Y-%m-%d %H:%M UTC");
        let home = team_display(&m.home_team);
        let away = team_display(&m.away_team);
        let score = score_str(m);
        let stage = stage_label(&m.stage);
        lines.push(format!("[{}]  {} {} {}  ({})", date, home, score, away, stage));
    }

    lines.push(String::new());
    lines.push(format!("Total: {} match(es)", matches.len()));
    lines.join("\n")
}

fn format_table(matches: &[Match]) -> String {
    if matches.is_empty() {
        return "No Champions League matches found in the selected period.".to_string();
    }

    const W_DATE: usize = 19;
    const W_TEAM: usize = 22;
    const W_SCORE: usize = 7;
    const W_STAGE: usize = 18;
    let total_width = W_DATE + 1 + W_TEAM + 1 + W_SCORE + 1 + W_TEAM + 1 + W_STAGE;
    let sep = "─".repeat(total_width);

    let mut lines = vec![
        "UEFA Champions League — Weekly Summary".to_string(),
        sep.clone(),
        format!(
            "{:<W_DATE$} {:<W_TEAM$} {:<W_SCORE$} {:<W_TEAM$} {:<W_STAGE$}",
            "Date (UTC)", "Home Team", "Score", "Away Team", "Stage"
        ),
        sep.clone(),
    ];

    for m in matches {
        let date = m.utc_date.format("%Y-%m-%d %H:%M").to_string();
        let home = team_display(&m.home_team);
        let away = team_display(&m.away_team);
        let score = score_str(m);
        let stage = stage_label(&m.stage);
        lines.push(format!(
            "{:<W_DATE$} {:<W_TEAM$} {:<W_SCORE$} {:<W_TEAM$} {:<W_STAGE$}",
            date, home, score, away, stage
        ));
    }

    lines.push(sep);
    lines.push(format!("Total: {} match(es)", matches.len()));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Match, Score, ScoreDetail, Team};
    use chrono::DateTime;

    fn make_match(
        id: u64,
        status: &str,
        home: &str,
        away: &str,
        home_score: Option<i32>,
        away_score: Option<i32>,
        stage: &str,
    ) -> Match {
        Match {
            id,
            utc_date: DateTime::parse_from_rfc3339("2024-04-09T19:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
            status: status.to_string(),
            stage: stage.to_string(),
            home_team: Team {
                id: 1,
                name: home.to_string(),
                short_name: None,
                tla: None,
            },
            away_team: Team {
                id: 2,
                name: away.to_string(),
                short_name: None,
                tla: None,
            },
            score: Score {
                winner: None,
                duration: None,
                full_time: ScoreDetail { home: home_score, away: away_score },
                half_time: ScoreDetail { home: None, away: None },
            },
        }
    }

    #[test]
    fn test_empty_plain() {
        let out = format_plain(&[]);
        assert!(out.contains("No Champions League matches found"));
    }

    #[test]
    fn test_empty_table() {
        let out = format_table(&[]);
        assert!(out.contains("No Champions League matches found"));
    }

    #[test]
    fn test_table_finished_match() {
        let matches = vec![make_match(1, "FINISHED", "Real Madrid", "Man City", Some(2), Some(1), "QUARTER_FINALS")];
        let out = format_table(&matches);
        assert!(out.contains("Real Madrid"));
        assert!(out.contains("Man City"));
        assert!(out.contains("2-1"));
        assert!(out.contains("Quarter Finals"));
        assert!(out.contains("Total: 1 match(es)"));
    }

    #[test]
    fn test_plain_scheduled_shows_vs() {
        let matches = vec![make_match(2, "SCHEDULED", "Bayern", "Arsenal", None, None, "SEMI_FINALS")];
        let out = format_plain(&matches);
        assert!(out.contains("Bayern"));
        assert!(out.contains("Arsenal"));
        assert!(out.contains("vs"));
        assert!(out.contains("Semi Finals"));
    }

    #[test]
    fn test_score_str_finished() {
        let m = make_match(1, "FINISHED", "A", "B", Some(3), Some(0), "FINAL");
        assert_eq!(score_str(&m), "3-0");
    }

    #[test]
    fn test_score_str_in_play() {
        let m = make_match(1, "IN_PLAY", "A", "B", Some(1), Some(1), "FINAL");
        assert_eq!(score_str(&m), "1-1");
    }

    #[test]
    fn test_score_str_scheduled() {
        let m = make_match(2, "SCHEDULED", "A", "B", None, None, "FINAL");
        assert_eq!(score_str(&m), "vs");
    }

    #[test]
    fn test_stage_label_formats_correctly() {
        assert_eq!(stage_label("QUARTER_FINALS"), "Quarter Finals");
        assert_eq!(stage_label("SEMI_FINALS"), "Semi Finals");
        assert_eq!(stage_label("FINAL"), "Final");
        assert_eq!(stage_label("GROUP_STAGE"), "Group Stage");
    }

    #[test]
    fn test_output_format_from_str() {
        assert!(matches!(OutputFormat::from_str("table").unwrap(), OutputFormat::Table));
        assert!(matches!(OutputFormat::from_str("plain").unwrap(), OutputFormat::Plain));
        assert!(matches!(OutputFormat::from_str("json").unwrap(), OutputFormat::Json));
        assert!(matches!(OutputFormat::from_str("TABLE").unwrap(), OutputFormat::Table));
        assert!(OutputFormat::from_str("xml").is_err());
    }

    #[test]
    fn test_json_format_produces_valid_json() {
        let matches = vec![make_match(1, "FINISHED", "A", "B", Some(1), Some(0), "FINAL")];
        let out = format_matches(&matches, &OutputFormat::Json).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert!(parsed.is_array());
        assert_eq!(parsed.as_array().unwrap().len(), 1);
    }

    #[test]
    fn test_multiple_matches_count() {
        let matches = vec![
            make_match(1, "FINISHED", "A", "B", Some(2), Some(0), "QUARTER_FINALS"),
            make_match(2, "FINISHED", "C", "D", Some(1), Some(1), "QUARTER_FINALS"),
        ];
        let out = format_table(&matches);
        assert!(out.contains("Total: 2 match(es)"));
    }
}
