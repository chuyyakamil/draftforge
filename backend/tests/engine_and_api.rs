use std::collections::HashSet;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use draftforge_server::api::{AppState, build_router};
use draftforge_server::data::champions::ChampionCatalog;
use draftforge_server::domain::{ActionKind, DraftState, PriorGameLockout, Role, Side};
use draftforge_server::engine::bayesian::{compute_pool_squeeze_score, evaluate_draft};
use draftforge_server::engine::fearless::{
    DraftError, apply_step, assign_roles, build_preset, turn_spec,
};
use draftforge_server::engine::telemetry::build_series_dossier;
use draftforge_server::grid::fixture::FixtureGridClient;
use draftforge_server::grid::graphql::{
    LOL_TITLE_ID, build_series_list_request, build_series_state_request,
    parse_series_list_response, parse_series_state_response,
};
use draftforge_server::grid::live::LiveGridClient;
use draftforge_server::grid::{GridClient, GridError};

fn c9_series() -> draftforge_server::domain::SeriesData {
    let client = FixtureGridClient::new();
    client
        .series_list()
        .iter()
        .find(|s| s.id == "c9-fly-lcs-2026-finals")
        .expect("c9 fixture missing")
        .clone()
}

fn test_router() -> axum::Router {
    let grid: Arc<dyn GridClient> = Arc::new(FixtureGridClient::new());
    build_router(AppState { grid }, None)
}

#[test]
fn fixture_series_strictly_obey_hard_fearless_across_all_games() {
    let client = FixtureGridClient::new();
    let catalog = ChampionCatalog::global();

    for series in client.series_list() {
        let mut seen_picks: HashSet<String> = HashSet::new();
        for game in &series.games {
            for b in game.blue_bans.iter().chain(game.red_bans.iter()) {
                assert!(
                    catalog.get(b).is_some(),
                    "unknown ban '{b}' in {} game {}",
                    series.id,
                    game.game_number
                );
            }
            for p in game.blue_picks.iter().chain(game.red_picks.iter()) {
                assert!(
                    catalog.get(&p.champion_id).is_some(),
                    "unknown pick '{}' in {} game {}",
                    p.champion_id,
                    series.id,
                    game.game_number
                );
                assert!(
                    seen_picks.insert(p.champion_id.clone()),
                    "Hard Fearless violation in {} game {}: '{}' already picked in earlier game",
                    series.id,
                    game.game_number,
                    p.champion_id
                );
            }
        }
        assert_eq!(
            seen_picks.len(),
            series.games.len() * 10,
            "expected 10 unique picks per game in {}",
            series.id
        );
    }
}

#[test]
fn catalog_matchups_are_strictly_antisymmetric() {
    let cat = ChampionCatalog::global();
    let pairs = [
        ("rumble", "ksante"),
        ("poppy", "vi"),
        ("taliyah", "sylas"),
        ("varus", "kalista"),
        ("renata", "rell"),
        ("gnar", "ornn"), // fallback archetype path
    ];
    for (a, b) in pairs {
        let ab = cat.matchup_edge(a, b);
        let ba = cat.matchup_edge(b, a);
        assert!(
            (ab + ba).abs() < 1e-9,
            "matchup edge not anti-symmetric for {a} vs {b}: {ab} vs {ba}"
        );
    }
    assert!(cat.matchup_edge("rumble", "ksante") > 0.10);
    assert!(cat.matchup_edge("poppy", "vi") > 0.10);
}

#[test]
fn fearless_state_machine_enforces_20_step_pro_turn_order() {
    let expected_order = [
        (Side::Blue, ActionKind::Ban),
        (Side::Red, ActionKind::Ban),
        (Side::Blue, ActionKind::Ban),
        (Side::Red, ActionKind::Ban),
        (Side::Blue, ActionKind::Ban),
        (Side::Red, ActionKind::Ban),
        (Side::Blue, ActionKind::Pick),
        (Side::Red, ActionKind::Pick),
        (Side::Red, ActionKind::Pick),
        (Side::Blue, ActionKind::Pick),
        (Side::Blue, ActionKind::Pick),
        (Side::Red, ActionKind::Pick),
        (Side::Red, ActionKind::Ban),
        (Side::Blue, ActionKind::Ban),
        (Side::Red, ActionKind::Ban),
        (Side::Blue, ActionKind::Ban),
        (Side::Red, ActionKind::Pick),
        (Side::Blue, ActionKind::Pick),
        (Side::Blue, ActionKind::Pick),
        (Side::Red, ActionKind::Pick),
    ];

    for (step, &(side, action)) in expected_order.iter().enumerate() {
        let t = turn_spec(step).expect("turn should exist");
        assert_eq!(t.side, side, "wrong side at step {step}");
        assert_eq!(t.action, action, "wrong action at step {step}");
    }
    assert!(turn_spec(20).is_none());

    let series = c9_series();
    let mut state = build_preset(&series, "game1-fresh");
    let script = [
        // 6 Phase 1 bans
        "yone", "azir", "sejuani", "nocturne", "ashe", "xayah",
        // 6 Phase 1 picks: B1, R1, R2, B2, B3, R3
        "ksante", "rumble", "vi", "skarner", "aurora", "orianna",
        // 4 Phase 2 bans: R4, B4, R5, B5
        "braum", "poppy", "gnar", "bard", // 4 Phase 2 picks: R4, B4, B5, R5
        "varus", "kalista", "renata", "rell",
    ];
    for champ in script {
        state = apply_step(&state, champ).expect("valid tournament step failed");
    }
    assert_eq!(state.blue_bans.len(), 5);
    assert_eq!(state.red_bans.len(), 5);
    assert_eq!(state.blue_picks.len(), 5);
    assert_eq!(state.red_picks.len(), 5);
    assert_eq!(apply_step(&state, "jinx"), Err(DraftError::DraftComplete));
}

