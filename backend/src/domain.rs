use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Role {
    Top,
    Jgl,
    Mid,
    Bot,
    Sup,
}

impl Role {
    pub const ALL: [Role; 5] = [Role::Top, Role::Jgl, Role::Mid, Role::Bot, Role::Sup];

    pub fn as_str(self) -> &'static str {
        match self {
            Role::Top => "TOP",
            Role::Jgl => "JGL",
            Role::Mid => "MID",
            Role::Bot => "BOT",
            Role::Sup => "SUP",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Blue,
    Red,
}

impl Side {
    pub fn opponent(self) -> Self {
        match self {
            Side::Blue => Side::Red,
            Side::Red => Side::Blue,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActionKind {
    Ban,
    Pick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum DamageType {
    Ad,
    Ap,
    Hybrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataMode {
    LiveGrid,
    FixtureDemo,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CompVector {
    pub engage: f64,
    pub poke: f64,
    pub scaling: f64,
    pub frontline: f64,
    pub pick: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Champion {
    pub id: String,
    pub name: String,
    pub monogram: String,
    pub roles: Vec<Role>,
    pub damage: DamageType,
    pub base_win_rate: f64,
    pub pick_presence: f64,
    pub archetype: CompVector,
    pub tier: String,
    pub accent_hue: u16,
}

impl Champion {
    pub fn primary_role(&self) -> Role {
        self.roles.first().copied().unwrap_or(Role::Mid)
    }

    pub fn can_play(&self, role: Role) -> bool {
        self.roles.contains(&role)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ThreatTag {
    MustBan,
    FearlessTarget,
    ComfortPocket,
    FlexThreat,
    Standard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerChampStat {
    pub champion_id: String,
    pub champion_name: String,
    pub games: u32,
    pub wins: u32,
    pub win_rate: f64,
    pub kda: f64,
    pub comfort: f64,
    pub cs_per_min: f64,
    pub threat_tag: ThreatTag,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerProfile {
    pub id: String,
    pub handle: String,
    pub team_code: String,
    pub role: Role,
    pub kda_avg: f64,
    pub kill_participation: f64,
    pub gold_diff_15_avg: Option<i32>,
    pub champion_pool: Vec<PlayerChampStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamRoster {
    pub code: String,
    pub name: String,
    pub region: String,
    pub players: Vec<PlayerProfile>,
}

impl TeamRoster {
    pub fn has_pool_data(&self) -> bool {
        self.players.iter().any(|p| !p.champion_pool.is_empty())
    }

    pub fn player_by_role(&self, role: Role) -> Option<&PlayerProfile> {
        self.players.iter().find(|p| p.role == role)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RolePick {
    pub role: Role,
    pub champion_id: String,
    pub player_handle: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelinePoint {
    pub minute: u8,
    pub blue_gold_diff: i32,
    pub blue_xp_diff: i32,
    pub blue_dragons: u8,
    pub red_dragons: u8,
    pub blue_grubs: u8,
    pub red_grubs: u8,
    pub blue_barons: u8,
    pub red_barons: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectiveEvent {
    pub minute: u8,
    pub side: Side,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameRecord {
    pub game_number: u8,
    pub blue_team: String,
    pub red_team: String,
    pub winner: Side,
    pub duration_sec: u32,
    pub blue_bans: Vec<String>,
    pub red_bans: Vec<String>,
    pub blue_picks: Vec<RolePick>,
    pub red_picks: Vec<RolePick>,
    pub timeline: Vec<TimelinePoint>,
    pub events: Vec<ObjectiveEvent>,
    // None when the source has no objective or tracking data for the game
    pub first_grubs_side: Option<Side>,
    pub first_dragon_side: Option<Side>,
    pub blue_vision_per_min: Option<f64>,
    pub red_vision_per_min: Option<f64>,
    pub blue_jg_prox_top_10m: Option<f64>,
    pub blue_jg_prox_bot_10m: Option<f64>,
    pub red_jg_prox_top_10m: Option<f64>,
    pub red_jg_prox_bot_10m: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesData {
    pub id: String,
    pub tournament: String,
    pub patch: String,
    pub date: String,
    pub format: String,
    pub team_a: TeamRoster,
    pub team_b: TeamRoster,
    pub games: Vec<GameRecord>,
}

impl SeriesData {
    pub fn summary(&self) -> SeriesSummary {
        let mut score_a = 0u8;
        let mut score_b = 0u8;
        for g in &self.games {
            let winner_code = match g.winner {
                Side::Blue => &g.blue_team,
                Side::Red => &g.red_team,
            };
            if winner_code == &self.team_a.code {
                score_a += 1;
            } else if winner_code == &self.team_b.code {
                score_b += 1;
            }
        }
        SeriesSummary {
            id: self.id.clone(),
            tournament: self.tournament.clone(),
            patch: self.patch.clone(),
            date: self.date.clone(),
            format: self.format.clone(),
            team_a_code: self.team_a.code.clone(),
            team_a_name: self.team_a.name.clone(),
            team_b_code: self.team_b.code.clone(),
            team_b_name: self.team_b.name.clone(),
            score_a,
            score_b,
            games_played: self.games.len() as u8,
        }
    }

    pub fn roster_for_code(&self, code: &str) -> Option<&TeamRoster> {
        if self.team_a.code.eq_ignore_ascii_case(code) {
            Some(&self.team_a)
        } else if self.team_b.code.eq_ignore_ascii_case(code) {
            Some(&self.team_b)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesSummary {
    pub id: String,
    pub tournament: String,
    pub patch: String,
    pub date: String,
    pub format: String,
    pub team_a_code: String,
    pub team_a_name: String,
    pub team_b_code: String,
    pub team_b_name: String,
    pub score_a: u8,
    pub score_b: u8,
    pub games_played: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroKpis {
    pub team_code: String,
    pub games_analyzed: usize,
    // Games with gold, objective and tracking data; the rates below use only these
    pub telemetry_games: usize,
    pub gold_diff_15_avg: f64,
    pub gold_lead_15_win_rate: f64,
    pub first_grubs_rate: f64,
    pub first_grubs_win_conversion: f64,
    pub first_dragon_rate: f64,
    pub first_dragon_win_conversion: f64,
    pub baron_control_rate: f64,
    pub blue_side_win_rate: f64,
    pub red_side_win_rate: f64,
    pub avg_game_duration_min: f64,
    pub vision_score_per_min: f64,
    pub jg_prox_top_10m: f64,
    pub jg_prox_bot_10m: f64,
    // Counts behind the percentages above
    pub gold_lead_15_wins: usize,
    pub gold_lead_15_games: usize,
    pub first_grubs_takes: usize,
    pub first_grubs_wins: usize,
    pub first_dragon_takes: usize,
    pub first_dragon_wins: usize,
    pub barons_taken: usize,
    pub barons_total: usize,
    pub blue_side_wins: usize,
    pub blue_side_games: usize,
    pub red_side_wins: usize,
    pub red_side_games: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FearlessVulnerability {
    pub player_handle: String,
    pub role: Role,
    pub viable_comfort_count: usize,
    pub locked_out_count: usize,
    pub remaining_signature: Vec<String>,
    pub risk_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamDossier {
    pub team: TeamRoster,
    pub kpis: MacroKpis,
    pub coach_brief: Vec<String>,
    pub fearless_vulnerabilities: Vec<FearlessVulnerability>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesDossier {
    pub summary: SeriesSummary,
    pub data_mode: DataMode,
    pub team_a: TeamDossier,
    pub team_b: TeamDossier,
    pub games: Vec<GameRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnSpec {
    pub step: usize,
    pub side: Side,
    pub action: ActionKind,
    pub phase: u8,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriorGameLockout {
    pub game_number: u8,
    pub blue_picks: Vec<String>,
    pub red_picks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftState {
    pub series_id: String,
    pub game_number: u8,
    pub blue_team: String,
    pub red_team: String,
    #[serde(default)]
    pub prior_games: Vec<PriorGameLockout>,
    #[serde(default)]
    pub blue_bans: Vec<String>,
    #[serde(default)]
    pub red_bans: Vec<String>,
    #[serde(default)]
    pub blue_picks: Vec<String>,
    #[serde(default)]
    pub red_picks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignedPick {
    pub champion_id: String,
    pub champion_name: String,
    pub role: Role,
    pub player_handle: Option<String>,
    pub comfort: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WinProbBreakdown {
    pub base_meta_delta: f64,
    pub matchup_delta: f64,
    pub synergy_delta: f64,
    pub mastery_delta: f64,
    pub fearless_squeeze_delta: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompositionRadar {
    pub engage: f64,
    pub poke: f64,
    pub scaling: f64,
    pub frontline: f64,
    pub pick: f64,
    pub ap_ratio: f64,
    pub ad_ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolSqueezeAlert {
    pub team_code: String,
    pub side: Side,
    pub player_handle: String,
    pub role: Role,
    pub remaining_comfort_picks: usize,
    pub locked_out_comfort: Vec<String>,
    pub remaining_candidates: Vec<String>,
    pub severity: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub rank: usize,
    pub champion_id: String,
    pub champion_name: String,
    pub primary_role: Role,
    pub action: ActionKind,
    pub side: Side,
    pub projected_win_prob: f64,
    pub delta_win_prob: f64,
    pub pool_squeeze_score: f64,
    pub counter_edge: f64,
    pub synergy_edge: f64,
    pub mastery_edge: f64,
    pub ev_score: f64,
    // Out of DraftEvaluation::weight_variants
    pub first_in: u32,
    pub top5_in: u32,
    pub rationale: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftEvaluation {
    pub game_number: u8,
    pub step: usize,
    pub is_complete: bool,
    pub current_turn: Option<TurnSpec>,
    pub blue_win_prob: f64,
    pub red_win_prob: f64,
    // Range of blue_win_prob when every factor weight moves by weight_tolerance
    pub blue_win_prob_low: f64,
    pub blue_win_prob_high: f64,
    pub weight_tolerance: f64,
    pub weight_variants: u32,
    pub blue_pool_data: bool,
    pub red_pool_data: bool,
    pub data_warning: Option<String>,
    pub breakdown: WinProbBreakdown,
    pub blue_assigned: Vec<AssignedPick>,
    pub red_assigned: Vec<AssignedPick>,
    pub blue_open_roles: Vec<Role>,
    pub red_open_roles: Vec<Role>,
    pub blue_radar: CompositionRadar,
    pub red_radar: CompositionRadar,
    pub globally_locked: Vec<String>,
    pub unavailable_current: Vec<String>,
    pub legal_champions: Vec<String>,
    pub recommendations: Vec<Recommendation>,
    pub pool_squeeze_alerts: Vec<PoolSqueezeAlert>,
    pub fearless_depletion_pct: f64,
}
