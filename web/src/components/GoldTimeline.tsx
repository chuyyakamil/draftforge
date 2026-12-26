import { useEffect, useRef, useState } from 'react';
import type { GameRecord } from '../api/client';
import { signed } from '../format';

const HEIGHT = 240;
const PAD = { left: 44, right: 16, top: 14, bottom: 28 };

export function formatDuration(sec: number): string {
  return `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, '0')}`;
}

interface GoldTimelineProps {
  games: GameRecord[];
  selected: number;
  onSelect: (idx: number) => void;
}

export function GoldTimeline({ games, selected, onSelect }: GoldTimelineProps) {
  const [minute, setMinute] = useState(15);
  const [width, setWidth] = useState(620);
  const wrap = useRef<HTMLDivElement>(null);

  // The viewBox follows the container so axis text stays at 12px on phones.
  useEffect(() => {
    const el = wrap.current;
    if (!el) return;
    const observer = new ResizeObserver(([entry]) => setWidth(Math.max(240, entry.contentRect.width)));
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const game = games[selected] ?? games[0];
  if (!game || game.timeline.length === 0) {
    return (
      <section className="panel">
        <p className="muted">This series has no gold timeline.</p>
      </section>
    );
  }

  const points = game.timeline;
  const plotW = width - PAD.left - PAD.right;
  const plotH = HEIGHT - PAD.top - PAD.bottom;
  const bound = Math.ceil(Math.max(4000, ...points.map((p) => Math.abs(p.blue_gold_diff))) / 4000) * 4000;
  const x = (idx: number) => PAD.left + (idx / Math.max(1, points.length - 1)) * plotW;
  const y = (gold: number) => PAD.top + ((bound - gold) / (2 * bound)) * plotH;
  const zero = y(0);

  const line = points.map((p, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)} ${y(p.blue_gold_diff).toFixed(1)}`).join(' ');
  const area = `${line} L${x(points.length - 1).toFixed(1)} ${zero} L${x(0).toFixed(1)} ${zero} Z`;

  const found = points.findIndex((p) => p.minute === minute);
  const active = found >= 0 ? found : points.length - 1;
  const at = points[active];
  const leader = at.blue_gold_diff >= 0 ? game.blue_team : game.red_team;

  return (
    <section className="panel" aria-labelledby="gold-title">
      <div className="panel-head">
        <div>
          <h2 id="gold-title">Gold difference by minute</h2>
          <p>
            <span className="t-blue">{game.blue_team}</span> ahead above zero,{' '}
            <span className="t-red">{game.red_team}</span> below.{' '}
            {game.winner === 'blue' ? game.blue_team : game.red_team} won in{' '}
            <span className="num">{formatDuration(game.duration_sec)}</span>
          </p>
        </div>
        <div className="btn-row" role="group" aria-label="Game">
          {games.map((g, idx) => (
            <button
              key={g.game_number}
              type="button"
              className="btn"
              aria-label={`Game ${g.game_number}`}
              aria-pressed={selected === idx}
              onClick={() => onSelect(idx)}
            >
              G{g.game_number}
            </button>
          ))}
        </div>
      </div>

      <div ref={wrap}>
        <svg className="chart" viewBox={`0 0 ${width} ${HEIGHT}`} height={HEIGHT} aria-hidden="true">
          <defs>
            <clipPath id="above-zero">
              <rect x="0" y="0" width={width} height={zero} />
            </clipPath>
            <clipPath id="below-zero">
              <rect x="0" y={zero} width={width} height={HEIGHT - zero} />
            </clipPath>
          </defs>
          {[bound, bound / 2, 0, -bound / 2, -bound].map((tick) => (
            <g key={tick}>
              <line
                x1={PAD.left}
                x2={width - PAD.right}
                y1={y(tick)}
                y2={y(tick)}
                stroke={tick === 0 ? 'var(--ink-2)' : 'var(--line)'}
              />
              <text className="svg-num" x={PAD.left - 8} y={y(tick)} textAnchor="end" dominantBaseline="middle">
                {tick === 0 ? '0' : `${signed(tick / 1000, 0)}k`}
              </text>
            </g>
          ))}
          <line
            x1={x(active)}
            x2={x(active)}
            y1={PAD.top}
            y2={PAD.top + plotH}
            stroke="var(--ink-2)"
            strokeDasharray="2 3"
          />
          {(['blue', 'red'] as const).map((side) => (
            <g key={side} clipPath={`url(#${side === 'blue' ? 'above' : 'below'}-zero)`}>
              <path d={area} fill={`var(--${side})`} fillOpacity="0.16" />
              <path className="chart-line" d={line} stroke={`var(--${side})`} />
            </g>
          ))}
          {points.map((p, i) => (
            <g key={p.minute}>
              <circle
                cx={x(i)}
                cy={y(p.blue_gold_diff)}
                r={i === active ? 5 : 3.5}
                fill={p.blue_gold_diff >= 0 ? 'var(--blue)' : 'var(--red)'}
                stroke="var(--panel)"
                strokeWidth="2"
              />
              <rect
                x={x(i) - plotW / points.length / 2}
                y={0}
                width={plotW / points.length}
                height={HEIGHT}
                fill="transparent"
                onPointerEnter={() => setMinute(p.minute)}
                onClick={() => setMinute(p.minute)}
              />
            </g>
          ))}
          {points.map((p, i) => (
            <text key={p.minute} className="svg-num" x={x(i)} y={HEIGHT - 8} textAnchor="middle">
              {p.minute}
            </text>
          ))}
        </svg>
      </div>

      <div className="btn-row" role="group" aria-label="Minute">
        {points.map((p) => (
          <button
            key={p.minute}
            type="button"
            className="btn"
            aria-pressed={p.minute === at.minute}
            onClick={() => setMinute(p.minute)}
          >
            <span className="num">{p.minute}m</span>
          </button>
        ))}
      </div>

      <div className="snapshot" aria-live="polite">
        <span>
          Gold@{at.minute}
          <span className="num">
            {leader} +{Math.abs(at.blue_gold_diff).toLocaleString('en-US')}
          </span>
        </span>
        <span>
          Voidgrubs
          <span className="num">
            {at.blue_grubs}-{at.red_grubs}
          </span>
        </span>
        <span>
          Dragons
          <span className="num">
            {at.blue_dragons}-{at.red_dragons}
          </span>
        </span>
        <span>
          Barons
          <span className="num">
            {at.blue_barons}-{at.red_barons}
          </span>
        </span>
      </div>

      <ul className="events">
        {game.events.map((e) => (
          <li key={`${e.minute}-${e.kind}`}>
            <span className="num muted">{e.minute}m</span>
            <span className={`num t-${e.side}`}>{e.side === 'blue' ? game.blue_team : game.red_team}</span>
            <span>{e.kind}</span>
            <span className="muted">{e.detail}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