#[test]
fn fearless_lockout_blocks_prior_game_champions_across_games_2_to_5() {
    let series = c9_series();
    let g4 = build_preset(&series, "game4-squeeze");
    let eval = evaluate_draft(&g4, Some(&series)).expect("evaluate game4 preset");
    assert_eq!(eval.globally_locked.len(), 30);

    // Game 1 pick `ksante`, Game 2 pick `sejuani`, Game 3 pick `maokai` must all be blocked.
    for (champ, expected_game) in [("ksante", 1), ("sejuani", 2), ("maokai", 3)] {
        let err = apply_step(&g4, champ).expect_err("Fearless-locked champ should be rejected");
        assert_eq!(
            err,
            DraftError::FearlessLocked {
                champion: champ.to_string(),
                locked_in_game: expected_game
            }
        );
    }

    // Game 5 locks out all 40 champions from Games 1-4.
    let g5 = build_preset(&series, "game5-silver-scrapes");
    let eval5 = evaluate_draft(&g5, Some(&series)).expect("evaluate game5 preset");
    assert_eq!(eval5.globally_locked.len(), 40);
    assert_eq!(
        apply_step(&g5, "sylas"),
        Err(DraftError::FearlessLocked {
            champion: "sylas".to_string(),
            locked_in_game: 4
        })
    );
}

#[test]
fn following_recommendations_completes_every_preset() {
    for series in FixtureGridClient::new().series_list() {
        for preset in [
            "game1-fresh",
            "game3-adaptation",
            "game4-squeeze",
            "game5-silver-scrapes",
        ] {
            let mut state = build_preset(series, preset);
            let mut eval = evaluate_draft(&state, Some(series)).expect("evaluate preset");
            while !eval.is_complete {
                let top = eval.recommendations.first().unwrap_or_else(|| {
                    panic!("{} {preset} stuck at step {}", series.id, eval.step)
                });
                state = apply_step(&state, &top.champion_id).expect("apply top recommendation");
                eval = evaluate_draft(&state, Some(series)).expect("evaluate step");
            }
        }
    }
}

#[test]
fn duplicate_pick_or_ban_in_same_game_is_rejected() {
    let series = c9_series();
    let s0 = build_preset(&series, "game1-fresh");
    let s1 = apply_step(&s0, "aurora").expect("B-BAN 1 aurora");
    assert_eq!(
        apply_step(&s1, "aurora"),
        Err(DraftError::AlreadyUsed("aurora".to_string()))
    );
}

#[test]
fn role_coverage_rejects_impossible_role_stacking_and_allows_flex() {
    // Flex assignment: Aurora (Mid/Top) + Azir (Mid) => Aurora flexes Top, Azir takes Mid.
    let flex_picks = vec!["aurora".to_string(), "azir".to_string()];
    let assigned = assign_roles(&flex_picks, None).expect("flex pair must be assignable");
    let roles: HashSet<Role> = assigned.iter().map(|a| a.role).collect();
    assert!(roles.contains(&Role::Top));
    assert!(roles.contains(&Role::Mid));

    // Stacking two Bot-only ADCs (`kalista` + `jinx`) must fail role coverage.
    let series = c9_series();
    let mut state = build_preset(&series, "game1-fresh");
    for c in ["yone", "azir", "sejuani", "nocturne", "ashe", "xayah"] {
        state = apply_step(&state, c).unwrap();
    }
    state = apply_step(&state, "kalista").unwrap(); // B1
    state = apply_step(&state, "ksante").unwrap(); // R1
    state = apply_step(&state, "vi").unwrap(); // R2
    let err = apply_step(&state, "jinx").expect_err("double Bot-only pick should fail");
    assert!(matches!(err, DraftError::RoleConflict { .. }));
}

