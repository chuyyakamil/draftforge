import type { Champion, DraftEvaluation, DraftState, Side } from '../api/client';
import { sentenceCase } from '../format';
import { ChampEmblem } from './ChampEmblem';
import { RoleIcon } from './RoleIcon';

const SLOTS = [0, 1, 2, 3, 4];

interface SidePanelProps {
  side: Side;
  teamName: string;
  draftState: DraftState;
  evaluation: DraftEvaluation;
  champMap: Map<string, Champion>;
}

export function SidePanel({ side, teamName, draftState, evaluation, champMap }: SidePanelProps) {
  const isBlue = side === 'blue';
  const code = isBlue ? draftState.blue_team : draftState.red_team;
  const bans = isBlue ? draftState.blue_bans : draftState.red_bans;
  const picks = isBlue ? draftState.blue_picks : draftState.red_picks;
  const assigned = isBlue ? evaluation.blue_assigned : evaluation.red_assigned;
  const openRoles = isBlue ? evaluation.blue_open_roles : evaluation.red_open_roles;
  const hasPools = isBlue ? evaluation.blue_pool_data : evaluation.red_pool_data;
  const alerts = evaluation.pool_squeeze_alerts.filter((a) => a.side === side);
  const prefix = isBlue ? 'B' : 'R';
  const turn = evaluation.current_turn;
  const isTurn = (action: 'ban' | 'pick', idx: number) =>
    turn?.side === side &&
    turn.action === action &&
    (action === 'ban' ? bans : picks).length === idx;

  return (
    <section className={`panel side-panel ${side}`} aria-label={`${code}, ${side} side`}>
      <div className="side-head">
        <h2 className={`t-${side}`}>{code}</h2>
        <span className="muted small">{teamName}</span>
        <span className="num small muted">{picks.length}/5 picks</span>
      </div>

      <div>
        <h3 className="label">Bans</h3>
        <ul className="ban-row">
          {SLOTS.map((idx) => {
            const id = bans[idx];
            return (
              <li
                key={idx}
                className={`ban-slot ${id ? '' : 'empty'} ${isTurn('ban', idx) ? 'active-turn' : ''}`}
              >
                {id ? (champMap.get(id)?.name ?? id) : <span className="num">{prefix + (idx + 1)}</span>}
              </li>
            );
          })}
        </ul>
      </div>

      <div>
        <h3 className="label">Picks</h3>
        <ul className="pick-list">
          {SLOTS.map((idx) => {
            const pick = assigned[idx];
            if (!pick) {
              const active = isTurn('pick', idx);
              return (
                <li key={idx} className={`pick-slot empty ${active ? 'active-turn' : ''}`}>
                  <span className="num">{prefix + (idx + 1)}</span>
                  <span>{active ? 'Picking now' : 'Open'}</span>
                </li>
              );
            }
            return (
              <li key={idx} className="pick-slot">
                <ChampEmblem
                  champion={champMap.get(pick.champion_id)}
                  fallbackId={pick.champion_id}
                />
                <div className="pick-meta">
                  <div className="row-between">
                    <strong>{pick.champion_name}</strong>
                    <span className="role">
                      <RoleIcon role={pick.role} size={12} />
                      {pick.role}
                    </span>
                  </div>
                  <div className="row-between small muted">
                    <span>{pick.player_handle ?? 'Unassigned'}</span>
                    <span className="num">
                      {pick.comfort !== null
                        ? `${Math.round(pick.comfort * 100)}% comfort`
                        : hasPools
                          ? 'Off-pool'
                          : 'No pool data'}
                    </span>
                  </div>
                </div>
              </li>
            );
          })}
        </ul>
      </div>

      <ul className="alerts">
        <li className="row-between">
          <span>Open roles</span>
          <span className="num small">{openRoles.join(' ') || 'None'}</span>
        </li>
        {alerts.map((a) => (
          <li key={`${a.player_handle}-${a.role}`}>
            <strong className={a.severity === 'CRITICAL' ? 't-warn' : ''}>
              {sentenceCase(a.severity)} squeeze.
            </strong>{' '}
            {a.message}
          </li>
        ))}
      </ul>
    </section>
  );
}
