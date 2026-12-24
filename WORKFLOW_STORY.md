# DraftForge — JetBrains + Junie AI-Powered Engineering Workflow Story

> Prepared for the **$1,000 Best AI-Powered Workflow Story** bonus track at the **Cloud9 × JetBrains: Sky's The Limit Hackathon 2026** (Category 2: League of Legends).

## 1. Problem Context
Hard Fearless Draft Bo5 (where every champion picked in Games 1–4 is permanently locked out for the remainder of the series) turns Game 4 and Game 5 drafts into a combinatorial champion-pool squeeze problem. Standard draft overlays evaluate single games in isolation and ignore how picking or banning a champion starves the opponent's remaining comfort pool two games later.

## 2. IDE & AI Agent Stack
- **JetBrains RustRover + Junie**: Core Rust analytics engine (`backend/`), GRID GraphQL client abstraction, 20-step Fearless Bo5 state machine, Bayesian log-odds evaluator, and 21 Cargo unit/integration tests.
- **JetBrains WebStorm + Junie**: Broadcast-grade React + TypeScript + Vite coaching war-room (`web/`), typed 1:1 API client mirroring Rust serde schemas, original SVG lane/emblem/radar/timeline visualizations (100% Riot IP compliant).
- **Data Spine**: `GridClient` trait targeting `https://api-op.grid.gg/central-data/graphql` & `series-state/graphql` when `GRID_API_KEY` is provided, with deterministic offline Bo5 Hard Fearless fixtures across **5 global 2026 pro series** (`C9 vs FLY` LTA North, `T1 vs GEN` LCK, `G2 vs FNC` LEC, `BLG vs TES` LPL, `C9 vs HLE` First Stand International) for flake-free development and demos.

## 3. Concrete Junie Workflow Iterations

### Iteration 1 — Strict Fearless Invariants & Flex Role Bipartite Solver (`RustRover`)
- **Prompt / Goal**: Implement the exact 20-step tournament pick/ban turn order (`B1-R1-B2-R2-B3-R3` bans, `B1-R1-R2-B2-B3-R3` picks, `R4-B4-R5-B5` bans, `R4-B4-B5-R5` picks), global G1–G5 lockouts, and flex-pick role assignment (`Top/Jgl/Mid/Bot/Sup`).
- **Junie Output + Verification**: Generated `engine/fearless.rs` with a fast backtracking bipartite matcher (`<= 120` states) so flex pairs like `Aurora + Azir` cleanly assign `Top + Mid` while double-Bot-only picks (`Kalista + Jinx`) return HTTP `400 ROLE_CONFLICT`. Verified immediately in RustRover's Cargo Test runner (`fearless_state_machine_enforces_20_step_pro_turn_order`, `role_coverage_rejects_impossible_role_stacking_and_allows_flex`).

### Iteration 2 — Calibrated Bayesian Win-Prob & Pool Squeeze Counterfactual Search (`RustRover`)
- **Prompt / Goal**: Replace black-box LLM guessing with a transparent, monotonic, anti-symmetric 5-factor log-odds model (Meta Prior, Lane Matchups, Comp Synergy + AP/AD Damage Balance, Player Comfort Mastery, and Game 4–5 Fearless Pool Squeeze).
- **Junie Output + Verification**: Built `engine/bayesian.rs` and property-style invariant tests verifying exact side-swap symmetry (`P_blue + P_blue_swapped == 100%`), counter-pick monotonicity (`Poppy` into `Vi`), mono-AD composition penalty, and Game 4 pool-squeeze escalation (`compute_pool_squeeze_score` rising sharply when an enemy ADC's top 3 picks are locked out in Games 1–3).

### Iteration 3 — GRID GraphQL Client Parity & 5-Series Global Hard Fearless Dataset (`RustRover`)
- **Prompt / Goal**: Keep live GRID Esports API integration zero-friction while guaranteeing deterministic offline testing across all major Tier-1 regions.
- **Junie Output + Verification**: Created `grid/graphql.rs` (Central Data `titleId: 3` `allSeries` + `seriesState` queries and typed JSON parsers), `grid/live.rs` (`reqwest` + `x-api-key` header), and `grid/fixture.rs` covering 5 global 2026 Bo5 series (`C9 vs FLY`, `T1 vs GEN`, `G2 vs FNC`, `BLG vs TES`, `C9 vs HLE`) verified by `fixture_series_strictly_obey_hard_fearless_across_all_games` (0 repeated picks across every single series).

### Iteration 4 — Coach War-Room UI, Exportable Briefs & SVG Telemetry (`WebStorm`)
- **Prompt / Goal**: Build a dark broadcast coaching board with zero copyrighted Riot assets, tabular-nums telemetry, live Win-Prob bar, Top-5 one-click recommendations, interactive **Export JSON / Copy Markdown Scouting Brief**, Composition Radar SVG, and Gold@15 / Objective Tempo SVG chart.
- **Junie Output + Verification**: Scaffolded strict TypeScript API types matching Axum handlers 1:1, original geometric monogram emblems & lane icons, one-click JSON + Markdown coaching brief exporters, and verified clean compilation with `tsc --noEmit` + `vite build`.

## 4. Measured Engineering Velocity & Quality Gates
- **Zero-warning Rust workspace**: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (**21/21 passing**).
- **Strict TypeScript frontend**: `tsc --noEmit` + production `vite build` served directly by `draftforge-server` on port `8790`.
- **Single-variable production flip**: `GRID_API_KEY=<key> cargo run --release` activates live GRID GraphQL ingestion with zero code changes.
