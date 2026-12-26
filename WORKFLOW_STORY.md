# DraftForge in JetBrains IDEs

Submission for the Best AI-Powered Workflow Story track, Cloud9 x JetBrains "Sky's The Limit" hackathon.

## The problem

In a Hard Fearless Bo5, every champion picked is locked for the rest of the series. By Game 4, 30 champions are gone and most players have one or two comfort picks left. A tool that looks at one game at a time cannot tell a coach that a Game 3 pick also takes away the opponent's last comfortable support.

## What the repo contains

The code splits into two workspaces: `backend/` is a Cargo project for RustRover and `web/` is a TypeScript project for WebStorm. The steps below map each goal to a small set of files and a check you can run.

`.idea/` is gitignored, and no Junie logs, prompts or guidelines are committed. This document is a run-ready checklist, not a record of IDE or agent sessions.

## Step 1: draft rules (RustRover, `backend/`)

Goal: implement the 20-step turn order, series-wide lockouts, and role assignment for flex picks.

Files: `backend/src/engine/fearless.rs`. A backtracking matcher checks at most 120 role orders. Aurora and Azir resolve to Top and Mid. Kalista and Jinx return `400 ROLE_CONFLICT`.

Checked by `fearless_state_machine_enforces_20_step_pro_turn_order` and `role_coverage_rejects_impossible_role_stacking_and_allows_flex`.

## Step 2: win probability and pool squeeze (RustRover, `backend/`)

Goal: score a draft from factors a coach can inspect, without asking a language model for a number.

Files: `backend/src/engine/bayesian.rs`, a five-factor log-odds model covering meta, matchup, synergy, mastery and pool squeeze. The weights are set by hand.

The tests check properties of the model. Swapping sides gives probabilities that sum to 100%. Poppy scores above Lee Sin into Vi. A composition with one damage type is penalized. The squeeze score rises once an opposing ADC's top three picks are locked. The win probability range always contains the estimate.

## Step 3: GRID client and fixtures (RustRover, `backend/`)

Goal: read GRID data when a key is present, and work offline when it is not.

Files: `backend/src/grid/`, a `GridClient` trait with two implementations. `live.rs` calls Central Data and Series State with an `x-api-key` header. `fixture.rs` holds five synthetic Bo5 series: C9 vs FLY, T1 vs GEN, G2 vs FNC, BLG vs TES and C9 vs HLE. The team and player names are real; the results and stats are made up.

`grid_series_reports_only_what_grid_sent` checks that fields GRID does not send stay empty.

Checked by `fixture_series_strictly_obey_hard_fearless_across_all_games`, which fails if any champion repeats within a series.

## Step 4: coach interface (WebStorm, `web/`)

Goal: show the board, the reasons behind each recommendation and the opponent's pools, and let a coach take the result away as a file.

Files: `web/src/`. The types in `web/src/api/client.ts` are written by hand to match the Rust responses in `backend/src/domain.rs`. The composition radar and gold timeline are hand-written SVG. The board exports as JSON or a Markdown brief.

Checked by `tsc --noEmit` and a production build served by the Axum binary. `tsc` checks the frontend against those types; it does not compare them with the Rust structs.

## Run the checks

1. Open `backend/` in RustRover and run in its terminal:

   ```bash
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```

2. Open `web/` in WebStorm and run in its terminal:

   ```bash
   bun install
   bun run typecheck
   bun run build
   ```

The suite has 32 Rust tests. They use fixtures, local state and a loopback server, so they need no internet access or API key.