#[test]
fn bayesian_win_prob_is_bounded_and_symmetric() {
    let empty = DraftState {
        series_id: "none".into(),
        game_number: 1,
        blue_team: "BLU".into(),
        red_team: "RED".into(),
        prior_games: vec![],
        blue_bans: vec![],
        red_bans: vec![],
        blue_picks: vec![],
        red_picks: vec![],
    };
    let eval_empty = evaluate_draft(&empty, None).unwrap();
    assert!((eval_empty.blue_win_prob - 50.0).abs() < 1e-6);
    assert!((eval_empty.red_win_prob - 50.0).abs() < 1e-6);

    let asym = DraftState {
        series_id: "none".into(),
        game_number: 1,
        blue_team: "BLU".into(),
        red_team: "RED".into(),
        prior_games: vec![],
        blue_bans: vec![],
        red_bans: vec![],
        blue_picks: vec![
            "rumble".into(),
            "poppy".into(),
            "aurora".into(),
            "varus".into(),
            "renata".into(),
        ],
        red_picks: vec![
            "ksante".into(),
            "vi".into(),
            "orianna".into(),
            "kalista".into(),
            "rell".into(),
        ],
    };
    let swapped = DraftState {
        blue_picks: asym.red_picks.clone(),
        red_picks: asym.blue_picks.clone(),
        ..asym.clone()
    };

    let e1 = evaluate_draft(&asym, None).unwrap();
    let e2 = evaluate_draft(&swapped, None).unwrap();
    assert!((5.0..=95.0).contains(&e1.blue_win_prob));
    assert!(
        (e1.blue_win_prob + e2.blue_win_prob - 100.0).abs() < 0.05,
        "swapping sides must mirror win prob: {} vs {}",
        e1.blue_win_prob,
        e2.blue_win_prob
    );
}

#[test]
fn bayesian_win_prob_monotonicity_under_counter_and_comfort() {
    let series = c9_series();

    // Red picks Vi jungle; Blue countering with Poppy (hard Vi counter) must beat picking Lee Sin
    let base_red = vec!["vi".to_string()];
    let with_counter = DraftState {
        series_id: "none".into(),
        game_number: 1,
        blue_team: "BLU".into(),
        red_team: "RED".into(),
        prior_games: vec![],
        blue_bans: vec![],
        red_bans: vec![],
        blue_picks: vec!["poppy".into()],
        red_picks: base_red.clone(),
    };
    let with_weaker = DraftState {
        blue_picks: vec!["leesin".into()],
        ..with_counter.clone()
    };
    let e_counter = evaluate_draft(&with_counter, None).unwrap();
    let e_weaker = evaluate_draft(&with_weaker, None).unwrap();
    assert!(
        e_counter.blue_win_prob > e_weaker.blue_win_prob,
        "Poppy counter ({}) should beat Lee Sin ({}) into Vi",
        e_counter.blue_win_prob,
        e_weaker.blue_win_prob
    );

    // Player mastery monotonicity: C9 Blaber on signature Skarner (94% comfort) vs off-pool Sion/Brand-like Zyra
    let comfort_state = DraftState {
        series_id: series.id.clone(),
        game_number: 1,
        blue_team: "C9".into(),
        red_team: "FLY".into(),
        prior_games: vec![],
        blue_bans: vec![],
        red_bans: vec![],
        blue_picks: vec!["skarner".into()],
        red_picks: vec!["sejuani".into()],
    };
    let off_comfort_state = DraftState {
        blue_picks: vec!["zyra".into()],
        ..comfort_state.clone()
    };
    let e_comf = evaluate_draft(&comfort_state, Some(&series)).unwrap();
    let e_off = evaluate_draft(&off_comfort_state, Some(&series)).unwrap();
    assert!(
        e_comf.breakdown.mastery_delta > e_off.breakdown.mastery_delta,
        "Blaber Skarner mastery ({}) must exceed off-pool Zyra ({})",
        e_comf.breakdown.mastery_delta,
        e_off.breakdown.mastery_delta
    );
}

#[test]
fn ap_ad_damage_balance_penalizes_mono_damage_comp() {
    let mono_ad = DraftState {
        series_id: "none".into(),
        game_number: 1,
        blue_team: "BLU".into(),
        red_team: "RED".into(),
        prior_games: vec![],
        blue_bans: vec![],
        red_bans: vec![],
        blue_picks: vec![
            "renekton".into(),
            "xinzhao".into(),
            "tristana".into(),
            "lucian".into(),
        ],
        red_picks: vec![
            "renekton".into(),
            "sejuani".into(),
            "orianna".into(),
            "ashe".into(),
        ],
    };
    // Remove shared pick `renekton` so state is legal.
    let mut state = mono_ad;
    state.red_picks[0] = "gnar".into();
    let eval = evaluate_draft(&state, None).unwrap();
    assert!(
        eval.breakdown.synergy_delta < 0.0,
        "mono-AD Blue comp should have negative synergy delta vs mixed Red comp, got {}",
        eval.breakdown.synergy_delta
    );
    assert!(eval.blue_radar.ad_ratio >= 0.95);
    assert!(eval.red_radar.ap_ratio >= 0.40);
}

