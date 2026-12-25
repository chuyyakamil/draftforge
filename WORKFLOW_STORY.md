# Building DraftForge with JetBrains IDEs and Junie

Submission for the Best AI-Powered Workflow Story track, Cloud9 x JetBrains "Sky's The Limit" hackathon.

## The problem

In a Hard Fearless Bo5, every champion picked is locked for the rest of the series. By Game 4, 30 champions are gone and most players have one or two comfort picks left. A tool that looks at one game at a time cannot tell a coach that a Game 3 pick also takes away the opponent's last comfortable support.

## The setup

RustRover and Junie were used for the backend: the draft rules, the scoring model and the GRID client. WebStorm and Junie were used for the React frontend.

Each iteration gave Junie one goal and a small set of files. The result had to pass a test that stated the rule in domain terms before the next iteration began.

## Iteration 1: draft rules (RustRover)

Goal: implement the 20-step turn order, series-wide lockouts, and role assignment for flex picks.

Result: `backend/src/engine/fearless.rs`. A backtracking matcher checks at most 120 role orders. Aurora and Azir resolve to Top and Mid. Kalista and Jinx return `400 ROLE_CONFLICT`.

Checked by `fearless_state_machine_enforces_20_step_pro_turn_order` and `role_coverage_rejects_impossible_role_stacking_and_allows_flex`.

## Iteration 2: win probability and pool squeeze (RustRover)

Goal: score a draft from factors a coach can inspect, without asking a language model for a number.

Result: `backend/src/engine/bayesian.rs`, a five-factor log-odds model covering meta, matchup, synergy, mastery and pool squeeze. The weights are set by hand.

The tests check properties of the model. Swapping sides gives probabilities that sum to 100%. Poppy scores above Lee Sin into Vi. A composition with one damage type is penalized. The squeeze score rises once an opposing ADC's top three picks are locked.

## Iteration 3: GRID client and fixtures (RustRover)

Goal: read GRID data when a key is present, and work offline when it is not.

Result: a `GridClient` trait with two implementations. `grid/live.rs` calls Central Data and Series State with an `x-api-key` header. `grid/fixture.rs` holds five demo Bo5 series: C9 vs FLY, T1 vs GEN, G2 vs FNC, BLG vs TES and C9 vs HLE.

Checked by `fixture_series_strictly_obey_hard_fearless_across_all_games`, which fails if any champion repeats within a series.

## Iteration 4: coach interface (WebStorm)

Goal: show the board, the reasons behind each recommendation and the opponent's pools, and let a coach take the result away as a file.

Result: `web/src`. TypeScript types mirror the Rust responses. The composition radar and gold timeline are hand-written SVG. The board exports as JSON or a Markdown brief.

Checked by `tsc --noEmit` and a production build served by the Axum binary.

## Checks

```bash
cd backend && cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace
cd ../web && bun run build
```

The suite has 22 Rust tests.
