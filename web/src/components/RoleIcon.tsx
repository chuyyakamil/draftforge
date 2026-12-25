import type { Role } from '../api/client';

interface IconProps {
  size?: number;
}

/** Lane glyphs drawn for this project. No Riot assets. */
export function RoleIcon({ role, size = 14 }: { role: Role; size?: number }) {
  const common = {
    width: size,
    height: size,
    viewBox: '0 0 16 16',
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: 1.65,
    strokeLinecap: 'round' as const,
    strokeLinejoin: 'round' as const,
  };

  switch (role) {
    case 'TOP':
      return (
        <svg {...common} aria-hidden="true">
          <path d="M2.5 11.5V3.5a1 1 0 0 1 1-1h8" />
          <path d="M13.5 6.5v6a1 1 0 0 1-1 1h-6" opacity="0.32" />
          <rect x="6.5" y="6.5" width="3" height="3" rx="0.6" opacity="0.5" />
        </svg>
      );
    case 'JGL':
      return (
        <svg {...common} aria-hidden="true">
          <path d="M8 2.2v11.6" />
          <path d="M4.2 6.8C4.2 4.8 6 3.5 8 3.5s3.8 1.3 3.8 3.3" />
          <path d="M3.2 11.2c1.4-.9 3-1.4 4.8-1.4s3.4.5 4.8 1.4" />
        </svg>
      );
    case 'MID':
      return (
        <svg {...common} aria-hidden="true">
          <path d="M3 13L13 3" />
          <path d="M3 7V3h4" opacity="0.32" />
          <path d="M13 9v4H9" opacity="0.32" />
        </svg>
      );
    case 'BOT':
      return (
        <svg {...common} aria-hidden="true">
          <path d="M13.5 4.5v8a1 1 0 0 1-1 1h-8" />
          <path d="M2.5 9.5v-6a1 1 0 0 1 1-1h6" opacity="0.32" />
          <rect x="6.5" y="6.5" width="3" height="3" rx="0.6" opacity="0.5" />
        </svg>
      );
    case 'SUP':
      return (
        <svg {...common} aria-hidden="true">
          <path d="M8 2.2l4.8 2v3.6c0 2.9-2 5-4.8 6-2.8-1-4.8-3.1-4.8-6V4.2L8 2.2z" />
          <path d="M8 5.8v4.2M6 7.9h4" />
        </svg>
      );
  }
}

export function BrandGlyph({ size = 18 }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.9"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <polygon points="12 2.5 20.5 7.4 20.5 16.6 12 21.5 3.5 16.6 3.5 7.4" />
      <path d="M12 2.5v19" opacity="0.45" />
      <path d="M7.5 10l4.5 2.6 4.5-2.6" />
    </svg>
  );
}
