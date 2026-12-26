import { useEffect, useMemo, useRef, useState } from 'react';
import type {
  Champion,
  DraftEvaluation,
  DraftState,
  Recommendation,
  Role,
  SeriesDossier,
  Side,
} from '../api/client';
import { buildMarkdownBrief } from '../brief';
import { range, sentenceCase, signed } from '../format';
import { ChampEmblem } from './ChampEmblem';
import { CompositionChart } from './CompositionChart';
import { RoleIcon } from './RoleIcon';
import { SidePanel } from './SidePanel';

const ROLES: Role[] = ['TOP', 'JGL', 'MID', 'BOT', 'SUP'];

const SCENARIOS = [
  { preset: 'game1-fresh', game: 1, label: 'Game 1' },
  { preset: 'game3-adaptation', game: 3, label: 'Game 3' },
  { preset: 'game4-squeeze', game: 4, label: 'Game 4 Fearless squeeze' },
  { preset: 'game5-silver-scrapes', game: 5, label: 'Game 5' },
];

interface DraftRoomProps {
  dossier: SeriesDossier;
  champions: Champion[];
  champMap: Map<string, Champion>;
  draftState: DraftState;
  evaluation: DraftEvaluation;
  busy: boolean;
  error: string | null;
  canUndo: boolean;
  onDismissError: () => void;
  onSelectPreset: (preset: string) => void;
  onApplyChampion: (championId: string) => void;
  onAutoStep: () => void;
  onSimToEnd: () => void;
  onUndo: () => void;
}

function downloadFile(content: string, type: string, name: string) {
  const url = URL.createObjectURL(new Blob([content], { type: `${type};charset=utf-8` }));
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  a.click();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // navigator.clipboard is undefined on plain http, e.g. a LAN address
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.readOnly = true;
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    try {
      return document.execCommand('copy');
    } catch {
      return false;
    } finally {
      ta.remove();
    }
  }
}

