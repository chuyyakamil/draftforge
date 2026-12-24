use async_trait::async_trait;

use crate::data::champions::ChampionCatalog;
use crate::domain::{
    DataMode, GameRecord, ObjectiveEvent, PlayerChampStat, PlayerProfile, Role, RolePick,
    SeriesData, SeriesSummary, Side, TeamRoster, ThreatTag, TimelinePoint,
};
use crate::grid::{GridClient, GridError};

pub struct FixtureGridClient {
    series: Vec<SeriesData>,
}

impl Default for FixtureGridClient {
    fn default() -> Self {
        Self::new()
    }
}

impl FixtureGridClient {
    pub fn new() -> Self {
        Self {
            series: vec![
                build_c9_vs_fly_series(),
                build_t1_vs_geng_series(),
                build_g2_vs_fnc_series(),
            ],
        }
    }

    pub fn series_list(&self) -> &[SeriesData] {
        &self.series
    }
}

#[async_trait]
impl GridClient for FixtureGridClient {
    fn mode(&self) -> DataMode {
        DataMode::FixtureDemo
    }

    fn endpoint(&self) -> &str {
        "fixture://draftforge-pro-bo5-v1"
    }

    async fn list_series(&self) -> Result<Vec<SeriesSummary>, GridError> {
        Ok(self.series.iter().map(SeriesData::summary).collect())
    }

    async fn get_series(&self, id: &str) -> Result<SeriesData, GridError> {
        self.series
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .ok_or_else(|| GridError::NotFound(id.to_string()))
    }
}

fn champ_stat(
    id: &str,
    games: u32,
    wins: u32,
    kda: f64,
    comfort: f64,
    cs_per_min: f64,
    threat_tag: ThreatTag,
) -> PlayerChampStat {
    let name = ChampionCatalog::global()
        .get(id)
        .map(|c| c.name.clone())
        .unwrap_or_else(|| id.to_string());
    let win_rate = if games > 0 {
        (wins as f64 / games as f64 * 1000.0).round() / 1000.0
    } else {
        0.5
    };
    PlayerChampStat {
        champion_id: id.to_string(),
        champion_name: name,
        games,
        wins,
        win_rate,
        kda,
        comfort,
        cs_per_min,
        threat_tag,
    }
}

