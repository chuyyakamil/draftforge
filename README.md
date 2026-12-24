# DraftForge

**Live Broadcast Coach War-Room:** [https://draftforge.kamilsolutions.live](https://draftforge.kamilsolutions.live) · **Repository:** [https://github.com/chuyyakamil/draftforge](https://github.com/chuyyakamil/draftforge)

**Quantitative League of Legends Fearless Draft Bo5 & Macro Scouting Engine** built for the **Cloud9 × JetBrains: Sky's The Limit Hackathon 2026** (Category 2: League of Legends + Best AI-Powered Workflow Story).

## Core Capabilities

- **Hard Fearless Bo5 State Machine (`backend/src/engine/fearless.rs`)**:
  - Enforces official 20-step tournament pick/ban turn order (`B1-R1-B2-R2-B3-R3` bans, `B1-R1-R2-B2-B3-R3` picks, `R4-B4-R5-B5` bans, `R4-B4-B5-R5` picks).
  - Tracks permanent global champion lockouts across Games 1–5 (`10 → 20 → 30 → 40` depleted champions) and rejects illegal repeats with HTTP `400 FEARLESS_LOCKED`.
  - Runs optimal bipartite 5-role flex assignment (`TOP / JGL / MID / BOT / SUP`) so flex picks resolve dynamically while impossible role stacks are blocked.
- **Bayesian Win-Probability & Pool Squeeze Recommender (`backend/src/engine/bayesian.rs`)**:
  - Transparent 5-factor log-odds model combining **(1) Meta Prior**, **(2) Anti-Symmetric Lane Matchup Delta**, **(3) Composition Synergy & AP/AD Damage Balance**, **(4) Player Champion-Pool Mastery**, and **(5) Game 4–5 Fearless Pool Squeeze Score**.
  - Evaluates every legal pick/ban counterfactually to return **Top-5 Recommendations** with exact `+ΔWin%`, `Pool Squeeze`, `Counter Edge`, and coach rationale.
- **GRID Esports GraphQL + Deterministic Bo5 Fixtures (`backend/src/grid/`)**:
  - Automatically activates `LiveGridClient` targeting `https://api-op.grid.gg/central-data/graphql` and `series-state/graphql` whenever `GRID_API_KEY` is set.
  - Defaults to `FixtureGridClient` containing **5 complete global 2026 Hard Fearless Bo5 series** (`Cloud9 vs FlyQuest` LTA North, `T1 vs Gen.G` LCK, `G2 vs Fnatic` LEC, `BLG vs TES` LPL, and `Cloud9 vs HLE` First Stand International) with 0 repeated picks per series, player mastery pools, and 5/10/15/20/25-minute objective timelines.
- **Broadcast Coach War-Room UI (`web/`)**:
  - **Tab 1 — Fearless Draft Room**: Live Win-Probability split bar, 5-factor delta strip, Blue/Red pick & ban boards, Top-5 clickable AI/Quant recommendations, searchable role-filtered champion pool, dual-team Composition Radar SVG, one-click **Game 4 Fearless Squeeze** & **Game 5 Silver Scrapes** presets, **Interactive Export Draft Report (Download JSON / Copy Markdown Scouting Brief)**, and Global Lockout Tray.
  - **Tab 2 — Opponent Scouting Dossier**: Automated coach brief, Gold@15 / Voidgrubs / Dragon / Side-Split / Jungle-Proximity KPIs, interactive Gold-Diff & Objective Timeline SVG chart, per-player champion pool heat table, and Game 4 Fearless vulnerability audit.
  - **Tab 3 — JetBrains AI Workflow**: Live architecture telemetry, 4-iteration RustRover/WebStorm + Junie workflow log, test quality gates, and [WORKFLOW_STORY.md](WORKFLOW_STORY.md) integration for the `$1,000` Best AI-Powered Workflow Story track.
  - **100% Riot IP Compliant**: Uses original geometric monograms and custom minimalist vector icons — zero copyrighted Riot art assets.

## Architecture

```text
GRID Esports GraphQL (or Offline Bo5 Fixtures)
        │
        ▼
backend/ (Rust · Axum · port 8790)
  ├── grid/      LiveGridClient (GRID_API_KEY) + FixtureGridClient
  ├── engine/    fearless.rs · bayesian.rs · telemetry.rs
  ├── data/      60-champion pro-meta catalog & anti-symmetric matchup matrix
  └── api/       /api/health · /api/series · /api/series/{id}/dossier
                 /api/draft/preset/{series_id}/{preset}
                 /api/draft/evaluate · /api/draft/simulate-step
                 + static serving of web/dist
        │
        ▼
web/ (React 19 · TypeScript · Vite)
  └── Tactical Dark Coach War-Room UI
```

## Quickstart

### Build Frontend + Run Single-Binary Local Server

```bash
cd web && bun install && bun run build && cd ../backend && cargo run --release
```

Then open **http://127.0.0.1:8790**.

### Switch to Live GRID Esports API (Zero Code Changes)

```bash
GRID_API_KEY="your_grid_api_key" cargo run --release --manifest-path backend/Cargo.toml
```

Check active mode at any time:

```bash
curl -s http://127.0.0.1:8790/api/health
```

## Verification

```bash
# Rust format, clippy, and 21 unit + integration tests
cd backend && cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test

# Frontend strict TypeScript check and Vite production bundle
cd web && bun run typecheck && bun run build
```

## License

MIT — see [LICENSE](LICENSE).