#[test]
fn pool_squeeze_score_rises_sharply_in_game_4_when_enemy_pool_pinched() {
    let series = c9_series();
    let g1 = build_preset(&series, "game1-fresh");
    let g4 = build_preset(&series, "game4-squeeze");

    // Massu's Varus, Ashe, Jhin are ALL locked in Games 1-3; Ziggs is one of his last Bot comfort picks in Game 4.
    let fly = series.roster_for_code("FLY");
    let sq_g1 = compute_pool_squeeze_score(&g1, ActionKind::Pick, "ziggs", fly, &[Role::Bot]);
    let sq_g4 = compute_pool_squeeze_score(&g4, ActionKind::Pick, "ziggs", fly, &[Role::Bot]);
    assert!(
        sq_g4 > sq_g1,
        "Game 4 Fearless squeeze ({sq_g4}) must exceed Game 1 ({sq_g1}) when Massu's top 3 picks are locked"
    );

    let eval_g4 = evaluate_draft(&g4, Some(&series)).unwrap();
    assert!(
        !eval_g4.pool_squeeze_alerts.is_empty(),
        "Game 4 squeeze state should surface pool squeeze alerts"
    );
}

#[test]
fn recommender_returns_top_5_legal_non_locked_champions_sorted_by_ev() {
    let series = c9_series();
    let g4 = build_preset(&series, "game4-squeeze");
    let eval = evaluate_draft(&g4, Some(&series)).unwrap();

    assert_eq!(eval.recommendations.len(), 5);
    let locked_set: HashSet<&String> = eval.globally_locked.iter().collect();
    let used_set: HashSet<&String> = eval.unavailable_current.iter().collect();

    for (idx, rec) in eval.recommendations.iter().enumerate() {
        assert_eq!(rec.rank, idx + 1);
        assert!(!locked_set.contains(&rec.champion_id));
        assert!(!used_set.contains(&rec.champion_id));
        if idx > 0 {
            assert!(
                eval.recommendations[idx - 1].ev_score >= rec.ev_score,
                "recommendations must be sorted descending by ev_score"
            );
        }
    }
}

#[test]
fn auto_play_full_game_4_fearless_draft_completes_validly() {
    let series = c9_series();
    let mut state = build_preset(&series, "game4-squeeze");

    let mut safety = 0;
    loop {
        let eval = evaluate_draft(&state, Some(&series)).unwrap();
        if eval.is_complete {
            assert_eq!(eval.step, 20);
            assert_eq!(eval.blue_assigned.len(), 5);
            assert_eq!(eval.red_assigned.len(), 5);
            assert!(eval.blue_open_roles.is_empty());
            assert!(eval.red_open_roles.is_empty());
            break;
        }
        let top = eval
            .recommendations
            .first()
            .expect("must have top recommendation");
        state = apply_step(&state, &top.champion_id).expect("recommended move must be legal");
        safety += 1;
        assert!(safety <= 20, "draft failed to terminate");
    }
}

#[test]
fn macro_telemetry_computes_accurate_kpis_and_coach_brief() {
    let series = c9_series();
    let dossier = build_series_dossier(&series, draftforge_server::domain::DataMode::FixtureDemo);

    assert_eq!(dossier.summary.score_a, 3);
    assert_eq!(dossier.summary.score_b, 2);
    assert_eq!(dossier.team_a.kpis.games_analyzed, 5);
    assert_eq!(dossier.team_b.kpis.games_analyzed, 5);
    assert!(dossier.team_a.kpis.first_grubs_rate > 0.0);
    assert!(dossier.team_a.coach_brief.len() >= 4);
    assert_eq!(dossier.team_b.fearless_vulnerabilities.len(), 5);
    assert!(
        dossier
            .team_b
            .fearless_vulnerabilities
            .iter()
            .any(|v| v.risk_level == "CRITICAL" || v.risk_level == "ELEVATED"),
        "FlyQuest should show elevated/critical Fearless vulnerability entering Game 4"
    );
}

#[test]
fn graphql_request_builders_produce_valid_grid_queries() {
    let list_req = build_series_list_request(15);
    assert!(list_req.query.contains("allSeries"));
    assert!(list_req.query.contains("ESPORTS"));
    assert_eq!(list_req.variables["titleId"], LOL_TITLE_ID.to_string());
    assert_eq!(list_req.variables["limit"], 15);

    let state_req = build_series_state_request("2648192");
    assert!(state_req.query.contains("seriesState"));
    assert!(state_req.query.contains("draftActions"));
    assert_eq!(state_req.variables["seriesId"], "2648192");
}

