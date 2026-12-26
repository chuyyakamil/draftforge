# DraftForge

DraftForge is a draft and scouting tool for League of Legends coaches preparing a Hard Fearless Bo5, where a champion picked in one game is locked for both teams for the rest of the series. It tracks the lockouts, estimates win probability after every pick and ban, and ranks the next move by its effect on this game and on the opponent's remaining champion pool.

Built for the Cloud9 x JetBrains "Sky's The Limit" hackathon, category 2 (League of Legends).

Live demo: https://draftforge.kamilsolutions.live

## Run it

You need Rust and [Bun](https://bun.sh).

```bash
cd web && bun install && bun run build
cd ../backend && cargo run --release
```

Open http://127.0.0.1:8790. The Rust server serves both the API and the built frontend.

| Variable | Default | Purpose |
| :--- | :--- | :--- |
| `PORT` | `8790` | HTTP port |
| `HOST` | `0.0.0.0` | Bind address |
| `GRID_API_KEY` | unset | Switches from synthetic fixtures to the GRID GraphQL API |
| `DRAFTFORGE_WEB_DIR` | `web/dist` | Location of the built frontend |

`GRID_CENTRAL_DATA_URL` and `GRID_SERIES_STATE_URL` override the GRID endpoints.

## Data

Without a GRID key the app uses five synthetic Bo5 fixtures: C9 vs FLY, T1 vs GEN, G2 vs FNC, BLG vs TES and C9 vs HLE. Each has rosters, champion pools, drafts, objective events and gold at 5-minute intervals. The team and player names are real, but the results and stats are made up. The header shows which source is active.

With `GRID_API_KEY` set, `LiveGridClient` reads series from GRID Central Data and draft state from Series State. Both clients implement the same `GridClient` trait. The live client has only been tested against recorded-format JSON and a local server, not against GRID with a real key.

Series State gives picks, bans, winners, KDA and game length. It gives no champion pools, gold curve or objective order, so in live mode those panels say so, and mastery and pool squeeze are left out of the estimate. Roles are inferred from the champions. Requests time out after 8 seconds and responses are cached for 30. If GRID fails during a draft, the board still scores and shows a warning with the error, and `/api/health` reports `degraded`.

## Draft rules

`backend/src/engine/fearless.rs` models one game as 20 ordered actions:

```text
bans   B1 R1 B2 R2 B3 R3
picks  B1 R1 R2 B2 B3 R3
bans   R4 B4 R5 B5
picks  R4 B4 B5 R5
```

Ten picks lock after each game, so Game 5 opens with 40 champions gone. Only picks lock; bans apply to the current game.

A team's five picks must cover five roles. Flex champions are assigned by backtracking, so Aurora and Azir resolve to Top and Mid, while Kalista and Jinx are rejected because both only play Bot.

The catalog has 60 champions, which leaves 20 for Game 5. Recommendations skip any move that would leave either team unable to fill a role.

## Win probability model

`backend/src/engine/bayesian.rs` starts from champion win-rate priors and adds evidence as log-odds:

1. Meta: champion base win rate.
2. Matchup: lane and jungle matchups, antisymmetric between sides.
3. Synergy: engage, frontline and scaling fit, plus AP/AD balance.
4. Mastery: the player's comfort and win rate on the champion.
5. Pool squeeze: comfort picks each team has left in its open roles, weighted more in later games.

The sum goes through a sigmoid and is clamped to 5-95%. The weights are set by hand. They have not been fitted to or calibrated against match results, so use the output to compare options, not as a forecast.

The app shows how much the answer depends on those weights. Next to the estimate is the range it covers when every weight is up to 25% off. The ranking is recomputed for all 64 combinations of the six weights at 25% above or below, and each recommendation shows how many of those keep it in the top five.

For recommendations, the engine scores every candidate, adds a term for how much it shrinks the opponent's pool, and returns the top five with the reason for each.

## API

| Method | Route | Returns |
| :--- | :--- | :--- |
| GET | `/api/health` | Status, data mode and catalog counts |
| GET | `/api/champions` | Champion catalog |
| GET | `/api/series` | Series list |
| GET | `/api/series/{id}/dossier` | Rosters, macro KPIs, coach brief, game timelines |
| GET | `/api/draft/preset/{series_id}/{preset}` | Board for `game1-fresh`, `game3-adaptation`, `game4-squeeze` or `game5-silver-scrapes` |
| POST | `/api/draft/evaluate` | Win probability, factors, recommendations |
| POST | `/api/draft/simulate-step` | Board after one pick or ban |
| POST | `/api/draft/simulate-to-end` | Finished board, with every step before it |

Rejected drafts return 400 with a code such as `FEARLESS_LOCKED` or `ROLE_CONFLICT`.

## Tests

```bash
cd backend
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace

cd ../web
bun run build
```

The 32 Rust tests cover turn order, lockouts, role assignment, model symmetry and monotonicity, weight sensitivity, GRID response parsing, timeouts and outages, fixture integrity and the HTTP routes. One plays the top recommendation from every preset in every series through to a finished draft. `bun run build` type-checks the frontend before bundling.

[WORKFLOW_STORY.md](WORKFLOW_STORY.md) maps each part of the code to its checks and explains how to run them in RustRover and WebStorm.

## License

MIT. See [LICENSE](LICENSE). Champion monograms and lane icons are original; the app contains no Riot art. DraftForge is not affiliated with Riot Games, Cloud9 or GRID.
