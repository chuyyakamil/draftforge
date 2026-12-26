use std::collections::HashSet;

use crate::domain::{
    DataMode, FearlessVulnerability, MacroKpis, SeriesData, SeriesDossier, Side, TeamDossier,
    TeamRoster,
};

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn build_series_dossier(series: &SeriesData, data_mode: DataMode) -> SeriesDossier {
    let team_a = build_team_dossier(series, &series.team_a);
    let team_b = build_team_dossier(series, &series.team_b);

    SeriesDossier {
        summary: series.summary(),
        data_mode,
        team_a,
        team_b,
        games: series.games.clone(),
    }
}

fn build_team_dossier(series: &SeriesData, team: &TeamRoster) -> TeamDossier {
    let kpis = compute_macro_kpis(series, &team.code);
    let fearless_vulnerabilities = compute_fearless_vulnerabilities(series, team);
    let coach_brief = generate_coach_brief(team, &kpis, &fearless_vulnerabilities);

    TeamDossier {
        team: team.clone(),
        kpis,
        coach_brief,
        fearless_vulnerabilities,
    }
}

pub fn compute_macro_kpis(series: &SeriesData, team_code: &str) -> MacroKpis {
    let mut games_analyzed = 0usize;
    let mut telemetry_games = 0usize;
    let mut gdiff_15_sum = 0.0;
    let mut ahead_15_games = 0usize;
    let mut ahead_15_wins = 0usize;

    let mut first_grubs_takes = 0usize;
    let mut first_grubs_wins = 0usize;
    let mut first_dragon_takes = 0usize;
    let mut first_dragon_wins = 0usize;

    let mut total_barons_series = 0u32;
    let mut team_barons = 0u32;

    let mut blue_games = 0usize;
    let mut blue_wins = 0usize;
    let mut red_games = 0usize;
    let mut red_wins = 0usize;

    let mut duration_sec_sum = 0.0;
    let mut vision_sum = 0.0;
    let mut jg_top_sum = 0.0;
    let mut jg_bot_sum = 0.0;

    for g in &series.games {
        let side = if g.blue_team == team_code {
            Side::Blue
        } else if g.red_team == team_code {
            Side::Red
        } else {
            continue;
        };
        games_analyzed += 1;
        let won = g.winner == side;

        match side {
            Side::Blue => {
                blue_games += 1;
                if won {
                    blue_wins += 1;
                }
                vision_sum += g.blue_vision_per_min.unwrap_or_default();
                jg_top_sum += g.blue_jg_prox_top_10m.unwrap_or_default();
                jg_bot_sum += g.blue_jg_prox_bot_10m.unwrap_or_default();
            }
            Side::Red => {
                red_games += 1;
                if won {
                    red_wins += 1;
                }
                vision_sum += g.red_vision_per_min.unwrap_or_default();
                jg_top_sum += g.red_jg_prox_top_10m.unwrap_or_default();
                jg_bot_sum += g.red_jg_prox_bot_10m.unwrap_or_default();
            }
        }

        if !g.timeline.is_empty() {
            telemetry_games += 1;
        }

        if let Some(p15) = g.timeline.iter().find(|t| t.minute == 15) {
            let signed_gdiff = match side {
                Side::Blue => p15.blue_gold_diff,
                Side::Red => -p15.blue_gold_diff,
            };
            gdiff_15_sum += f64::from(signed_gdiff);
            if signed_gdiff > 0 {
                ahead_15_games += 1;
                if won {
                    ahead_15_wins += 1;
                }
            }
        }

        if g.first_grubs_side == Some(side) {
            first_grubs_takes += 1;
            if won {
                first_grubs_wins += 1;
            }
        }
        if g.first_dragon_side == Some(side) {
            first_dragon_takes += 1;
            if won {
                first_dragon_wins += 1;
            }
        }

        if let Some(last_tp) = g.timeline.last() {
            let (tb, ob) = match side {
                Side::Blue => (
                    u32::from(last_tp.blue_barons),
                    u32::from(last_tp.red_barons),
                ),
                Side::Red => (
                    u32::from(last_tp.red_barons),
                    u32::from(last_tp.blue_barons),
                ),
            };
            team_barons += tb;
            total_barons_series += tb + ob;
        }

        duration_sec_sum += f64::from(g.duration_sec);
    }

    let pct = |num: usize, den: usize| -> f64 {
        if den == 0 {
            0.0
        } else {
            round1((num as f64 / den as f64) * 100.0)
        }
    };

    let n = games_analyzed.max(1) as f64;
    let tn = telemetry_games.max(1) as f64;
    MacroKpis {
        team_code: team_code.to_string(),
        games_analyzed,
        telemetry_games,
        gold_diff_15_avg: round1(gdiff_15_sum / tn),
        gold_lead_15_win_rate: pct(ahead_15_wins, ahead_15_games),
        first_grubs_rate: pct(first_grubs_takes, telemetry_games),
        first_grubs_win_conversion: pct(first_grubs_wins, first_grubs_takes),
        first_dragon_rate: pct(first_dragon_takes, telemetry_games),
        first_dragon_win_conversion: pct(first_dragon_wins, first_dragon_takes),
        baron_control_rate: pct(team_barons as usize, total_barons_series as usize),
        blue_side_win_rate: pct(blue_wins, blue_games),
        red_side_win_rate: pct(red_wins, red_games),
        avg_game_duration_min: round1((duration_sec_sum / n) / 60.0),
        vision_score_per_min: round2(vision_sum / tn),
        jg_prox_top_10m: round1(jg_top_sum / tn),
        jg_prox_bot_10m: round1(jg_bot_sum / tn),
        gold_lead_15_wins: ahead_15_wins,
        gold_lead_15_games: ahead_15_games,
        first_grubs_takes,
        first_grubs_wins,
        first_dragon_takes,
        first_dragon_wins,
        barons_taken: team_barons as usize,
        barons_total: total_barons_series as usize,
        blue_side_wins: blue_wins,
        blue_side_games: blue_games,
        red_side_wins: red_wins,
        red_side_games: red_games,
    }
}

