use std::collections::{HashMap, HashSet};

use crate::data::champions::ChampionCatalog;
use crate::domain::{
    ActionKind, AssignedPick, CompositionRadar, DamageType, DraftEvaluation, DraftState,
    PoolSqueezeAlert, Recommendation, Role, SeriesData, Side, TeamRoster, ThreatTag,
    WinProbBreakdown,
};
use crate::engine::fearless::{
    DraftError, assign_roles, current_turn_for_state, draft_stays_completable, global_lockout_map,
    globally_locked_sorted, legal_champions_for_turn, open_roles_for_picks, total_actions,
    unavailable_current_game, validate_state,
};

struct RawScore {
    blue_win_prob: f64,
    l_meta: f64,
    l_matchup: f64,
    l_synergy: f64,
    l_mastery: f64,
    l_squeeze: f64,
    blue_assigned: Vec<AssignedPick>,
    red_assigned: Vec<AssignedPick>,
    blue_open_roles: Vec<Role>,
    red_open_roles: Vec<Role>,
}

const WEIGHT_TOLERANCE: f64 = 0.25;
// Five model factors plus the pool-squeeze term of the ranking, each low or high.
const WEIGHT_VARIANTS: u32 = 1 << 6;
const PICK_SQUEEZE_WEIGHT: f64 = 0.045;
const BAN_SQUEEZE_WEIGHT: f64 = 0.065;
const BAN_DENIAL_WEIGHT: f64 = 0.45;

type Factors = [f64; 5];
type Weights = [f64; 6];

impl RawScore {
    fn factors(&self) -> Factors {
        [
            self.l_meta,
            self.l_matchup,
            self.l_synergy,
            self.l_mastery,
            self.l_squeeze,
        ]
    }
}

fn blue_prob(logit: f64) -> f64 {
    sigmoid(logit).clamp(0.05, 0.95) * 100.0
}

fn blue_prob_range(factors: &Factors) -> (f64, f64) {
    let total: f64 = factors.iter().sum();
    let swing = WEIGHT_TOLERANCE * factors.iter().map(|f| f.abs()).sum::<f64>();
    (blue_prob(total - swing), blue_prob(total + swing))
}

fn weight_variant(bits: u32) -> Weights {
    std::array::from_fn(|i| {
        if bits >> i & 1 == 1 {
            1.0 + WEIGHT_TOLERANCE
        } else {
            1.0 - WEIGHT_TOLERANCE
        }
    })
}

/// What a candidate's ranking score depends on, kept so it can be re-scored under other weights.
struct EvTerms {
    after: Factors,
    /// Board if the opponent takes the champion instead. Bans only.
    opponent_takes: Option<Factors>,
    squeeze: f64,
}

impl EvTerms {
    fn score(&self, action: ActionKind, side: Side, base: &Factors, w: &Weights) -> f64 {
        let side_prob = |f: &Factors| {
            let p = blue_prob(f.iter().zip(w).map(|(f, w)| f * w).sum());
            if side == Side::Blue { p } else { 100.0 - p }
        };
        let now = side_prob(base);
        let gain = side_prob(&self.after) - now;
        match action {
            ActionKind::Pick => gain + self.squeeze * PICK_SQUEEZE_WEIGHT * w[5],
            ActionKind::Ban => {
                let denied = self
                    .opponent_takes
                    .as_ref()
                    .map_or(0.0, |f| (now - side_prob(f)).max(0.0));
                (gain + denied * BAN_DENIAL_WEIGHT).max(0.0)
                    + self.squeeze * BAN_SQUEEZE_WEIGHT * w[5]
            }
        }
    }
}

/// Counts, over every weight variant, how often each candidate ranks first and in the top five.
fn count_rank_stability(
    scored: &mut [(Recommendation, EvTerms)],
    action: ActionKind,
    side: Side,
    base: &Factors,
) {
    for bits in 0..WEIGHT_VARIANTS {
        let w = weight_variant(bits);
        let mut order: Vec<(usize, f64)> = scored
            .iter()
            .enumerate()
            .map(|(i, (_, terms))| (i, terms.score(action, side, base, &w)))
            .collect();
        // `scored` is already ranked, so a stable sort keeps that order for ties.
        order.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (place, (i, _)) in order.iter().take(5).enumerate() {
            let rec = &mut scored[*i].0;
            rec.top5_in += 1;
            rec.first_in += u32::from(place == 0);
        }
    }
}

fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn compute_composition_radar(picks: &[String]) -> CompositionRadar {
    let catalog = ChampionCatalog::global();
    if picks.is_empty() {
        return CompositionRadar {
            engage: 0.0,
            poke: 0.0,
            scaling: 0.0,
            frontline: 0.0,
            pick: 0.0,
            ap_ratio: 0.5,
            ad_ratio: 0.5,
        };
    }

    let mut engage = 0.0;
    let mut poke = 0.0;
    let mut scaling = 0.0;
    let mut frontline = 0.0;
    let mut pick = 0.0;
    let mut ap_units = 0.0;
    let mut ad_units = 0.0;
    let mut count = 0.0;

    for id in picks {
        if let Some(c) = catalog.get(id) {
            engage += c.archetype.engage;
            poke += c.archetype.poke;
            scaling += c.archetype.scaling;
            frontline += c.archetype.frontline;
            pick += c.archetype.pick;
            match c.damage {
                DamageType::Ap => ap_units += 1.0,
                DamageType::Ad => ad_units += 1.0,
                DamageType::Hybrid => {
                    ap_units += 0.5;
                    ad_units += 0.5;
                }
            }
            count += 1.0;
        }
    }

    if count == 0.0 {
        return CompositionRadar {
            engage: 0.0,
            poke: 0.0,
            scaling: 0.0,
            frontline: 0.0,
            pick: 0.0,
            ap_ratio: 0.5,
            ad_ratio: 0.5,
        };
    }

    CompositionRadar {
        engage: round1((engage / count) * 100.0),
        poke: round1((poke / count) * 100.0),
        scaling: round1((scaling / count) * 100.0),
        frontline: round1((frontline / count) * 100.0),
        pick: round1((pick / count) * 100.0),
        ap_ratio: round2(ap_units / count),
        ad_ratio: round2(ad_units / count),
    }
}

fn comp_synergy_score(picks: &[String]) -> f64 {
    let catalog = ChampionCatalog::global();
    if picks.len() < 2 {
        return 0.0;
    }

    let champs: Vec<_> = picks.iter().filter_map(|id| catalog.get(id)).collect();
    let n = champs.len() as f64;
    let mean_engage = champs.iter().map(|c| c.archetype.engage).sum::<f64>() / n;
    let mean_poke = champs.iter().map(|c| c.archetype.poke).sum::<f64>() / n;
    let mean_scaling = champs.iter().map(|c| c.archetype.scaling).sum::<f64>() / n;
    let mean_pick = champs.iter().map(|c| c.archetype.pick).sum::<f64>() / n;
    let max_frontline = champs
        .iter()
        .map(|c| c.archetype.frontline)
        .fold(0.0_f64, f64::max);

    let mut score = 0.0;

    // Cohesive win condition bonuses (hard engage + follow-up, poke + scaling, or pick comps)
    if mean_engage >= 0.65 && max_frontline >= 0.72 {
        score += 0.10 + (mean_engage - 0.65) * 0.25;
    }
    if mean_poke >= 0.62 && mean_scaling >= 0.68 {
        score += 0.08 + (mean_poke - 0.62) * 0.20;
    }
    if mean_pick >= 0.72 {
        score += 0.07;
    }

    // Structural penalties for late-draft holes (no frontline or mono-damage profile)
    if champs.len() >= 4 && max_frontline < 0.55 {
        score -= 0.14;
    }
    if champs.len() >= 4 && mean_engage < 0.45 && mean_poke < 0.62 {
        score -= 0.10;
    }

    if champs.len() >= 3 {
        let mut ap_w = 0.0;
        let mut ad_w = 0.0;
        for c in &champs {
            match c.damage {
                DamageType::Ap => ap_w += 1.0,
                DamageType::Ad => ad_w += 1.0,
                DamageType::Hybrid => {
                    ap_w += 0.5;
                    ad_w += 0.5;
                }
            }
        }
        let max_share = (ap_w / n).max(ad_w / n);
        if max_share >= 0.85 {
            score -= 0.16;
        } else if max_share <= 0.65 {
            score += 0.06;
        }
    }

    score
}

