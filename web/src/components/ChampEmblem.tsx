import type { Champion, DamageType } from '../api/client';

interface ChampEmblemProps {
  champion?: Champion;
  fallbackId?: string;
  size?: 'sm' | 'md';
  locked?: boolean;
}

function dmgColor(dmg?: DamageType): string {
  switch (dmg) {
    case 'AP':
      return '#38bdf8';
    case 'AD':
      return '#f97316';
    case 'HYBRID':
      return '#a78bfa';
    default:
      return '#64748b';
  }
}

export function ChampEmblem({
  champion,
  fallbackId,
  size = 'md',
  locked = false,
}: ChampEmblemProps) {
  const hue = champion?.accent_hue ?? 208;
  const monogram =
    champion?.monogram ??
    (fallbackId ? fallbackId.slice(0, 2).toUpperCase() : '--');

  return (
    <div
      className={`emblem ${size === 'sm' ? 'sm' : ''} ${locked ? 'locked' : ''}`}
      style={{
        background: `linear-gradient(145deg, hsla(${hue}, 62%, 34%, 0.36), hsla(${hue}, 42%, 14%, 0.72))`,
        borderColor: `hsla(${hue}, 65%, 56%, 0.38)`,
        color: `hsl(${hue}, 82%, 82%)`,
      }}
      title={champion ? `${champion.name} (${champion.damage})` : fallbackId}
    >
      <span>{monogram}</span>
      {champion && (
        <span
          className="emblem-dmg"
          style={{ backgroundColor: dmgColor(champion.damage) }}
        />
      )}
    </div>
  );
}
