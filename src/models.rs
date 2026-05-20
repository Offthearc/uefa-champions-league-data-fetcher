use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub id: u64,
    pub name: String,
    pub short_name: Option<String>,
    pub tla: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ScoreDetail {
    pub home: Option<i32>,
    pub away: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Score {
    pub winner: Option<String>,
    pub duration: Option<String>,
    pub full_time: ScoreDetail,
    pub half_time: ScoreDetail,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub id: u64,
    pub utc_date: DateTime<Utc>,
    pub status: String,
    pub stage: String,
    pub home_team: Team,
    pub away_team: Team,
    pub score: Score,
}

#[derive(Debug, Deserialize)]
pub struct MatchesResponse {
    pub matches: Vec<Match>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_finished_match_deserialization() {
        let json = r#"{
            "id": 419243,
            "utcDate": "2024-04-09T19:00:00Z",
            "status": "FINISHED",
            "stage": "QUARTER_FINALS",
            "homeTeam": {
                "id": 86,
                "name": "Real Madrid CF",
                "shortName": "Real Madrid",
                "tla": "RMA"
            },
            "awayTeam": {
                "id": 674,
                "name": "Manchester City FC",
                "shortName": "Man City",
                "tla": "MCF"
            },
            "score": {
                "winner": "HOME_TEAM",
                "duration": "REGULAR",
                "fullTime": {"home": 3, "away": 3},
                "halfTime": {"home": 2, "away": 2}
            }
        }"#;

        let m: Match = serde_json::from_str(json).unwrap();
        assert_eq!(m.id, 419243);
        assert_eq!(m.status, "FINISHED");
        assert_eq!(m.stage, "QUARTER_FINALS");
        assert_eq!(m.home_team.name, "Real Madrid CF");
        assert_eq!(m.away_team.short_name.as_deref(), Some("Man City"));
        assert_eq!(m.score.full_time.home, Some(3));
        assert_eq!(m.score.full_time.away, Some(3));
        assert_eq!(m.score.winner.as_deref(), Some("HOME_TEAM"));
    }

    #[test]
    fn test_scheduled_match_null_score() {
        let json = r#"{
            "id": 99999,
            "utcDate": "2025-05-28T19:00:00Z",
            "status": "SCHEDULED",
            "stage": "FINAL",
            "homeTeam": {"id": 1, "name": "Team A", "shortName": null, "tla": null},
            "awayTeam": {"id": 2, "name": "Team B", "shortName": null, "tla": null},
            "score": {
                "winner": null,
                "duration": null,
                "fullTime": {"home": null, "away": null},
                "halfTime": {"home": null, "away": null}
            }
        }"#;

        let m: Match = serde_json::from_str(json).unwrap();
        assert_eq!(m.status, "SCHEDULED");
        assert!(m.score.full_time.home.is_none());
        assert!(m.score.full_time.away.is_none());
        assert!(m.score.winner.is_none());
    }

    #[test]
    fn test_matches_response_deserialization() {
        let json = r#"{
            "count": 1,
            "matches": [
                {
                    "id": 1,
                    "utcDate": "2024-04-09T19:00:00Z",
                    "status": "FINISHED",
                    "stage": "FINAL",
                    "homeTeam": {"id": 1, "name": "Team A", "shortName": "TA", "tla": "TAA"},
                    "awayTeam": {"id": 2, "name": "Team B", "shortName": "TB", "tla": "TBB"},
                    "score": {
                        "winner": "HOME_TEAM",
                        "duration": "REGULAR",
                        "fullTime": {"home": 1, "away": 0},
                        "halfTime": {"home": 1, "away": 0}
                    }
                }
            ]
        }"#;

        let resp: MatchesResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.matches.len(), 1);
        assert_eq!(resp.matches[0].id, 1);
    }
}