/// Simulates Fearless depletion entering Game 4 (Games 1-3 locked out) to surface
/// which players suffer the sharpest comfort-pool collapse in deep Bo5s.
fn compute_fearless_vulnerabilities(
    series: &SeriesData,
    team: &TeamRoster,
) -> Vec<FearlessVulnerability> {
    let locked_g1_to_g3: HashSet<String> = series
        .games
        .iter()
        .filter(|g| g.game_number <= 3)
        .flat_map(|g| g.blue_picks.iter().chain(g.red_picks.iter()))
        .map(|p| p.champion_id.to_ascii_lowercase())
        .collect();

    team.players
        .iter()
        .filter(|p| !p.champion_pool.is_empty())
        .map(|p| {
            let locked_out_count = p
                .champion_pool
                .iter()
                .filter(|s| locked_g1_to_g3.contains(&s.champion_id))
                .count();
            let remaining_signature: Vec<String> = p
                .champion_pool
                .iter()
                .filter(|s| s.comfort >= 0.80 && !locked_g1_to_g3.contains(&s.champion_id))
                .map(|s| s.champion_name.clone())
                .collect();
            let viable_comfort_count = remaining_signature.len();
            let risk_level = if viable_comfort_count <= 1 {
                "CRITICAL"
            } else if viable_comfort_count == 2 {
                "ELEVATED"
            } else {
                "STABLE"
            };

            FearlessVulnerability {
                player_handle: p.handle.clone(),
                role: p.role,
                viable_comfort_count,
                locked_out_count,
                remaining_signature,
                risk_level: risk_level.to_string(),
            }
        })
        .collect()
}

fn generate_coach_brief(
    team: &TeamRoster,
    kpis: &MacroKpis,
    vulnerabilities: &[FearlessVulnerability],
) -> Vec<String> {
    let mut brief = Vec::new();

    if kpis.telemetry_games > 0 {
        // 1. Objective tempo & gold@15 conversion
        let g15_sign = if kpis.gold_diff_15_avg >= 0.0 {
            "+"
        } else {
            ""
        };
        brief.push(format!(
        "{} averages {g15_sign}{:.0} gold at 15 and won {} of {} games when ahead there. They took first Voidgrubs in {} of {} games and won {} of those.",
        team.code,
        kpis.gold_diff_15_avg,
        kpis.gold_lead_15_wins,
        kpis.gold_lead_15_games,
        kpis.first_grubs_takes,
        kpis.telemetry_games,
        kpis.first_grubs_wins
    ));

        // 2. Jungle proximity & vision identity
        let pathing_bias = if kpis.jg_prox_top_10m > kpis.jg_prox_bot_10m + 2.0 {
            format!(
                "paths toward top ({:.0}% top, {:.0}% bot by 10 minutes)",
                kpis.jg_prox_top_10m, kpis.jg_prox_bot_10m
            )
        } else if kpis.jg_prox_bot_10m > kpis.jg_prox_top_10m + 2.0 {
            format!(
                "paths toward bot ({:.0}% bot, {:.0}% top by 10 minutes)",
                kpis.jg_prox_bot_10m, kpis.jg_prox_top_10m
            )
        } else {
            format!(
                "splits time evenly ({:.0}% top, {:.0}% bot by 10 minutes)",
                kpis.jg_prox_top_10m, kpis.jg_prox_bot_10m
            )
        };
        brief.push(format!(
            "{}'s jungler {}. Vision score is {:.2} per minute and Barons taken: {} of {}.",
            team.code,
            pathing_bias,
            kpis.vision_score_per_min,
            kpis.barons_taken,
            kpis.barons_total
        ));
    }

    // 3. Side selection split
    brief.push(format!(
        "They won {} of {} games on blue side and {} of {} on red side. Average game length is {:.1} minutes.",
        kpis.blue_side_wins, kpis.blue_side_games, kpis.red_side_wins, kpis.red_side_games, kpis.avg_game_duration_min
    ));

    // 4. Highest-leverage Fearless Game 4-5 squeeze target
    if let Some(target) = vulnerabilities.iter().min_by_key(|v| {
        (
            v.viable_comfort_count,
            std::cmp::Reverse(v.locked_out_count),
        )
    }) {
        let rem = if target.remaining_signature.is_empty() {
            "none left".to_string()
        } else {
            target.remaining_signature.join(", ")
        };
        brief.push(format!(
            "For Games 4 and 5, target {} ({}) in the first ban phase. Comfort picks left after Game 3: {} ({rem}).",
            target.player_handle,
            target.role.as_str(),
            target.viable_comfort_count
        ));
    }

    brief
}
