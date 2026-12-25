use std::collections::{HashMap, HashSet};

use thiserror::Error;

use crate::data::champions::ChampionCatalog;
use crate::domain::{
    ActionKind, AssignedPick, DraftState, PriorGameLockout, Role, SeriesData, Side, TeamRoster,
    TurnSpec,
};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DraftError {
    #[error("game number must be between 1 and 5 (got {0})")]
    InvalidGameNumber(u8),
    #[error("draft is already complete (20/20 actions applied)")]
    DraftComplete,
    #[error("unknown champion id: {0}")]
    UnknownChampion(String),
    #[error("champion '{champion}' is Fearless-locked from Game {locked_in_game}")]
    FearlessLocked {
        champion: String,
        locked_in_game: u8,
    },
    #[error("champion '{0}' was already picked or banned in this game")]
    AlreadyUsed(String),
    #[error("champion '{champion}' cannot fill any remaining open role ({open_roles})")]
    RoleConflict {
        champion: String,
        open_roles: String,
    },
    #[error("invalid draft turn state: {0}")]
    InvalidTurnOrder(String),
}

struct TurnDef {
    side: Side,
    action: ActionKind,
    phase: u8,
    label: &'static str,
}

/// Official pro LoL tournament 20-step pick/ban sequence:
/// Phase 1 Bans:  B1, R1, B2, R2, B3, R3
/// Phase 1 Picks: B1, R1, R2, B2, B3, R3
/// Phase 2 Bans:  R4, B4, R5, B5
/// Phase 2 Picks: R4, B4, B5, R5
const DRAFT_SEQUENCE: [TurnDef; 20] = [
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Ban,
        phase: 1,
        label: "B-BAN 1",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Ban,
        phase: 1,
        label: "R-BAN 1",
    },
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Ban,
        phase: 1,
        label: "B-BAN 2",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Ban,
        phase: 1,
        label: "R-BAN 2",
    },
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Ban,
        phase: 1,
        label: "B-BAN 3",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Ban,
        phase: 1,
        label: "R-BAN 3",
    },
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Pick,
        phase: 1,
        label: "B1 PICK",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Pick,
        phase: 1,
        label: "R1 PICK",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Pick,
        phase: 1,
        label: "R2 PICK",
    },
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Pick,
        phase: 1,
        label: "B2 PICK",
    },
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Pick,
        phase: 1,
        label: "B3 PICK",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Pick,
        phase: 1,
        label: "R3 PICK",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Ban,
        phase: 2,
        label: "R-BAN 4",
    },
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Ban,
        phase: 2,
        label: "B-BAN 4",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Ban,
        phase: 2,
        label: "R-BAN 5",
    },
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Ban,
        phase: 2,
        label: "B-BAN 5",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Pick,
        phase: 2,
        label: "R4 PICK",
    },
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Pick,
        phase: 2,
        label: "B4 PICK",
    },
    TurnDef {
        side: Side::Blue,
        action: ActionKind::Pick,
        phase: 2,
        label: "B5 PICK",
    },
    TurnDef {
        side: Side::Red,
        action: ActionKind::Pick,
        phase: 2,
        label: "R5 PICK",
    },
];

pub fn turn_spec(step: usize) -> Option<TurnSpec> {
    DRAFT_SEQUENCE.get(step).map(|t| TurnSpec {
        step,
        side: t.side,
        action: t.action,
        phase: t.phase,
        label: t.label.to_string(),
    })
}

pub fn expected_counts_at_step(step: usize) -> (usize, usize, usize, usize) {
    let mut bb = 0;
    let mut rb = 0;
    let mut bp = 0;
    let mut rp = 0;
    for def in DRAFT_SEQUENCE.iter().take(step) {
        match (def.side, def.action) {
            (Side::Blue, ActionKind::Ban) => bb += 1,
            (Side::Red, ActionKind::Ban) => rb += 1,
            (Side::Blue, ActionKind::Pick) => bp += 1,
            (Side::Red, ActionKind::Pick) => rp += 1,
        }
    }
    (bb, rb, bp, rp)
}

pub fn total_actions(state: &DraftState) -> usize {
    state.blue_bans.len() + state.red_bans.len() + state.blue_picks.len() + state.red_picks.len()
}

/// Returns `(champion_id -> locked_in_game_number)` for all prior-game picks.
pub fn global_lockout_map(state: &DraftState) -> HashMap<String, u8> {
    let mut locked = HashMap::new();
    for g in &state.prior_games {
        if g.game_number >= state.game_number {
            continue;
        }
        for champ in g.blue_picks.iter().chain(g.red_picks.iter()) {
            locked
                .entry(champ.to_ascii_lowercase())
                .or_insert(g.game_number);
        }
    }
    locked
}