#[test]
fn graphql_parsers_map_grid_central_data_and_series_state_json() {
    let list_json = r#"{
      "data": {
        "allSeries": {
          "edges": [
            {
              "node": {
                "id": "grid-9901",
                "startTimeScheduled": "2026-12-20T18:00:00Z",
                "tournament": { "name": "LTA North Finals" },
                "format": { "name": "Bo5" },
                "teams": [
                  { "baseInfo": { "id": "t1", "name": "Cloud9", "nameShortened": "C9" } },
                  { "baseInfo": { "id": "t2", "name": "FlyQuest", "nameShortened": "FLY" } }
                ]
              }
            }
          ]
        }
      }
    }"#;
    let list = parse_series_list_response(list_json).expect("parse series list");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "grid-9901");
    assert_eq!(list[0].team_a_code, "C9");
    assert_eq!(list[0].team_b_code, "FLY");

    let state_json = r#"{
      "data": {
        "seriesState": {
          "id": "grid-9901",
          "started": true,
          "finished": true,
          "teams": [
            { "id": "t1", "name": "Cloud9", "score": 1 },
            { "id": "t2", "name": "FlyQuest", "score": 0 }
          ],
          "games": [
            {
              "sequenceNumber": 1,
              "finished": true,
              "clock": { "currentSeconds": 1840 },
              "teams": [
                {
                  "id": "t1",
                  "name": "Cloud9",
                  "side": "blue",
                  "won": true,
                  "kills": 16,
                  "netWorth": 61200,
                  "players": [
                    { "id": "p1", "name": "Thanatos", "kills": 4, "deaths": 1, "assists": 6, "character": { "name": "K'Sante" } },
                    { "id": "p2", "name": "Blaber", "kills": 3, "deaths": 2, "assists": 10, "character": { "name": "Skarner" } }
                  ]
                },
                {
                  "id": "t2",
                  "name": "FlyQuest",
                  "side": "red",
                  "won": false,
                  "kills": 8,
                  "netWorth": 52400,
                  "players": [
                    { "id": "p6", "name": "Bwipo", "kills": 2, "deaths": 4, "assists": 3, "character": { "name": "Rumble" } },
                    { "id": "p7", "name": "Inspired", "kills": 2, "deaths": 3, "assists": 5, "character": { "name": "Vi" } }
                  ]
                }
              ],
              "draftActions": [
                { "type": "ban", "drafter": { "id": "t1" }, "draftable": { "name": "Yone" } },
                { "type": "ban", "drafter": { "id": "t2" }, "draftable": { "name": "Aurora" } }
              ]
            }
          ]
        }
      }
    }"#;
    let parsed = parse_series_state_response(state_json).expect("parse series state");
    assert_eq!(parsed.games.len(), 1);
    assert_eq!(parsed.games[0].blue_bans, vec!["yone"]);
    assert_eq!(parsed.games[0].red_bans, vec!["aurora"]);
    assert_eq!(parsed.games[0].blue_picks[0].champion_id, "ksante");

    // Verify GraphQL errors propagate cleanly
    let err_json = r#"{"errors": [{"message": "Invalid x-api-key"}]}"#;
    assert!(parse_series_list_response(err_json).is_err());
}

#[tokio::test]
async fn api_health_endpoint_reports_fixture_mode_and_counts() {
    let app = test_router();
    let res = app
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
    assert_eq!(json["mode"], "fixture_demo");
    assert_eq!(json["series_count"], 5);
    assert_eq!(json["champion_count"], 60);
}

