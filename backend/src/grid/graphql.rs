use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::domain::{
    GameRecord, PlayerProfile, Role, RolePick, SeriesData, SeriesSummary, Side, TeamRoster,
};
use crate::engine::fearless::assign_roles;
use crate::grid::GridError;

/// League of Legends title ID in the GRID Central Data API.
pub const LOL_TITLE_ID: u32 = 3;

pub const CENTRAL_DATA_SERIES_QUERY: &str = r#"
query RecentLolEsportsSeries($titleId: ID!, $limit: Int!) {
  allSeries(
    filter: { titleId: $titleId, types: ESPORTS }
    first: $limit
    orderBy: StartTimeScheduled
    orderDirection: DESC
  ) {
    edges {
      node {
        id
        startTimeScheduled
        tournament {
          name
        }
        format {
          name
        }
        teams {
          baseInfo {
            id
            name
            nameShortened
          }
        }
      }
    }
  }
}
"#;

pub const SERIES_STATE_QUERY: &str = r#"
query LolSeriesState($seriesId: ID!) {
  seriesState(id: $seriesId) {
    id
    started
    finished
    teams {
      id
      name
      score
    }
    games {
      sequenceNumber
      finished
      clock {
        currentSeconds
      }
      teams {
        id
        name
        side
        won
        kills
        netWorth
        players {
          id
          name
          kills
          deaths
          assists
          character {
            name
          }
        }
      }
      draftActions {
        type
        drafter {
          id
        }
        draftable {
          name
        }
      }
    }
  }
}
"#;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphQlRequest {
    pub query: String,
    pub variables: Value,
}

#[derive(Debug, Deserialize)]
pub struct GraphQlResponse<T> {
    pub data: Option<T>,
    pub errors: Option<Vec<GraphQlErrorItem>>,
}

#[derive(Debug, Deserialize)]
pub struct GraphQlErrorItem {
    pub message: String,
}

pub fn build_series_list_request(limit: usize) -> GraphQlRequest {
    GraphQlRequest {
        query: CENTRAL_DATA_SERIES_QUERY.trim().to_string(),
        variables: json!({
            "titleId": LOL_TITLE_ID.to_string(),
            "limit": limit,
        }),
    }
}