pub fn globally_locked_sorted(state: &DraftState) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut ordered = Vec::new();
    for g in &state.prior_games {
        if g.game_number >= state.game_number {
            continue;
        }
        for champ in g.blue_picks.iter().chain(g.red_picks.iter()) {
            let id = champ.to_ascii_lowercase();
            if seen.insert(id.clone()) {
                ordered.push(id);
            }
        }
    }
    ordered
}

pub fn unavailable_current_game(state: &DraftState) -> HashSet<String> {
    state
        .blue_bans
        .iter()
        .chain(state.red_bans.iter())
        .chain(state.blue_picks.iter())
        .chain(state.red_picks.iter())
        .map(|s| s.to_ascii_lowercase())
        .collect()
}

/// Validates a draft state's game number, global Fearless lockouts, uniqueness, and role coverage.
/// When `strict_turn_order` is true (used by `apply_step`), also requires exact adherence to `DRAFT_SEQUENCE`.
pub fn validate_state(state: &DraftState, strict_turn_order: bool) -> Result<(), DraftError> {
    if !(1..=5).contains(&state.game_number) {
        return Err(DraftError::InvalidGameNumber(state.game_number));
    }
    let catalog = ChampionCatalog::global();
    let locked = global_lockout_map(state);
    let mut seen_current = HashSet::new();

    for champ in state
        .blue_bans
        .iter()
        .chain(state.red_bans.iter())
        .chain(state.blue_picks.iter())
        .chain(state.red_picks.iter())
    {
        let id = champ.to_ascii_lowercase();
        if catalog.get(&id).is_none() {
            return Err(DraftError::UnknownChampion(champ.clone()));
        }
        if let Some(&game) = locked.get(&id) {
            return Err(DraftError::FearlessLocked {
                champion: id,
                locked_in_game: game,
            });
        }
        if !seen_current.insert(id.clone()) {
            return Err(DraftError::AlreadyUsed(id));
        }
    }

    if state.blue_picks.len() > 5 || state.red_picks.len() > 5 {
        return Err(DraftError::InvalidTurnOrder(
            "a team cannot have more than 5 picks".into(),
        ));
    }
    if state.blue_bans.len() > 5 || state.red_bans.len() > 5 {
        return Err(DraftError::InvalidTurnOrder(
            "a team cannot have more than 5 bans".into(),
        ));
    }

    if assign_roles(&state.blue_picks, None).is_none() {
        return Err(DraftError::RoleConflict {
            champion: state.blue_picks.last().cloned().unwrap_or_default(),
            open_roles: "Blue roster has incompatible role overlap".into(),
        });
    }
    if assign_roles(&state.red_picks, None).is_none() {
        return Err(DraftError::RoleConflict {
            champion: state.red_picks.last().cloned().unwrap_or_default(),
            open_roles: "Red roster has incompatible role overlap".into(),
        });
    }

    if strict_turn_order {
        let step = total_actions(state);
        if step > DRAFT_SEQUENCE.len() {
            return Err(DraftError::DraftComplete);
        }
        let expected = expected_counts_at_step(step);
        let actual = (
            state.blue_bans.len(),
            state.red_bans.len(),
            state.blue_picks.len(),
            state.red_picks.len(),
        );
        if actual != expected {
            return Err(DraftError::InvalidTurnOrder(format!(
                "expected counts (BB,RB,BP,RP)={expected:?} at step {step}, got {actual:?}"
            )));
        }
    }

    Ok(())
}

/// Determines the next turn spec. Follows `DRAFT_SEQUENCE` when state matches standard progression;
/// for custom partial pick-only states (e.g. direct counterfactual evaluation), infers the next pick turn.
pub fn current_turn_for_state(state: &DraftState) -> Option<TurnSpec> {
    let step = total_actions(state);
    if step >= DRAFT_SEQUENCE.len() {
        return None;
    }
    let expected = expected_counts_at_step(step);
    let actual = (
        state.blue_bans.len(),
        state.red_bans.len(),
        state.blue_picks.len(),
        state.red_picks.len(),
    );
    if actual == expected {
        return turn_spec(step);
    }

    if state.blue_picks.len() >= 5 && state.red_picks.len() >= 5 {
        return None;
    }
    let side = if state.blue_picks.len() <= state.red_picks.len() {
        Side::Blue
    } else {
        Side::Red
    };
    let pick_num = match side {
        Side::Blue => state.blue_picks.len() + 1,
        Side::Red => state.red_picks.len() + 1,
    };
    Some(TurnSpec {
        step,
        side,
        action: ActionKind::Pick,
        phase: if pick_num <= 3 { 1 } else { 2 },
        label: format!(
            "{}{} PICK",
            if side == Side::Blue { "B" } else { "R" },
            pick_num
        ),
    })
}