fn mastery_score(assigned: &[AssignedPick], roster: Option<&TeamRoster>) -> f64 {
    let Some(team) = roster else {
        return 0.0;
    };
    let mut total = 0.0;
    for pick in assigned {
        if let Some(player) = team
            .player_by_role(pick.role)
            .filter(|p| !p.champion_pool.is_empty())
        {
            if let Some(stat) = player
                .champion_pool
                .iter()
                .find(|s| s.champion_id == pick.champion_id)
            {
                let comfort_edge = (stat.comfort - 0.74) * 0.65;
                let wr_edge = (stat.win_rate - 0.50) * 0.25;
                total += comfort_edge + wr_edge;
            } else {
                // Forced off documented pro champion pool under Fearless pressure
                total -= 0.08;
            }
        }
    }
    total
}

fn open_role_squeeze_penalty(
    open_roles: &[Role],
    roster: Option<&TeamRoster>,
    locked: &HashMap<String, u8>,
    used: &HashSet<String>,
    game_number: u8,
) -> f64 {
    let Some(team) = roster else {
        return 0.0;
    };
    let fearless_multiplier = 0.60 + 0.20 * f64::from(game_number.saturating_sub(1));
    let mut penalty = 0.0;

    for &role in open_roles {
        if let Some(player) = team
            .player_by_role(role)
            .filter(|p| !p.champion_pool.is_empty())
        {
            let remaining_comfort = player
                .champion_pool
                .iter()
                .filter(|s| {
                    s.comfort >= 0.80
                        && !locked.contains_key(&s.champion_id)
                        && !used.contains(&s.champion_id)
                })
                .count();
            let role_pen = match remaining_comfort {
                0 => 0.18,
                1 => 0.09,
                2 => 0.03,
                _ => 0.0,
            };
            penalty += role_pen * fearless_multiplier;
        }
    }

    penalty
}

fn score_raw(
    state: &DraftState,
    blue_roster: Option<&TeamRoster>,
    red_roster: Option<&TeamRoster>,
) -> RawScore {
    let catalog = ChampionCatalog::global();
    let locked = global_lockout_map(state);
    let used = unavailable_current_game(state);

    let blue_assigned = assign_roles(&state.blue_picks, blue_roster).unwrap_or_default();
    let red_assigned = assign_roles(&state.red_picks, red_roster).unwrap_or_default();
    let blue_open_roles = open_roles_for_picks(&state.blue_picks, blue_roster);
    let red_open_roles = open_roles_for_picks(&state.red_picks, red_roster);

    // (a) Champion base win-rate prior
    let blue_meta: f64 = state
        .blue_picks
        .iter()
        .filter_map(|id| catalog.get(id))
        .map(|c| (c.base_win_rate - 0.50) * 8.5)
        .sum();
    let red_meta: f64 = state
        .red_picks
        .iter()
        .filter_map(|id| catalog.get(id))
        .map(|c| (c.base_win_rate - 0.50) * 8.5)
        .sum();
    let l_meta = blue_meta - red_meta;

    // (b) Pairwise lane matchup delta + jungle/solo skirmish edges
    let mut l_matchup = 0.0;
    for bp in &blue_assigned {
        if let Some(rp) = red_assigned.iter().find(|r| r.role == bp.role) {
            l_matchup += catalog.matchup_edge(&bp.champion_id, &rp.champion_id) * 1.45;
        }
    }
    if let Some(b_jg) = blue_assigned.iter().find(|p| p.role == Role::Jgl) {
        for r_solo in red_assigned
            .iter()
            .filter(|r| matches!(r.role, Role::Top | Role::Mid))
        {
            l_matchup += catalog.matchup_edge(&b_jg.champion_id, &r_solo.champion_id) * 0.20;
        }
    }
    if let Some(r_jg) = red_assigned.iter().find(|p| p.role == Role::Jgl) {
        for b_solo in blue_assigned
            .iter()
            .filter(|b| matches!(b.role, Role::Top | Role::Mid))
        {
            l_matchup -= catalog.matchup_edge(&r_jg.champion_id, &b_solo.champion_id) * 0.20;
        }
    }

    // (c) Composition synergy & damage balance
    let l_synergy = comp_synergy_score(&state.blue_picks) - comp_synergy_score(&state.red_picks);

    // (d) Player champion-pool mastery
    let l_mastery =
        mastery_score(&blue_assigned, blue_roster) - mastery_score(&red_assigned, red_roster);

    // (e) Fearless pool squeeze advantage (positive when opponent is squeezed harder)
    let blue_pen = open_role_squeeze_penalty(
        &blue_open_roles,
        blue_roster,
        &locked,
        &used,
        state.game_number,
    );
    let red_pen = open_role_squeeze_penalty(
        &red_open_roles,
        red_roster,
        &locked,
        &used,
        state.game_number,
    );
    let l_squeeze = red_pen - blue_pen;

    let total_logit = l_meta + l_matchup + l_synergy + l_mastery + l_squeeze;
    let blue_win_prob = blue_prob(total_logit);

    RawScore {
        blue_win_prob,
        l_meta,
        l_matchup,
        l_synergy,
        l_mastery,
        l_squeeze,
        blue_assigned,
        red_assigned,
        blue_open_roles,
        red_open_roles,
    }
}

