export type Role = 'TOP' | 'JGL' | 'MID' | 'BOT' | 'SUP';
export type Side = 'blue' | 'red';
export type ActionKind = 'ban' | 'pick';
export type DamageType = 'AD' | 'AP' | 'HYBRID';
export type DataMode = 'live_grid' | 'fixture_demo';
export type ThreatTag =
  | 'MUST_BAN'
  | 'FEARLESS_TARGET'
  | 'COMFORT_POCKET'
  | 'FLEX_THREAT'
  | 'STANDARD';

export interface CompVector {
  engage: number;
  poke: number;
  scaling: number;
  frontline: number;
  pick: number;
}

export interface Champion {
  id: string;
  name: string;
  monogram: string;
  roles: Role[];
  damage: DamageType;
  base_win_rate: number;
  pick_presence: number;
  archetype: CompVector;
  tier: string;
  accent_hue: number;
}

export interface HealthResponse {
  status: string;
  mode: DataMode;
  grid_endpoint: string;
  version: string;
  series_count: number;
  champion_count: number;
}

export interface SeriesSummary {
  id: string;
  tournament: string;
  patch: string;
  date: string;
  format: string;
  team_a_code: string;
  team_a_name: string;
  team_b_code: string;
  team_b_name: string;
  score_a: number;
  score_b: number;
  games_played: number;
}

export interface PlayerChampStat {
  champion_id: string;
  champion_name: string;
  games: number;
  wins: number;
  win_rate: number;
  kda: number;
  comfort: number;
  cs_per_min: number;
  threat_tag: ThreatTag;
}

export interface PlayerProfile {
  id: string;
  handle: string;
  team_code: string;
  role: Role;
  kda_avg: number;
  kill_participation: number;
  gold_diff_15_avg: number | null;
  champion_pool: PlayerChampStat[];
}

export interface TeamRoster {
  code: string;
  name: string;
  region: string;
  players: PlayerProfile[];
}

export interface MacroKpis {
  team_code: string;
  games_analyzed: number;
  telemetry_games: number;
  gold_diff_15_avg: number;
  gold_lead_15_win_rate: number;
  first_grubs_rate: number;
  first_grubs_win_conversion: number;
  first_dragon_rate: number;
  first_dragon_win_conversion: number;
  baron_control_rate: number;
  blue_side_win_rate: number;
  red_side_win_rate: number;
  avg_game_duration_min: number;
  vision_score_per_min: number;
  jg_prox_top_10m: number;
  jg_prox_bot_10m: number;
  gold_lead_15_wins: number;
  gold_lead_15_games: number;
  first_grubs_takes: number;
  first_grubs_wins: number;
  first_dragon_takes: number;
  first_dragon_wins: number;
  barons_taken: number;
  barons_total: number;
  blue_side_wins: number;
  blue_side_games: number;
  red_side_wins: number;
  red_side_games: number;
}

export interface FearlessVulnerability {
  player_handle: string;
  role: Role;
  viable_comfort_count: number;
  locked_out_count: number;
  remaining_signature: string[];
  risk_level: 'CRITICAL' | 'ELEVATED' | 'STABLE' | string;
}

export interface TeamDossier {
  team: TeamRoster;
  kpis: MacroKpis;
  coach_brief: string[];
  fearless_vulnerabilities: FearlessVulnerability[];
}

export interface RolePick {
  role: Role;
  champion_id: string;
  player_handle: string;
}

export interface TimelinePoint {
  minute: number;
  blue_gold_diff: number;
  blue_xp_diff: number;
  blue_dragons: number;
  red_dragons: number;
  blue_grubs: number;
  red_grubs: number;
  blue_barons: number;
  red_barons: number;
}

export interface ObjectiveEvent {
  minute: number;
  side: Side;
  kind: string;
  detail: string;
}

export interface GameRecord {
  game_number: number;
  blue_team: string;
  red_team: string;
  winner: Side;
  duration_sec: number;
  blue_bans: string[];
  red_bans: string[];
  blue_picks: RolePick[];
  red_picks: RolePick[];
  timeline: TimelinePoint[];
  events: ObjectiveEvent[];
  first_grubs_side: Side | null;
  first_dragon_side: Side | null;
  blue_vision_per_min: number | null;
  red_vision_per_min: number | null;
  blue_jg_prox_top_10m: number | null;
  blue_jg_prox_bot_10m: number | null;
  red_jg_prox_top_10m: number | null;
  red_jg_prox_bot_10m: number | null;
}

export interface SeriesDossier {
  summary: SeriesSummary;
  data_mode: DataMode;
  team_a: TeamDossier;
  team_b: TeamDossier;
  games: GameRecord[];
}

export interface TurnSpec {
  step: number;
  side: Side;
  action: ActionKind;
  phase: number;
  label: string;
}