/// Assigns up to 5 picked champions to distinct LoL roles (`Top`, `Jgl`, `Mid`, `Bot`, `Sup`),
/// maximizing primary-role fit and optional player comfort ratings.
pub fn assign_roles(picks: &[String], roster: Option<&TeamRoster>) -> Option<Vec<AssignedPick>> {
    let catalog = ChampionCatalog::global();
    if picks.len() > 5 {
        return None;
    }
    let mut champs = Vec::with_capacity(picks.len());
    for id in picks {
        champs.push(catalog.get(id)?);
    }

    struct AssignSearch<'a> {
        champs: &'a [&'a crate::domain::Champion],
        roster: Option<&'a TeamRoster>,
        used_mask: u8,
        current: Vec<Role>,
        best_score: f64,
        best_roles: Option<Vec<Role>>,
    }

    impl AssignSearch<'_> {
        fn run(&mut self, idx: usize, score: f64) {
            if idx == self.champs.len() {
                if score > self.best_score {
                    self.best_score = score;
                    self.best_roles = Some(self.current.clone());
                }
                return;
            }
            let champ = self.champs[idx];
            for (role_idx, &role) in Role::ALL.iter().enumerate() {
                let bit = 1u8 << role_idx;
                if (self.used_mask & bit) != 0 || !champ.can_play(role) {
                    continue;
                }
                let primary_bonus = if champ.primary_role() == role {
                    1.0
                } else {
                    0.35
                };
                let mastery_bonus = self
                    .roster
                    .and_then(|r| r.player_by_role(role))
                    .and_then(|p| p.champion_pool.iter().find(|s| s.champion_id == champ.id))
                    .map(|s| s.comfort * 0.6)
                    .unwrap_or(0.0);

                self.used_mask |= bit;
                self.current.push(role);
                self.run(idx + 1, score + primary_bonus + mastery_bonus);
                self.current.pop();
                self.used_mask &= !bit;
            }
        }
    }

    let mut search = AssignSearch {
        champs: &champs,
        roster,
        used_mask: 0,
        current: Vec::with_capacity(champs.len()),
        best_score: f64::NEG_INFINITY,
        best_roles: None,
    };
    search.run(0, 0.0);

    search.best_roles.map(|roles| {
        champs
            .iter()
            .zip(roles)
            .map(|(champ, role)| {
                let player = roster.and_then(|r| r.player_by_role(role));
                let comfort = player
                    .and_then(|p| p.champion_pool.iter().find(|s| s.champion_id == champ.id))
                    .map(|s| s.comfort);
                AssignedPick {
                    champion_id: champ.id.clone(),
                    champion_name: champ.name.clone(),
                    role,
                    player_handle: player.map(|p| p.handle.clone()),
                    comfort,
                }
            })
            .collect()
    })
}

pub fn open_roles_for_picks(picks: &[String], roster: Option<&TeamRoster>) -> Vec<Role> {
    let assigned = assign_roles(picks, roster).unwrap_or_default();
    let taken: HashSet<Role> = assigned.iter().map(|a| a.role).collect();
    Role::ALL
        .into_iter()
        .filter(|r| !taken.contains(r))
        .collect()
}

pub fn can_team_pick(picks: &[String], candidate_id: &str) -> bool {
    if picks.len() >= 5 {
        return false;
    }
    let mut trial = picks.to_vec();
    trial.push(candidate_id.to_ascii_lowercase());
    assign_roles(&trial, None).is_some()
}

/// Returns all legal champion IDs for the active turn in `state`.
pub fn legal_champions_for_turn(state: &DraftState, turn: &TurnSpec) -> Vec<String> {
    let catalog = ChampionCatalog::global();
    let locked = global_lockout_map(state);
    let used = unavailable_current_game(state);
    let side_picks = match turn.side {
        Side::Blue => &state.blue_picks,
        Side::Red => &state.red_picks,
    };

    catalog
        .all()
        .iter()
        .filter(|c| !locked.contains_key(&c.id) && !used.contains(&c.id))
        .filter(|c| match turn.action {
            ActionKind::Ban => true,
            ActionKind::Pick => can_team_pick(side_picks, &c.id),
        })
        .map(|c| c.id.clone())
        .collect()
}