export function DraftRoom({
  dossier,
  champions,
  champMap,
  draftState,
  evaluation,
  busy,
  error,
  canUndo,
  onDismissError,
  onSelectPreset,
  onApplyChampion,
  onAutoStep,
  onSimToEnd,
  onUndo,
}: DraftRoomProps) {
  const [exported, setExported] = useState<{ kind: 'json' | 'md'; text: string } | null>(null);
  const exportTimer = useRef(0);
  useEffect(() => () => window.clearTimeout(exportTimer.current), []);

  const showExported = (kind: 'json' | 'md', text: string) => {
    window.clearTimeout(exportTimer.current);
    setExported({ kind, text });
    exportTimer.current = window.setTimeout(() => setExported(null), 2400);
  };

  const fileStem = `draftforge-${draftState.series_id}-game${draftState.game_number}`;

  const exportJson = () => {
    const payload = {
      tool: 'DraftForge',
      exported_at: new Date().toISOString(),
      data_mode: dossier.data_mode,
      series: dossier.summary,
      draft_state: draftState,
      evaluation,
      macro_kpis: { team_a: dossier.team_a.kpis, team_b: dossier.team_b.kpis },
    };
    downloadFile(JSON.stringify(payload, null, 2), 'application/json', `${fileStem}.json`);
    showExported('json', 'Downloaded');
  };

  const copyBrief = async () => {
    const markdown = buildMarkdownBrief(dossier, draftState, evaluation, champMap);
    if (await copyText(markdown)) {
      showExported('md', 'Copied');
    } else {
      downloadFile(markdown, 'text/markdown', `${fileStem}-brief.md`);
      showExported('md', 'Saved as a file');
    }
  };

  const lockedBefore = (game: number) =>
    dossier.games
      .filter((g) => g.game_number < game)
      .reduce((n, g) => n + g.blue_picks.length + g.red_picks.length, 0);

  const { blue_win_prob_low: low, blue_win_prob_high: high, weight_variants: variants } = evaluation;
  const tolerance = Math.round(evaluation.weight_tolerance * 100);
  const favored = low > 50 ? draftState.blue_team : high < 50 ? draftState.red_team : null;
  const top = evaluation.recommendations[0];
  const turn = evaluation.current_turn;
  const actingTeam = turn?.side === 'red' ? draftState.red_team : draftState.blue_team;
  const teamName = (code: string) =>
    dossier.team_a.team.code === code ? dossier.team_a.team.name : dossier.team_b.team.name;
  const b = evaluation.breakdown;
  const factors = [
    ['Meta', b.base_meta_delta],
    ['Matchup', b.matchup_delta],
    ['Synergy', b.synergy_delta],
    ['Mastery', b.mastery_delta],
    ['Pool squeeze', b.fearless_squeeze_delta],
  ] as const;

  return (
    <div className="stack" aria-busy={busy}>
      <div className="draft-toolbar">
        <div className="btn-row" role="group" aria-label="Scenario">
          {SCENARIOS.map((s) => (
            <button
              key={s.preset}
              type="button"
              className="btn"
              aria-pressed={draftState.game_number === s.game}
              onClick={() => onSelectPreset(s.preset)}
              disabled={busy}
            >
              {s.label}
              <span className="num small muted">{lockedBefore(s.game)} locked</span>
            </button>
          ))}
        </div>

        <div className="btn-row">
          <button type="button" className="btn" onClick={onUndo} disabled={!canUndo || busy}>
            Undo
          </button>
          <button
            type="button"
            className="btn"
            onClick={onSimToEnd}
            disabled={evaluation.is_complete || busy}
          >
            Simulate to end
          </button>
          <button type="button" className="btn" onClick={exportJson}>
            {exported?.kind === 'json' ? exported.text : 'Export JSON'}
          </button>
          <button type="button" className="btn" onClick={copyBrief}>
            {exported?.kind === 'md' ? exported.text : 'Copy Markdown brief'}
          </button>
          <button
            type="button"
            className="btn btn-primary"
            onClick={onAutoStep}
            disabled={evaluation.is_complete || busy}
          >
            {top && turn ? `${turn.action === 'ban' ? 'Ban' : 'Pick'} ${top.champion_name}` : 'Draft complete'}
          </button>
          <span className="sr-only" role="status">
            {exported?.text}
          </span>
        </div>
      </div>

      {error && (
        <div className="notice" role="alert">
          <span>{error}</span>
          <button type="button" className="btn" onClick={onDismissError}>
            Dismiss
          </button>
        </div>
      )}

      {evaluation.data_warning && (
        <div className="notice" role="status">
          <span>{evaluation.data_warning}</span>
        </div>
      )}

      <section className="panel" aria-label="Win probability">
        <div className="winprob">
          <div className="team-prob">
            <span className="team-code">{draftState.blue_team}</span>
            <span className="prob-pct t-blue">{Math.round(evaluation.blue_win_prob)}%</span>
            <span className="small muted">Blue side</span>
          </div>
          <div className="winprob-center">
            <p className="turn-line">
              Game {draftState.game_number} of 5,{' '}
              {turn ? (
                <>
                  <span className={`t-${turn.side}`}>{actingTeam}</span> to {turn.action}, slot {slotName(turn.label)}
                </>
              ) : (
                'draft complete'
              )}
            </p>
            <div className="prob-bar" aria-hidden="true">
              <div className="prob-bar-fill" style={{ width: `${evaluation.blue_win_prob}%` }} />
              <div className="prob-range" style={{ left: `${low}%`, width: `${high - low}%` }} />
            </div>
            <p className="range-line small muted">
              {draftState.blue_team} <span className="num">{range(low, high)}</span> if every weight
              is up to {tolerance}% off
            </p>
          </div>
          <div className="team-prob red">
            <span className="team-code">{draftState.red_team}</span>
            <span className="prob-pct t-red">{100 - Math.round(evaluation.blue_win_prob)}%</span>
            <span className="small muted">Red side</span>
          </div>
        </div>

        <div className="factors">
          <span>Points for {draftState.blue_team} vs 50%:</span>
          {factors.map(([label, value]) => (
            <span key={label}>
              {label}
              <span className="num">{signed(value)}</span>
            </span>
          ))}
          <span className="factors-lock">
            Fearless locked
            <span className="num">
              {evaluation.globally_locked.length}/{champions.length}
            </span>
          </span>
        </div>
      </section>

      <section className="panel board-strip" aria-label="Current board">
        <BoardRow
          side="blue"
          code={draftState.blue_team}
          picks={draftState.blue_picks}
          bans={draftState.blue_bans}
          champMap={champMap}
        />
        <BoardRow
          side="red"
          code={draftState.red_team}
          picks={draftState.red_picks}
          bans={draftState.red_bans}
          champMap={champMap}
        />
      </section>

      <div className="draft-grid">
        <SidePanel
          side="blue"
          teamName={teamName(draftState.blue_team)}
          draftState={draftState}
          evaluation={evaluation}
          champMap={champMap}
        />

        <div className="stack center-stack">
          <section className="panel" aria-labelledby="rec-title">
            {turn ? (
              <>
                <div className="panel-head">
                  <h2 id="rec-title">
                    Top {turn.action}s for {actingTeam}
                  </h2>
                  <p>
                    Select a row to apply it.{' '}
                    <span className="num">{evaluation.legal_champions.length}</span> legal champions
                  </p>
                </div>
                {top && (
                  <p className="rec-stability">
                    {turn.action === 'pick'
                      ? 'Ranked by win points, plus up to 4.5 for shrinking the opposing pool.'
                      : 'Ranked by win points and what the ban denies, plus up to 6.5 for shrinking the opposing pool.'}{' '}
                    {top.champion_name} ranks first in{' '}
                    <span className="num">
                      {top.first_in} of {variants}
                    </span>{' '}
                    checks with the model weights moved {tolerance}% up or down.
                  </p>
                )}
                <div className="rec-list">
                  {evaluation.recommendations.map((rec) => (
                    <RecommendationRow
                      key={rec.champion_id}
                      rec={rec}
                      variants={variants}
                      champion={champMap.get(rec.champion_id)}
                      disabled={busy}
                      onApply={() => onApplyChampion(rec.champion_id)}
                    />
                  ))}
                </div>
              </>
            ) : (
              <>
                <div className="panel-head">
                  <h2 id="rec-title">
                    {favored ? `${favored} favored after draft` : 'Too close to call after draft'}
                  </h2>
                </div>
                <p className="muted">
                  All 20 actions are in. Load another game above, or undo to try a different line.
                </p>
              </>
            )}
          </section>

          <ChampionPicker
            champions={champions}
            evaluation={evaluation}
            busy={busy}
            onApply={onApplyChampion}
          />

          <CompositionChart
            blue={evaluation.blue_radar}
            red={evaluation.red_radar}
            blueCode={draftState.blue_team}
            redCode={draftState.red_team}
          />
        </div>

        <SidePanel
          side="red"
          teamName={teamName(draftState.red_team)}
          draftState={draftState}
          evaluation={evaluation}
          champMap={champMap}
        />
      </div>

      <section className="panel" aria-labelledby="lockout-title">
        <div className="panel-head">
          <h2 id="lockout-title">Global lockout tray</h2>
          <p>
            <span className="num">{evaluation.globally_locked.length}</span> champions locked for
            both teams until the series ends
          </p>
        </div>
        {draftState.prior_games.length === 0 ? (
          <p className="muted">
            Nothing is locked in Game 1. Load Game 3, 4 or 5 to see earlier picks removed from the
            pool.
          </p>
        ) : (
          <div className="lockout-grid">
            {draftState.prior_games.map((pg) => (
              <div key={pg.game_number}>
                <h3>Game {pg.game_number}</h3>
                <p>
                  {[...pg.blue_picks, ...pg.red_picks]
                    .map((id) => champMap.get(id)?.name ?? id)
                    .join(', ')}
                </p>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

function BoardRow({
  side,
  code,
  picks,
  bans,
  champMap,
}: {
  side: Side;
  code: string;
  picks: string[];
  bans: string[];
  champMap: Map<string, Champion>;
}) {
  const names = (ids: string[]) => ids.map((id) => champMap.get(id)?.name ?? id).join(', ') || 'None';
  return (
    <div>
      <strong className={`t-${side}`}>{code}</strong>
      <p>Picks: {names(picks)}</p>
      <p className="muted">Bans: {names(bans)}</p>
    </div>
  );
}

function RecommendationRow({
  rec,
  variants,
  champion,
  disabled,
  onApply,
}: {
  rec: Recommendation;
  variants: number;
  champion?: Champion;
  disabled: boolean;
  onApply: () => void;
}) {
  const metrics = [
    ['Win, pts', signed(rec.delta_win_prob)],
    ['Squeeze /100', rec.pool_squeeze_score.toFixed(0)],
    ['Counter, pts', signed(rec.counter_edge)],
    ['In top 5', `${rec.top5_in}/${variants}`],
  ];
  return (
    <button type="button" className="rec-row" onClick={onApply} disabled={disabled}>
      <span className="num muted">{rec.rank}</span>
      <ChampEmblem champion={champion} fallbackId={rec.champion_id} />
      <span>
        <span className="rec-name">
          <strong>{rec.champion_name}</strong>
          <span className="role">
            <RoleIcon role={rec.primary_role} size={12} />
            {rec.primary_role}
          </span>
          <span className="small muted">{rec.tags.slice(0, 3).map(sentenceCase).join(', ')}</span>
        </span>
        <span className="rec-why">{rec.rationale}</span>
      </span>
      <span className="rec-metrics">
        {metrics.map(([label, value]) => (
          <span key={label}>
            <span className="small muted">{label}</span>
            <span className="num">{value}</span>
          </span>
        ))}
      </span>
    </button>
  );
}

function ChampionPicker({
  champions,
  evaluation,
  busy,
  onApply,
}: {
  champions: Champion[];
  evaluation: DraftEvaluation;
  busy: boolean;
  onApply: (championId: string) => void;
}) {
  const [role, setRole] = useState<'ALL' | Role>('ALL');
  const [search, setSearch] = useState('');

  const tiles = useMemo(() => {
    const locked = new Set(evaluation.globally_locked);
    const used = new Set(evaluation.unavailable_current);
    const legal = new Set(evaluation.legal_champions);
    const q = search.trim().toLowerCase();

    const blockReason = (id: string) => {
      if (locked.has(id)) return 'Fearless locked';
      if (used.has(id)) return 'Used this game';
      if (!legal.has(id) && !evaluation.is_complete) return 'Role filled';
      return null;
    };
    const order = (id: string) => (legal.has(id) ? 0 : locked.has(id) ? 2 : 1);

    return champions
      .filter((c) => role === 'ALL' || c.roles.includes(role))
      .filter((c) => !q || c.name.toLowerCase().includes(q) || c.id.includes(q))
      .sort((x, y) => order(x.id) - order(y.id) || y.pick_presence - x.pick_presence)
      .map((champion) => ({
        champion,
        blocked: blockReason(champion.id),
        legal: legal.has(champion.id),
      }));
  }, [champions, evaluation, role, search]);

  return (
    <section className="panel" aria-labelledby="pool-title">
      <div className="panel-head">
        <h2 id="pool-title">Champion pool</h2>
      </div>
      <div className="picker-controls">
        <div className="btn-row role-filters" role="group" aria-label="Filter by role">
          {(['ALL', ...ROLES] as const).map((r) => (
            <button
              key={r}
              type="button"
              className="btn"
              aria-pressed={role === r}
              onClick={() => setRole(r)}
            >
              {r === 'ALL' ? (
                'All'
              ) : (
                <>
                  <RoleIcon role={r} size={13} />
                  {r}
                </>
              )}
            </button>
          ))}
        </div>
        <input
          type="search"
          className="search-input"
          aria-label="Search champions"
          placeholder="Search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
        />
      </div>

      {tiles.length === 0 ? (
        <p className="muted">No champions match. Clear the search or choose another role.</p>
      ) : (
        <div className="champ-grid" tabIndex={0} role="group" aria-label="Champions">
          {tiles.map(({ champion: c, blocked, legal }) => (
            <button
              key={c.id}
              type="button"
              className={`champ-tile ${blocked ? 'blocked' : ''}`}
              disabled={busy || evaluation.is_complete || !legal}
              onClick={() => onApply(c.id)}
            >
              <ChampEmblem champion={c} fallbackId={c.id} size="sm" />
              <span>
                <span className="champ-name">{c.name}</span>
                <span className="champ-sub">
                  {blocked ?? `${c.roles.join('/')}, ${damageLabel(c.damage)}`}
                </span>
              </span>
            </button>
          ))}
        </div>
      )}
    </section>
  );
}

// "B-BAN 1" and "B2 PICK" both become "B1" / "B2".
function slotName(label: string): string {
  return label.replace('-BAN ', '').replace(' PICK', '');
}

function damageLabel(damage: Champion['damage']): string {
  return damage === 'HYBRID' ? 'mixed' : damage;
}
