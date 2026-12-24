import { useMemo, useState } from 'react';
import type { Champion, GameRecord, SeriesDossier, TeamDossier, ThreatTag } from '../api/client';
import { ChampEmblem } from './ChampEmblem';
import { RoleIcon } from './RoleIcon';

interface ScoutingDossierProps {
  dossier: SeriesDossier;
  champMap: Map<string, Champion>;
}

function fmtDuration(sec: number): string {
  const m = Math.floor(sec / 60);
  const s = sec % 60;
  return `${m}:${String(s).padStart(2, '0')}`;
}

function wrClass(wr: number): string {
  if (wr >= 0.7) return 'hot';
  if (wr >= 0.5) return 'mid';
  return 'cold';
}

function threatLabel(tag: ThreatTag): { text: string; cls: string } {
  switch (tag) {
    case 'MUST_BAN':
      return { text: 'MUST BAN', cls: 'CRITICAL' };
    case 'FEARLESS_TARGET':
      return { text: 'FEARLESS TARGET', cls: 'ELEVATED' };
    case 'FLEX_THREAT':
      return { text: 'FLEX', cls: 'STABLE' };
    case 'COMFORT_POCKET':
      return { text: 'COMFORT', cls: 'STABLE' };
    default:
      return { text: 'STD', cls: 'STABLE' };
  }
}

