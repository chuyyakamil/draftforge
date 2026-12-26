import type {
  AssignedPick,
  Champion,
  CompositionRadar,
  DraftEvaluation,
  DraftState,
  MacroKpis,
  SeriesDossier,
} from './api/client';
import { range, rate, sentenceCase, signed } from './format';

const pickCell = (p?: AssignedPick) =>
  p ? `${p.champion_name} (${p.role}${p.player_handle ? `, ${p.player_handle}` : ''})` : 'Open';

const comfortCell = (p?: AssignedPick) =>
  p && p.comfort !== null ? `${Math.round(p.comfort * 100)}%` : '-';

const compLine = (code: string, r: CompositionRadar) =>
  `- ${code}: ${Math.round(r.ap_ratio * 100)}% AP / ${Math.round(r.ad_ratio * 100)}% AD, engage ${Math.round(r.engage)}, frontline ${Math.round(r.frontline)}, scaling ${Math.round(r.scaling)}`;

// KPI rates already arrive as 0-100.
const macroLine = (k: MacroKpis) =>
  k.telemetry_games === 0
    ? `- ${k.team_code}: no gold, objective or vision data for this series`
    : `- ${k.team_code}: ${signed(k.gold_diff_15_avg, 0)} gold at 15, first Voidgrubs ${rate(k.first_grubs_rate, k.first_grubs_takes, k.telemetry_games)}, first dragon ${rate(k.first_dragon_rate, k.first_dragon_takes, k.telemetry_games)}, Barons ${rate(k.baron_control_rate, k.barons_taken, k.barons_total)}, vision ${k.vision_score_per_min.toFixed(2)}/min`;

export function buildMarkdownBrief(
  dossier: SeriesDossier,
  draft: DraftState,
  evaluation: DraftEvaluation,
  champMap: Map<string, Champion>,
): string {
  const { summary, team_a, team_b } = dossier;
  const names = (ids: string[]) =>
    ids.map((id) => champMap.get(id)?.name ?? id).join(', ') || 'None';
  const kpisFor = (code: string) => (team_a.team.code === code ? team_a.kpis : team_b.kpis);
  const b = evaluation.breakdown;
  const factors = [
    b.base_meta_delta,
    b.matchup_delta,
    b.synergy_delta,
    b.mastery_delta,
    b.fearless_squeeze_delta,
  ];
  const factorCells = (sign: 1 | -1) => factors.map((f) => signed(f * sign)).join(' | ');
  const progress = evaluation.is_complete
    ? 'draft complete, 20 of 20 actions'
    : `action ${evaluation.step} of 20, ${evaluation.current_turn?.label ?? ''}`;

  const lines = [
    `# DraftForge brief: ${draft.blue_team} vs ${draft.red_team}, Game ${draft.game_number}`,
    '',
    `- Series: ${summary.team_a_name} vs ${summary.team_b_name}, ${summary.tournament}`,
    `- Format: ${summary.format}, patch ${summary.patch}`,
    `- Data: ${dossier.data_mode === 'live_grid' ? 'GRID live' : 'synthetic demo fixture, not live stats'}`,
    `- Board: ${progress}`,
    `- Fearless lockout: ${evaluation.globally_locked.length} champions (${evaluation.fearless_depletion_pct.toFixed(1)}% of the catalog)`,
    '',
    '## Win probability',
    '',
    `The weights are set by hand. With each one up to ${Math.round(evaluation.weight_tolerance * 100)}% off, ${draft.blue_team} lands at ${range(evaluation.blue_win_prob_low, evaluation.blue_win_prob_high)}. Factor columns are percentage points relative to 50%.`,
    ...(evaluation.data_warning ? ['', evaluation.data_warning] : []),
    '',
    '| Side | Team | Win probability | Meta | Matchup | Synergy | Mastery | Pool squeeze |',
    '| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |',
    `| Blue | ${draft.blue_team} | ${Math.round(evaluation.blue_win_prob)}% | ${factorCells(1)} |`,
    `| Red | ${draft.red_team} | ${100 - Math.round(evaluation.blue_win_prob)}% | ${factorCells(-1)} |`,
    '',
    '## Draft',
    '',
    `- ${draft.blue_team} bans: ${names(draft.blue_bans)}`,
    `- ${draft.red_team} bans: ${names(draft.red_bans)}`,
    '',
    `| Pick | ${draft.blue_team} (Blue) | Comfort | ${draft.red_team} (Red) | Comfort |`,
    '| ---: | :--- | ---: | :--- | ---: |',
  ];

  for (let i = 0; i < 5; i += 1) {
    const blue = evaluation.blue_assigned[i];
    const red = evaluation.red_assigned[i];
    lines.push(
      `| ${i + 1} | ${pickCell(blue)} | ${comfortCell(blue)} | ${pickCell(red)} | ${comfortCell(red)} |`,
    );
  }

  lines.push(
    '',
    '## Composition',
    '',
    compLine(draft.blue_team, evaluation.blue_radar),
    compLine(draft.red_team, evaluation.red_radar),
  );

  if (evaluation.recommendations.length > 0) {
    lines.push(
      '',
      '## Recommendations for the next action',
      '',
      '| # | Champion | Role | Win prob. (pts) | Squeeze | Counter (pts) | In top 5 | Rationale |',
      '| ---: | :--- | :--- | ---: | ---: | ---: | ---: | :--- |',
    );
    for (const r of evaluation.recommendations) {
      lines.push(
        `| ${r.rank} | ${r.champion_name} | ${r.primary_role} | ${signed(r.delta_win_prob)} | ${r.pool_squeeze_score.toFixed(0)} | ${signed(r.counter_edge)} | ${r.top5_in}/${evaluation.weight_variants} | ${r.rationale} |`,
      );
    }
  }

  if (evaluation.pool_squeeze_alerts.length > 0) {
    lines.push('', '## Pool squeeze', '');
    for (const a of evaluation.pool_squeeze_alerts) {
      lines.push(`- ${sentenceCase(a.severity)}, ${a.team_code}: ${a.message}`);
    }
  }

  lines.push(
    '',
    '## Series macro',
    '',
    macroLine(kpisFor(draft.blue_team)),
    macroLine(kpisFor(draft.red_team)),
    '',
  );

  return lines.join('\n');
}