/// Whether both teams can still fill all five roles once `champion_id` is picked or banned.
pub fn draft_stays_completable(state: &DraftState, turn: &TurnSpec, champion_id: &str) -> bool {
    let mut blue = state.blue_picks.clone();
    let mut red = state.red_picks.clone();
    match (turn.action, turn.side) {
        (ActionKind::Pick, Side::Blue) => blue.push(champion_id.to_string()),
        (ActionKind::Pick, Side::Red) => red.push(champion_id.to_string()),
        (ActionKind::Ban, _) => {}
    }

    let locked = global_lockout_map(state);
    let used = unavailable_current_game(state);
    let mut champs: Vec<(&[Role], Option<usize>)> = Vec::new();
    for champ in ChampionCatalog::global().all() {
        let side = if blue.contains(&champ.id) {
            Some(0)
        } else if red.contains(&champ.id) {
            Some(1)
        } else if locked.contains_key(&champ.id)
            || used.contains(&champ.id)
            || champ.id == champion_id
        {
            continue;
        } else {
            None
        };
        champs.push((&champ.roles, side));
    }

    // Bipartite matching: ten (side, role) slots against drafted and still-available champions.
    fn place(
        slot: (usize, Role),
        champs: &[(&[Role], Option<usize>)],
        owner: &mut [Option<(usize, Role)>],
        seen: &mut [bool],
    ) -> bool {
        for (i, (roles, side)) in champs.iter().enumerate() {
            if seen[i] || side.is_some_and(|s| s != slot.0) || !roles.contains(&slot.1) {
                continue;
            }
            seen[i] = true;
            if owner[i].is_none_or(|prev| place(prev, champs, owner, seen)) {
                owner[i] = Some(slot);
                return true;
            }
        }
        false
    }

    let mut owner = vec![None; champs.len()];
    [0, 1].into_iter().all(|side| {
        [Role::Top, Role::Jgl, Role::Mid, Role::Bot, Role::Sup]
            .into_iter()
            .all(|role| {
                place(
                    (side, role),
                    &champs,
                    &mut owner,
                    &mut vec![false; champs.len()],
                )
            })
    })
}

