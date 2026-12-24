import type { DataMode } from '../api/client';

interface WorkflowStoryProps {
  dataMode: DataMode;
  gridEndpoint: string;
}

export function WorkflowStory({ dataMode, gridEndpoint }: WorkflowStoryProps) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      <section className="panel" style={{ padding: '16px 18px' }}>
        <div style={{ display: 'flex', flexWrap: 'wrap', justifyContent: 'space-between', gap: 10 }}>
          <div>
            <span className="section-label">
              Cloud9 × JetBrains Sky&apos;s The Limit Hackathon 2026
            </span>
            <h2 style={{ fontSize: 18, fontWeight: 700, marginTop: 3 }}>
              JetBrains RustRover + WebStorm + Junie AI Engineering Workflow
            </h2>
            <p style={{ fontSize: 13, color: 'var(--text-secondary)', marginTop: 4, maxWidth: 820 }}>
              How DraftForge moves from GRID Esports GraphQL telemetry to a deterministic Rust
              Fearless Bo5 solver and broadcast-grade React coach war room — designed for both
              Category 2 (LoL) and the $1,000 Best AI-Powered Workflow Story bonus.
            </p>
          </div>
          <div style={{ alignSelf: 'center' }}>
            <span className={`mode-pill ${dataMode === 'live_grid' ? 'live' : 'fixture'}`}>
              <span className="status-dot" />
              {dataMode === 'live_grid' ? `LIVE: ${gridEndpoint}` : 'READY FOR GRID_API_KEY'}
            </span>
          </div>
        </div>
      </section>

      <div className="workflow-grid">
        <article className="panel">
          <span className="section-label">Stage 1 · RustRover + Junie</span>
          <h3 style={{ fontSize: 14.5, fontWeight: 700, marginTop: 4 }}>
            Typed Domain &amp; Hard Fearless Invariants
          </h3>
          <p style={{ fontSize: 12.5, color: 'var(--text-secondary)', marginTop: 6 }}>
            Inside JetBrains RustRover, Junie generated the 20-step official tournament pick/ban
            state machine, optimal 5-role bipartite flex solver, and anti-symmetric lane matchup
            matrix alongside 21 automated invariants verified via Cargo test runs.
          </p>
          <div style={{ marginTop: 10, display: 'flex', flexWrap: 'wrap', gap: 6 }}>
            <span className="tag-pill comfort">RustRover</span>
            <span className="tag-pill squeeze">20-Step State Machine</span>
            <span className="tag-pill counter">Bipartite Role Solver</span>
          </div>
        </article>

        <article className="panel">
          <span className="section-label">Stage 2 · GRID GraphQL Abstraction</span>
          <h3 style={{ fontSize: 14.5, fontWeight: 700, marginTop: 4 }}>
            Zero-Code-Change Live / Fixture Parity
          </h3>
          <p style={{ fontSize: 12.5, color: 'var(--text-secondary)', marginTop: 6 }}>
            A clean async <code>GridClient</code> trait isolates{' '}
            <code>LiveGridClient</code> (targeting <code>api-op.grid.gg/central-data/graphql</code>{' '}
            &amp; <code>series-state/graphql</code> with <code>x-api-key</code>) from{' '}
            <code>FixtureGridClient</code> (50-unique-pick Bo5 Hard Fearless datasets).
          </p>
          <div style={{ marginTop: 10, display: 'flex', flexWrap: 'wrap', gap: 6 }}>
            <span className="tag-pill comfort">GRID Central Data</span>
            <span className="tag-pill counter">Series State GraphQL</span>
            <span className="tag-pill">Zero Rate-Limit Flakes</span>
          </div>
        </article>

        <article className="panel">
          <span className="section-label">Stage 3 · WebStorm + Junie</span>
          <h3 style={{ fontSize: 14.5, fontWeight: 700, marginTop: 4 }}>
            Coach-Grade War Room &amp; Verification Loop
          </h3>
          <p style={{ fontSize: 12.5, color: 'var(--text-secondary)', marginTop: 6 }}>
            In WebStorm, TypeScript interfaces stay 1:1 with Rust serde types. Junie accelerated
            SVG Composition Radar and Gold-Diff Tempo visualization components using 100% original
            vector emblems (strict Riot IP compliance) verified via <code>tsc --noEmit</code>.
          </p>
          <div style={{ marginTop: 10, display: 'flex', flexWrap: 'wrap', gap: 6 }}>
            <span className="tag-pill comfort">WebStorm</span>
            <span className="tag-pill counter">100% Original SVGs</span>
            <span className="tag-pill squeeze">Tabular Telemetry</span>
          </div>
        </article>
      </div>

      <section className="panel">
        <span className="section-label">Instant Live GRID Activation</span>
        <h3 style={{ fontSize: 14, fontWeight: 700, marginTop: 3, marginBottom: 8 }}>
          Flip From Offline Demo Fixtures to Live GRID Esports API in One Environment Variable
        </h3>
        <pre className="code-block">{`# Demo Mode (works immediately offline with 3 authentic Hard Fearless Bo5 series):
cd backend && cargo run --release

# Live GRID Esports API Mode (auto-activates LiveGridClient targeting api-op.grid.gg):
GRID_API_KEY="your_devpost_grid_key" cargo run --release

# Verify active mode & endpoints:
curl -s http://127.0.0.1:8790/api/health | jq .`}</pre>
      </section>

      <section className="panel">
        <span className="section-label">Architecture Dataflow</span>
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(4, minmax(0, 1fr))',
            gap: 10,
            marginTop: 10,
          }}
        >
          {[
            {
              step: '01 INGEST',
              title: 'GRID GraphQL / Fixtures',
              desc: 'Central Data allSeries + Series State draft actions, gold timelines, rosters',
            },
            {
              step: '02 SOLVE',
              title: 'Fearless Bo5 State Machine',
              desc: 'Enforces 20-step turn order, global G1–G5 lockouts & flex role assignment',
            },
            {
              step: '03 QUANTIFY',
              title: 'Bayesian EV Recommender',
              desc: '5-factor log-odds Win% + Game 4–5 Pool Squeeze counterfactual search',
            },
            {
              step: '04 BRIEF',
              title: 'Tactical Coach War Room',
              desc: 'Single-binary Axum server serving live Draft Room + Scouting Dossier UI',
            },
          ].map((item) => (
            <div key={item.step} className="card">
              <div className="mono" style={{ fontSize: 10.5, color: 'var(--blue)', fontWeight: 700 }}>
                {item.step}
              </div>
              <div style={{ fontWeight: 700, fontSize: 13, marginTop: 4 }}>{item.title}</div>
              <div style={{ fontSize: 11.5, color: 'var(--text-secondary)', marginTop: 4 }}>
                {item.desc}
              </div>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
