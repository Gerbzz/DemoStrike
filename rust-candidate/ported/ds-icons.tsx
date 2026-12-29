// Uniform 1.75px-stroke SVG icon set for DemoStrike (Craft Floor: zero Unicode glyphs as UI icons).
import React from 'react';

type IconProps = {
  size?: number;
  className?: string;
};

function baseProps(size: number, className?: string) {
  return {
    width: size,
    height: size,
    viewBox: '0 0 20 20',
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: 1.75,
    strokeLinecap: 'round' as const,
    strokeLinejoin: 'round' as const,
    'aria-hidden': true as const,
    className,
    style: { flexShrink: 0, fill: 'none' },
  };
}

export function IconRefresh({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M16.5 10a6.5 6.5 0 1 1-1.7-4.4" />
      <path d="M16.5 3.5v3.2h-3.2" />
    </svg>
  );
}

export function IconArrowRight({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M4 10h12" />
      <path d="M11.5 5.5 16 10l-4.5 4.5" />
    </svg>
  );
}

export function IconArrowLeft({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M16 10H4" />
      <path d="M8.5 5.5 4 10l4.5 4.5" />
    </svg>
  );
}

export function IconStar({ size = 14, filled = false, className }: IconProps & { filled?: boolean }) {
  return (
    <svg
      {...baseProps(size, className)}
      style={{ flexShrink: 0, fill: filled ? 'currentColor' : 'none' }}
    >
      <path d="m10 2.5 2.3 4.7 5.2.7-3.75 3.65.88 5.2L10 14.3l-4.63 2.45.88-5.2L2.5 7.9l5.2-.7L10 2.5Z" />
    </svg>
  );
}

export function IconPlus({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M10 4.5v11" />
      <path d="M4.5 10h11" />
    </svg>
  );
}

export function IconMinus({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M4.5 10h11" />
    </svg>
  );
}

export function IconClose({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="m5 5 10 10" />
      <path d="M15 5 5 15" />
    </svg>
  );
}

export function IconCheck({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="m4.5 10.5 3.5 3.5 7.5-8" />
    </svg>
  );
}

export function IconUpload({ size = 15, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M10 13V4" />
      <path d="m6.2 7.8 3.8-3.8 3.8 3.8" />
      <path d="M3.5 13.5v2a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1v-2" />
    </svg>
  );
}

export function IconFolder({ size = 15, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M2.5 5.5a1.5 1.5 0 0 1 1.5-1.5h3.4l1.6 1.8H16a1.5 1.5 0 0 1 1.5 1.5v7.2a1.5 1.5 0 0 1-1.5 1.5H4a1.5 1.5 0 0 1-1.5-1.5V5.5Z" />
    </svg>
  );
}

export function IconFilm({ size = 15, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <rect x="2.5" y="4" width="15" height="12" rx="1.8" />
      <path d="M6.5 4v12M13.5 4v12M2.5 8h4M13.5 8h4M2.5 12h4M13.5 12h4" />
    </svg>
  );
}

export function IconSliders({ size = 15, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M3.5 5.5h13M3.5 10h13M3.5 14.5h13" />
      <circle cx="7" cy="5.5" r="1.5" fill="currentColor" />
      <circle cx="13" cy="10" r="1.5" fill="currentColor" />
      <circle cx="8.5" cy="14.5" r="1.5" fill="currentColor" />
    </svg>
  );
}

export function IconKeyboard({ size = 15, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <rect x="2.5" y="4.5" width="15" height="11" rx="2" />
      <path d="M5.5 8.5h1M9.5 8.5h1M13.5 8.5h1M6.5 12h7" />
    </svg>
  );
}

export function IconDownload({ size = 15, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M10 3.5v9" />
      <path d="m6.2 8.7 3.8 3.8 3.8-3.8" />
      <path d="M3.5 15.5h13" />
    </svg>
  );
}

export function IconExternal({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M11 3.5h5.5V9" />
      <path d="M16.5 3.5 9.5 10.5" />
      <path d="M14.5 12v3a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 15V7A1.5 1.5 0 0 1 5 5.5h3" />
    </svg>
  );
}

export function IconMinimize({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M4 10h12" />
    </svg>
  );
}

export function IconMaximize({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <rect x="4" y="4" width="12" height="12" rx="1.2" />
    </svg>
  );
}

export function IconRestore({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <rect x="3.5" y="6" width="10" height="10" rx="1.2" />
      <path d="M6.5 6V4.7A1.2 1.2 0 0 1 7.7 3.5h7.6a1.2 1.2 0 0 1 1.2 1.2v7.6a1.2 1.2 0 0 1-1.2 1.2H13.5" />
    </svg>
  );
}

export function IconMatches({ size = 18, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <rect x="3" y="4" width="14" height="13" rx="2" />
      <path d="M3 8.5h14M7 2.5v3M13 2.5v3" />
    </svg>
  );
}

export function IconPlayers({ size = 18, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <circle cx="10" cy="6.8" r="3" />
      <path d="M4.2 16.5c.7-3 3-4.7 5.8-4.7s5.1 1.7 5.8 4.7" />
    </svg>
  );
}

export function IconTeams({ size = 18, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <circle cx="7.5" cy="7" r="2.5" />
      <circle cx="13.5" cy="7.5" r="2" />
      <path d="M3 16.5c.6-2.5 2.3-4 4.5-4s3.9 1.5 4.5 4" />
      <path d="M12.2 12.8c1.9.3 3.3 1.6 3.8 3.7" />
    </svg>
  );
}

export function IconQueue({ size = 18, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M4 5.5h12M4 10h9M4 14.5h6" />
      <path d="m13.5 13 1.5 1.5 2.5-3" />
    </svg>
  );
}

export function IconSettings({ size = 18, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <circle cx="10" cy="10" r="2.6" />
      <path d="M10 3v1.8M10 15.2V17M3 10h1.8M15.2 10H17M5.05 5.05l1.28 1.28M13.67 13.67l1.28 1.28M14.95 5.05l-1.28 1.28M6.33 13.67l-1.28 1.28" />
    </svg>
  );
}

export function IconPinned({ size = 18, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="M10 3.2 12 7.3l4.5.65-3.25 3.15.77 4.45L10 13.45 5.98 15.55l.77-4.45L3.5 7.95 8 7.3 10 3.2Z" />
    </svg>
  );
}

export function IconChevronDown({ size = 14, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <path d="m5.5 7.5 4.5 4.5 4.5-4.5" />
    </svg>
  );
}

export function IconRadar({ size = 15, className }: IconProps) {
  return (
    <svg {...baseProps(size, className)}>
      <circle cx="10" cy="10" r="7" />
      <circle cx="10" cy="10" r="3.5" />
      <path d="M10 10 15 5" />
    </svg>
  );
}
