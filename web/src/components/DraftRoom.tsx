import { useMemo, useState } from 'react';
import type {
  Champion,
  CompositionRadar,
  DraftEvaluation,
  DraftState,
  Role,
  SeriesDossier,
} from '../api/client';
import { ChampEmblem } from './ChampEmblem';
import { BoltIcon, LockIcon, RoleIcon } from './RoleIcon';

const ROLES: Role[] = ['TOP', 'JGL', 'MID', 'BOT', 'SUP'];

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

function fmtSigned(val: number): string {
  const sign = val > 0 ? '+' : '';
  return `${sign}${val.toFixed(1)}%`;
}

function factorClass(val: number): string {
  if (val > 0.15) return 'pos';
  if (val < -0.15) return 'neg';
  return 'zero';
}

function tagClass(tag: string): string {
  if (tag.includes('SQUEEZE')) return 'squeeze';
  if (tag.includes('COUNTER')) return 'counter';
  if (tag.includes('COMFORT') || tag.includes('TARGET')) return 'comfort';
  return '';
}

function CompRadarChart({
  blue,
  red,
  blueCode,
  redCode,
}: {
  blue: CompositionRadar;
  red: CompositionRadar;
  blueCode: string;
  redCode: string;
}) {
  const axes: { key: keyof CompositionRadar; label: string }[] = [
    { key: 'engage', label: 'ENGAGE' },
    { key: 'frontline', label: 'FRONT' },
    { key: 'scaling', label: 'SCALE' },
    { key: 'poke', label: 'POKE' },
    { key: 'pick', label: 'PICK' },
  ];

  const cx = 110;
  const cy = 104;
  const maxR = 72;

  const pointAt = (idx: number, pct: number): [number, number] => {
    const angle = -Math.PI / 2 + (idx * 2 * Math.PI) / axes.length;
    const r = (Math.max(0, Math.min(100, pct)) / 100) * maxR;
    return [cx + Math.cos(angle) * r, cy + Math.sin(angle) * r];
  };

  const toPoly = (radar: CompositionRadar) =>
    axes
      .map((a, i) => pointAt(i, Number(radar[a.key])).map((n) => n.toFixed(1)).join(','))
      .join(' ');

  return (
    <div className="radar-split">
      <svg
        width="220"
        height="204"
        viewBox="0 0 220 204"
        role="img"
        aria-label="Team Composition Archetype Radar"
      >
        {[25, 50, 75, 100].map((ring) => {
          const pts = axes
            .map((_, i) => pointAt(i, ring).map((n) => n.toFixed(1)).join(','))
            .join(' ');
          return (
            <polygon
              key={ring}
              points={pts}
              fill="none"
              stroke="rgba(255,255,255,0.08)"
              strokeWidth="1"
            />
          );
        })}
        {axes.map((a, i) => {
          const [x2, y2] = pointAt(i, 100);
          const [lx, ly] = pointAt(i, 122);
          return (
            <g key={a.label}>
              <line
                x1={cx}
                y1={cy}
                x2={x2}
                y2={y2}
                stroke="rgba(255,255,255,0.08)"
                strokeWidth="1"
              />
              <text
                x={lx}
                y={ly}
                textAnchor="middle"
                dominantBaseline="middle"
                fill="#8896ae"
                fontSize="9.5"
                fontFamily="JetBrains Mono, monospace"
                fontWeight="600"
              >
                {a.label}
              </text>
            </g>
          );
        })}
        <polygon
          points={toPoly(red)}
          fill="rgba(244, 63, 94, 0.2)"
          stroke="#fb7185"
          strokeWidth="1.75"
        />
        <polygon
          points={toPoly(blue)}
          fill="rgba(56, 189, 248, 0.22)"
          stroke="#38bdf8"
          strokeWidth="1.75"
        />
      </svg>

      <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
          <span className="section-label">Comp Identity &amp; Damage Split</span>
          <div style={{ display: 'flex', gap: 10, fontSize: 11 }}>
            <span style={{ color: 'var(--blue)', fontWeight: 700 }}>■ {blueCode}</span>
            <span style={{ color: 'var(--red)', fontWeight: 700 }}>■ {redCode}</span>
          </div>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
          <div className="card" style={{ padding: '8px 10px' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11 }}>
              <span style={{ color: 'var(--blue)', fontWeight: 700 }}>{blueCode} DMG</span>
              <span className="mono" style={{ color: 'var(--text-secondary)' }}>
                {Math.round(blue.ap_ratio * 100)}% AP / {Math.round(blue.ad_ratio * 100)}% AD
              </span>
            </div>
            <div
              style={{
                height: 6,
                borderRadius: 99,
                overflow: 'hidden',
                display: 'flex',
                marginTop: 6,
                background: '#1e293b',
              }}
            >
              <div style={{ width: `${blue.ap_ratio * 100}%`, background: '#38bdf8' }} />
              <div style={{ width: `${blue.ad_ratio * 100}%`, background: '#f97316' }} />
            </div>
          </div>

          <div className="card" style={{ padding: '8px 10px' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11 }}>
              <span style={{ color: 'var(--red)', fontWeight: 700 }}>{redCode} DMG</span>
              <span className="mono" style={{ color: 'var(--text-secondary)' }}>
                {Math.round(red.ap_ratio * 100)}% AP / {Math.round(red.ad_ratio * 100)}% AD
              </span>
            </div>
            <div
              style={{
                height: 6,
                borderRadius: 99,
                overflow: 'hidden',
                display: 'flex',
                marginTop: 6,
                background: '#1e293b',
              }}
            >
              <div style={{ width: `${red.ap_ratio * 100}%`, background: '#38bdf8' }} />
              <div style={{ width: `${red.ad_ratio * 100}%`, background: '#f97316' }} />
            </div>
          </div>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(5, 1fr)', gap: 6 }}>
          {axes.map((a) => (
            <div
              key={a.label}
              style={{
                background: 'var(--bg-card)',
                border: '1px solid var(--border-subtle)',
                borderRadius: 6,
                padding: '5px 6px',
                textAlign: 'center',
              }}
            >
              <div className="section-label" style={{ fontSize: 9 }}>
                {a.label}
              </div>
              <div className="mono" style={{ fontSize: 11, marginTop: 2 }}>
                <span style={{ color: 'var(--blue)' }}>{Math.round(Number(blue[a.key]))}</span>
                <span style={{ color: 'var(--text-muted)' }}> / </span>
                <span style={{ color: 'var(--red)' }}>{Math.round(Number(red[a.key]))}</span>
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

function buildMarkdownScoutingBrief(
  dossier: SeriesDossier,
  draftState: DraftState,
  evaluation: DraftEvaluation,
  champMap: Map<string, Champion>,
): string {
  const cname = (id: string) => champMap.get(id)?.name ?? id;
  const blueKpis =
    dossier.team_a.team.code === draftState.blue_team
      ? dossier.team_a.kpis
      : dossier.team_b.kpis;
  const redKpis =
    dossier.team_a.team.code === draftState.red_team
      ? dossier.team_a.kpis
      : dossier.team_b.kpis;

  const lines: string[] = [
    `# DraftForge Scouting & Fearless Draft Brief`,
    ``,
    `- **Series:** ${dossier.summary.team_a_name} (${dossier.summary.team_a_code}) vs ${dossier.summary.team_b_name} (${dossier.summary.team_b_code}) · ${dossier.summary.tournament}`,
    `- **Format / Patch:** ${dossier.summary.format} · Patch ${dossier.summary.patch}`,
    `- **Active Board:** Game ${draftState.game_number} / 5 (${evaluation.is_complete ? 'Draft Complete 20/20' : `Step ${evaluation.step}/20 — ${evaluation.current_turn?.label ?? ''}`})`,
    `- **Global Fearless Lockout:** ${evaluation.globally_locked.length} champions depleted (${evaluation.fearless_depletion_pct.toFixed(1)}%)`,
    ``,
    `## Bayesian Win Probability & Factor Attribution`,
    ``,
    `| Side | Team | Projected Win% | Meta Δ | Matchup Δ | Synergy Δ | Mastery Δ | Pool Squeeze Δ |`,
    `| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |`,
    `| Blue | **${draftState.blue_team}** | **${evaluation.blue_win_prob.toFixed(1)}%** | ${fmtSigned(evaluation.breakdown.base_meta_delta)} | ${fmtSigned(evaluation.breakdown.matchup_delta)} | ${fmtSigned(evaluation.breakdown.synergy_delta)} | ${fmtSigned(evaluation.breakdown.mastery_delta)} | ${fmtSigned(evaluation.breakdown.fearless_squeeze_delta)} |`,
    `| Red | **${draftState.red_team}** | **${evaluation.red_win_prob.toFixed(1)}%** | ${fmtSigned(-evaluation.breakdown.base_meta_delta)} | ${fmtSigned(-evaluation.breakdown.matchup_delta)} | ${fmtSigned(-evaluation.breakdown.synergy_delta)} | ${fmtSigned(-evaluation.breakdown.mastery_delta)} | ${fmtSigned(-evaluation.breakdown.fearless_squeeze_delta)} |`,
    ``,
    `## Current Draft State`,
    ``,
    `- **${draftState.blue_team} Bans:** ${draftState.blue_bans.length ? draftState.blue_bans.map(cname).join(', ') : 'None'}`,
    `- **${draftState.red_team} Bans:** ${draftState.red_bans.length ? draftState.red_bans.map(cname).join(', ') : 'None'}`,
    ``,
    `| Slot | ${draftState.blue_team} (Blue) | Comfort | ${draftState.red_team} (Red) | Comfort |`,
    `| :--- | :--- | ---: | :--- | ---: |`,
  ];

  for (let i = 0; i < 5; i += 1) {
    const b = evaluation.blue_assigned[i];
    const r = evaluation.red_assigned[i];
    const bCell = b ? `${b.champion_name} (${b.role}${b.player_handle ? ` · ${b.player_handle}` : ''})` : '—';
    const bComf = b && b.comfort !== null ? `${Math.round(b.comfort * 100)}%` : '—';
    const rCell = r ? `${r.champion_name} (${r.role}${r.player_handle ? ` · ${r.player_handle}` : ''})` : '—';
    const rComf = r && r.comfort !== null ? `${Math.round(r.comfort * 100)}%` : '—';
    lines.push(`| #${i + 1} | ${bCell} | ${bComf} | ${rCell} | ${rComf} |`);
  }

  lines.push(
    ``,
    `## Composition Identity & Damage Split`,
    ``,
    `- **${draftState.blue_team}:** ${Math.round(evaluation.blue_radar.ap_ratio * 100)}% AP / ${Math.round(evaluation.blue_radar.ad_ratio * 100)}% AD · Engage ${Math.round(evaluation.blue_radar.engage)} · Frontline ${Math.round(evaluation.blue_radar.frontline)} · Scaling ${Math.round(evaluation.blue_radar.scaling)}`,
    `- **${draftState.red_team}:** ${Math.round(evaluation.red_radar.ap_ratio * 100)}% AP / ${Math.round(evaluation.red_radar.ad_ratio * 100)}% AD · Engage ${Math.round(evaluation.red_radar.engage)} · Frontline ${Math.round(evaluation.red_radar.frontline)} · Scaling ${Math.round(evaluation.red_radar.scaling)}`,
  );

  if (evaluation.recommendations.length > 0 && !evaluation.is_complete) {
    lines.push(
      ``,
      `## Top-5 Quantitative Recommendations (${evaluation.current_turn?.label ?? 'Next Action'})`,
      ``,
      `| # | Champion | Role | ΔWin% | Squeeze | Counter | Rationale |`,
      `| ---: | :--- | :--- | ---: | ---: | ---: | :--- |`,
    );
    for (const rec of evaluation.recommendations) {
      lines.push(
        `| ${rec.rank} | **${rec.champion_name}** | ${rec.primary_role} | ${rec.delta_win_prob >= 0 ? '+' : ''}${rec.delta_win_prob.toFixed(1)}% | ${rec.pool_squeeze_score.toFixed(0)} | ${rec.counter_edge >= 0 ? '+' : ''}${rec.counter_edge.toFixed(1)}% | ${rec.rationale} |`,
      );
    }
  }

  if (evaluation.pool_squeeze_alerts.length > 0) {
    lines.push(``, `## Active Fearless Pool Squeeze Alerts`, ``);
    for (const alert of evaluation.pool_squeeze_alerts) {
      lines.push(`- **[${alert.severity}] ${alert.team_code} ${alert.player_handle} (${alert.role}):** ${alert.message}`);
    }
  }

  lines.push(
    ``,
    `## Series Macro Telemetry Snapshot`,
    ``,
    `- **${blueKpis.team_code}:** GD@15 ${blueKpis.gold_diff_15_avg >= 0 ? '+' : ''}${Math.round(blueKpis.gold_diff_15_avg)}g · 1st Grubs ${Math.round(blueKpis.first_grubs_rate * 100)}% · 1st Dragon ${Math.round(blueKpis.first_dragon_rate * 100)}% · Baron ${Math.round(blueKpis.baron_control_rate * 100)}% · Vision ${blueKpis.vision_score_per_min.toFixed(2)}/m`,
    `- **${redKpis.team_code}:** GD@15 ${redKpis.gold_diff_15_avg >= 0 ? '+' : ''}${Math.round(redKpis.gold_diff_15_avg)}g · 1st Grubs ${Math.round(redKpis.first_grubs_rate * 100)}% · 1st Dragon ${Math.round(redKpis.first_dragon_rate * 100)}% · Baron ${Math.round(redKpis.baron_control_rate * 100)}% · Vision ${redKpis.vision_score_per_min.toFixed(2)}/m`,
  );

  return lines.join('\n');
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
  const [roleFilter, setRoleFilter] = useState<'ALL' | Role>('ALL');
  const [search, setSearch] = useState('');
  const [exportStatus, setExportStatus] = useState<string | null>(null);

  const flashExportStatus = (msg: string) => {
    setExportStatus(msg);
    window.setTimeout(() => {
      setExportStatus((cur) => (cur === msg ? null : cur));
    }, 2400);
  };

  const handleDownloadJsonReport = () => {
    const payload = {
      tool: 'DraftForge',
      exported_at: new Date().toISOString(),
      series: dossier.summary,
      draft_state: draftState,
      evaluation,
      macro_kpis: {
        team_a: dossier.team_a.kpis,
        team_b: dossier.team_b.kpis,
      },
    };
    const blob = new Blob([JSON.stringify(payload, null, 2)], {
      type: 'application/json;charset=utf-8',
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `draftforge-${draftState.series_id}-game${draftState.game_number}.json`;
    a.click();
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
    flashExportStatus('JSON Report Downloaded');
  };

  const handleCopyMarkdownBrief = async () => {
    const markdown = buildMarkdownScoutingBrief(dossier, draftState, evaluation, champMap);
    let copied = false;
    if (navigator.clipboard?.writeText) {
      try {
        await navigator.clipboard.writeText(markdown);
        copied = true;
      } catch {
        copied = false;
      }
    }
    if (!copied) {
      const ta = document.createElement('textarea');
      ta.value = markdown;
      ta.setAttribute('readonly', 'true');
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      try {
        copied = document.execCommand('copy');
      } catch {
        copied = false;
      }
      document.body.removeChild(ta);
    }
    if (copied) {
      flashExportStatus('Markdown Brief Copied');
    } else {
      const blob = new Blob([markdown], { type: 'text/markdown;charset=utf-8' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `draftforge-${draftState.series_id}-game${draftState.game_number}-brief.md`;
      a.click();
      window.setTimeout(() => URL.revokeObjectURL(url), 1000);
      flashExportStatus('Markdown Brief Downloaded');
    }
  };

  const lockedSet = useMemo(
    () => new Set(evaluation.globally_locked),
    [evaluation.globally_locked],
  );
  const usedSet = useMemo(
    () => new Set(evaluation.unavailable_current),
    [evaluation.unavailable_current],
  );
  const legalSet = useMemo(
    () => new Set(evaluation.legal_champions),
    [evaluation.legal_champions],
  );

  const filteredChampions = useMemo(() => {
    const q = search.trim().toLowerCase();
    return champions
      .filter((c) => (roleFilter === 'ALL' ? true : c.roles.includes(roleFilter)))
      .filter((c) => (q ? c.name.toLowerCase().includes(q) || c.id.includes(q) : true))
      .sort((a, b) => {
        const aLegal = legalSet.has(a.id) ? 0 : lockedSet.has(a.id) ? 2 : 1;
        const bLegal = legalSet.has(b.id) ? 0 : lockedSet.has(b.id) ? 2 : 1;
        if (aLegal !== bLegal) return aLegal - bLegal;
        return b.pick_presence - a.pick_presence;
      });
  }, [champions, roleFilter, search, legalSet, lockedSet]);

  const turn = evaluation.current_turn;
  const blueAlerts = evaluation.pool_squeeze_alerts.filter((a) => a.side === 'blue');
  const redAlerts = evaluation.pool_squeeze_alerts.filter((a) => a.side === 'red');

  const blueTeamName =
    dossier.team_a.team.code === draftState.blue_team
      ? dossier.team_a.team.name
      : dossier.team_b.team.name;
  const redTeamName =
    dossier.team_a.team.code === draftState.red_team
      ? dossier.team_a.team.name
      : dossier.team_b.team.name;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      {/* Scenario Presets & Controls */}
      <div className="panel" style={{ padding: '10px 14px' }}>
        <div className="draft-toolbar">
          <div className="toolbar-group">
            <span className="section-label" style={{ marginRight: 4 }}>
              Bo5 Scenario:
            </span>
            <button
              type="button"
              className={`btn ${draftState.game_number === 1 ? 'btn-blue' : 'btn-ghost'}`}
              onClick={() => onSelectPreset('game1-fresh')}
              disabled={busy}
            >
              Reset Game 1
            </button>
            <button
              type="button"
              className={`btn ${draftState.game_number === 3 ? 'btn-blue' : 'btn-ghost'}`}
              onClick={() => onSelectPreset('game3-adaptation')}
              disabled={busy}
            >
              Game 3 (20 Locked)
            </button>
            <button
              type="button"
              className={`btn ${draftState.game_number === 4 ? 'btn-gold' : 'btn-ghost'}`}
              onClick={() => onSelectPreset('game4-squeeze')}
              disabled={busy}
            >
              <LockIcon size={12} />
              Game 4 Fearless Squeeze (30 Locked)
            </button>
            <button
              type="button"
              className={`btn ${draftState.game_number === 5 ? 'btn-gold' : 'btn-ghost'}`}
              onClick={() => onSelectPreset('game5-silver-scrapes')}
              disabled={busy}
            >
              Game 5 Silver Scrapes (40 Locked)
            </button>
          </div>

          <div className="toolbar-group">
            <button
              type="button"
              className="btn btn-ghost"
              onClick={onUndo}
              disabled={!canUndo || busy}
            >
              Undo Step
            </button>
            <button
              type="button"
              className="btn btn-emerald"
              onClick={onAutoStep}
              disabled={evaluation.is_complete || busy}
            >
              <BoltIcon size={12} />
              Apply Top #1 Rec
            </button>
            <button
              type="button"
              className="btn btn-blue"
              onClick={onSimToEnd}
              disabled={evaluation.is_complete || busy}
            >
              Sim To Finish
            </button>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={handleDownloadJsonReport}
              title="Download structured JSON snapshot of current draft evaluation, recommendations, and macro KPIs"
            >
              Export JSON
            </button>
            <button
              type="button"
              className="btn btn-gold"
              onClick={handleCopyMarkdownBrief}
              title="Copy a coach-ready Markdown scouting & draft brief to clipboard"
            >
              {exportStatus ?? 'Copy MD Brief'}
            </button>
          </div>
        </div>
      </div>

      {error && (
        <div className="error-toast" role="alert">
          <span>{error}</span>
          <button type="button" className="btn btn-ghost" onClick={onDismissError}>
            Dismiss
          </button>
        </div>
      )}

      {/* Broadcast Win Probability & Factor Strip */}
      <div className="panel winprob-panel">
        <div className="winprob-top">
          <div className="team-prob-block">
            <span className="team-code-lg blue">{draftState.blue_team}</span>
            <span className="prob-pct blue">{evaluation.blue_win_prob.toFixed(1)}%</span>
            <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>BLUE</span>
          </div>

          <div className="turn-center">
            <div
              className={`turn-banner ${
                evaluation.is_complete ? 'complete' : turn?.side ?? ''
              }`}
            >
              <span>GAME {draftState.game_number} / 5</span>
              <span>·</span>
              {evaluation.is_complete ? (
                <span>DRAFT COMPLETE (20 / 20)</span>
              ) : (
                <span>
                  PHASE {turn?.phase} · {turn?.label} ·{' '}
                  {turn?.side === 'blue' ? draftState.blue_team : draftState.red_team}
                </span>
              )}
            </div>
            <div className="winprob-bar-track" aria-label="Bayesian Win Probability">
              <div
                className="winprob-bar-fill"
                style={{ width: `${evaluation.blue_win_prob}%` }}
              />
              <div className="winprob-midtick" />
            </div>
          </div>

          <div className="team-prob-block red">
            <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>RED</span>
            <span className="prob-pct red">{evaluation.red_win_prob.toFixed(1)}%</span>
            <span className="team-code-lg red">{draftState.red_team}</span>
          </div>
        </div>

        <div className="breakdown-strip">
          <div className="factor-pills">
            <span className="section-label" style={{ alignSelf: 'center', marginRight: 2 }}>
              Blue ΔLog-Odds:
            </span>
            <span className="factor-pill">
              Meta
              <span className={`factor-val ${factorClass(evaluation.breakdown.base_meta_delta)}`}>
                {fmtSigned(evaluation.breakdown.base_meta_delta)}
              </span>
            </span>
            <span className="factor-pill">
              Matchup
              <span className={`factor-val ${factorClass(evaluation.breakdown.matchup_delta)}`}>
                {fmtSigned(evaluation.breakdown.matchup_delta)}
              </span>
            </span>
            <span className="factor-pill">
              Synergy
              <span className={`factor-val ${factorClass(evaluation.breakdown.synergy_delta)}`}>
                {fmtSigned(evaluation.breakdown.synergy_delta)}
              </span>
            </span>
            <span className="factor-pill">
              Mastery
              <span className={`factor-val ${factorClass(evaluation.breakdown.mastery_delta)}`}>
                {fmtSigned(evaluation.breakdown.mastery_delta)}
              </span>
            </span>
            <span className="factor-pill">
              Pool Squeeze
              <span
                className={`factor-val ${factorClass(evaluation.breakdown.fearless_squeeze_delta)}`}
              >
                {fmtSigned(evaluation.breakdown.fearless_squeeze_delta)}
              </span>
            </span>
          </div>

          <div className="mono" style={{ fontSize: 11, color: '#fbbf24' }}>
            FEARLESS LOCKOUT: {evaluation.globally_locked.length} / {champions.length} (
            {evaluation.fearless_depletion_pct.toFixed(1)}%)
          </div>
        </div>
      </div>

      {/* 3-Column Draft Board */}
      <div className="draft-grid">
        {/* BLUE TEAM COLUMN */}
        <section className="panel side-panel blue" aria-label="Blue side draft">
          <div className="side-header">
            <div className="side-title">
              <span style={{ color: 'var(--blue)' }}>{draftState.blue_team}</span>
              <span style={{ fontSize: 12, color: 'var(--text-secondary)', fontWeight: 500 }}>
                {blueTeamName}
              </span>
            </div>
            <span className="mono" style={{ fontSize: 11, color: 'var(--text-muted)' }}>
              {draftState.blue_picks.length}/5
            </span>
          </div>

          <div>
            <div className="section-label" style={{ marginBottom: 5 }}>
              Blue Bans
            </div>
            <div className="ban-row">
              {[0, 1, 2, 3, 4].map((idx) => {
                const cid = draftState.blue_bans[idx];
                const champ = cid ? champMap.get(cid) : undefined;
                const isActive =
                  turn?.side === 'blue' &&
                  turn.action === 'ban' &&
                  draftState.blue_bans.length === idx;
                return (
                  <div
                    key={idx}
                    className={`ban-slot ${cid ? 'filled' : ''} ${isActive ? 'active-turn' : ''}`}
                    title={champ ? `Banned: ${champ.name}` : `Ban slot ${idx + 1}`}
                  >
                    <span className="mono" style={{ fontWeight: 700, fontSize: 11 }}>
                      {champ ? champ.monogram : `B${idx + 1}`}
                    </span>
                    <span style={{ fontSize: 9, opacity: 0.78 }}>
                      {champ ? champ.name.slice(0, 6) : 'BAN'}
                    </span>
                  </div>
                );
              })}
            </div>
          </div>

          <div>
            <div className="section-label" style={{ marginBottom: 6 }}>
              Blue Picks
            </div>
            <div className="pick-list">
              {[0, 1, 2, 3, 4].map((idx) => {
                const assigned = evaluation.blue_assigned[idx];
                const champ = assigned ? champMap.get(assigned.champion_id) : undefined;
                const isActive =
                  turn?.side === 'blue' &&
                  turn.action === 'pick' &&
                  draftState.blue_picks.length === idx;
                return (
                  <div
                    key={idx}
                    className={`pick-slot ${!assigned ? 'empty' : ''} ${
                      isActive ? 'active-blue' : ''
                    }`}
                  >
                    {assigned ? (
                      <>
                        <ChampEmblem champion={champ} fallbackId={assigned.champion_id} />
                        <div className="pick-meta">
                          <div className="pick-name-row">
                            <span className="pick-champ-name">{assigned.champion_name}</span>
                            <span className="role-chip">
                              <RoleIcon role={assigned.role} size={11} />
                              {assigned.role}
                            </span>
                          </div>
                          <div className="pick-sub">
                            <span>{assigned.player_handle ?? 'Flex slot'}</span>
                            <span className="mono">
                              {assigned.comfort !== null
                                ? `${Math.round(assigned.comfort * 100)}% comfort`
                                : 'Off-pool'}
                            </span>
                          </div>
                        </div>
                      </>
                    ) : (
                      <div
                        style={{
                          width: '100%',
                          display: 'flex',
                          justifyContent: 'space-between',
                          alignItems: 'center',
                          fontSize: 12,
                        }}
                      >
                        <span className="mono">B{idx + 1} PICK</span>
                        <span style={{ fontSize: 11 }}>
                          {isActive ? 'SELECTING NOW…' : 'Open slot'}
                        </span>
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>

          <div className="squeeze-box">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <span className="section-label">Open Roles</span>
              <span className="mono" style={{ fontSize: 10.5, color: 'var(--text-secondary)' }}>
                {evaluation.blue_open_roles.join(' · ') || 'FULL'}
              </span>
            </div>
            {blueAlerts.map((a) => (
              <div
                key={`${a.player_handle}-${a.role}`}
                className={`squeeze-alert ${a.severity === 'CRITICAL' ? 'critical' : ''}`}
              >
                <strong className="mono">{a.severity} SQUEEZE:</strong> {a.message}
              </div>
            ))}
          </div>
        </section>

        {/* CENTER QUANT ENGINE & PICKER */}
        <div className="center-stack">
          {/* Top-5 AI / Quant Recommendations */}
          <section className="panel" aria-label="Top 5 quantitative recommendations">
            <div
              style={{
                display: 'flex',
                justifyContent: 'space-between',
                alignItems: 'center',
                gap: 10,
              }}
            >
              <div>
                <h2 style={{ fontSize: 14, fontWeight: 700 }}>
                  {evaluation.is_complete
                    ? 'Final Bo5 Game Composition Verdict'
                    : `Top-5 Quantitative ${turn?.action === 'ban' ? 'Bans' : 'Picks'} · ${
                        turn?.side === 'blue' ? draftState.blue_team : draftState.red_team
                      } (${turn?.label})`}
                </h2>
                <div style={{ fontSize: 11.5, color: 'var(--text-secondary)', marginTop: 2 }}>
                  {evaluation.is_complete
                    ? 'All 20 Fearless draft actions locked. Switch scenarios or jump to Opponent Scouting.'
                    : 'Click any row to execute immediately. Ranked by counterfactual +ΔWin% + Game 4–5 Pool Squeeze EV.'}
                </div>
              </div>
              {!evaluation.is_complete && (
                <span className="mono" style={{ fontSize: 11, color: 'var(--text-muted)' }}>
                  {evaluation.legal_champions.length} LEGAL
                </span>
              )}
            </div>

            {!evaluation.is_complete ? (
              <div className="rec-list">
                {evaluation.recommendations.map((rec) => {
                  const champ = champMap.get(rec.champion_id);
                  return (
                    <button
                      key={rec.champion_id}
                      type="button"
                      className={`rec-row ${turn?.side === 'red' ? 'red-turn' : ''}`}
                      onClick={() => onApplyChampion(rec.champion_id)}
                      disabled={busy}
                    >
                      <span className="rec-rank">#{rec.rank}</span>
                      <ChampEmblem champion={champ} fallbackId={rec.champion_id} />
                      <div className="rec-body">
                        <div className="rec-head">
                          <span className="rec-name">{rec.champion_name}</span>
                          <span className="role-chip">
                            <RoleIcon role={rec.primary_role} size={10} />
                            {rec.primary_role}
                          </span>
                          {rec.tags.slice(0, 3).map((t) => (
                            <span key={t} className={`tag-pill ${tagClass(t)}`}>
                              {t}
                            </span>
                          ))}
                        </div>
                        <div className="rec-rationale" title={rec.rationale}>
                          {rec.rationale}
                        </div>
                      </div>
                      <div className="rec-metrics">
                        <div className="metric-cell">
                          <span className="metric-label">ΔWin%</span>
                          <span className="metric-val pos">
                            {rec.delta_win_prob >= 0 ? '+' : ''}
                            {rec.delta_win_prob.toFixed(1)}%
                          </span>
                        </div>
                        <div className="metric-cell">
                          <span className="metric-label">Squeeze</span>
                          <span className="metric-val gold">
                            {rec.pool_squeeze_score.toFixed(0)}
                          </span>
                        </div>
                        <div className="metric-cell">
                          <span className="metric-label">Counter</span>
                          <span className="metric-val">
                            {rec.counter_edge >= 0 ? '+' : ''}
                            {rec.counter_edge.toFixed(1)}%
                          </span>
                        </div>
                      </div>
                    </button>
                  );
                })}
              </div>
            ) : (
              <div
                className="card"
                style={{
                  marginTop: 10,
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  gap: 12,
                }}
              >
                <div>
                  <strong style={{ fontSize: 13 }}>
                    {evaluation.blue_win_prob >= 50 ? draftState.blue_team : draftState.red_team}{' '}
                    favored in Game {draftState.game_number} draft
                  </strong>
                  <div style={{ fontSize: 12, color: 'var(--text-secondary)', marginTop: 2 }}>
                    Projected Win Probability: {draftState.blue_team}{' '}
                    <span className="mono">{evaluation.blue_win_prob.toFixed(1)}%</span> vs{' '}
                    {draftState.red_team}{' '}
                    <span className="mono">{evaluation.red_win_prob.toFixed(1)}%</span>
                  </div>
                </div>
                <button
                  type="button"
                  className="btn btn-gold"
                  onClick={() => onSelectPreset('game4-squeeze')}
                >
                  Load Game 4 Squeeze
                </button>
              </div>
            )}
          </section>

          {/* Interactive Champion Pool Picker */}
          <section className="panel" aria-label="Champion pool selector">
            <div className="picker-controls">
              <div className="role-filter-row">
                <button
                  type="button"
                  className={`filter-chip ${roleFilter === 'ALL' ? 'active' : ''}`}
                  onClick={() => setRoleFilter('ALL')}
                >
                  ALL ({champions.length})
                </button>
                {ROLES.map((r) => (
                  <button
                    key={r}
                    type="button"
                    className={`filter-chip ${roleFilter === r ? 'active' : ''}`}
                    onClick={() => setRoleFilter(r)}
                  >
                    <RoleIcon role={r} size={11} />
                    {r}
                  </button>
                ))}
              </div>
              <input
                type="search"
                className="search-input"
                placeholder="Filter champion…"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
              />
            </div>

            <div className="champ-grid">
              {filteredChampions.map((c) => {
                const isLocked = lockedSet.has(c.id);
                const isUsed = usedSet.has(c.id);
                const isLegal = legalSet.has(c.id);
                const disabled = busy || evaluation.is_complete || !isLegal;

                const statusClass = isLocked
                  ? 'locked'
                  : isUsed
                    ? 'used'
                    : !isLegal
                      ? 'role-blocked'
                      : '';
                const subText = isLocked
                  ? 'FEARLESS LOCK'
                  : isUsed
                    ? 'DRAFTED'
                    : !isLegal && !evaluation.is_complete
                      ? 'ROLE FULL'
                      : `${c.roles.join('/')} · ${c.tier}`;

                return (
                  <button
                    key={c.id}
                    type="button"
                    className={`champ-tile ${statusClass}`}
                    disabled={disabled}
                    onClick={() => onApplyChampion(c.id)}
                    title={`${c.name} (${c.roles.join('/')}) — ${subText}`}
                  >
                    <ChampEmblem champion={c} size="sm" locked={isLocked || isUsed} />
                    <div className="champ-tile-info">
                      <span className="champ-tile-name">{c.name}</span>
                      <span className="champ-tile-sub">{subText}</span>
                    </div>
                  </button>
                );
              })}
            </div>
          </section>

          {/* Dual Composition Radar */}
          <section className="panel" aria-label="Composition radar">
            <CompRadarChart
              blue={evaluation.blue_radar}
              red={evaluation.red_radar}
              blueCode={draftState.blue_team}
              redCode={draftState.red_team}
            />
          </section>
        </div>

        {/* RED TEAM COLUMN */}
        <section className="panel side-panel red" aria-label="Red side draft">
          <div className="side-header">
            <div className="side-title">
              <span style={{ color: 'var(--red)' }}>{draftState.red_team}</span>
              <span style={{ fontSize: 12, color: 'var(--text-secondary)', fontWeight: 500 }}>
                {redTeamName}
              </span>
            </div>
            <span className="mono" style={{ fontSize: 11, color: 'var(--text-muted)' }}>
              {draftState.red_picks.length}/5
            </span>
          </div>

          <div>
            <div className="section-label" style={{ marginBottom: 5 }}>
              Red Bans
            </div>
            <div className="ban-row">
              {[0, 1, 2, 3, 4].map((idx) => {
                const cid = draftState.red_bans[idx];
                const champ = cid ? champMap.get(cid) : undefined;
                const isActive =
                  turn?.side === 'red' &&
                  turn.action === 'ban' &&
                  draftState.red_bans.length === idx;
                return (
                  <div
                    key={idx}
                    className={`ban-slot ${cid ? 'filled' : ''} ${isActive ? 'active-turn' : ''}`}
                    title={champ ? `Banned: ${champ.name}` : `Ban slot ${idx + 1}`}
                  >
                    <span className="mono" style={{ fontWeight: 700, fontSize: 11 }}>
                      {champ ? champ.monogram : `R${idx + 1}`}
                    </span>
                    <span style={{ fontSize: 9, opacity: 0.78 }}>
                      {champ ? champ.name.slice(0, 6) : 'BAN'}
                    </span>
                  </div>
                );
              })}
            </div>
          </div>

          <div>
            <div className="section-label" style={{ marginBottom: 6 }}>
              Red Picks
            </div>
            <div className="pick-list">
              {[0, 1, 2, 3, 4].map((idx) => {
                const assigned = evaluation.red_assigned[idx];
                const champ = assigned ? champMap.get(assigned.champion_id) : undefined;
                const isActive =
                  turn?.side === 'red' &&
                  turn.action === 'pick' &&
                  draftState.red_picks.length === idx;
                return (
                  <div
                    key={idx}
                    className={`pick-slot ${!assigned ? 'empty' : ''} ${
                      isActive ? 'active-red' : ''
                    }`}
                  >
                    {assigned ? (
                      <>
                        <ChampEmblem champion={champ} fallbackId={assigned.champion_id} />
                        <div className="pick-meta">
                          <div className="pick-name-row">
                            <span className="pick-champ-name">{assigned.champion_name}</span>
                            <span className="role-chip">
                              <RoleIcon role={assigned.role} size={11} />
                              {assigned.role}
                            </span>
                          </div>
                          <div className="pick-sub">
                            <span>{assigned.player_handle ?? 'Flex slot'}</span>
                            <span className="mono">
                              {assigned.comfort !== null
                                ? `${Math.round(assigned.comfort * 100)}% comfort`
                                : 'Off-pool'}
                            </span>
                          </div>
                        </div>
                      </>
                    ) : (
                      <div
                        style={{
                          width: '100%',
                          display: 'flex',
                          justifyContent: 'space-between',
                          alignItems: 'center',
                          fontSize: 12,
                        }}
                      >
                        <span className="mono">R{idx + 1} PICK</span>
                        <span style={{ fontSize: 11 }}>
                          {isActive ? 'SELECTING NOW…' : 'Open slot'}
                        </span>
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>

          <div className="squeeze-box">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <span className="section-label">Open Roles</span>
              <span className="mono" style={{ fontSize: 10.5, color: 'var(--text-secondary)' }}>
                {evaluation.red_open_roles.join(' · ') || 'FULL'}
              </span>
            </div>
            {redAlerts.map((a) => (
              <div
                key={`${a.player_handle}-${a.role}`}
                className={`squeeze-alert ${a.severity === 'CRITICAL' ? 'critical' : ''}`}
              >
                <strong className="mono">{a.severity} SQUEEZE:</strong> {a.message}
              </div>
            ))}
          </div>
        </section>
      </div>

      {/* Global Fearless Lockout Tray */}
      <section className="panel" aria-label="Global Fearless lockout tray">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <span style={{ color: 'var(--gold)' }}>
              <LockIcon size={14} />
            </span>
            <h3 style={{ fontSize: 13.5, fontWeight: 700 }}>
              Global Fearless Lockout Tray (Games 1–{Math.max(1, draftState.game_number - 1)})
            </h3>
          </div>
          <span className="mono" style={{ fontSize: 11.5, color: 'var(--text-secondary)' }}>
            {evaluation.globally_locked.length} CHAMPIONS PERMANENTLY EXHAUSTED
          </span>
        </div>

        {draftState.prior_games.length === 0 ? (
          <div style={{ marginTop: 8, fontSize: 12, color: 'var(--text-muted)' }}>
            Game 1 starts with a fresh 60-champion meta pool. Load Game 3, Game 4 Fearless
            Squeeze, or Game 5 Silver Scrapes to inspect deep-series pool depletion.
          </div>
        ) : (
          <div className="lockout-grid">
            {draftState.prior_games.map((pg) => (
              <div key={pg.game_number} className="lockout-game-box">
                <div
                  style={{
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'center',
                  }}
                >
                  <span className="mono" style={{ fontSize: 11, fontWeight: 700, color: '#fbbf24' }}>
                    GAME {pg.game_number} LOCKED
                  </span>
                  <span className="mono" style={{ fontSize: 10, color: 'var(--text-muted)' }}>
                    {pg.blue_picks.length + pg.red_picks.length} champs
                  </span>
                </div>
                <div className="lockout-chips">
                  {[...pg.blue_picks, ...pg.red_picks].map((cid) => (
                    <span key={cid} className="locked-chip">
                      {champMap.get(cid)?.name ?? cid}
                    </span>
                  ))}
                </div>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