/// Computes Pool Squeeze Score (0..100) for taking or banning `champ_id` against `opponent_roster`.
/// Captures both immediate open-role starvation AND Game 4-5 Bo5 Fearless depletion.
pub fn compute_pool_squeeze_score(
    state: &DraftState,
    action: ActionKind,
    champ_id: &str,
    opponent_roster: Option<&TeamRoster>,
    opponent_open_roles: &[Role],
) -> f64 {
    let Some(opp) = opponent_roster else {
        return 0.0;
    };
    let catalog = ChampionCatalog::global();
    let Some(champ) = catalog.get(champ_id) else {
        return 0.0;
    };

    let locked = global_lockout_map(state);
    let used = unavailable_current_game(state);
    let game_factor = 0.70 + 0.20 * f64::from(state.game_number.saturating_sub(1));
    let mut best_squeeze = 0.0_f64;

    for &role in &champ.roles {
        if let Some(player) = opp.player_by_role(role)
            && let Some(stat) = player
                .champion_pool
                .iter()
                .find(|s| s.champion_id == champ.id)
        {
            let remaining_comfort = player
                .champion_pool
                .iter()
                .filter(|s| {
                    s.comfort >= 0.80
                        && !locked.contains_key(&s.champion_id)
                        && !used.contains(&s.champion_id)
                })
                .count();

            let is_open_now = opponent_open_roles.contains(&role);
            let scarcity_mult = match remaining_comfort {
                0 | 1 => 2.1,
                2 => 1.65,
                3 => 1.20,
                _ => 0.85,
            };
            let threat_bonus = match stat.threat_tag {
                ThreatTag::MustBan => 16.0,
                ThreatTag::FearlessTarget => 14.0,
                ThreatTag::FlexThreat => 12.0,
                ThreatTag::ComfortPocket => 10.0,
                ThreatTag::Standard => 4.0,
            };
            // Picks permanently lock the champion out for Games 4-5; bans squeeze the current game.
            let horizon_mult = match (action, is_open_now) {
                (ActionKind::Pick, true) => 1.15,
                (ActionKind::Pick, false) => {
                    if state.game_number < 5 {
                        0.72
                    } else {
                        0.15
                    }
                }
                (ActionKind::Ban, true) => 1.05,
                (ActionKind::Ban, false) => 0.08,
            };

            let raw =
                (stat.comfort * 26.0 + threat_bonus) * scarcity_mult * game_factor * horizon_mult;
            best_squeeze = best_squeeze.max(raw);
        }
    }

    round1(best_squeeze.clamp(0.0, 100.0))
}