function GoldTimelineChart({
  games,
  selectedGameIdx,
  onSelectGame,
}: {
  games: GameRecord[];
  selectedGameIdx: number;
  onSelectGame: (idx: number) => void;
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  const game = games[selectedGameIdx] ?? games[0];
  if (!game) return null;

  const width = 620;
  const height = 228;
  const padL = 52;
  const padR = 20;
  const padT = 22;
  const padB = 30;
  const plotW = width - padL - padR;
  const plotH = height - padT - padB;

  const points = game.timeline;
  const maxAbs = Math.max(
    3000,
    ...points.map((p) => Math.abs(p.blue_gold_diff)),
  );
  const yBound = Math.ceil(maxAbs / 2000) * 2000;

  const xAt = (idx: number) =>
    padL + (points.length > 1 ? (idx / (points.length - 1)) * plotW : plotW / 2);
  const yAt = (val: number) => padT + ((yBound - val) / (2 * yBound)) * plotH;
  const yZero = yAt(0);

  const coords = points.map((p, idx) => ({ x: xAt(idx), y: yAt(p.blue_gold_diff), p }));
  const linePath = coords
    .map((c, idx) => `${idx === 0 ? 'M' : 'L'} ${c.x.toFixed(1)} ${c.y.toFixed(1)}`)
    .join(' ');
  const areaPath = `${linePath} L ${coords[coords.length - 1].x.toFixed(1)} ${yZero.toFixed(1)} L ${coords[0].x.toFixed(1)} ${yZero.toFixed(1)} Z`;

  const lastDiff = points[points.length - 1]?.blue_gold_diff ?? 0;
  const areaFill = lastDiff >= 0 ? 'rgba(56, 189, 248, 0.2)' : 'rgba(244, 63, 94, 0.2)';
  const strokeColor = lastDiff >= 0 ? '#38bdf8' : '#fb7185';
  const activePoint = hoverIdx !== null ? coords[hoverIdx] : coords[coords.length - 1];

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <div
        style={{
          display: 'flex',
          flexWrap: 'wrap',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: 8,
        }}
      >
        <div>
          <h3 style={{ fontSize: 13.5, fontWeight: 700 }}>
            Gold Differential &amp; Objective Tempo Timeline
          </h3>
          <div style={{ fontSize: 11.5, color: 'var(--text-secondary)', marginTop: 2 }}>
            <span style={{ color: 'var(--blue)', fontWeight: 700 }}>{game.blue_team}</span> (Blue,
            above 0) vs{' '}
            <span style={{ color: 'var(--red)', fontWeight: 700 }}>{game.red_team}</span> (Red,
            below 0) · Winner:{' '}
            <strong className="mono">
              {game.winner === 'blue' ? game.blue_team : game.red_team}
            </strong>{' '}
            ({fmtDuration(game.duration_sec)})
          </div>
        </div>

        <div style={{ display: 'flex', gap: 4 }}>
          {games.map((g, idx) => (
            <button
              key={g.game_number}
              type="button"
              className={`filter-chip ${selectedGameIdx === idx ? 'active' : ''}`}
              onClick={() => onSelectGame(idx)}
            >
              G{g.game_number}
            </button>
          ))}
        </div>
      </div>

      <svg
        width="100%"
        viewBox={`0 0 ${width} ${height}`}
        style={{
          background: '#080c13',
          borderRadius: 8,
          border: '1px solid var(--border-subtle)',
          display: 'block',
        }}
        role="img"
        aria-label="Game gold differential chart"
        onMouseLeave={() => setHoverIdx(null)}
      >
        {[-yBound, -yBound / 2, 0, yBound / 2, yBound].map((tick) => {
          const y = yAt(tick);
          return (
            <g key={tick}>
              <line
                x1={padL}
                y1={y}
                x2={width - padR}
                y2={y}
                stroke={tick === 0 ? 'rgba(255,255,255,0.22)' : 'rgba(255,255,255,0.06)'}
                strokeDasharray={tick === 0 ? undefined : '3 3'}
              />
              <text
                x={padL - 8}
                y={y + 3}
                textAnchor="end"
                fill="#76859f"
                fontSize="10"
                fontFamily="JetBrains Mono, monospace"
              >
                {tick === 0 ? '0' : `${tick > 0 ? '+' : ''}${(tick / 1000).toFixed(0)}k`}
              </text>
            </g>
          );
        })}

        <path d={areaPath} fill={areaFill} />
        <path d={linePath} fill="none" stroke={strokeColor} strokeWidth="2.4" />

        {coords.map((c, idx) => (
          <g key={c.p.minute}>
            <text
              x={c.x}
              y={height - 10}
              textAnchor="middle"
              fill="#8896ae"
              fontSize="10.5"
              fontFamily="JetBrains Mono, monospace"
            >
              {c.p.minute}m
            </text>
            <circle
              cx={c.x}
              cy={c.y}
              r={hoverIdx === idx ? 5.5 : 3.8}
              fill={c.p.blue_gold_diff >= 0 ? '#38bdf8' : '#fb7185'}
              stroke="#080c13"
              strokeWidth="1.5"
            />
            <rect
              x={c.x - 28}
              y={padT}
              width={56}
              height={plotH}
              fill="transparent"
              style={{ cursor: 'crosshair' }}
              onMouseEnter={() => setHoverIdx(idx)}
            />
          </g>
        ))}

        {activePoint && (
          <g>
            <line
              x1={activePoint.x}
              y1={padT}
              x2={activePoint.x}
              y2={padT + plotH}
              stroke="rgba(255,255,255,0.18)"
              strokeDasharray="2 3"
            />
          </g>
        )}
      </svg>

      {activePoint && (
        <div
          style={{
            display: 'flex',
            flexWrap: 'wrap',
            justifyContent: 'space-between',
            gap: 10,
            padding: '8px 10px',
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: 8,
            fontSize: 11.5,
          }}
        >
          <span className="mono" style={{ color: '#fbbf24', fontWeight: 700 }}>
            @{activePoint.p.minute}:00 SNAPSHOT
          </span>
          <span className="mono">
            Gold Diff ({game.blue_team}):{' '}
            <strong
              style={{
                color: activePoint.p.blue_gold_diff >= 0 ? 'var(--blue)' : 'var(--red)',
              }}
            >
              {activePoint.p.blue_gold_diff >= 0 ? '+' : ''}
              {activePoint.p.blue_gold_diff}g
            </strong>
          </span>
          <span className="mono" style={{ color: 'var(--text-secondary)' }}>
            Grubs: {activePoint.p.blue_grubs}–{activePoint.p.red_grubs}
          </span>
          <span className="mono" style={{ color: 'var(--text-secondary)' }}>
            Drakes: {activePoint.p.blue_dragons}–{activePoint.p.red_dragons}
          </span>
          <span className="mono" style={{ color: 'var(--text-secondary)' }}>
            Barons: {activePoint.p.blue_barons}–{activePoint.p.red_barons}
          </span>
        </div>
      )}

      {/* Key Objective Event Markers */}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 5 }}>
        {game.events.map((e, i) => (
          <div
            key={i}
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 10,
              padding: '6px 9px',
              background: 'var(--bg-card)',
              borderRadius: 6,
              border: '1px solid var(--border-subtle)',
              fontSize: 11.5,
            }}
          >
            <span className="mono" style={{ color: 'var(--text-muted)', minWidth: 32 }}>
              {e.minute}:00
            </span>
            <span
              className="mono"
              style={{
                fontSize: 10,
                fontWeight: 700,
                padding: '1px 6px',
                borderRadius: 4,
                background: e.side === 'blue' ? 'var(--blue-dim)' : 'var(--red-dim)',
                color: e.side === 'blue' ? 'var(--blue)' : 'var(--red)',
              }}
            >
              {e.side === 'blue' ? game.blue_team : game.red_team}
            </span>
            <strong style={{ whiteSpace: 'nowrap' }}>{e.kind}</strong>
            <span style={{ color: 'var(--text-secondary)' }}>{e.detail}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

export function ScoutingDossier({ dossier, champMap }: ScoutingDossierProps) {
  const [selectedSide, setSelectedSide] = useState<'b' | 'a'>('b');
  const [selectedGameIdx, setSelectedGameIdx] = useState(0);

  const activeDossier: TeamDossier =
    selectedSide === 'b' ? dossier.team_b : dossier.team_a;
  const { team, kpis, coach_brief, fearless_vulnerabilities } = activeDossier;

  const vulnMap = useMemo(() => {
    const m = new Map<string, (typeof fearless_vulnerabilities)[number]>();
    for (const v of fearless_vulnerabilities) {
      m.set(v.player_handle, v);
    }
    return m;
  }, [fearless_vulnerabilities]);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      {/* Dossier Header & Team Toggle */}
      <div className="panel" style={{ padding: '12px 16px' }}>
        <div className="draft-toolbar">
          <div>
            <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
              <h2 style={{ fontSize: 16, fontWeight: 700 }}>
                {team.name} ({team.code}) — Coaching Scouting Dossier
              </h2>
              <span className="brand-badge">{team.region}</span>
              <span className="mono" style={{ fontSize: 11, color: 'var(--text-muted)' }}>
                Patch {dossier.summary.patch} · {dossier.summary.format}
              </span>
            </div>
            <div style={{ fontSize: 12, color: 'var(--text-secondary)', marginTop: 3 }}>
              {dossier.summary.tournament} ({dossier.summary.team_a_code}{' '}
              {dossier.summary.score_a}–{dossier.summary.score_b} {dossier.summary.team_b_code})
            </div>
          </div>

          <div className="toolbar-group">
            <button
              type="button"
              className={`btn ${selectedSide === 'b' ? 'btn-blue' : 'btn-ghost'}`}
              onClick={() => setSelectedSide('b')}
            >
              Scout {dossier.team_b.team.code} ({dossier.team_b.team.name})
            </button>
            <button
              type="button"
              className={`btn ${selectedSide === 'a' ? 'btn-blue' : 'btn-ghost'}`}
              onClick={() => setSelectedSide('a')}
            >
              Audit {dossier.team_a.team.code} ({dossier.team_a.team.name})
            </button>
          </div>
        </div>
      </div>

      {/* 5 Macro KPI Cards */}
      <div className="kpi-grid">
        <div className="kpi-card">
          <span className="section-label">Gold Diff @15m</span>
          <span
            className="kpi-value"
            style={{ color: kpis.gold_diff_15_avg >= 0 ? '#34d399' : 'var(--red)' }}
          >
            {kpis.gold_diff_15_avg >= 0 ? '+' : ''}
            {Math.round(kpis.gold_diff_15_avg)}g
          </span>
          <span className="kpi-sub">
            Ahead @15m Win Conv:{' '}
            <strong className="mono">{kpis.gold_lead_15_win_rate.toFixed(0)}%</strong>
          </span>
        </div>

        <div className="kpi-card">
          <span className="section-label">First Voidgrubs</span>
          <span className="kpi-value" style={{ color: 'var(--blue)' }}>
            {kpis.first_grubs_rate.toFixed(0)}%
          </span>
          <span className="kpi-sub">
            Win Conversion:{' '}
            <strong className="mono">{kpis.first_grubs_win_conversion.toFixed(0)}%</strong>
          </span>
        </div>

        <div className="kpi-card">
          <span className="section-label">First Dragon</span>
          <span className="kpi-value" style={{ color: '#fbbf24' }}>
            {kpis.first_dragon_rate.toFixed(0)}%
          </span>
          <span className="kpi-sub">
            Win Conv: <strong className="mono">{kpis.first_dragon_win_conversion.toFixed(0)}%</strong>{' '}
            · Baron <strong className="mono">{kpis.baron_control_rate.toFixed(0)}%</strong>
          </span>
        </div>

        <div className="kpi-card">
          <span className="section-label">Side Winrate Split</span>
          <span className="kpi-value">
            <span style={{ color: 'var(--blue)' }}>{kpis.blue_side_win_rate.toFixed(0)}%</span>
            <span style={{ color: 'var(--text-muted)', fontSize: 15 }}> / </span>
            <span style={{ color: 'var(--red)' }}>{kpis.red_side_win_rate.toFixed(0)}%</span>
          </span>
          <span className="kpi-sub">
            Blue / Red · Avg Game{' '}
            <strong className="mono">{kpis.avg_game_duration_min.toFixed(1)}m</strong>
          </span>
        </div>

        <div className="kpi-card">
          <span className="section-label">JG Proximity @10m</span>
          <span className="kpi-value" style={{ fontSize: 19 }}>
            {kpis.jg_prox_top_10m.toFixed(0)}% Top · {kpis.jg_prox_bot_10m.toFixed(0)}% Bot
          </span>
          <span className="kpi-sub">
            Vision Tempo:{' '}
            <strong className="mono">{kpis.vision_score_per_min.toFixed(2)} / min</strong>
          </span>
        </div>
      </div>

      {/* Gold Diff SVG Chart + Coach Executive Brief */}
      <div className="dossier-two-col">
        <section className="panel">
          <GoldTimelineChart
            games={dossier.games}
            selectedGameIdx={selectedGameIdx}
            onSelectGame={setSelectedGameIdx}
          />
        </section>

        <section className="panel" style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          <div>
            <span className="section-label">Automated Coach Brief</span>
            <h3 style={{ fontSize: 14, fontWeight: 700, marginTop: 3 }}>
              Actionable Scouting Priorities vs {team.code}
            </h3>
            <ul className="brief-list">
              {coach_brief.map((bullet, idx) => (
                <li key={idx} className="brief-item">
                  {bullet}
                </li>
              ))}
            </ul>
          </div>

          <div>
            <span className="section-label">Game 4 Fearless Depletion Audit</span>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 6, marginTop: 8 }}>
              {fearless_vulnerabilities.map((v) => (
                <div
                  key={v.player_handle}
                  className="card"
                  style={{
                    padding: '8px 10px',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'space-between',
                    gap: 8,
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <span className="role-chip">
                      <RoleIcon role={v.role} size={11} />
                      {v.role}
                    </span>
                    <strong style={{ fontSize: 12.5 }}>{v.player_handle}</strong>
                    <span style={{ fontSize: 11.5, color: 'var(--text-secondary)' }}>
                      {v.locked_out_count} locked · {v.viable_comfort_count} comfort left
                    </span>
                  </div>
                  <span className={`risk-pill ${v.risk_level}`}>{v.risk_level}</span>
                </div>
              ))}
            </div>
          </div>
        </section>
      </div>

      {/* Per-Player Champion Pool Heat Table */}
      <section className="panel">
        <div style={{ marginBottom: 10 }}>
          <span className="section-label">Roster Champion Mastery Matrix</span>
          <h3 style={{ fontSize: 14, fontWeight: 700, marginTop: 2 }}>
            {team.name} — Per-Player Champion Pool &amp; Threat Classification
          </h3>
        </div>

        <div style={{ overflowX: 'auto' }}>
          <table className="heat-table">
            <thead>
              <tr>
                <th>Player</th>
                <th>KDA / KP</th>
                <th>GD@15</th>
                <th>G4 Risk</th>
                <th>Champion Pool (Games · WR% · KDA · Threat)</th>
              </tr>
            </thead>
            <tbody>
              {team.players.map((p) => {
                const vuln = vulnMap.get(p.handle);
                return (
                  <tr key={p.id}>
                    <td>
                      <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                        <span className="role-chip">
                          <RoleIcon role={p.role} size={11} />
                          {p.role}
                        </span>
                        <strong style={{ fontSize: 13 }}>{p.handle}</strong>
                      </div>
                    </td>
                    <td className="mono" style={{ whiteSpace: 'nowrap' }}>
                      {p.kda_avg.toFixed(1)} · {Math.round(p.kill_participation * 100)}%
                    </td>
                    <td
                      className="mono"
                      style={{
                        color: p.gold_diff_15_avg >= 0 ? '#34d399' : 'var(--red)',
                        whiteSpace: 'nowrap',
                      }}
                    >
                      {p.gold_diff_15_avg >= 0 ? '+' : ''}
                      {p.gold_diff_15_avg}g
                    </td>
                    <td>
                      <span className={`risk-pill ${vuln?.risk_level ?? 'STABLE'}`}>
                        {vuln?.risk_level ?? 'STABLE'}
                      </span>
                    </td>
                    <td>
                      <div className="pool-pills">
                        {p.champion_pool.map((st) => {
                          const champ = champMap.get(st.champion_id);
                          const threat = threatLabel(st.threat_tag);
                          return (
                            <div key={st.champion_id} className="pool-stat-chip">
                              <ChampEmblem
                                champion={champ}
                                fallbackId={st.champion_id}
                                size="sm"
                              />
                              <div>
                                <div
                                  style={{
                                    display: 'flex',
                                    alignItems: 'center',
                                    gap: 5,
                                    fontWeight: 600,
                                  }}
                                >
                                  <span>{st.champion_name}</span>
                                  <span className={`wr-badge ${wrClass(st.win_rate)}`}>
                                    {Math.round(st.win_rate * 100)}%
                                  </span>
                                </div>
                                <div
                                  className="mono"
                                  style={{ fontSize: 10, color: 'var(--text-muted)' }}
                                >
                                  {st.games}g · {st.kda.toFixed(1)} KDA · {threat.text}
                                </div>
                              </div>
                            </div>
                          );
                        })}
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </section>

      {/* Series Historical Bo5 Draft Ledger */}
      <section className="panel">
        <span className="section-label">Bo5 Hard Fearless Game Log</span>
        <h3 style={{ fontSize: 14, fontWeight: 700, marginTop: 2, marginBottom: 10 }}>
          Series Draft Progression (Zero Repeated Picks Across Games 1–{dossier.games.length})
        </h3>
        <div style={{ overflowX: 'auto' }}>
          <table className="heat-table">
            <thead>
              <tr>
                <th>Game</th>
                <th>Winner</th>
                <th>Blue Composition</th>
                <th>Red Composition</th>
                <th>Duration</th>
              </tr>
            </thead>
            <tbody>
              {dossier.games.map((g) => (
                <tr key={g.game_number}>
                  <td className="mono" style={{ fontWeight: 700 }}>
                    G{g.game_number}
                  </td>
                  <td>
                    <span
                      className="mono"
                      style={{
                        fontWeight: 700,
                        color: g.winner === 'blue' ? 'var(--blue)' : 'var(--red)',
                      }}
                    >
                      {g.winner === 'blue' ? g.blue_team : g.red_team}
                    </span>
                  </td>
                  <td>
                    <span style={{ color: 'var(--blue)', fontWeight: 700, marginRight: 6 }}>
                      {g.blue_team}:
                    </span>
                    {g.blue_picks.map((p) => champMap.get(p.champion_id)?.name ?? p.champion_id).join(', ')}
                  </td>
                  <td>
                    <span style={{ color: 'var(--red)', fontWeight: 700, marginRight: 6 }}>
                      {g.red_team}:
                    </span>
                    {g.red_picks.map((p) => champMap.get(p.champion_id)?.name ?? p.champion_id).join(', ')}
                  </td>
                  <td className="mono">{fmtDuration(g.duration_sec)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}
