import type { Champion } from '../api/client';

interface ChampEmblemProps {
  champion?: Champion;
  fallbackId: string;
  size?: 'sm' | 'md';
}

export function ChampEmblem({ champion, fallbackId, size = 'md' }: ChampEmblemProps) {
  return (
    <span className={`emblem ${size}`} aria-hidden="true">
      {champion?.monogram ?? fallbackId.slice(0, 2).toUpperCase()}
    </span>
  );
}