fn build_pool_squeeze_alerts(
    state: &DraftState,
    blue_roster: Option<&TeamRoster>,
    red_roster: Option<&TeamRoster>,
    blue_open: &[Role],
    red_open: &[Role],
) -> Vec<PoolSqueezeAlert> {
    let locked = global_lockout_map(state);
    let used = unavailable_current_game(state);
    let mut alerts = Vec::new();

    let scan_side = |roster: Option<&TeamRoster>,
                     side: Side,
                     open_roles: &[Role],
                     out: &mut Vec<PoolSqueezeAlert>| {
        let Some(team) = roster else { return };
        for player in team.players.iter().filter(|p| !p.champion_pool.is_empty()) {
            let locked_comfort: Vec<String> = player
                .champion_pool
                .iter()
                .filter(|s| locked.contains_key(&s.champion_id))
                .map(|s| s.champion_name.clone())
                .collect();
            let remaining: Vec<String> = player
                .champion_pool
                .iter()
                .filter(|s| {
                    s.comfort >= 0.80
                        && !locked.contains_key(&s.champion_id)
                        && !used.contains(&s.champion_id)
                })
                .map(|s| s.champion_name.clone())
                .collect();

            let role_open = open_roles.contains(&player.role);
            if role_open && remaining.len() <= 2 {
                let severity = if remaining.len() <= 1 {
                    "CRITICAL"
                } else {
                    "HIGH"
                };
                let message = if remaining.is_empty() {
                    format!(
                        "{} ({}) has no comfort picks left.",
                        player.handle,
                        player.role.as_str()
                    )
                } else {
                    format!(
                        "{} ({}) has {} of {} comfort picks left: {}.",
                        player.handle,
                        player.role.as_str(),
                        remaining.len(),
                        remaining.len() + locked_comfort.len(),
                        remaining.join(", ")
                    )
                };
                out.push(PoolSqueezeAlert {
                    team_code: team.code.clone(),
                    side,
                    player_handle: player.handle.clone(),
                    role: player.role,
                    remaining_comfort_picks: remaining.len(),
                    locked_out_comfort: locked_comfort,
                    remaining_candidates: remaining,
                    severity: severity.to_string(),
                    message,
                });
            }
        }
    };

    scan_side(blue_roster, Side::Blue, blue_open, &mut alerts);
    scan_side(red_roster, Side::Red, red_open, &mut alerts);

    alerts.sort_by(|a, b| {
        a.remaining_comfort_picks
            .cmp(&b.remaining_comfort_picks)
            .then_with(|| a.player_handle.cmp(&b.player_handle))
    });
    alerts
}

/// Evaluates any Fearless Bo5 draft state: Bayesian win probability, 5-factor breakdown,
/// composition radars, pool-squeeze warnings, and top-5 pick/ban recommendations.
pub fn evaluate_draft(
    state: &DraftState,
    series: Option<&SeriesData>,
) -> Result<DraftEvaluation, DraftError> {
    validate_state(state, false)?;

    let catalog = ChampionCatalog::global();
    let blue_roster = series.and_then(|s| s.roster_for_code(&state.blue_team));
    let red_roster = series.and_then(|s| s.roster_for_code(&state.red_team));

    let base = score_raw(state, blue_roster, red_roster);
    let step = total_actions(state);
    let current_turn = current_turn_for_state(state);
    let is_complete = current_turn.is_none();

    let globally_locked = globally_locked_sorted(state);
    let mut unavailable_current: Vec<String> =
        unavailable_current_game(state).into_iter().collect();
    unavailable_current.sort();

    let legal_champions = current_turn
        .as_ref()
        .map(|t| legal_champions_for_turn(state, t))
        .unwrap_or_default();

    // Scale log-odds components proportionally into percentage-point deltas from 50%.
    let net_from_50 = base.blue_win_prob - 50.0;
    let total_logit =
        base.l_meta + base.l_matchup + base.l_synergy + base.l_mastery + base.l_squeeze;
    let scale = if total_logit.abs() > 1e-6 {
        net_from_50 / total_logit
    } else {
        25.0
    };

    let breakdown = WinProbBreakdown {
        base_meta_delta: round2(base.l_meta * scale),
        matchup_delta: round2(base.l_matchup * scale),
        synergy_delta: round2(base.l_synergy * scale),
        mastery_delta: round2(base.l_mastery * scale),
        fearless_squeeze_delta: round2(base.l_squeeze * scale),
    };

    let recommendations = match current_turn.as_ref() {
        Some(turn) => compute_recommendations(
            state,
            turn,
            &legal_champions,
            &base,
            blue_roster,
            red_roster,
        ),
        None => Vec::new(),
    };

    let pool_squeeze_alerts = build_pool_squeeze_alerts(
        state,
        blue_roster,
        red_roster,
        &base.blue_open_roles,
        &base.red_open_roles,
    );

    let (low, high) = blue_prob_range(&base.factors());
    let blue_pool_data = blue_roster.is_some_and(TeamRoster::has_pool_data);
    let red_pool_data = red_roster.is_some_and(TeamRoster::has_pool_data);
    let missing: Vec<&str> = [
        (blue_pool_data, state.blue_team.as_str()),
        (red_pool_data, state.red_team.as_str()),
    ]
    .into_iter()
    .filter_map(|(present, code)| (!present).then_some(code))
    .collect();
    let data_warning = (!missing.is_empty()).then(|| {
        format!(
            "No champion pool data for {}. Mastery and pool squeeze leave them out.",
            missing.join(" and ")
        )
    });

    let blue_win_prob = round2(base.blue_win_prob);
    let red_win_prob = round2(100.0 - blue_win_prob);
    let fearless_depletion_pct =
        round1((globally_locked.len() as f64 / catalog.all().len() as f64) * 100.0);

    Ok(DraftEvaluation {
        game_number: state.game_number,
        step,
        is_complete,
        current_turn,
        blue_win_prob,
        red_win_prob,
        blue_win_prob_low: round2(low),
        blue_win_prob_high: round2(high),
        weight_tolerance: WEIGHT_TOLERANCE,
        weight_variants: WEIGHT_VARIANTS,
        blue_pool_data,
        red_pool_data,
        data_warning,
        breakdown,
        blue_assigned: base.blue_assigned,
        red_assigned: base.red_assigned,
        blue_open_roles: base.blue_open_roles,
        red_open_roles: base.red_open_roles,
        blue_radar: compute_composition_radar(&state.blue_picks),
        red_radar: compute_composition_radar(&state.red_picks),
        globally_locked,
        unavailable_current,
        legal_champions,
        recommendations,
        pool_squeeze_alerts,
        fearless_depletion_pct,
    })
}