export interface PriorGameLockout {
  game_number: number;
  blue_picks: string[];
  red_picks: string[];
}

export interface DraftState {
  series_id: string;
  game_number: number;
  blue_team: string;
  red_team: string;
  prior_games: PriorGameLockout[];
  blue_bans: string[];
  red_bans: string[];
  blue_picks: string[];
  red_picks: string[];
}

export interface AssignedPick {
  champion_id: string;
  champion_name: string;
  role: Role;
  player_handle: string | null;
  comfort: number | null;
}

export interface WinProbBreakdown {
  base_meta_delta: number;
  matchup_delta: number;
  synergy_delta: number;
  mastery_delta: number;
  fearless_squeeze_delta: number;
}

export interface CompositionRadar {
  engage: number;
  poke: number;
  scaling: number;
  frontline: number;
  pick: number;
  ap_ratio: number;
  ad_ratio: number;
}

export interface PoolSqueezeAlert {
  team_code: string;
  side: Side;
  player_handle: string;
  role: Role;
  remaining_comfort_picks: number;
  locked_out_comfort: string[];
  remaining_candidates: string[];
  severity: string;
  message: string;
}

export interface Recommendation {
  rank: number;
  champion_id: string;
  champion_name: string;
  primary_role: Role;
  action: ActionKind;
  side: Side;
  projected_win_prob: number;
  delta_win_prob: number;
  pool_squeeze_score: number;
  counter_edge: number;
  synergy_edge: number;
  mastery_edge: number;
  ev_score: number;
  first_in: number;
  top5_in: number;
  rationale: string;
  tags: string[];
}

export interface DraftEvaluation {
  game_number: number;
  step: number;
  is_complete: boolean;
  current_turn: TurnSpec | null;
  blue_win_prob: number;
  red_win_prob: number;
  blue_win_prob_low: number;
  blue_win_prob_high: number;
  weight_tolerance: number;
  weight_variants: number;
  blue_pool_data: boolean;
  red_pool_data: boolean;
  data_warning: string | null;
  breakdown: WinProbBreakdown;
  blue_assigned: AssignedPick[];
  red_assigned: AssignedPick[];
  blue_open_roles: Role[];
  red_open_roles: Role[];
  blue_radar: CompositionRadar;
  red_radar: CompositionRadar;
  globally_locked: string[];
  unavailable_current: string[];
  legal_champions: string[];
  recommendations: Recommendation[];
  pool_squeeze_alerts: PoolSqueezeAlert[];
  fearless_depletion_pct: number;
}

export interface PresetResponse {
  preset: string;
  state: DraftState;
  evaluation: DraftEvaluation;
}

export interface SimulateStepResponse {
  state: DraftState;
  applied_champion: string;
  evaluation: DraftEvaluation;
}

export interface SimulateToEndResponse {
  state: DraftState;
  history: DraftState[];
  evaluation: DraftEvaluation;
}

async function apiJson<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    ...init,
    headers: {
      'content-type': 'application/json',
      ...(init?.headers ?? {}),
    },
  });
  // A proxy in front of the server answers with HTML when the server is down.
  const data = await res.json().catch(() => null);
  if (!res.ok || data === null) {
    const msg = typeof data?.error === 'string' ? data.error : `The server returned HTTP ${res.status}. Try again.`;
    throw new Error(msg);
  }
  return data as T;
}

export function fetchHealth(): Promise<HealthResponse> {
  return apiJson('/api/health');
}

export async function fetchChampions(): Promise<Champion[]> {
  const res = await apiJson<{ count: number; champions: Champion[] }>('/api/champions');
  return res.champions;
}

export async function fetchSeries(): Promise<{ mode: DataMode; series: SeriesSummary[] }> {
  return apiJson('/api/series');
}

export function fetchDossier(seriesId: string): Promise<SeriesDossier> {
  return apiJson(`/api/series/${encodeURIComponent(seriesId)}/dossier`);
}

export function fetchPreset(seriesId: string, preset: string): Promise<PresetResponse> {
  return apiJson(
    `/api/draft/preset/${encodeURIComponent(seriesId)}/${encodeURIComponent(preset)}`,
  );
}

export function evaluateDraft(state: DraftState): Promise<DraftEvaluation> {
  return apiJson('/api/draft/evaluate', {
    method: 'POST',
    body: JSON.stringify(state),
  });
}

export function simulateStep(
  state: DraftState,
  championId?: string,
  autoPick = false,
): Promise<SimulateStepResponse> {
  return apiJson('/api/draft/simulate-step', {
    method: 'POST',
    body: JSON.stringify({
      state,
      champion_id: championId ?? null,
      auto_pick: autoPick,
    }),
  });
}

export function simulateToEnd(state: DraftState): Promise<SimulateToEndResponse> {
  return apiJson('/api/draft/simulate-to-end', {
    method: 'POST',
    body: JSON.stringify({ state }),
  });
}
