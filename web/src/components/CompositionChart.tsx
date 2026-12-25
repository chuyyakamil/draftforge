import type { CompositionRadar } from '../api/client';

const AXES = [
  { key: 'engage', label: 'Engage' },
  { key: 'frontline', label: 'Frontline' },
  { key: 'scaling', label: 'Scaling' },
  { key: 'poke', label: 'Poke' },
  { key: 'pick', label: 'Pick' },
] as const;

const CX = 150;
const CY = 108;
const R = 78;

function pointAt(idx: number, pct: number): [number, number] {
  const angle = -Math.PI / 2 + (idx * 2 * Math.PI) / AXES.length;
  const r = (Math.max(0, pct) / 100) * R;
  return [CX + Math.cos(angle) * r, CY + Math.sin(angle) * r];
}

function polygon(value: (idx: number) => number): string {
  return AXES.map((_, i) =>
    pointAt(i, value(i))
      .map((n) => n.toFixed(1))
      .join(','),
  ).join(' ');
}

interface CompositionChartProps {
  blue: CompositionRadar;
  red: CompositionRadar;
  blueCode: string;
  redCode: string;
}

export function CompositionChart({ blue, red, blueCode, redCode }: CompositionChartProps) {
  const shape = (radar: CompositionRadar) =>
    polygon((i) => Math.min(100, radar[AXES[i].key]));

  return (
    <section className="panel" aria-labelledby="comp-title">
      <div className="panel-head">
        <h2 id="comp-title">Composition radar</h2>
        <p>Average of the drafted champions, 0 to 100</p>
      </div>
      <div className="radar-split">
        <svg viewBox="0 0 300 206" aria-hidden="true">
          {[25, 50, 75, 100].map((ring) => (
            <polygon key={ring} className="ring" points={polygon(() => ring)} />
          ))}
          {AXES.map((axis, i) => {
            const [x2, y2] = pointAt(i, 100);
            const [lx, ly] = pointAt(i, 117);
            const side = Math.round(lx - CX);
            return (
              <g key={axis.key}>
                <line className="ring" x1={CX} y1={CY} x2={x2} y2={y2} />
                <text
                  className="svg-label"
                  x={lx}
                  y={ly}
                  textAnchor={Math.abs(side) < 60 ? 'middle' : side > 0 ? 'start' : 'end'}
                  dominantBaseline="middle"
                >
                  {axis.label}
                </text>
              </g>
            );
          })}
          <polygon className="poly-red" points={shape(red)} />
          <polygon className="poly-blue" points={shape(blue)} />
        </svg>

        <table className="table comp-table">
          <thead>
            <tr>
              <th scope="col">Trait</th>
              <th scope="col" className="right t-blue">
                {blueCode}
              </th>
              <th scope="col" className="right t-red">
                {redCode}
              </th>
            </tr>
          </thead>
          <tbody>
            {AXES.map((axis) => (
              <tr key={axis.key}>
                <td>{axis.label}</td>
                <td className="right num">{Math.round(blue[axis.key])}</td>
                <td className="right num">{Math.round(red[axis.key])}</td>
              </tr>
            ))}
            <tr>
              <td>AP / AD damage</td>
              <td className="right num">{damageSplit(blue)}</td>
              <td className="right num">{damageSplit(red)}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  );
}

function damageSplit(radar: CompositionRadar): string {
  return `${Math.round(radar.ap_ratio * 100)} / ${Math.round(radar.ad_ratio * 100)}%`;
}