/// Validates and applies a single pick or ban step to `state`, returning the updated `DraftState`.
pub fn apply_step(state: &DraftState, champion_id: &str) -> Result<DraftState, DraftError> {
    validate_state(state, true)?;
    let step = total_actions(state);
    let turn = turn_spec(step).ok_or(DraftError::DraftComplete)?;

    let cid = champion_id.to_ascii_lowercase();
    let catalog = ChampionCatalog::global();
    if catalog.get(&cid).is_none() {
        return Err(DraftError::UnknownChampion(champion_id.to_string()));
    }

    let locked = global_lockout_map(state);
    if let Some(&locked_game) = locked.get(&cid) {
        return Err(DraftError::FearlessLocked {
            champion: cid,
            locked_in_game: locked_game,
        });
    }

    let used = unavailable_current_game(state);
    if used.contains(&cid) {
        return Err(DraftError::AlreadyUsed(cid));
    }

    let mut next = state.clone();
    match (turn.side, turn.action) {
        (Side::Blue, ActionKind::Ban) => next.blue_bans.push(cid),
        (Side::Red, ActionKind::Ban) => next.red_bans.push(cid),
        (Side::Blue, ActionKind::Pick) => {
            if !can_team_pick(&next.blue_picks, &cid) {
                let open = open_roles_for_picks(&next.blue_picks, None)
                    .iter()
                    .map(|r| r.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(DraftError::RoleConflict {
                    champion: cid,
                    open_roles: open,
                });
            }
            next.blue_picks.push(cid);
        }
        (Side::Red, ActionKind::Pick) => {
            if !can_team_pick(&next.red_picks, &cid) {
                let open = open_roles_for_picks(&next.red_picks, None)
                    .iter()
                    .map(|r| r.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(DraftError::RoleConflict {
                    champion: cid,
                    open_roles: open,
                });
            }
            next.red_picks.push(cid);
        }
    }

    Ok(next)
}

/// Constructs ready-to-play Bo5 presets from any series (`game1-fresh`, `game3-adaptation`, `game4-squeeze`, `game5-silver-scrapes`).
pub fn build_preset(series: &SeriesData, preset: &str) -> DraftState {
    let prior_up_to = |max_game: u8| -> Vec<PriorGameLockout> {
        series
            .games
            .iter()
            .filter(|g| g.game_number < max_game)
            .map(|g| PriorGameLockout {
                game_number: g.game_number,
                blue_picks: g.blue_picks.iter().map(|p| p.champion_id.clone()).collect(),
                red_picks: g.red_picks.iter().map(|p| p.champion_id.clone()).collect(),
            })
            .collect()
    };

    match preset {
        "game3-adaptation" => {
            let game3 = series.games.iter().find(|g| g.game_number == 3);
            let prior_games = prior_up_to(3);
            let mut state = DraftState {
                series_id: series.id.clone(),
                game_number: 3,
                blue_team: game3
                    .map(|g| g.blue_team.clone())
                    .unwrap_or_else(|| series.team_a.code.clone()),
                red_team: game3
                    .map(|g| g.red_team.clone())
                    .unwrap_or_else(|| series.team_b.code.clone()),
                prior_games,
                blue_bans: Vec::new(),
                red_bans: Vec::new(),
                blue_picks: Vec::new(),
                red_picks: Vec::new(),
            };
            // Pre-apply Phase 1 bans + B1 pick from Game 3 so the board opens on the R1 response.
            if let Some(g3) = game3 {
                let step_champs = [
                    g3.blue_bans.first(),
                    g3.red_bans.first(),
                    g3.blue_bans.get(1),
                    g3.red_bans.get(1),
                    g3.blue_bans.get(2),
                    g3.red_bans.get(2),
                    g3.blue_picks.first().map(|p| &p.champion_id),
                ];
                for champ in step_champs.into_iter().flatten() {
                    if let Ok(next) = apply_step(&state, champ) {
                        state = next;
                    }
                }
            }
            state
        }
        "game4-squeeze" => {
            let game4 = series.games.iter().find(|g| g.game_number == 4);
            let prior_games = prior_up_to(4);
            let mut state = DraftState {
                series_id: series.id.clone(),
                game_number: 4,
                blue_team: game4
                    .map(|g| g.blue_team.clone())
                    .unwrap_or_else(|| series.team_a.code.clone()),
                red_team: game4
                    .map(|g| g.red_team.clone())
                    .unwrap_or_else(|| series.team_b.code.clone()),
                prior_games,
                blue_bans: Vec::new(),
                red_bans: Vec::new(),
                blue_picks: Vec::new(),
                red_picks: Vec::new(),
            };
            // Pre-apply Phase 1 bans + B1, R1, R2 so the board opens on the B2 pick.
            if let Some(g4) = game4 {
                let step_champs = [
                    g4.blue_bans.first(),
                    g4.red_bans.first(),
                    g4.blue_bans.get(1),
                    g4.red_bans.get(1),
                    g4.blue_bans.get(2),
                    g4.red_bans.get(2),
                    g4.blue_picks.first().map(|p| &p.champion_id),
                    g4.red_picks.get(1).map(|p| &p.champion_id),
                    g4.red_picks.get(2).map(|p| &p.champion_id),
                ];
                for champ in step_champs.into_iter().flatten() {
                    if let Ok(next) = apply_step(&state, champ) {
                        state = next;
                    }
                }
            }
            state
        }
        "game5-silver-scrapes" => {
            let game5 = series.games.iter().find(|g| g.game_number == 5);
            let max_g = if series.games.len() >= 5 {
                5
            } else {
                (series.games.len() as u8).clamp(1, 5)
            };
            DraftState {
                series_id: series.id.clone(),
                game_number: max_g,
                blue_team: game5
                    .map(|g| g.blue_team.clone())
                    .unwrap_or_else(|| series.team_b.code.clone()),
                red_team: game5
                    .map(|g| g.red_team.clone())
                    .unwrap_or_else(|| series.team_a.code.clone()),
                prior_games: prior_up_to(max_g),
                blue_bans: Vec::new(),
                red_bans: Vec::new(),
                blue_picks: Vec::new(),
                red_picks: Vec::new(),
            }
        }
        _ => DraftState {
            series_id: series.id.clone(),
            game_number: 1,
            blue_team: series.team_a.code.clone(),
            red_team: series.team_b.code.clone(),
            prior_games: Vec::new(),
            blue_bans: Vec::new(),
            red_bans: Vec::new(),
            blue_picks: Vec::new(),
            red_picks: Vec::new(),
        },
    }
}
