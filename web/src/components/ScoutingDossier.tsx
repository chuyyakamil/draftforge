import { useState } from 'react';
import type { Champion, RolePick, SeriesDossier } from '../api/client';
import { rate, sentenceCase, signed } from '../format';
import { ChampEmblem } from './ChampEmblem';
import { formatDuration, GoldTimeline } from './GoldTimeline';
import { RoleIcon } from './RoleIcon';

interface ScoutingDossierProps {
  dossier: SeriesDossier;
  champMap: Map<string, Champion>;
}

function Risk({ level }: { level: string }) {
  const tone = level === 'CRITICAL' ? 't-warn' : level === 'STABLE' ? 'muted' : '';
  return <span className={tone}>{sentenceCase(level)}</span>;
}

export function ScoutingDossier({ dossier, champMap }: ScoutingDossierProps) {
  const [scouted, setScouted] = useState<'team_a' | 'team_b'>('team_b');
  const [gameIdx, setGameIdx] = useState(0);
  const { summary, games } = dossier;
  const { team, kpis, coach_brief, fearless_vulnerabilities } = dossier[scouted];
  const hasTelemetry = kpis.telemetry_games > 0;
  const pct = (v: number) => `${v.toFixed(0)}%`;
  const riskFor = (handle: string) =>
    fearless_vulnerabilities.find((v) => v.player_handle === handle)?.risk_level;
  const champNames = (picks: RolePick[]) =>
    picks.map((p) => champMap.get(p.champion_id)?.name ?? p.champion_id).join(', ');

  return (
    <div className="stack">
      <div className="draft-toolbar">
        <div>
          <h2>
            {team.name} <span className="muted">{team.region}</span>
          </h2>
          <p className="small muted">
            {summary.tournament}, {summary.team_a_code} {summary.score_a}-{summary.score_b}{' '}
            {summary.team_b_code}, patch {summary.patch}
          </p>
        </div>
        <div className="btn-row" role="group" aria-label="Team to scout">
          {(['team_b', 'team_a'] as const).map((key) => (
            <button
              key={key}
              type="button"
              className="btn"
              aria-pressed={scouted === key}
              onClick={() => setScouted(key)}
            >
              Scout {dossier[key].team.code}
            </button>
          ))}
        </div>
      </div>

      <div className="kpi-grid">
        <div className="kpi">
          <div className="label">Gold@15, average</div>
          <div className="kpi-value">{hasTelemetry ? signed(kpis.gold_diff_15_avg, 0) : 'n/a'}</div>
          <div className="small muted">
            Wins <span className="num">{rate(kpis.gold_lead_15_win_rate, kpis.gold_lead_15_wins, kpis.gold_lead_15_games)}</span> when ahead
          </div>
        </div>
        <div className="kpi">
          <div className="label">First Voidgrubs</div>
          <div className="kpi-value">{rate(kpis.first_grubs_rate, kpis.first_grubs_takes, kpis.telemetry_games)}</div>
          <div className="small muted">
            Wins <span className="num">{rate(kpis.first_grubs_win_conversion, kpis.first_grubs_wins, kpis.first_grubs_takes)}</span> of those
          </div>
        </div>
        <div className="kpi">
          <div className="label">First dragon</div>
          <div className="kpi-value">{rate(kpis.first_dragon_rate, kpis.first_dragon_takes, kpis.telemetry_games)}</div>
          <div className="small muted">
            Wins <span className="num">{rate(kpis.first_dragon_win_conversion, kpis.first_dragon_wins, kpis.first_dragon_takes)}</span>, Barons{' '}
            <span className="num">{rate(kpis.baron_control_rate, kpis.barons_taken, kpis.barons_total)}</span>
          </div>
        </div>
        <div className="kpi">
          <div className="label">Win rate, blue / red side</div>
          <div className="kpi-value">
            <span className="t-blue">{pct(kpis.blue_side_win_rate)}</span>
            <span className="muted"> / </span>
            <span className="t-red">{pct(kpis.red_side_win_rate)}</span>
          </div>
          <div className="small muted">
            Won{' '}
            <span className="num">
              {kpis.blue_side_wins}/{kpis.blue_side_games}
            </span>{' '}
            blue,{' '}
            <span className="num">
              {kpis.red_side_wins}/{kpis.red_side_games}
            </span>{' '}
            red. Average game <span className="num">{kpis.avg_game_duration_min.toFixed(1)}</span> min
          </div>
        </div>
        <div className="kpi">
          <div className="label">Jungle time by 10m, top / bot</div>
          <div className="kpi-value">
            {hasTelemetry
              ? `${pct(kpis.jg_prox_top_10m)} / ${pct(kpis.jg_prox_bot_10m)}`
              : 'n/a'}
          </div>
          <div className="small muted">
            Vision <span className="num">{hasTelemetry ? kpis.vision_score_per_min.toFixed(2) : 'n/a'}</span> per min
          </div>
        </div>
      </div>

      <div className="two-col">
        <GoldTimeline games={games} selected={gameIdx} onSelect={setGameIdx} />

        <div className="stack">
          <section className="panel" aria-labelledby="brief-title">
            <div className="panel-head">
              <h2 id="brief-title">Coach brief on {team.code}</h2>
            </div>
            <ul className="brief-list">
              {coach_brief.map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
          </section>

          <section className="panel" aria-labelledby="risk-title">
            <div className="panel-head">
              <h2 id="risk-title">Champion pools entering Game 4</h2>
            </div>
            {fearless_vulnerabilities.length === 0 && (
              <p className="muted">GRID has no champion pool history for this series.</p>
            )}
            <ul className="risk-list">
              {fearless_vulnerabilities.map((v) => (
                <li key={v.player_handle}>
                  <span className="role">
                    <RoleIcon role={v.role} size={12} />
                    {v.role}
                  </span>
                  <strong>{v.player_handle}</strong>
                  <span className="risk-detail muted">
                    <span className="num">{v.viable_comfort_count}</span> comfort left,{' '}
                    <span className="num">{v.locked_out_count}</span> locked
                  </span>
                  <Risk level={v.risk_level} />
                </li>
              ))}
            </ul>
          </section>
        </div>
      </div>

      <section className="panel" aria-labelledby="pools-title">
        <div className="panel-head">
          <h2 id="pools-title">{team.name} champion pools</h2>
          <p>Win rate, games and KDA per champion</p>
        </div>
        <table className="table stack-table pool-table">
          <thead>
            <tr>
              <th scope="col">Player</th>
              <th scope="col">KDA</th>
              <th scope="col">Kill part.</th>
              <th scope="col">Gold@15</th>
              <th scope="col">Game 4 risk</th>
              <th scope="col">Champions</th>
            </tr>
          </thead>
          <tbody>
            {team.players.map((p) => (
              <tr key={p.id}>
                <td className="wide">
                  <strong>{p.handle}</strong>{' '}
                  <span className="role">
                    <RoleIcon role={p.role} size={12} />
                    {p.role}
                  </span>
                </td>
                <td className="num" data-label="KDA">
                  {p.kda_avg.toFixed(1)}
                </td>
                <td className="num" data-label="Kill participation">
                  {Math.round(p.kill_participation * 100)}%
                </td>
                <td className="num" data-label="Gold@15">
                  {p.gold_diff_15_avg === null ? 'n/a' : signed(p.gold_diff_15_avg, 0)}
                </td>
                <td data-label="Game 4 risk">
                  {riskFor(p.handle) ? <Risk level={riskFor(p.handle) ?? ''} /> : 'n/a'}
                </td>
                <td className="wide">
                  <ul className="pool">
                    {p.champion_pool.map((st) => (
                      <li key={st.champion_id}>
                        <ChampEmblem
                          champion={champMap.get(st.champion_id)}
                          fallbackId={st.champion_id}
                          size="sm"
                        />
                        <div>
                          <div>
                            {st.champion_name}{' '}
                            <span className="num small">{Math.round(st.win_rate * 100)}%</span>
                          </div>
                          <div className="small muted">
                            <span className="num">
                              {st.games}g {st.kda.toFixed(1)}
                            </span>
                            {st.threat_tag !== 'STANDARD' && (
                              <span className={st.threat_tag === 'MUST_BAN' ? 't-warn' : ''}>
                                {' '}
                                {sentenceCase(st.threat_tag)}
                              </span>
                            )}
                          </div>
                        </div>
                      </li>
                    ))}
                  </ul>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      <section className="panel" aria-labelledby="log-title">
        <div className="panel-head">
          <h2 id="log-title">Picks by game</h2>
          <p>No champion repeats within a Hard Fearless series</p>
        </div>
        <table className="table stack-table">
          <thead>
            <tr>
              <th scope="col">Game</th>
              <th scope="col">Winner</th>
              <th scope="col">Blue side</th>
              <th scope="col">Red side</th>
              <th scope="col">Length</th>
            </tr>
          </thead>
          <tbody>
            {games.map((g) => (
              <tr key={g.game_number}>
                <td className="num" data-label="Game">
                  {g.game_number}
                </td>
                <td className={`t-${g.winner}`} data-label="Winner">
                  {g.winner === 'blue' ? g.blue_team : g.red_team}
                </td>
                <td className="wide" data-label="Blue side">
                  <span className="t-blue">{g.blue_team}</span> {champNames(g.blue_picks)}
                </td>
                <td className="wide" data-label="Red side">
                  <span className="t-red">{g.red_team}</span> {champNames(g.red_picks)}
                </td>
                <td className="num" data-label="Length">
                  {formatDuration(g.duration_sec)}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
}