#[tokio::test]
async fn api_series_and_dossier_endpoints_return_full_scouting_report() {
    let app = test_router();
    let res = app
        .clone()
        .oneshot(Request::get("/api/series").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let list: Value = serde_json::from_slice(&body).unwrap();
    let series = list["series"].as_array().unwrap();
    assert_eq!(series.len(), 5);

    let ids: Vec<&str> = series.iter().map(|s| s["id"].as_str().unwrap()).collect();
    for expected_id in [
        "c9-fly-lcs-2026-finals",
        "t1-geng-lck-2026-playoffs",
        "g2-fnc-lec-2026-finals",
        "blg-tes-lpl-2026-finals",
        "c9-hle-firststand-2026",
    ] {
        assert!(
            ids.contains(&expected_id),
            "expected fixture series '{expected_id}', got {ids:?}"
        );
    }

    // Verify dossiers and Game 4 Fearless presets work for newly added LPL + International series
    for id in ["blg-tes-lpl-2026-finals", "c9-hle-firststand-2026"] {
        let d_res = app
            .clone()
            .oneshot(
                Request::get(format!("/api/series/{id}/dossier"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(d_res.status(), StatusCode::OK);
        let d_bytes = d_res.into_body().collect().await.unwrap().to_bytes();
        let d_json: Value = serde_json::from_slice(&d_bytes).unwrap();
        assert_eq!(d_json["games"].as_array().unwrap().len(), 5);

        let p_res = app
            .clone()
            .oneshot(
                Request::get(format!("/api/draft/preset/{id}/game4-squeeze"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(p_res.status(), StatusCode::OK);
        let p_bytes = p_res.into_body().collect().await.unwrap().to_bytes();
        let p_json: Value = serde_json::from_slice(&p_bytes).unwrap();
        assert_eq!(
            p_json["evaluation"]["globally_locked"]
                .as_array()
                .unwrap()
                .len(),
            30
        );
    }

    let dossier_res = app
        .clone()
        .oneshot(
            Request::get("/api/series/c9-fly-lcs-2026-finals/dossier")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(dossier_res.status(), StatusCode::OK);
    let dossier_bytes = dossier_res.into_body().collect().await.unwrap().to_bytes();
    let dossier: Value = serde_json::from_slice(&dossier_bytes).unwrap();
    assert_eq!(dossier["summary"]["team_a_code"], "C9");
    assert_eq!(dossier["games"].as_array().unwrap().len(), 5);

    let missing_res = app
        .oneshot(
            Request::get("/api/series/does-not-exist/dossier")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn api_draft_preset_and_evaluate_endpoints() {
    let app = test_router();
    let preset_res = app
        .clone()
        .oneshot(
            Request::get("/api/draft/preset/c9-fly-lcs-2026-finals/game4-squeeze")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(preset_res.status(), StatusCode::OK);
    let preset_bytes = preset_res.into_body().collect().await.unwrap().to_bytes();
    let preset: Value = serde_json::from_slice(&preset_bytes).unwrap();
    assert_eq!(preset["state"]["game_number"], 4);
    assert_eq!(
        preset["evaluation"]["globally_locked"]
            .as_array()
            .unwrap()
            .len(),
        30
    );

    let eval_res = app
        .oneshot(
            Request::post("/api/draft/evaluate")
                .header("content-type", "application/json")
                .body(Body::from(preset["state"].to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(eval_res.status(), StatusCode::OK);
    let eval_bytes = eval_res.into_body().collect().await.unwrap().to_bytes();
    let eval: Value = serde_json::from_slice(&eval_bytes).unwrap();
    assert_eq!(eval["recommendations"].as_array().unwrap().len(), 5);
}

#[tokio::test]
async fn api_simulate_step_enforces_fearless_lockout_with_http_400() {
    let app = test_router();
    let series = c9_series();
    let g4 = build_preset(&series, "game4-squeeze");

    // Attempt to pick Game 1 Fearless-locked `ksante` in Game 4 -> must return HTTP 400 FEARLESS_LOCKED
    let bad_req = json!({
        "state": g4,
        "champion_id": "ksante"
    });
    let bad_res = app
        .clone()
        .oneshot(
            Request::post("/api/draft/simulate-step")
                .header("content-type", "application/json")
                .body(Body::from(bad_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_res.status(), StatusCode::BAD_REQUEST);
    let bad_bytes = bad_res.into_body().collect().await.unwrap().to_bytes();
    let bad_json: Value = serde_json::from_slice(&bad_bytes).unwrap();
    assert_eq!(bad_json["code"], "FEARLESS_LOCKED");

    // Valid auto_pick advances step from 9 -> 10
    let ok_req = json!({
        "state": g4,
        "auto_pick": true
    });
    let ok_res = app
        .oneshot(
            Request::post("/api/draft/simulate-step")
                .header("content-type", "application/json")
                .body(Body::from(ok_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok_res.status(), StatusCode::OK);
    let ok_bytes = ok_res.into_body().collect().await.unwrap().to_bytes();
    let ok_json: Value = serde_json::from_slice(&ok_bytes).unwrap();
    assert_eq!(ok_json["evaluation"]["step"], 10);
    assert!(ok_json["applied_champion"].as_str().is_some());
}

#[tokio::test]
async fn api_champions_endpoint_exposes_complete_catalog() {
    let app = test_router();
    let res = app
        .oneshot(Request::get("/api/champions").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["count"], 60);
    assert_eq!(json["champions"].as_array().unwrap().len(), 60);
}

#[test]
fn prior_game_lockout_ignores_future_game_entries() {
    let state = DraftState {
        series_id: "custom".into(),
        game_number: 2,
        blue_team: "C9".into(),
        red_team: "FLY".into(),
        prior_games: vec![
            PriorGameLockout {
                game_number: 1,
                blue_picks: vec!["ksante".into()],
                red_picks: vec!["rumble".into()],
            },
            PriorGameLockout {
                game_number: 3,
                blue_picks: vec!["gnar".into()],
                red_picks: vec!["jax".into()],
            },
        ],
        blue_bans: vec![],
        red_bans: vec![],
        blue_picks: vec![],
        red_picks: vec![],
    };
    let eval = evaluate_draft(&state, None).unwrap();
    assert_eq!(eval.globally_locked.len(), 2);
    assert!(eval.legal_champions.contains(&"gnar".to_string()));
    assert!(!eval.legal_champions.contains(&"ksante".to_string()));
}

#[tokio::test]
async fn kpi_counts_match_their_percentages() {
    let client = FixtureGridClient::new();
    for summary in client.list_series().await.unwrap() {
        let series = client.get_series(&summary.id).await.unwrap();
        let dossier =
            build_series_dossier(&series, draftforge_server::domain::DataMode::FixtureDemo);
        for k in [&dossier.team_a.kpis, &dossier.team_b.kpis] {
            for (pct, count, total) in [
                (
                    k.gold_lead_15_win_rate,
                    k.gold_lead_15_wins,
                    k.gold_lead_15_games,
                ),
                (k.first_grubs_rate, k.first_grubs_takes, k.games_analyzed),
                (
                    k.first_grubs_win_conversion,
                    k.first_grubs_wins,
                    k.first_grubs_takes,
                ),
                (k.first_dragon_rate, k.first_dragon_takes, k.games_analyzed),
                (
                    k.first_dragon_win_conversion,
                    k.first_dragon_wins,
                    k.first_dragon_takes,
                ),
                (k.baron_control_rate, k.barons_taken, k.barons_total),
                (k.blue_side_win_rate, k.blue_side_wins, k.blue_side_games),
                (k.red_side_win_rate, k.red_side_wins, k.red_side_games),
            ] {
                let expected = if total == 0 {
                    0.0
                } else {
                    count as f64 / total as f64 * 100.0
                };
                assert!((pct - expected).abs() < 0.06, "{pct} vs {count}/{total}");
            }
            assert_eq!(k.blue_side_games + k.red_side_games, k.games_analyzed);
        }
    }
}

#[tokio::test]
async fn fixture_series_are_labeled_synthetic() {
    let client = FixtureGridClient::new();
    for summary in client.list_series().await.unwrap() {
        assert!(
            summary.tournament.starts_with("Synthetic demo series"),
            "{} has tournament label {}",
            summary.id,
            summary.tournament
        );
    }
}

const GRID_STATE: &str = r#"{"data":{"seriesState":{"id":"g1","teams":[
  {"id":"t1","name":"Cloud9"},{"id":"t2","name":"FlyQuest"}],
 "games":[
  {"sequenceNumber":1,"clock":{"currentSeconds":1840},"teams":[
   {"id":"t1","side":"blue","won":true,"players":[
    {"id":"s","name":"Vulcan","kills":0,"deaths":2,"assists":12,"character":{"name":"Rell"}},
    {"id":"m","name":"Loki","kills":6,"deaths":1,"assists":4,"character":{"name":"Orianna"}},
    {"id":"t","name":"Thanatos","kills":2,"deaths":2,"assists":6,"character":{"name":"K'Sante"}},
    {"id":"b","name":"Zven","kills":8,"deaths":0,"assists":4,"character":{"name":"Jinx"}},
    {"id":"j","name":"Blaber","kills":4,"deaths":1,"assists":9,"character":{"name":"Vi"}}]},
   {"id":"t2","side":"red","won":false,"players":[
    {"id":"x","name":"Bwipo","kills":1,"deaths":4,"assists":2,"character":null}]}]},
  {"sequenceNumber":2,"teams":[
   {"id":"t1","side":"blue","won":false,"players":[]},
   {"id":"t2","side":"red","won":false,"players":[]}]}]}}}"#;

#[test]
fn grid_series_reports_only_what_grid_sent() {
    let series = parse_series_state_response(GRID_STATE).unwrap();

    assert_eq!(series.games.len(), 1, "game 2 has no winner yet");
    let game = &series.games[0];
    assert!(game.timeline.is_empty() && game.events.is_empty());
    assert!(game.first_grubs_side.is_none() && game.blue_vision_per_min.is_none());
    assert!(game.red_picks.is_empty(), "no character means no pick");

    let role_of = |id: &str| {
        let pick = game.blue_picks.iter().find(|p| p.champion_id == id);
        pick.map(|p| p.role)
    };
    assert_eq!(role_of("rell"), Some(Role::Sup));
    assert_eq!(role_of("orianna"), Some(Role::Mid));
    assert_eq!(role_of("jinx"), Some(Role::Bot));

    let loki = series.team_a.player_by_role(Role::Mid).unwrap();
    assert_eq!(loki.handle, "Loki");
    assert_eq!(loki.kda_avg, 10.0);
    assert!((loki.kill_participation - 0.5).abs() < 1e-9);
    assert!(loki.gold_diff_15_avg.is_none() && loki.champion_pool.is_empty());

    let dossier = build_series_dossier(&series, draftforge_server::domain::DataMode::LiveGrid);
    assert_eq!(dossier.team_a.kpis.telemetry_games, 0);
    assert_eq!(dossier.team_a.kpis.games_analyzed, 1);
    assert!(dossier.team_a.fearless_vulnerabilities.is_empty());
    assert!(
        dossier
            .team_a
            .coach_brief
            .iter()
            .all(|l| !l.contains("Voidgrubs") && !l.contains("jungler"))
    );
}

#[test]
fn missing_champion_pools_are_flagged_and_not_scored_as_off_pool() {
    let series = parse_series_state_response(GRID_STATE).unwrap();
    let mut state = build_preset(&series, "game1-fresh");
    for id in ["vi", "azir"] {
        state.blue_picks.push(id.into());
    }
    let eval = evaluate_draft(&state, Some(&series)).unwrap();
    assert_eq!(eval.breakdown.mastery_delta, 0.0);
    assert_eq!(eval.breakdown.fearless_squeeze_delta, 0.0);
    assert!(eval.pool_squeeze_alerts.is_empty());
    assert!(!eval.blue_pool_data && !eval.red_pool_data);
    assert!(eval.data_warning.is_some());

    let fixture = c9_series();
    let full = evaluate_draft(&build_preset(&fixture, "game4-squeeze"), Some(&fixture)).unwrap();
    assert!(full.blue_pool_data && full.red_pool_data && full.data_warning.is_none());
}

#[test]
fn weight_range_brackets_the_estimate_and_mirrors_between_sides() {
    let series = c9_series();
    for preset in ["game1-fresh", "game3-adaptation", "game4-squeeze"] {
        let state = build_preset(&series, preset);
        let eval = evaluate_draft(&state, Some(&series)).unwrap();
        assert!(eval.blue_win_prob_low <= eval.blue_win_prob);
        assert!(eval.blue_win_prob <= eval.blue_win_prob_high);
    }

    let mut state = build_preset(&series, "game1-fresh");
    state.blue_picks = vec!["rumble".into(), "vi".into()];
    state.red_picks = vec!["ksante".into(), "poppy".into()];
    let blue = evaluate_draft(&state, None).unwrap();
    std::mem::swap(&mut state.blue_picks, &mut state.red_picks);
    let red = evaluate_draft(&state, None).unwrap();
    assert!(blue.blue_win_prob_low < blue.blue_win_prob_high);
    assert!((blue.blue_win_prob_low + red.blue_win_prob_high - 100.0).abs() < 0.05);
}

#[tokio::test]
async fn rank_stability_counts_are_consistent_for_every_preset() {
    let client = FixtureGridClient::new();
    for summary in client.list_series().await.unwrap() {
        let series = client.get_series(&summary.id).await.unwrap();
        for preset in [
            "game1-fresh",
            "game3-adaptation",
            "game4-squeeze",
            "game5-silver-scrapes",
        ] {
            let eval = evaluate_draft(&build_preset(&series, preset), Some(&series)).unwrap();
            let recs = &eval.recommendations;
            assert!(recs.iter().map(|r| r.first_in).sum::<u32>() <= eval.weight_variants);
            for r in recs {
                assert!(r.first_in <= r.top5_in && r.top5_in <= eval.weight_variants);
            }
            assert!(
                recs[0].top5_in > 0,
                "{} {preset}: the top move never makes the top 5",
                summary.id
            );
        }
    }
}

struct DownGrid;

#[async_trait::async_trait]
impl GridClient for DownGrid {
    fn mode(&self) -> draftforge_server::domain::DataMode {
        draftforge_server::domain::DataMode::LiveGrid
    }
    fn endpoint(&self) -> &str {
        "http://grid.test"
    }
    async fn list_series(
        &self,
    ) -> Result<Vec<draftforge_server::domain::SeriesSummary>, GridError> {
        Err(GridError::Upstream("HTTP 503".into()))
    }
    async fn get_series(
        &self,
        _id: &str,
    ) -> Result<draftforge_server::domain::SeriesData, GridError> {
        Err(GridError::Upstream("HTTP 503".into()))
    }
}

async fn call(app: axum::Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

fn post_json(path: &str, body: Value) -> Request<Body> {
    Request::post(path)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[tokio::test]
async fn grid_outage_is_reported_by_health_and_by_the_evaluation() {
    let app = build_router(
        AppState {
            grid: Arc::new(DownGrid),
        },
        None,
    );
    let health = Request::get("/api/health").body(Body::empty()).unwrap();
    let (status, body) = call(app.clone(), health).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "degraded");
    assert!(body["grid_error"].as_str().unwrap().contains("503"));

    let state = build_preset(&c9_series(), "game4-squeeze");
    let (status, body) = call(app, post_json("/api/draft/evaluate", json!(state))).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["data_warning"].as_str().unwrap().contains("503"));
}

#[tokio::test]
async fn simulate_to_end_matches_stepping_through_the_top_moves() {
    let start = build_preset(&c9_series(), "game4-squeeze");
    let (status, all) = call(
        test_router(),
        post_json("/api/draft/simulate-to-end", json!({ "state": start })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(all["evaluation"]["is_complete"], true);

    let mut state = json!(start);
    for before in all["history"].as_array().unwrap() {
        assert_eq!(before, &state);
        let body = json!({ "state": state, "auto_pick": true });
        let (_, step) = call(test_router(), post_json("/api/draft/simulate-step", body)).await;
        state = step["state"].clone();
    }
    assert_eq!(all["state"], state);
}

#[tokio::test]
async fn grid_client_times_out_on_a_silent_server() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let client = LiveGridClient::with_timeout(
        "key".into(),
        url.clone(),
        url,
        std::time::Duration::from_millis(100),
    );
    let err = client.list_series().await.unwrap_err();
    assert!(err.to_string().contains("in time"), "{err}");
}

#[tokio::test]
async fn grid_client_reuses_a_recent_series_response() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let app = axum::Router::new().route(
        "/",
        axum::routing::post(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            async { GRID_STATE }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });

    let client = LiveGridClient::new("key".into(), url.clone(), url);
    for _ in 0..3 {
        assert_eq!(client.get_series("g1").await.unwrap().id, "g1");
    }
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}