fn compute_recommendations(
    state: &DraftState,
    turn: &crate::domain::TurnSpec,
    legal_champions: &[String],
    base: &RawScore,
    blue_roster: Option<&TeamRoster>,
    red_roster: Option<&TeamRoster>,
) -> Vec<Recommendation> {
    let catalog = ChampionCatalog::global();
    let (acting_roster, opponent_roster, opponent_open) = match turn.side {
        Side::Blue => (blue_roster, red_roster, &base.red_open_roles),
        Side::Red => (red_roster, blue_roster, &base.blue_open_roles),
    };
    let sign = if turn.side == Side::Blue { 1.0 } else { -1.0 };
    let base_side_prob = if turn.side == Side::Blue {
        base.blue_win_prob
    } else {
        100.0 - base.blue_win_prob
    };

    // The 60-champion catalog runs short of roles in Game 5, so skip moves that strand a side.
    let completable: Vec<&String> = legal_champions
        .iter()
        .filter(|cid| draft_stays_completable(state, turn, cid))
        .collect();
    let candidates = if completable.is_empty() {
        legal_champions.iter().collect()
    } else {
        completable
    };

    let base_factors = base.factors();
    let mut scored: Vec<(Recommendation, EvTerms)> = Vec::with_capacity(candidates.len());

    for cid in candidates {
        let Some(champ) = catalog.get(cid) else {
            continue;
        };
        let pool_squeeze =
            compute_pool_squeeze_score(state, turn.action, cid, opponent_roster, opponent_open);

        let (
            projected_win_prob,
            delta_win_prob,
            counter_edge,
            synergy_edge,
            mastery_edge,
            ev_score,
            tags,
            rationale,
            terms,
        ) = match turn.action {
            ActionKind::Pick => {
                let mut sim = state.clone();
                match turn.side {
                    Side::Blue => sim.blue_picks.push(cid.clone()),
                    Side::Red => sim.red_picks.push(cid.clone()),
                }
                let next = score_raw(&sim, blue_roster, red_roster);
                let next_side_prob = if turn.side == Side::Blue {
                    next.blue_win_prob
                } else {
                    100.0 - next.blue_win_prob
                };
                let delta = next_side_prob - base_side_prob;
                let counter = (next.l_matchup - base.l_matchup) * sign * 22.0;
                let synergy = (next.l_synergy - base.l_synergy) * sign * 22.0;
                let mastery = (next.l_mastery - base.l_mastery) * sign * 22.0;
                let terms = EvTerms {
                    after: next.factors(),
                    opponent_takes: None,
                    squeeze: pool_squeeze,
                };
                let ev = terms.score(turn.action, turn.side, &base_factors, &[1.0; 6]);

                let mut tags = Vec::new();
                if pool_squeeze >= 42.0 {
                    tags.push("POOL SQUEEZE".to_string());
                }
                if counter >= 1.8 {
                    tags.push("LANE COUNTER".to_string());
                }
                if mastery >= 1.5 {
                    tags.push("SIGNATURE COMFORT".to_string());
                }
                if synergy >= 1.5 {
                    tags.push("COMP SYNERGY".to_string());
                }
                if champ.roles.len() > 1 {
                    tags.push("FLEX PICK".to_string());
                }
                if tags.is_empty() {
                    tags.push("META VALUE".to_string());
                }

                let rationale = build_pick_rationale(
                    champ.name.as_str(),
                    acting_roster,
                    opponent_roster,
                    cid,
                    counter,
                    synergy,
                    mastery,
                    pool_squeeze,
                    state.game_number,
                );

                (
                    round2(next_side_prob),
                    round2(delta),
                    round2(counter),
                    round2(synergy),
                    round2(mastery),
                    round2(ev),
                    tags,
                    rationale,
                    terms,
                )
            }
            ActionKind::Ban => {
                // Counterfactual ban valuation: measure how much the opponent loses if denied this champion,
                // plus the immediate Fearless squeeze delta when banning it.
                let mut sim_ban = state.clone();
                match turn.side {
                    Side::Blue => sim_ban.blue_bans.push(cid.clone()),
                    Side::Red => sim_ban.red_bans.push(cid.clone()),
                }
                let after_ban = score_raw(&sim_ban, blue_roster, red_roster);
                let after_ban_side_prob = if turn.side == Side::Blue {
                    after_ban.blue_win_prob
                } else {
                    100.0 - after_ban.blue_win_prob
                };

                // How dangerous is this pick if opponent grabs it next?
                let opp_can_pick = champ.roles.iter().any(|r| opponent_open.contains(r));
                let mut opponent_takes = None;
                let (denied_threat, denied_counter, denied_mastery) = if opp_can_pick {
                    let mut sim_opp = state.clone();
                    match turn.side.opponent() {
                        Side::Blue => sim_opp.blue_picks.push(cid.clone()),
                        Side::Red => sim_opp.red_picks.push(cid.clone()),
                    }
                    if assign_roles(&sim_opp.blue_picks, blue_roster).is_some()
                        && assign_roles(&sim_opp.red_picks, red_roster).is_some()
                    {
                        let opp_score = score_raw(&sim_opp, blue_roster, red_roster);
                        opponent_takes = Some(opp_score.factors());
                        let opp_gain = if turn.side == Side::Blue {
                            base.blue_win_prob - opp_score.blue_win_prob
                        } else {
                            opp_score.blue_win_prob - base.blue_win_prob
                        };
                        let counter_threat = (base.l_matchup - opp_score.l_matchup) * sign * 22.0;
                        let mastery_threat = (base.l_mastery - opp_score.l_mastery) * sign * 22.0;
                        (
                            opp_gain.max(0.0),
                            counter_threat.max(0.0),
                            mastery_threat.max(0.0),
                        )
                    } else {
                        (0.0, 0.0, 0.0)
                    }
                } else {
                    (0.0, 0.0, 0.0)
                };

                let squeeze_delta = after_ban_side_prob - base_side_prob;
                let effective_delta = (squeeze_delta + denied_threat * BAN_DENIAL_WEIGHT).max(0.0);
                let terms = EvTerms {
                    after: after_ban.factors(),
                    opponent_takes,
                    squeeze: pool_squeeze,
                };
                let ev = terms.score(turn.action, turn.side, &base_factors, &[1.0; 6]);

                let mut tags = Vec::new();
                if pool_squeeze >= 45.0 {
                    tags.push("POOL SQUEEZE BAN".to_string());
                }
                if denied_mastery >= 1.5 {
                    tags.push("TARGET BAN".to_string());
                }
                if denied_counter >= 1.8 {
                    tags.push("COUNTER DENIAL".to_string());
                }
                if champ.roles.len() > 1 && opp_can_pick {
                    tags.push("FLEX DENIAL".to_string());
                }
                if tags.is_empty() {
                    tags.push("META BAN".to_string());
                }

                let rationale = build_ban_rationale(
                    champ.name.as_str(),
                    opponent_roster,
                    cid,
                    denied_threat,
                    opp_can_pick,
                );

                (
                    round2((base_side_prob + effective_delta).clamp(5.0, 95.0)),
                    round2(effective_delta),
                    round2(denied_counter),
                    0.0,
                    round2(denied_mastery),
                    round2(ev),
                    tags,
                    rationale,
                    terms,
                )
            }
        };

        let rec = Recommendation {
            rank: 0,
            champion_id: champ.id.clone(),
            champion_name: champ.name.clone(),
            primary_role: champ.primary_role(),
            action: turn.action,
            side: turn.side,
            projected_win_prob,
            delta_win_prob,
            pool_squeeze_score: pool_squeeze,
            counter_edge,
            synergy_edge,
            mastery_edge,
            ev_score,
            first_in: 0,
            top5_in: 0,
            rationale,
            tags,
        };
        scored.push((rec, terms));
    }

    scored.sort_by(|(a, _), (b, _)| {
        b.ev_score
            .total_cmp(&a.ev_score)
            .then_with(|| b.delta_win_prob.total_cmp(&a.delta_win_prob))
            .then_with(|| a.champion_id.cmp(&b.champion_id))
    });
    count_rank_stability(&mut scored, turn.action, turn.side, &base_factors);
    scored
        .into_iter()
        .take(5)
        .enumerate()
        .map(|(idx, (rec, _))| Recommendation {
            rank: idx + 1,
            ..rec
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn build_pick_rationale(
    champ_name: &str,
    acting_roster: Option<&TeamRoster>,
    opponent_roster: Option<&TeamRoster>,
    cid: &str,
    counter: f64,
    synergy: f64,
    mastery: f64,
    squeeze: f64,
    game_number: u8,
) -> String {
    let mut parts = Vec::new();
    if let Some(team) = acting_roster
        && let Some((player, stat)) = team.players.iter().find_map(|p| {
            p.champion_pool
                .iter()
                .find(|s| s.champion_id == cid)
                .map(|s| (p, s))
        })
        && mastery >= 1.2
    {
        parts.push(format!(
            "{} wins {:.0}% over {} games",
            player.handle,
            stat.win_rate * 100.0,
            stat.games
        ));
    }
    if counter >= 1.5 {
        parts.push(format!("Gains {counter:.1} pts from lane matchup"));
    }
    if squeeze >= 40.0 {
        let opp_code = opponent_roster.map(|r| r.code.as_str()).unwrap_or("OPP");
        parts.push(format!(
            "Shrinks {opp_code}'s pool for Games {}-5",
            game_number.min(4)
        ));
    }
    // Every synergy pick already carries the comp synergy tag.
    if synergy >= 1.2 && parts.is_empty() {
        parts.push("Improves composition synergy".to_string());
    }
    if parts.is_empty() {
        format!("{champ_name} ranks here on its base win rate.")
    } else {
        format!("{}.", parts.join(". "))
    }
}

fn build_ban_rationale(
    champ_name: &str,
    opponent_roster: Option<&TeamRoster>,
    cid: &str,
    denied_threat: f64,
    opp_can_pick: bool,
) -> String {
    if !opp_can_pick {
        return format!("Low priority: the opponent has already filled {champ_name}'s role.");
    }
    if let Some(opp) = opponent_roster
        && let Some((player, stat)) = opp.players.iter().find_map(|p| {
            p.champion_pool
                .iter()
                .find(|s| s.champion_id == cid)
                .map(|s| (p, s))
        })
    {
        return format!(
            "Takes {champ_name} from {} ({:.0}% win rate, {:.0}% comfort), worth {denied_threat:.1} pts to them.",
            player.handle,
            stat.win_rate * 100.0,
            stat.comfort * 100.0
        );
    }
    format!("Removes {champ_name}, worth {denied_threat:.1} pts to the opponent.")
}
