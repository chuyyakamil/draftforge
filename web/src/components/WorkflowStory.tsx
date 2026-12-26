import type { DataMode } from '../api/client';

interface WorkflowStoryProps {
  dataMode: DataMode;
  gridEndpoint: string;
  seriesCount: number;
  championCount: number;
}

const ITERATIONS = [
  {
    ide: 'RustRover, backend/',
    title: 'Fearless state machine and role assignment',
    goal: 'Implement the 20-step tournament turn order, lock every pick for the rest of the series, and assign five picks to five roles when champions can flex.',
    artifact: 'backend/src/engine/fearless.rs',
    check:
      'Aurora and Azir resolve to Top and Mid. Kalista and Jinx are both Bot only, so the API returns 400 ROLE_CONFLICT.',
  },
  {
    ide: 'RustRover, backend/',
    title: 'Win probability and pool squeeze',
    goal: 'Score a draft from five visible factors: meta prior, lane matchup, composition synergy, player mastery and Fearless pool squeeze.',
    artifact: 'backend/src/engine/bayesian.rs',
    check:
      'Swapping sides gives probabilities that sum to 100%. Poppy scores above Lee Sin into Vi. A single-damage-type composition is penalized. Squeeze rises when an opponent loses comfort picks.',
  },
  {
    ide: 'RustRover, backend/',
    title: 'GRID client and offline fixtures',
    goal: 'Put GRID Central Data and Series State behind one GridClient trait, with synthetic series for development without an API key.',
    artifact: 'backend/src/grid/{graphql,live,fixture}.rs',
    check:
      'A test walks every fixture series and fails if any champion is picked twice in the same series.',
  },
  {
    ide: 'WebStorm, web/',
    title: 'Coach interface and exports',
    goal: 'Match the Rust response types with handwritten TypeScript types, draw the composition radar and gold timeline as SVG, and export the board as JSON or Markdown.',
    artifact: 'web/src/components/, web/src/brief.ts',
    check: 'tsc --noEmit passes and the Vite build is served by the Axum binary.',
  },
];

const CHECKS = [
  ['cargo fmt --all --check', 'Rust formatting'],
  ['cargo clippy --workspace --all-targets -- -D warnings', 'Rust lints, with warnings as errors'],
  ['cargo test --workspace', '32 tests: draft rules, model invariants, fixtures, GRID parsing and outages, HTTP routes'],
  ['bun run build', 'TypeScript check, then the production bundle'],
];

const REPRO = `cd web && bun install && bun run build
cd ../backend && cargo run --release

# With GRID data
GRID_API_KEY="..." cargo run --release

# Active data mode and catalog counts
curl -s http://127.0.0.1:8790/api/health`;

export function WorkflowStory({
  dataMode,
  gridEndpoint,
  seriesCount,
  championCount,
}: WorkflowStoryProps) {
  return (
    <div className="stack">
      <section className="panel">
        <h2>DraftForge in RustRover and WebStorm</h2>
        <p className="lede">
          Open backend/ in RustRover and web/ in WebStorm. Each step below has one goal, a small set
          of files and a check you can run. The full write-up is in WORKFLOW_STORY.md.
        </p>
        <p className="lede">
          .idea/ is gitignored and the repo has no Junie logs, so treat this as a run-ready
          checklist, not a record of IDE sessions.
        </p>
        <p className="lede">
          This server has <span className="num">{seriesCount}</span> series and{' '}
          <span className="num">{championCount}</span> champions loaded from{' '}
          {dataMode === 'live_grid' ? gridEndpoint : 'synthetic demo fixtures'}.
        </p>
      </section>

      <section className="panel" aria-labelledby="steps-title">
        <div className="panel-head">
          <h2 id="steps-title">Four steps</h2>
        </div>
        <ol className="steps">
          {ITERATIONS.map((it, idx) => (
            <li key={it.title}>
              <div>
                <div className="label">
                  {idx + 1}. {it.ide}
                </div>
                <code>{it.artifact}</code>
              </div>
              <div>
                <h3>{it.title}</h3>
                <p>
                  <b>Goal:</b> {it.goal}
                </p>
                <p>
                  <b>Check:</b> {it.check}
                </p>
              </div>
            </li>
          ))}
        </ol>
      </section>

      <div className="two-col">
        <section className="panel" aria-labelledby="checks-title">
          <div className="panel-head">
            <h2 id="checks-title">Checks to run</h2>
          </div>
          <table className="table stack-table">
            <tbody>
              {CHECKS.map(([command, scope]) => (
                <tr key={command}>
                  <td className="wide">
                    <code>{command}</code>
                  </td>
                  <td className="wide muted">{scope}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>

        <section className="panel" aria-labelledby="repro-title">
          <div className="panel-head">
            <h2 id="repro-title">Run it locally</h2>
          </div>
          <pre className="code-block" tabIndex={0}>
            {REPRO}
          </pre>
        </section>
      </div>
    </div>
  );
}