pub fn build_series_state_request(series_id: &str) -> GraphQlRequest {
    GraphQlRequest {
        query: SERIES_STATE_QUERY.trim().to_string(),
        variables: json!({
            "seriesId": series_id,
        }),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AllSeriesData {
    all_series: SeriesConnection,
}

#[derive(Debug, Deserialize)]
struct SeriesConnection {
    edges: Vec<SeriesEdge>,
}

#[derive(Debug, Deserialize)]
struct SeriesEdge {
    node: SeriesNode,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeriesNode {
    id: String,
    start_time_scheduled: Option<String>,
    tournament: Option<NamedField>,
    format: Option<NamedField>,
    teams: Vec<TeamParticipant>,
}

#[derive(Debug, Deserialize)]
struct NamedField {
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TeamParticipant {
    base_info: Option<TeamBaseInfo>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TeamBaseInfo {
    name: String,
    name_shortened: Option<String>,
}

pub fn parse_series_list_response(raw_json: &str) -> Result<Vec<SeriesSummary>, GridError> {
    let parsed: GraphQlResponse<AllSeriesData> =
        serde_json::from_str(raw_json).map_err(|e| GridError::Parse(e.to_string()))?;

    if let Some(errors) = parsed.errors
        && !errors.is_empty()
    {
        let joined = errors
            .into_iter()
            .map(|e| e.message)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(GridError::Upstream(joined));
    }

    let data = parsed
        .data
        .ok_or_else(|| GridError::Parse("missing `data` in GRID Central Data response".into()))?;

    let mut summaries = Vec::new();
    for edge in data.all_series.edges {
        let node = edge.node;
        if node.teams.len() < 2 {
            continue;
        }
        let team_a = node.teams[0].base_info.as_ref();
        let team_b = node.teams[1].base_info.as_ref();
        let (team_a_name, team_a_code) = match team_a {
            Some(t) => (
                t.name.clone(),
                t.name_shortened
                    .clone()
                    .unwrap_or_else(|| abbreviate(&t.name)),
            ),
            None => ("Blue Side".to_string(), "BLU".to_string()),
        };
        let (team_b_name, team_b_code) = match team_b {
            Some(t) => (
                t.name.clone(),
                t.name_shortened
                    .clone()
                    .unwrap_or_else(|| abbreviate(&t.name)),
            ),
            None => ("Red Side".to_string(), "RED".to_string()),
        };
        let date = node
            .start_time_scheduled
            .unwrap_or_default()
            .chars()
            .take(10)
            .collect();

        summaries.push(SeriesSummary {
            id: node.id,
            tournament: node
                .tournament
                .map(|t| t.name)
                .unwrap_or_else(|| "GRID Esports Series".to_string()),
            patch: "LIVE".to_string(),
            date,
            format: node
                .format
                .map(|f| f.name)
                .unwrap_or_else(|| "Bo5 Fearless".to_string()),
            team_a_code,
            team_a_name,
            team_b_code,
            team_b_name,
            score_a: 0,
            score_b: 0,
            games_played: 0,
        });
    }

    Ok(summaries)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeriesStateData {
    series_state: Option<GridSeriesState>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GridSeriesState {
    id: String,
    teams: Vec<GridSeriesTeam>,
    games: Vec<GridGameState>,
}

#[derive(Debug, Deserialize)]
struct GridSeriesTeam {
    id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GridGameState {
    sequence_number: u8,
    clock: Option<GridClock>,
    teams: Vec<GridGameTeam>,
    #[serde(default)]
    draft_actions: Vec<GridDraftAction>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GridClock {
    current_seconds: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GridGameTeam {
    id: String,
    #[serde(default)]
    _name: Option<String>,
    side: Option<String>,
    won: Option<bool>,
    #[serde(default)]
    players: Vec<GridPlayerState>,
}

#[derive(Debug, Deserialize)]
struct GridPlayerState {
    id: String,
    name: String,
    kills: Option<u32>,
    deaths: Option<u32>,
    assists: Option<u32>,
    character: Option<NamedField>,
}

#[derive(Debug, Deserialize)]
struct GridDraftAction {
    #[serde(rename = "type")]
    action_type: String,
    drafter: Option<IdField>,
    draftable: Option<NamedField>,
}

#[derive(Debug, Deserialize)]
struct IdField {
    id: String,
}

pub fn parse_series_state_response(raw_json: &str) -> Result<SeriesData, GridError> {
    let parsed: GraphQlResponse<SeriesStateData> =
        serde_json::from_str(raw_json).map_err(|e| GridError::Parse(e.to_string()))?;

    if let Some(errors) = parsed.errors
        && !errors.is_empty()
    {
        let joined = errors
            .into_iter()
            .map(|e| e.message)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(GridError::Upstream(joined));
    }

    let state = parsed
        .data
        .and_then(|d| d.series_state)
        .ok_or_else(|| GridError::NotFound("seriesState returned null".to_string()))?;

    if state.teams.len() < 2 {
        return Err(GridError::Parse(
            "GRID seriesState has fewer than 2 teams".to_string(),
        ));
    }

    let team_a_name = state.teams[0].name.clone();
    let team_b_name = state.teams[1].name.clone();
    let team_a_code = abbreviate(&team_a_name);
    let team_b_code = abbreviate(&team_b_name);
    let team_a_id = state.teams[0].id.clone();

    let mut games = Vec::new();

    for g in &state.games {
        if g.teams.len() < 2 {
            continue;
        }
        let (blue_team_raw, red_team_raw) = if g.teams[0]
            .side
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case("red"))
        {
            (&g.teams[1], &g.teams[0])
        } else {
            (&g.teams[0], &g.teams[1])
        };

        let blue_code = if blue_team_raw.id == team_a_id {
            team_a_code.clone()
        } else {
            team_b_code.clone()
        };
        let red_code = if red_team_raw.id == team_a_id {
            team_a_code.clone()
        } else {
            team_b_code.clone()
        };

        // A game in progress has no winner yet; its picks lock only once it ends.
        let winner = if blue_team_raw.won == Some(true) {
            Side::Blue
        } else if red_team_raw.won == Some(true) {
            Side::Red
        } else {
            continue;
        };

        let mut blue_bans = Vec::new();
        let mut red_bans = Vec::new();
        for action in &g.draft_actions {
            if action.action_type.eq_ignore_ascii_case("ban")
                && let Some(champ) = action
                    .draftable
                    .as_ref()
                    .map(|d| normalize_champ_id(&d.name))
            {
                let is_blue = action
                    .drafter
                    .as_ref()
                    .is_some_and(|d| d.id == blue_team_raw.id);
                if is_blue {
                    blue_bans.push(champ);
                } else {
                    red_bans.push(champ);
                }
            }
        }

        let map_picks = |players: &[GridPlayerState]| -> Vec<RolePick> {
            players
                .iter()
                .zip(infer_roles(players))
                .filter_map(|(p, role)| {
                    Some(RolePick {
                        role,
                        champion_id: normalize_champ_id(&p.character.as_ref()?.name),
                        player_handle: p.name.clone(),
                    })
                })
                .collect()
        };

        let duration_sec = g
            .clock
            .as_ref()
            .and_then(|c| c.current_seconds)
            .unwrap_or(1860);

        games.push(GameRecord {
            game_number: g.sequence_number,
            blue_team: blue_code,
            red_team: red_code,
            winner,
            duration_sec,
            blue_bans,
            red_bans,
            blue_picks: map_picks(&blue_team_raw.players),
            red_picks: map_picks(&red_team_raw.players),
            // Series State has end-of-game totals only: no gold curve, objectives or tracking.
            timeline: Vec::new(),
            events: Vec::new(),
            first_grubs_side: None,
            first_dragon_side: None,
            blue_vision_per_min: None,
            red_vision_per_min: None,
            blue_jg_prox_top_10m: None,
            blue_jg_prox_bot_10m: None,
            red_jg_prox_top_10m: None,
            red_jg_prox_bot_10m: None,
        });
    }

    let build_roster = |team_id: &str, code: &str, name: &str| -> TeamRoster {
        let team_games: Vec<&GridGameTeam> = state
            .games
            .iter()
            .filter_map(|g| g.teams.iter().find(|t| t.id == team_id))
            .collect();
        let lineup = team_games.first().map_or(&[][..], |t| &t.players[..]);
        let players = lineup
            .iter()
            .zip(infer_roles(lineup))
            .map(|(p, role)| {
                let (mut kills, mut deaths, mut assists, mut team_kills) = (0, 0, 0, 0);
                for t in &team_games {
                    if let Some(s) = t.players.iter().find(|s| s.id == p.id) {
                        kills += s.kills.unwrap_or(0);
                        deaths += s.deaths.unwrap_or(0);
                        assists += s.assists.unwrap_or(0);
                        team_kills += t.players.iter().filter_map(|x| x.kills).sum::<u32>();
                    }
                }
                let takedowns = f64::from(kills + assists);
                PlayerProfile {
                    id: p.id.clone(),
                    handle: p.name.clone(),
                    team_code: code.to_string(),
                    role,
                    kda_avg: (takedowns / f64::from(deaths.max(1)) * 10.0).round() / 10.0,
                    kill_participation: if team_kills == 0 {
                        0.0
                    } else {
                        takedowns / f64::from(team_kills)
                    },
                    gold_diff_15_avg: None,
                    // One Fearless series only shows champions that are already locked.
                    champion_pool: Vec::new(),
                }
            })
            .collect();
        TeamRoster {
            code: code.to_string(),
            name: name.to_string(),
            region: "GRID".to_string(),
            players,
        }
    };

    Ok(SeriesData {
        id: state.id,
        tournament: "GRID Live Series".to_string(),
        patch: "LIVE".to_string(),
        date: String::new(),
        format: "Bo5 Fearless".to_string(),
        team_a: build_roster(&team_a_id, &team_a_code, &team_a_name),
        team_b: build_roster(&state.teams[1].id, &team_b_code, &team_b_name),
        games,
    })
}

/// GRID sends no lane, so take it from the champions and fall back to list order.
fn infer_roles(players: &[GridPlayerState]) -> Vec<Role> {
    let ids: Vec<String> = players
        .iter()
        .filter_map(|p| p.character.as_ref())
        .map(|c| normalize_champ_id(&c.name))
        .collect();
    let assigned = if ids.len() == Role::ALL.len() && players.len() == ids.len() {
        assign_roles(&ids, None)
    } else {
        None
    };
    match assigned {
        Some(picks) => ids
            .iter()
            .filter_map(|id| picks.iter().find(|p| &p.champion_id == id).map(|p| p.role))
            .collect(),
        None => Role::ALL.to_vec(),
    }
}

pub fn normalize_champ_id(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn abbreviate(name: &str) -> String {
    let letters: String = name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .collect::<String>()
        .to_ascii_uppercase();
    if letters.len() >= 2 {
        letters.chars().take(3).collect()
    } else {
        name.chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(3)
            .collect::<String>()
            .to_ascii_uppercase()
    }
}