fn rp(role: Role, champion_id: &str, player_handle: &str) -> RolePick {
    RolePick {
        role,
        champion_id: champion_id.to_string(),
        player_handle: player_handle.to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
fn tp(
    minute: u8,
    blue_gold_diff: i32,
    blue_xp_diff: i32,
    blue_dragons: u8,
    red_dragons: u8,
    blue_grubs: u8,
    red_grubs: u8,
    blue_barons: u8,
    red_barons: u8,
) -> TimelinePoint {
    TimelinePoint {
        minute,
        blue_gold_diff,
        blue_xp_diff,
        blue_dragons,
        red_dragons,
        blue_grubs,
        red_grubs,
        blue_barons,
        red_barons,
    }
}

fn ev(minute: u8, side: Side, kind: &str, detail: &str) -> ObjectiveEvent {
    ObjectiveEvent {
        minute,
        side,
        kind: kind.to_string(),
        detail: detail.to_string(),
    }
}

fn bans(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn build_c9_vs_fly_series() -> SeriesData {
    use Role::{Bot, Jgl, Mid, Sup, Top};
    use Side::{Blue, Red};
    use ThreatTag::{ComfortPocket, FearlessTarget, FlexThreat, MustBan, Standard};

    let c9 = TeamRoster {
        code: "C9".to_string(),
        name: "Cloud9".to_string(),
        region: "LTA North".to_string(),
        players: vec![
            PlayerProfile {
                id: "c9-thanatos".to_string(),
                handle: "Thanatos".to_string(),
                team_code: "C9".to_string(),
                role: Top,
                kda_avg: 4.4,
                kill_participation: 0.64,
                gold_diff_15_avg: 340,
                champion_pool: vec![
                    champ_stat("ksante", 11, 9, 5.8, 0.95, 8.9, MustBan),
                    champ_stat("gnar", 8, 6, 4.7, 0.89, 8.7, ComfortPocket),
                    champ_stat("gragas", 6, 5, 4.9, 0.86, 8.2, FlexThreat),
                    champ_stat("camille", 5, 4, 4.5, 0.84, 8.8, FearlessTarget),
                    champ_stat("renekton", 7, 4, 3.8, 0.80, 8.6, Standard),
                    champ_stat("ambessa", 4, 3, 4.2, 0.78, 8.5, Standard),
                ],
            },
            PlayerProfile {
                id: "c9-blaber".to_string(),
                handle: "Blaber".to_string(),
                team_code: "C9".to_string(),
                role: Jgl,
                kda_avg: 4.9,
                kill_participation: 0.76,
                gold_diff_15_avg: 420,
                champion_pool: vec![
                    champ_stat("skarner", 9, 7, 6.1, 0.94, 6.4, MustBan),
                    champ_stat("nocturne", 7, 6, 5.5, 0.92, 6.8, ComfortPocket),
                    champ_stat("viego", 6, 5, 5.2, 0.88, 6.9, FearlessTarget),
                    champ_stat("wukong", 6, 4, 4.4, 0.84, 6.3, Standard),
                    champ_stat("xinzhao", 5, 3, 4.1, 0.82, 6.1, Standard),
                    champ_stat("vi", 5, 4, 4.8, 0.83, 6.0, Standard),
                ],
            },
            PlayerProfile {
                id: "c9-loki".to_string(),
                handle: "Loki".to_string(),
                team_code: "C9".to_string(),
                role: Mid,
                kda_avg: 5.3,
                kill_participation: 0.71,
                gold_diff_15_avg: 290,
                champion_pool: vec![
                    champ_stat("aurora", 9, 8, 6.8, 0.95, 9.2, MustBan),
                    champ_stat("sylas", 8, 6, 5.1, 0.91, 8.7, ComfortPocket),
                    champ_stat("azir", 7, 5, 5.6, 0.88, 9.5, FearlessTarget),
                    champ_stat("taliyah", 6, 4, 4.8, 0.84, 9.0, FlexThreat),
                    champ_stat("neeko", 5, 4, 5.4, 0.83, 8.4, FlexThreat),
                    champ_stat("ahri", 4, 3, 5.0, 0.79, 8.8, Standard),
                ],
            },
            PlayerProfile {
                id: "c9-zven".to_string(),
                handle: "Zven".to_string(),
                team_code: "C9".to_string(),
                role: Bot,
                kda_avg: 5.8,
                kill_participation: 0.73,
                gold_diff_15_avg: 260,
                champion_pool: vec![
                    champ_stat("kalista", 8, 7, 6.2, 0.93, 9.6, MustBan),
                    champ_stat("xayah", 7, 6, 6.4, 0.91, 9.8, ComfortPocket),
                    champ_stat("ezreal", 8, 5, 5.4, 0.87, 9.4, Standard),
                    champ_stat("kaisa", 6, 4, 5.1, 0.84, 9.5, Standard),
                    champ_stat("lucian", 5, 4, 5.9, 0.85, 9.6, FearlessTarget),
                    champ_stat("varus", 5, 3, 4.7, 0.80, 9.2, Standard),
                ],
            },
            PlayerProfile {
                id: "c9-vulcan".to_string(),
                handle: "Vulcan".to_string(),
                team_code: "C9".to_string(),
                role: Sup,
                kda_avg: 4.6,
                kill_participation: 0.78,
                gold_diff_15_avg: 110,
                champion_pool: vec![
                    champ_stat("renata", 9, 8, 6.3, 0.94, 1.3, MustBan),
                    champ_stat("alistar", 8, 6, 4.9, 0.91, 1.4, ComfortPocket),
                    champ_stat("braum", 7, 6, 5.7, 0.90, 1.3, ComfortPocket),
                    champ_stat("thresh", 6, 5, 5.2, 0.89, 1.3, FearlessTarget),
                    champ_stat("rakan", 7, 4, 4.4, 0.85, 1.4, Standard),
                    champ_stat("nautilus", 5, 3, 3.7, 0.81, 1.5, Standard),
                ],
            },
        ],
    };

    let fly = TeamRoster {
        code: "FLY".to_string(),
        name: "FlyQuest".to_string(),
        region: "LTA North".to_string(),
        players: vec![
            PlayerProfile {
                id: "fly-bwipo".to_string(),
                handle: "Bwipo".to_string(),
                team_code: "FLY".to_string(),
                role: Top,
                kda_avg: 3.9,
                kill_participation: 0.66,
                gold_diff_15_avg: 210,
                champion_pool: vec![
                    champ_stat("rumble", 9, 7, 4.6, 0.93, 8.6, MustBan),
                    champ_stat("ambessa", 8, 6, 4.5, 0.90, 8.5, ComfortPocket),
                    champ_stat("jax", 7, 5, 4.2, 0.88, 8.9, FearlessTarget),
                    champ_stat("ornn", 6, 4, 4.7, 0.84, 7.8, Standard),
                    champ_stat("aatrox", 5, 3, 3.6, 0.79, 8.4, Standard),
                ],
            },
            PlayerProfile {
                id: "fly-inspired".to_string(),
                handle: "Inspired".to_string(),
                team_code: "FLY".to_string(),
                role: Jgl,
                kda_avg: 5.6,
                kill_participation: 0.79,
                gold_diff_15_avg: 480,
                champion_pool: vec![
                    champ_stat("vi", 10, 8, 6.0, 0.94, 6.2, MustBan),
                    champ_stat("sejuani", 9, 7, 6.4, 0.93, 6.1, ComfortPocket),
                    champ_stat("maokai", 7, 6, 6.7, 0.91, 5.9, FlexThreat),
                    champ_stat("poppy", 6, 4, 5.1, 0.86, 5.8, FlexThreat),
                    champ_stat("zyra", 5, 4, 5.3, 0.85, 7.3, FearlessTarget),
                ],
            },
            PlayerProfile {
                id: "fly-quad".to_string(),
                handle: "Quad".to_string(),
                team_code: "FLY".to_string(),
                role: Mid,
                kda_avg: 5.1,
                kill_participation: 0.70,
                gold_diff_15_avg: 240,
                champion_pool: vec![
                    champ_stat("orianna", 10, 8, 6.5, 0.95, 9.4, MustBan),
                    champ_stat("yone", 8, 7, 5.9, 0.92, 9.3, MustBan),
                    champ_stat("ahri", 7, 5, 5.5, 0.87, 8.9, ComfortPocket),
                    champ_stat("syndra", 5, 3, 4.3, 0.80, 9.1, FearlessTarget),
                    champ_stat("corki", 5, 3, 4.8, 0.77, 9.2, Standard),
                ],
            },
            PlayerProfile {
                id: "fly-massu".to_string(),
                handle: "Massu".to_string(),
                team_code: "FLY".to_string(),
                role: Bot,
                kda_avg: 5.5,
                kill_participation: 0.72,
                gold_diff_15_avg: 310,
                champion_pool: vec![
                    champ_stat("varus", 11, 9, 6.6, 0.95, 9.7, MustBan),
                    champ_stat("ashe", 9, 7, 6.1, 0.92, 9.4, ComfortPocket),
                    champ_stat("jhin", 7, 5, 6.0, 0.89, 9.2, ComfortPocket),
                    champ_stat("ziggs", 5, 3, 5.0, 0.81, 9.3, FearlessTarget),
                    champ_stat("jinx", 4, 2, 4.5, 0.76, 9.6, FearlessTarget),
                ],
            },
            PlayerProfile {
                id: "fly-busio".to_string(),
                handle: "Busio".to_string(),
                team_code: "FLY".to_string(),
                role: Sup,
                kda_avg: 4.5,
                kill_participation: 0.77,
                gold_diff_15_avg: 95,
                champion_pool: vec![
                    champ_stat("rell", 9, 7, 5.3, 0.93, 1.3, MustBan),
                    champ_stat("nautilus", 8, 6, 4.5, 0.90, 1.4, ComfortPocket),
                    champ_stat("leona", 7, 5, 4.6, 0.88, 1.3, ComfortPocket),
                    champ_stat("bard", 6, 5, 5.8, 0.91, 1.4, FearlessTarget),
                    champ_stat("tahmkench", 4, 2, 4.1, 0.78, 1.5, Standard),
                ],
            },
        ],
    };

    let games = vec![
        GameRecord {
            game_number: 1,
            blue_team: "C9".into(),
            red_team: "FLY".into(),
            winner: Blue,
            duration_sec: 1902,
            blue_bans: bans(&["yone", "sejuani", "ashe", "poppy", "bard"]),
            red_bans: bans(&["azir", "nocturne", "xayah", "gnar", "braum"]),
            blue_picks: vec![
                rp(Top, "ksante", "Thanatos"),
                rp(Jgl, "skarner", "Blaber"),
                rp(Mid, "aurora", "Loki"),
                rp(Bot, "kalista", "Zven"),
                rp(Sup, "renata", "Vulcan"),
            ],
            red_picks: vec![
                rp(Top, "rumble", "Bwipo"),
                rp(Jgl, "vi", "Inspired"),
                rp(Mid, "orianna", "Quad"),
                rp(Bot, "varus", "Massu"),
                rp(Sup, "rell", "Busio"),
            ],
            timeline: vec![
                tp(5, 380, 220, 0, 0, 0, 0, 0, 0),
                tp(10, 1250, 880, 1, 0, 3, 0, 0, 0),
                tp(15, 2420, 1650, 2, 0, 5, 1, 0, 0),
                tp(20, 4180, 2900, 2, 1, 5, 1, 0, 0),
                tp(25, 6850, 4720, 3, 1, 5, 1, 1, 0),
            ],
            events: vec![
                ev(
                    6,
                    Blue,
                    "Voidgrubs (3)",
                    "Blaber & Thanatos secure 3 grubs uncontested",
                ),
                ev(
                    9,
                    Blue,
                    "Ocean Drake",
                    "Kalista/Renata bot prio converts first dragon",
                ),
                ev(14, Blue, "Rift Herald", "C9 cracks mid T1 turret at 15:10"),
                ev(
                    23,
                    Blue,
                    "Baron Nashor",
                    "Aurora flank locks Orianna before pit setup",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.42,
            red_vision_per_min: 3.08,
            blue_jg_prox_top_10m: 38.0,
            blue_jg_prox_bot_10m: 34.0,
            red_jg_prox_top_10m: 28.0,
            red_jg_prox_bot_10m: 44.0,
        },
        GameRecord {
            game_number: 2,
            blue_team: "FLY".into(),
            red_team: "C9".into(),
            winner: Blue,
            duration_sec: 1735,
            blue_bans: bans(&["sylas", "nocturne", "xayah", "braum", "gnar"]),
            red_bans: bans(&["maokai", "jhin", "bard", "poppy", "leona"]),
            blue_picks: vec![
                rp(Top, "ambessa", "Bwipo"),
                rp(Jgl, "sejuani", "Inspired"),
                rp(Mid, "yone", "Quad"),
                rp(Bot, "ashe", "Massu"),
                rp(Sup, "nautilus", "Busio"),
            ],
            red_picks: vec![
                rp(Top, "renekton", "Thanatos"),
                rp(Jgl, "xinzhao", "Blaber"),
                rp(Mid, "azir", "Loki"),
                rp(Bot, "kaisa", "Zven"),
                rp(Sup, "rakan", "Vulcan"),
            ],
            timeline: vec![
                tp(5, 440, 310, 0, 0, 0, 0, 0, 0),
                tp(10, 1680, 1140, 1, 0, 3, 0, 0, 0),
                tp(15, 3150, 2280, 2, 0, 6, 0, 0, 0),
                tp(20, 5240, 3600, 3, 0, 6, 0, 1, 0),
                tp(25, 7920, 5400, 4, 0, 6, 0, 1, 0),
            ],
            events: vec![
                ev(
                    7,
                    Blue,
                    "Voidgrubs (3)",
                    "Inspired tracks Xin Zhao top and takes full camp",
                ),
                ev(
                    11,
                    Blue,
                    "Infernal Drake",
                    "Ashe arrow pick on Rakan opens bot river",
                ),
                ev(
                    20,
                    Blue,
                    "Baron Nashor",
                    "Yone + Sejuani wombo forces instant Baron take",
                ),
                ev(
                    25,
                    Blue,
                    "Infernal Soul",
                    "FLY closes cleanly on 4-drake tempo",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.35,
            red_vision_per_min: 2.94,
            blue_jg_prox_top_10m: 31.0,
            blue_jg_prox_bot_10m: 43.0,
            red_jg_prox_top_10m: 41.0,
            red_jg_prox_bot_10m: 29.0,
        },
        GameRecord {
            game_number: 3,
            blue_team: "C9".into(),
            red_team: "FLY".into(),
            winner: Red,
            duration_sec: 2118,
            blue_bans: bans(&["poppy", "bard", "ziggs", "syndra", "zyra"]),
            red_bans: bans(&["sylas", "nocturne", "xayah", "braum", "gragas"]),
            blue_picks: vec![
                rp(Top, "gnar", "Thanatos"),
                rp(Jgl, "wukong", "Blaber"),
                rp(Mid, "taliyah", "Loki"),
                rp(Bot, "ezreal", "Zven"),
                rp(Sup, "alistar", "Vulcan"),
            ],
            red_picks: vec![
                rp(Top, "jax", "Bwipo"),
                rp(Jgl, "maokai", "Inspired"),
                rp(Mid, "ahri", "Quad"),
                rp(Bot, "jhin", "Massu"),
                rp(Sup, "leona", "Busio"),
            ],
            timeline: vec![
                tp(5, 290, 180, 0, 0, 0, 0, 0, 0),
                tp(10, 620, 410, 1, 0, 2, 1, 0, 0),
                tp(15, -480, -320, 1, 1, 3, 3, 0, 0),
                tp(20, -2140, -1480, 1, 2, 3, 3, 0, 0),
                tp(25, -4620, -3150, 1, 3, 3, 3, 0, 1),
            ],
            events: vec![
                ev(
                    8,
                    Blue,
                    "Cloud Drake",
                    "C9 trades first drake for top wave reset",
                ),
                ev(
                    14,
                    Red,
                    "Rift Herald",
                    "Maokai ult zones Taliyah off pit wall",
                ),
                ev(
                    19,
                    Red,
                    "Mountain Drake",
                    "Ahri + Leona chain CC catches Ezreal mid",
                ),
                ev(
                    24,
                    Red,
                    "Baron Nashor",
                    "Jax side-lane TP flanks C9 collapse",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.18,
            red_vision_per_min: 3.44,
            blue_jg_prox_top_10m: 36.0,
            blue_jg_prox_bot_10m: 33.0,
            red_jg_prox_top_10m: 34.0,
            red_jg_prox_bot_10m: 39.0,
        },
        GameRecord {
            game_number: 4,
            blue_team: "C9".into(),
            red_team: "FLY".into(),
            winner: Blue,
            duration_sec: 1810,
            blue_bans: bans(&["zyra", "corki", "jinx", "ornn", "tahmkench"]),
            red_bans: bans(&["nocturne", "neeko", "lucian", "thresh", "camille"]),
            blue_picks: vec![
                rp(Top, "gragas", "Thanatos"),
                rp(Jgl, "viego", "Blaber"),
                rp(Mid, "sylas", "Loki"),
                rp(Bot, "xayah", "Zven"),
                rp(Sup, "braum", "Vulcan"),
            ],
            red_picks: vec![
                rp(Top, "aatrox", "Bwipo"),
                rp(Jgl, "poppy", "Inspired"),
                rp(Mid, "syndra", "Quad"),
                rp(Bot, "ziggs", "Massu"),
                rp(Sup, "bard", "Busio"),
            ],
            timeline: vec![
                tp(5, 510, 340, 0, 0, 0, 0, 0, 0),
                tp(10, 1480, 990, 1, 0, 3, 0, 0, 0),
                tp(15, 2940, 2050, 2, 0, 6, 0, 0, 0),
                tp(20, 4880, 3310, 3, 0, 6, 0, 1, 0),
                tp(25, 7410, 5020, 3, 1, 6, 0, 1, 0),
            ],
            events: vec![
                ev(
                    6,
                    Blue,
                    "Voidgrubs (3)",
                    "Gragas + Sylas topside dive breaks Aatrox wave",
                ),
                ev(
                    12,
                    Blue,
                    "Hextech Drake",
                    "Braum unbreakable negates Ziggs siege poke",
                ),
                ev(
                    20,
                    Blue,
                    "Baron Nashor",
                    "Viego reset triple off Syndra pick",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.51,
            red_vision_per_min: 3.12,
            blue_jg_prox_top_10m: 42.0,
            blue_jg_prox_bot_10m: 31.0,
            red_jg_prox_top_10m: 29.0,
            red_jg_prox_bot_10m: 41.0,
        },
        GameRecord {
            game_number: 5,
            blue_team: "FLY".into(),
            red_team: "C9".into(),
            winner: Red,
            duration_sec: 2264,
            blue_bans: bans(&["pantheon", "leesin", "hwei", "smolder", "lulu"]),
            red_bans: bans(&["tristana", "jayce", "sion", "milio", "karma"]),
            blue_picks: vec![
                rp(Top, "ornn", "Bwipo"),
                rp(Jgl, "zyra", "Inspired"),
                rp(Mid, "corki", "Quad"),
                rp(Bot, "jinx", "Massu"),
                rp(Sup, "tahmkench", "Busio"),
            ],
            red_picks: vec![
                rp(Top, "camille", "Thanatos"),
                rp(Jgl, "nocturne", "Blaber"),
                rp(Mid, "neeko", "Loki"),
                rp(Bot, "lucian", "Zven"),
                rp(Sup, "thresh", "Vulcan"),
            ],
            timeline: vec![
                tp(5, -260, -190, 0, 0, 0, 0, 0, 0),
                tp(10, -980, -640, 0, 1, 0, 3, 0, 0),
                tp(15, -2180, -1540, 1, 1, 1, 5, 0, 0),
                tp(20, -3450, -2380, 1, 2, 1, 5, 0, 0),
                tp(25, -5890, -4020, 1, 3, 1, 5, 0, 1),
            ],
            events: vec![
                ev(
                    7,
                    Red,
                    "Voidgrubs (3)",
                    "Nocturne 6-camp tempo punishes Zyra pathing",
                ),
                ev(
                    13,
                    Red,
                    "Ocean Drake",
                    "Camille + Nocturne sidelane lockdown kills Corki",
                ),
                ev(
                    24,
                    Red,
                    "Baron Nashor",
                    "Neeko flash 4-man Pop Blossom wins series teamfight",
                ),
            ],
            first_grubs_side: Red,
            first_dragon_side: Red,
            blue_vision_per_min: 3.09,
            red_vision_per_min: 3.48,
            blue_jg_prox_top_10m: 27.0,
            blue_jg_prox_bot_10m: 45.0,
            red_jg_prox_top_10m: 44.0,
            red_jg_prox_bot_10m: 32.0,
        },
    ];

    SeriesData {
        id: "c9-fly-lcs-2026-finals".to_string(),
        tournament: "LTA North 2026 Split Finals".to_string(),
        patch: "26.4".to_string(),
        date: "2026-11-15".to_string(),
        format: "Bo5 Hard Fearless".to_string(),
        team_a: c9,
        team_b: fly,
        games,
    }
}

fn build_t1_vs_geng_series() -> SeriesData {
    use Role::{Bot, Jgl, Mid, Sup, Top};
    use Side::{Blue, Red};
    use ThreatTag::{ComfortPocket, FearlessTarget, FlexThreat, MustBan, Standard};

    let t1 = TeamRoster {
        code: "T1".to_string(),
        name: "T1".to_string(),
        region: "LCK".to_string(),
        players: vec![
            PlayerProfile {
                id: "t1-doran".into(),
                handle: "Doran".into(),
                team_code: "T1".into(),
                role: Top,
                kda_avg: 4.3,
                kill_participation: 0.65,
                gold_diff_15_avg: 280,
                champion_pool: vec![
                    champ_stat("rumble", 10, 8, 5.1, 0.94, 8.8, MustBan),
                    champ_stat("gnar", 9, 7, 4.9, 0.92, 8.9, ComfortPocket),
                    champ_stat("gragas", 7, 5, 4.8, 0.88, 8.3, FlexThreat),
                    champ_stat("camille", 6, 5, 5.0, 0.87, 9.0, FearlessTarget),
                    champ_stat("renekton", 6, 4, 3.9, 0.82, 8.6, Standard),
                ],
            },
            PlayerProfile {
                id: "t1-oner".into(),
                handle: "Oner".into(),
                team_code: "T1".into(),
                role: Jgl,
                kda_avg: 5.2,
                kill_participation: 0.77,
                gold_diff_15_avg: 390,
                champion_pool: vec![
                    champ_stat("vi", 12, 10, 6.4, 0.96, 6.3, MustBan),
                    champ_stat("leesin", 9, 8, 6.2, 0.95, 6.4, ComfortPocket),
                    champ_stat("xinzhao", 8, 6, 5.1, 0.90, 6.2, ComfortPocket),
                    champ_stat("nocturne", 6, 5, 5.4, 0.87, 6.7, FearlessTarget),
                    champ_stat("wukong", 6, 4, 4.5, 0.84, 6.3, Standard),
                ],
            },
            PlayerProfile {
                id: "t1-faker".into(),
                handle: "Faker".into(),
                team_code: "T1".into(),
                role: Mid,
                kda_avg: 5.4,
                kill_participation: 0.74,
                gold_diff_15_avg: 230,
                champion_pool: vec![
                    champ_stat("aurora", 9, 7, 6.3, 0.93, 9.1, MustBan),
                    champ_stat("ahri", 11, 9, 6.7, 0.96, 9.0, MustBan),
                    champ_stat("sylas", 9, 7, 5.6, 0.93, 8.8, ComfortPocket),
                    champ_stat("taliyah", 8, 6, 5.4, 0.90, 9.1, FlexThreat),
                    champ_stat("neeko", 7, 6, 5.9, 0.91, 8.6, FearlessTarget),
                ],
            },
            PlayerProfile {
                id: "t1-gumayusi".into(),
                handle: "Gumayusi".into(),
                team_code: "T1".into(),
                role: Bot,
                kda_avg: 6.1,
                kill_participation: 0.72,
                gold_diff_15_avg: 410,
                champion_pool: vec![
                    champ_stat("kalista", 10, 8, 6.5, 0.95, 9.8, MustBan),
                    champ_stat("ashe", 9, 7, 6.3, 0.93, 9.6, ComfortPocket),
                    champ_stat("xayah", 8, 7, 6.9, 0.94, 9.9, ComfortPocket),
                    champ_stat("jhin", 7, 5, 6.2, 0.89, 9.4, Standard),
                    champ_stat("lucian", 6, 5, 6.0, 0.88, 9.7, FearlessTarget),
                ],
            },
            PlayerProfile {
                id: "t1-keria".into(),
                handle: "Keria".into(),
                team_code: "T1".into(),
                role: Sup,
                kda_avg: 5.5,
                kill_participation: 0.81,
                gold_diff_15_avg: 185,
                champion_pool: vec![
                    champ_stat("bard", 10, 9, 7.1, 0.97, 1.4, MustBan),
                    champ_stat("renata", 9, 8, 6.5, 0.95, 1.3, MustBan),
                    champ_stat("poppy", 7, 6, 5.8, 0.92, 1.5, FlexThreat),
                    champ_stat("thresh", 8, 6, 5.6, 0.91, 1.3, ComfortPocket),
                    champ_stat("alistar", 6, 4, 4.7, 0.86, 1.4, Standard),
                ],
            },
        ],
    };

    let geng = TeamRoster {
        code: "GEN".to_string(),
        name: "Gen.G".to_string(),
        region: "LCK".to_string(),
        players: vec![
            PlayerProfile {
                id: "gen-kiin".into(),
                handle: "Kiin".into(),
                team_code: "GEN".into(),
                role: Top,
                kda_avg: 5.0,
                kill_participation: 0.66,
                gold_diff_15_avg: 440,
                champion_pool: vec![
                    champ_stat("ksante", 12, 10, 6.5, 0.96, 9.1, MustBan),
                    champ_stat("ambessa", 8, 7, 5.4, 0.92, 8.9, ComfortPocket),
                    champ_stat("jax", 8, 6, 5.1, 0.90, 9.2, ComfortPocket),
                    champ_stat("ornn", 7, 6, 5.8, 0.91, 8.1, FearlessTarget),
                    champ_stat("aatrox", 5, 3, 4.1, 0.82, 8.7, Standard),
                ],
            },
            PlayerProfile {
                id: "gen-canyon".into(),
                handle: "Canyon".into(),
                team_code: "GEN".into(),
                role: Jgl,
                kda_avg: 5.9,
                kill_participation: 0.78,
                gold_diff_15_avg: 510,
                champion_pool: vec![
                    champ_stat("skarner", 11, 9, 6.8, 0.96, 6.6, MustBan),
                    champ_stat("sejuani", 9, 7, 6.2, 0.92, 6.2, ComfortPocket),
                    champ_stat("maokai", 8, 7, 6.9, 0.93, 6.1, FlexThreat),
                    champ_stat("zyra", 7, 6, 6.1, 0.91, 7.6, FearlessTarget),
                    champ_stat("viego", 6, 4, 4.9, 0.85, 7.0, Standard),
                ],
            },
            PlayerProfile {
                id: "gen-chovy".into(),
                handle: "Chovy".into(),
                team_code: "GEN".into(),
                role: Mid,
                kda_avg: 6.8,
                kill_participation: 0.72,
                gold_diff_15_avg: 620,
                champion_pool: vec![
                    champ_stat("azir", 12, 10, 7.4, 0.97, 10.3, MustBan),
                    champ_stat("yone", 10, 9, 7.1, 0.96, 10.1, MustBan),
                    champ_stat("orianna", 9, 7, 6.9, 0.94, 10.0, ComfortPocket),
                    champ_stat("corki", 8, 6, 6.2, 0.91, 10.2, ComfortPocket),
                    champ_stat("smolder", 6, 5, 7.0, 0.90, 10.4, FearlessTarget),
                ],
            },
            PlayerProfile {
                id: "gen-ruler".into(),
                handle: "Ruler".into(),
                team_code: "GEN".into(),
                role: Bot,
                kda_avg: 6.4,
                kill_participation: 0.74,
                gold_diff_15_avg: 390,
                champion_pool: vec![
                    champ_stat("varus", 11, 9, 6.8, 0.95, 9.9, MustBan),
                    champ_stat("kaisa", 10, 8, 6.6, 0.94, 9.8, ComfortPocket),
                    champ_stat("ezreal", 9, 7, 6.5, 0.93, 9.7, ComfortPocket),
                    champ_stat("jinx", 6, 4, 5.4, 0.86, 9.9, FearlessTarget),
                    champ_stat("ziggs", 5, 3, 5.2, 0.82, 9.5, Standard),
                ],
            },
            PlayerProfile {
                id: "gen-duro".into(),
                handle: "Duro".into(),
                team_code: "GEN".into(),
                role: Sup,
                kda_avg: 4.9,
                kill_participation: 0.76,
                gold_diff_15_avg: 120,
                champion_pool: vec![
                    champ_stat("rell", 10, 8, 5.6, 0.94, 1.3, MustBan),
                    champ_stat("nautilus", 8, 6, 4.9, 0.90, 1.4, ComfortPocket),
                    champ_stat("rakan", 8, 6, 5.4, 0.91, 1.3, ComfortPocket),
                    champ_stat("leona", 7, 5, 4.8, 0.87, 1.3, Standard),
                    champ_stat("braum", 6, 4, 5.1, 0.85, 1.3, FearlessTarget),
                ],
            },
        ],
    };

    let games = vec![
        GameRecord {
            game_number: 1,
            blue_team: "GEN".into(),
            red_team: "T1".into(),
            winner: Blue,
            duration_sec: 1960,
            blue_bans: bans(&["ahri", "bard", "rumble", "poppy", "xayah"]),
            red_bans: bans(&["yone", "maokai", "kaisa", "rakan", "zyra"]),
            blue_picks: vec![
                rp(Top, "ksante", "Kiin"),
                rp(Jgl, "skarner", "Canyon"),
                rp(Mid, "azir", "Chovy"),
                rp(Bot, "varus", "Ruler"),
                rp(Sup, "rell", "Duro"),
            ],
            red_picks: vec![
                rp(Top, "gnar", "Doran"),
                rp(Jgl, "vi", "Oner"),
                rp(Mid, "aurora", "Faker"),
                rp(Bot, "kalista", "Gumayusi"),
                rp(Sup, "renata", "Keria"),
            ],
            timeline: vec![
                tp(5, 310, 250, 0, 0, 0, 0, 0, 0),
                tp(10, 1140, 920, 1, 0, 3, 0, 0, 0),
                tp(15, 2260, 1790, 2, 0, 5, 1, 0, 0),
                tp(20, 3890, 2810, 3, 0, 5, 1, 0, 0),
                tp(25, 6420, 4590, 3, 1, 5, 1, 1, 0),
            ],
            events: vec![
                ev(
                    6,
                    Blue,
                    "Voidgrubs (3)",
                    "Canyon secures full topside tempo",
                ),
                ev(14, Blue, "Mountain Drake", "Azir mid wave prio locks river"),
                ev(
                    23,
                    Blue,
                    "Baron Nashor",
                    "Skarner ult isolates Kalista at choke",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.62,
            red_vision_per_min: 3.45,
            blue_jg_prox_top_10m: 36.0,
            blue_jg_prox_bot_10m: 34.0,
            red_jg_prox_top_10m: 31.0,
            red_jg_prox_bot_10m: 42.0,
        },
        GameRecord {
            game_number: 2,
            blue_team: "T1".into(),
            red_team: "GEN".into(),
            winner: Blue,
            duration_sec: 1790,
            blue_bans: bans(&["yone", "maokai", "ezreal", "rakan", "zyra"]),
            red_bans: bans(&["sylas", "leesin", "xayah", "poppy", "neeko"]),
            blue_picks: vec![
                rp(Top, "rumble", "Doran"),
                rp(Jgl, "xinzhao", "Oner"),
                rp(Mid, "ahri", "Faker"),
                rp(Bot, "ashe", "Gumayusi"),
                rp(Sup, "bard", "Keria"),
            ],
            red_picks: vec![
                rp(Top, "ambessa", "Kiin"),
                rp(Jgl, "sejuani", "Canyon"),
                rp(Mid, "orianna", "Chovy"),
                rp(Bot, "kaisa", "Ruler"),
                rp(Sup, "nautilus", "Duro"),
            ],
            timeline: vec![
                tp(5, 420, 290, 0, 0, 0, 0, 0, 0),
                tp(10, 1520, 1080, 1, 0, 3, 0, 0, 0),
                tp(15, 2980, 2110, 2, 0, 6, 0, 0, 0),
                tp(20, 5110, 3490, 3, 0, 6, 0, 1, 0),
                tp(25, 7640, 5210, 3, 1, 6, 0, 1, 0),
            ],
            events: vec![
                ev(
                    7,
                    Blue,
                    "Voidgrubs (3)",
                    "Keria Bard roam turns 3v3 skirmish",
                ),
                ev(
                    13,
                    Blue,
                    "Hextech Drake",
                    "Ashe + Ahri pick chain melts Orianna",
                ),
                ev(
                    20,
                    Blue,
                    "Baron Nashor",
                    "Rumble Equalizer cuts pit entrance in half",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.74,
            red_vision_per_min: 3.31,
            blue_jg_prox_top_10m: 39.0,
            blue_jg_prox_bot_10m: 36.0,
            red_jg_prox_top_10m: 33.0,
            red_jg_prox_bot_10m: 38.0,
        },
        GameRecord {
            game_number: 3,
            blue_team: "GEN".into(),
            red_team: "T1".into(),
            winner: Blue,
            duration_sec: 2040,
            blue_bans: bans(&["sylas", "leesin", "xayah", "poppy", "neeko"]),
            red_bans: bans(&["zyra", "corki", "smolder", "ornn", "braum"]),
            blue_picks: vec![
                rp(Top, "jax", "Kiin"),
                rp(Jgl, "maokai", "Canyon"),
                rp(Mid, "yone", "Chovy"),
                rp(Bot, "ezreal", "Ruler"),
                rp(Sup, "rakan", "Duro"),
            ],
            red_picks: vec![
                rp(Top, "renekton", "Doran"),
                rp(Jgl, "wukong", "Oner"),
                rp(Mid, "taliyah", "Faker"),
                rp(Bot, "jhin", "Gumayusi"),
                rp(Sup, "alistar", "Keria"),
            ],
            timeline: vec![
                tp(5, 180, 120, 0, 0, 0, 0, 0, 0),
                tp(10, 890, 670, 1, 0, 2, 1, 0, 0),
                tp(15, 1940, 1460, 2, 0, 4, 2, 0, 0),
                tp(20, 3620, 2680, 2, 1, 4, 2, 0, 0),
                tp(25, 5980, 4310, 3, 1, 4, 2, 1, 0),
            ],
            events: vec![
                ev(
                    11,
                    Blue,
                    "Infernal Drake",
                    "Chovy Yone hits 115 CS @10m with prio",
                ),
                ev(
                    23,
                    Blue,
                    "Baron Nashor",
                    "Rakan + Maokai engage chains 3 carries",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.58,
            red_vision_per_min: 3.39,
            blue_jg_prox_top_10m: 34.0,
            blue_jg_prox_bot_10m: 39.0,
            red_jg_prox_top_10m: 37.0,
            red_jg_prox_bot_10m: 33.0,
        },
        GameRecord {
            game_number: 4,
            blue_team: "T1".into(),
            red_team: "GEN".into(),
            winner: Blue,
            duration_sec: 1850,
            blue_bans: bans(&["zyra", "smolder", "ornn", "ziggs", "braum"]),
            red_bans: bans(&["nocturne", "neeko", "camille", "lucian", "thresh"]),
            blue_picks: vec![
                rp(Top, "gragas", "Doran"),
                rp(Jgl, "leesin", "Oner"),
                rp(Mid, "sylas", "Faker"),
                rp(Bot, "xayah", "Gumayusi"),
                rp(Sup, "poppy", "Keria"),
            ],
            red_picks: vec![
                rp(Top, "aatrox", "Kiin"),
                rp(Jgl, "viego", "Canyon"),
                rp(Mid, "corki", "Chovy"),
                rp(Bot, "jinx", "Ruler"),
                rp(Sup, "leona", "Duro"),
            ],
            timeline: vec![
                tp(5, 470, 310, 0, 0, 0, 0, 0, 0),
                tp(10, 1590, 1120, 1, 0, 3, 0, 0, 0),
                tp(15, 2810, 1980, 2, 0, 6, 0, 0, 0),
                tp(20, 4950, 3440, 3, 0, 6, 0, 1, 0),
                tp(25, 7280, 5090, 3, 1, 6, 0, 1, 0),
            ],
            events: vec![
                ev(
                    6,
                    Blue,
                    "Voidgrubs (3)",
                    "Oner Lee Sin kick opens double kill",
                ),
                ev(
                    19,
                    Blue,
                    "Baron Nashor",
                    "Keria Poppy Steadfast Presence denies Leona engage",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.69,
            red_vision_per_min: 3.24,
            blue_jg_prox_top_10m: 41.0,
            blue_jg_prox_bot_10m: 34.0,
            red_jg_prox_top_10m: 29.0,
            red_jg_prox_bot_10m: 41.0,
        },
        GameRecord {
            game_number: 5,
            blue_team: "GEN".into(),
            red_team: "T1".into(),
            winner: Red,
            duration_sec: 2320,
            blue_bans: bans(&["pantheon", "jayce", "syndra", "hwei", "lulu"]),
            red_bans: bans(&["tristana", "sion", "tahmkench", "milio", "karma"]),
            blue_picks: vec![
                rp(Top, "ornn", "Kiin"),
                rp(Jgl, "zyra", "Canyon"),
                rp(Mid, "smolder", "Chovy"),
                rp(Bot, "ziggs", "Ruler"),
                rp(Sup, "braum", "Duro"),
            ],
            red_picks: vec![
                rp(Top, "camille", "Doran"),
                rp(Jgl, "nocturne", "Oner"),
                rp(Mid, "neeko", "Faker"),
                rp(Bot, "lucian", "Gumayusi"),
                rp(Sup, "thresh", "Keria"),
            ],
            timeline: vec![
                tp(5, -340, -210, 0, 0, 0, 0, 0, 0),
                tp(10, -1120, -780, 0, 1, 0, 3, 0, 0),
                tp(15, -2450, -1690, 0, 2, 1, 5, 0, 0),
                tp(20, -4020, -2890, 1, 2, 1, 5, 0, 1),
                tp(25, -6310, -4480, 1, 3, 1, 5, 0, 1),
            ],
            events: vec![
                ev(
                    8,
                    Red,
                    "Voidgrubs (3)",
                    "T1 exploits Smolder/Zyra zero early river priority",
                ),
                ev(
                    20,
                    Red,
                    "Baron Nashor",
                    "Camille + Nocturne dive eliminates Ziggs before Ornn horn",
                ),
            ],
            first_grubs_side: Red,
            first_dragon_side: Red,
            blue_vision_per_min: 3.22,
            red_vision_per_min: 3.71,
            blue_jg_prox_top_10m: 26.0,
            blue_jg_prox_bot_10m: 44.0,
            red_jg_prox_top_10m: 43.0,
            red_jg_prox_bot_10m: 35.0,
        },
    ];

    SeriesData {
        id: "t1-geng-lck-2026-playoffs".to_string(),
        tournament: "LCK 2026 Playoffs Upper Final".to_string(),
        patch: "26.4".to_string(),
        date: "2026-11-22".to_string(),
        format: "Bo5 Hard Fearless".to_string(),
        team_a: t1,
        team_b: geng,
        games,
    }
}

fn build_g2_vs_fnc_series() -> SeriesData {
    use Role::{Bot, Jgl, Mid, Sup, Top};
    use Side::{Blue, Red};
    use ThreatTag::{ComfortPocket, FearlessTarget, FlexThreat, MustBan, Standard};

    let g2 = TeamRoster {
        code: "G2".to_string(),
        name: "G2 Esports".to_string(),
        region: "LEC".to_string(),
        players: vec![
            PlayerProfile {
                id: "g2-bb".into(),
                handle: "BrokenBlade".into(),
                team_code: "G2".into(),
                role: Top,
                kda_avg: 4.5,
                kill_participation: 0.67,
                gold_diff_15_avg: 360,
                champion_pool: vec![
                    champ_stat("ambessa", 9, 8, 5.4, 0.94, 8.8, MustBan),
                    champ_stat("jax", 8, 6, 4.8, 0.91, 9.0, ComfortPocket),
                    champ_stat("camille", 7, 6, 5.2, 0.90, 8.9, FearlessTarget),
                    champ_stat("gnar", 6, 4, 4.4, 0.85, 8.6, Standard),
                    champ_stat("ksante", 6, 5, 4.9, 0.87, 8.7, Standard),
                ],
            },
            PlayerProfile {
                id: "g2-skewmond".into(),
                handle: "SkewMond".into(),
                team_code: "G2".into(),
                role: Jgl,
                kda_avg: 5.1,
                kill_participation: 0.75,
                gold_diff_15_avg: 330,
                champion_pool: vec![
                    champ_stat("vi", 9, 7, 5.6, 0.93, 6.2, MustBan),
                    champ_stat("wukong", 8, 7, 5.8, 0.92, 6.4, ComfortPocket),
                    champ_stat("maokai", 7, 5, 5.4, 0.88, 6.0, FlexThreat),
                    champ_stat("pantheon", 5, 4, 5.1, 0.86, 6.1, FlexThreat),
                    champ_stat("skarner", 6, 4, 4.9, 0.84, 6.3, Standard),
                ],
            },
            PlayerProfile {
                id: "g2-caps".into(),
                handle: "Caps".into(),
                team_code: "G2".into(),
                role: Mid,
                kda_avg: 5.7,
                kill_participation: 0.74,
                gold_diff_15_avg: 410,
                champion_pool: vec![
                    champ_stat("aurora", 10, 9, 7.0, 0.96, 9.3, MustBan),
                    champ_stat("yone", 9, 8, 6.4, 0.95, 9.5, MustBan),
                    champ_stat("sylas", 8, 6, 5.5, 0.92, 8.9, ComfortPocket),
                    champ_stat("azir", 8, 7, 6.3, 0.93, 9.6, ComfortPocket),
                    champ_stat("neeko", 5, 4, 5.3, 0.85, 8.6, FlexThreat),
                ],
            },
            PlayerProfile {
                id: "g2-hans".into(),
                handle: "Hans Sama".into(),
                team_code: "G2".into(),
                role: Bot,
                kda_avg: 5.9,
                kill_participation: 0.73,
                gold_diff_15_avg: 380,
                champion_pool: vec![
                    champ_stat("kalista", 11, 9, 6.8, 0.96, 9.7, MustBan),
                    champ_stat("jhin", 8, 7, 6.7, 0.93, 9.4, ComfortPocket),
                    champ_stat("xayah", 7, 6, 6.5, 0.91, 9.8, ComfortPocket),
                    champ_stat("ezreal", 6, 4, 5.1, 0.84, 9.4, Standard),
                    champ_stat("varus", 6, 5, 5.8, 0.88, 9.5, FearlessTarget),
                ],
            },
            PlayerProfile {
                id: "g2-labrov".into(),
                handle: "Labrov".into(),
                team_code: "G2".into(),
                role: Sup,
                kda_avg: 4.8,
                kill_participation: 0.79,
                gold_diff_15_avg: 130,
                champion_pool: vec![
                    champ_stat("rell", 9, 8, 5.8, 0.94, 1.3, MustBan),
                    champ_stat("alistar", 8, 7, 5.5, 0.93, 1.4, ComfortPocket),
                    champ_stat("rakan", 7, 5, 5.1, 0.89, 1.3, ComfortPocket),
                    champ_stat("bard", 6, 5, 6.0, 0.91, 1.4, FearlessTarget),
                    champ_stat("thresh", 5, 4, 5.0, 0.86, 1.3, Standard),
                ],
            },
        ],
    };

    let fnc = TeamRoster {
        code: "FNC".to_string(),
        name: "Fnatic".to_string(),
        region: "LEC".to_string(),
        players: vec![
            PlayerProfile {
                id: "fnc-oscar".into(),
                handle: "Oscarinin".into(),
                team_code: "FNC".into(),
                role: Top,
                kda_avg: 3.8,
                kill_participation: 0.62,
                gold_diff_15_avg: 140,
                champion_pool: vec![
                    champ_stat("rumble", 9, 7, 4.7, 0.92, 8.7, MustBan),
                    champ_stat("ksante", 8, 6, 4.9, 0.90, 8.6, ComfortPocket),
                    champ_stat("renekton", 7, 4, 3.8, 0.85, 8.5, Standard),
                    champ_stat("gragas", 6, 4, 4.2, 0.83, 8.1, FlexThreat),
                    champ_stat("aatrox", 5, 3, 3.7, 0.78, 8.4, FearlessTarget),
                ],
            },
            PlayerProfile {
                id: "fnc-razork".into(),
                handle: "Razork".into(),
                team_code: "FNC".into(),
                role: Jgl,
                kda_avg: 4.7,
                kill_participation: 0.77,
                gold_diff_15_avg: 290,
                champion_pool: vec![
                    champ_stat("skarner", 8, 6, 5.4, 0.92, 6.3, MustBan),
                    champ_stat("sejuani", 9, 7, 5.7, 0.93, 6.1, ComfortPocket),
                    champ_stat("xinzhao", 7, 5, 4.8, 0.88, 6.2, ComfortPocket),
                    champ_stat("viego", 6, 3, 4.3, 0.83, 6.8, FearlessTarget),
                    champ_stat("poppy", 5, 4, 4.9, 0.85, 5.9, FlexThreat),
                ],
            },
            PlayerProfile {
                id: "fnc-humanoid".into(),
                handle: "Humanoid".into(),
                team_code: "FNC".into(),
                role: Mid,
                kda_avg: 4.4,
                kill_participation: 0.69,
                gold_diff_15_avg: 190,
                champion_pool: vec![
                    champ_stat("orianna", 9, 7, 5.6, 0.93, 9.3, MustBan),
                    champ_stat("taliyah", 8, 6, 5.2, 0.91, 9.1, ComfortPocket),
                    champ_stat("ahri", 7, 4, 4.7, 0.86, 8.9, Standard),
                    champ_stat("syndra", 6, 4, 4.8, 0.85, 9.2, FearlessTarget),
                    champ_stat("corki", 5, 3, 4.4, 0.79, 9.1, Standard),
                ],
            },
            PlayerProfile {
                id: "fnc-upset".into(),
                handle: "Upset".into(),
                team_code: "FNC".into(),
                role: Bot,
                kda_avg: 5.6,
                kill_participation: 0.73,
                gold_diff_15_avg: 280,
                champion_pool: vec![
                    champ_stat("varus", 9, 7, 6.1, 0.93, 9.7, MustBan),
                    champ_stat("kaisa", 9, 7, 6.3, 0.94, 9.8, ComfortPocket),
                    champ_stat("ashe", 7, 5, 5.7, 0.89, 9.5, ComfortPocket),
                    champ_stat("jinx", 6, 4, 5.5, 0.86, 9.8, FearlessTarget),
                    champ_stat("lucian", 5, 3, 5.0, 0.81, 9.5, Standard),
                ],
            },
            PlayerProfile {
                id: "fnc-mikyx".into(),
                handle: "Mikyx".into(),
                team_code: "FNC".into(),
                role: Sup,
                kda_avg: 4.6,
                kill_participation: 0.78,
                gold_diff_15_avg: 105,
                champion_pool: vec![
                    champ_stat("renata", 8, 6, 5.6, 0.92, 1.3, MustBan),
                    champ_stat("nautilus", 9, 7, 4.9, 0.93, 1.4, ComfortPocket),
                    champ_stat("leona", 7, 5, 4.7, 0.88, 1.3, ComfortPocket),
                    champ_stat("braum", 6, 4, 5.0, 0.86, 1.3, FearlessTarget),
                    champ_stat("poppy", 5, 4, 4.8, 0.84, 1.5, FlexThreat),
                ],
            },
        ],
    };

    let games = vec![
        GameRecord {
            game_number: 1,
            blue_team: "G2".into(),
            red_team: "FNC".into(),
            winner: Blue,
            duration_sec: 1840,
            blue_bans: bans(&["rumble", "sejuani", "orianna", "kaisa", "nautilus"]),
            red_bans: bans(&["yone", "azir", "jhin", "alistar", "bard"]),
            blue_picks: vec![
                rp(Top, "ambessa", "BrokenBlade"),
                rp(Jgl, "vi", "SkewMond"),
                rp(Mid, "aurora", "Caps"),
                rp(Bot, "kalista", "Hans Sama"),
                rp(Sup, "rell", "Labrov"),
            ],
            red_picks: vec![
                rp(Top, "ksante", "Oscarinin"),
                rp(Jgl, "skarner", "Razork"),
                rp(Mid, "taliyah", "Humanoid"),
                rp(Bot, "varus", "Upset"),
                rp(Sup, "renata", "Mikyx"),
            ],
            timeline: vec![
                tp(5, 490, 320, 0, 0, 0, 0, 0, 0),
                tp(10, 1410, 960, 1, 0, 3, 0, 0, 0),
                tp(15, 2750, 1920, 2, 0, 5, 1, 0, 0),
                tp(20, 4690, 3210, 3, 0, 5, 1, 1, 0),
                tp(25, 7120, 4880, 3, 1, 5, 1, 1, 0),
            ],
            events: vec![
                ev(
                    6,
                    Blue,
                    "Voidgrubs (3)",
                    "Vi + Aurora dive forces Taliyah flash",
                ),
                ev(
                    20,
                    Blue,
                    "Baron Nashor",
                    "Rell + Ambessa wombo wins 20m pit fight",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.46,
            red_vision_per_min: 3.19,
            blue_jg_prox_top_10m: 38.0,
            blue_jg_prox_bot_10m: 36.0,
            red_jg_prox_top_10m: 30.0,
            red_jg_prox_bot_10m: 41.0,
        },
        GameRecord {
            game_number: 2,
            blue_team: "FNC".into(),
            red_team: "G2".into(),
            winner: Blue,
            duration_sec: 1995,
            blue_bans: bans(&["yone", "azir", "jhin", "alistar", "bard"]),
            red_bans: bans(&["xinzhao", "ahri", "ashe", "leona", "braum"]),
            blue_picks: vec![
                rp(Top, "rumble", "Oscarinin"),
                rp(Jgl, "sejuani", "Razork"),
                rp(Mid, "orianna", "Humanoid"),
                rp(Bot, "kaisa", "Upset"),
                rp(Sup, "nautilus", "Mikyx"),
            ],
            red_picks: vec![
                rp(Top, "gnar", "BrokenBlade"),
                rp(Jgl, "maokai", "SkewMond"),
                rp(Mid, "sylas", "Caps"),
                rp(Bot, "ezreal", "Hans Sama"),
                rp(Sup, "rakan", "Labrov"),
            ],
            timeline: vec![
                tp(5, 220, 150, 0, 0, 0, 0, 0, 0),
                tp(10, 940, 610, 1, 0, 3, 0, 0, 0),
                tp(15, 2110, 1480, 2, 0, 5, 1, 0, 0),
                tp(20, 3780, 2590, 2, 1, 5, 1, 0, 0),
                tp(25, 6140, 4120, 3, 1, 5, 1, 1, 0),
            ],
            events: vec![
                ev(
                    9,
                    Blue,
                    "Infernal Drake",
                    "Rumble TP equalizes bot 4v4 for double kill",
                ),
                ev(
                    24,
                    Blue,
                    "Baron Nashor",
                    "Orianna Shockwave + Sejuani lock down Sylas",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.38,
            red_vision_per_min: 3.12,
            blue_jg_prox_top_10m: 35.0,
            blue_jg_prox_bot_10m: 39.0,
            red_jg_prox_top_10m: 33.0,
            red_jg_prox_bot_10m: 36.0,
        },
        GameRecord {
            game_number: 3,
            blue_team: "G2".into(),
            red_team: "FNC".into(),
            winner: Blue,
            duration_sec: 1765,
            blue_bans: bans(&["syndra", "viego", "jinx", "braum", "gragas"]),
            red_bans: bans(&["azir", "xayah", "camille", "bard", "pantheon"]),
            blue_picks: vec![
                rp(Top, "jax", "BrokenBlade"),
                rp(Jgl, "wukong", "SkewMond"),
                rp(Mid, "yone", "Caps"),
                rp(Bot, "jhin", "Hans Sama"),
                rp(Sup, "alistar", "Labrov"),
            ],
            red_picks: vec![
                rp(Top, "renekton", "Oscarinin"),
                rp(Jgl, "xinzhao", "Razork"),
                rp(Mid, "ahri", "Humanoid"),
                rp(Bot, "ashe", "Upset"),
                rp(Sup, "leona", "Mikyx"),
            ],
            timeline: vec![
                tp(5, 360, 240, 0, 0, 0, 0, 0, 0),
                tp(10, 1480, 1020, 1, 0, 3, 0, 0, 0),
                tp(15, 2910, 2040, 2, 0, 6, 0, 0, 0),
                tp(20, 5020, 3410, 3, 0, 6, 0, 1, 0),
                tp(25, 7690, 5320, 4, 0, 6, 0, 1, 0),
            ],
            events: vec![
                ev(
                    7,
                    Blue,
                    "Voidgrubs (3)",
                    "Wukong + Yone double knockup wins river",
                ),
                ev(
                    20,
                    Blue,
                    "Baron Nashor",
                    "G2 snowballs 6 grubs into mid inhib",
                ),
            ],
            first_grubs_side: Blue,
            first_dragon_side: Blue,
            blue_vision_per_min: 3.55,
            red_vision_per_min: 3.04,
            blue_jg_prox_top_10m: 41.0,
            blue_jg_prox_bot_10m: 32.0,
            red_jg_prox_top_10m: 32.0,
            red_jg_prox_bot_10m: 38.0,
        },
        GameRecord {
            game_number: 4,
            blue_team: "FNC".into(),
            red_team: "G2".into(),
            winner: Red,
            duration_sec: 1920,
            blue_bans: bans(&["neeko", "nocturne", "lucian", "thresh", "poppy"]),
            red_bans: bans(&["corki", "aatrox", "zyra", "smolder", "tahmkench"]),
            blue_picks: vec![
                rp(Top, "gragas", "Oscarinin"),
                rp(Jgl, "viego", "Razork"),
                rp(Mid, "syndra", "Humanoid"),
                rp(Bot, "jinx", "Upset"),
                rp(Sup, "braum", "Mikyx"),
            ],
            red_picks: vec![
                rp(Top, "camille", "BrokenBlade"),
                rp(Jgl, "pantheon", "SkewMond"),
                rp(Mid, "azir", "Caps"),
                rp(Bot, "xayah", "Hans Sama"),
                rp(Sup, "bard", "Labrov"),
            ],
            timeline: vec![
                tp(5, -290, -210, 0, 0, 0, 0, 0, 0),
                tp(10, -1180, -820, 0, 1, 0, 3, 0, 0),
                tp(15, -2490, -1710, 0, 2, 1, 5, 0, 0),
                tp(20, -4380, -2990, 1, 2, 1, 5, 0, 1),
                tp(25, -6740, -4610, 1, 3, 1, 5, 0, 1),
            ],
            events: vec![
                ev(
                    6,
                    Red,
                    "Voidgrubs (3)",
                    "Pantheon Grand Starfall punishes Syndra push",
                ),
                ev(
                    20,
                    Red,
                    "Baron Nashor",
                    "Bard Tempered Fate freezes Braum frontline",
                ),
            ],
            first_grubs_side: Red,
            first_dragon_side: Red,
            blue_vision_per_min: 3.11,
            red_vision_per_min: 3.59,
            blue_jg_prox_top_10m: 28.0,
            blue_jg_prox_bot_10m: 43.0,
            red_jg_prox_top_10m: 42.0,
            red_jg_prox_bot_10m: 34.0,
        },
    ];

    SeriesData {
        id: "g2-fnc-lec-2026-finals".to_string(),
        tournament: "LEC 2026 Spring Finals".to_string(),
        patch: "26.4".to_string(),
        date: "2026-11-29".to_string(),
        format: "Bo5 Hard Fearless".to_string(),
        team_a: g2,
        team_b: fnc,
        games,
    }
}
