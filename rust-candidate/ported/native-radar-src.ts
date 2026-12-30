import { Game } from 'csdm/common/types/counter-strike';
import type { Map as CsdmMap } from 'csdm/common/types/map';
import { RadarLevel } from 'csdm/ui/maps/radar-level';
import { useMapsState } from 'csdm/ui/maps/use-maps-state';
import { selectedRadarFile } from './native-selected-radar';

export type CalibratedMapSpec = Pick<CsdmMap, 'posX' | 'posY' | 'scale' | 'radarSize' | 'thresholdZ'>;

// Canonical 11-map CS2 coordinate calibration shared with src/replay2d/maps.rs,
// including corrected de_cbble (-3615, 2712, 4.724792) and 2-level Z thresholds.
export const CALIBRATED_CS2_MAPS: Record<string, CalibratedMapSpec> = {
  de_ancient: { posX: -2953, posY: 2164, scale: 5, radarSize: 1024, thresholdZ: null },
  de_anubis: { posX: -2796, posY: 3328, scale: 5.22, radarSize: 1024, thresholdZ: null },
  de_cache: { posX: -2000, posY: 3250, scale: 5.5, radarSize: 1024, thresholdZ: null },
  de_cbble: { posX: -3615, posY: 2712, scale: 4.724792, radarSize: 1024, thresholdZ: null },
  de_dust2: { posX: -2476, posY: 3239, scale: 4.4, radarSize: 1024, thresholdZ: null },
  de_inferno: { posX: -2087, posY: 3870, scale: 4.9, radarSize: 1024, thresholdZ: null },
  de_mirage: { posX: -3230, posY: 1713, scale: 5, radarSize: 1024, thresholdZ: null },
  de_nuke: { posX: -3453, posY: 2887, scale: 7, radarSize: 1024, thresholdZ: -495 },
  de_overpass: { posX: -4831, posY: 1781, scale: 5.2, radarSize: 1024, thresholdZ: null },
  de_train: { posX: -2308, posY: 2078, scale: 4.082077, radarSize: 1024, thresholdZ: -50 },
  de_vertigo: { posX: -3168, posY: 1762, scale: 4, radarSize: 1024, thresholdZ: 11700 },
};

export function buildCalibratedMap(mapName: string): CsdmMap | null {
  const spec = CALIBRATED_CS2_MAPS[mapName];
  if (!spec) return null;
  return {
    id: mapName,
    name: mapName,
    game: Game.CS2,
    posX: spec.posX,
    posY: spec.posY,
    scale: spec.scale,
    radarSize: spec.radarSize,
    thresholdZ: spec.thresholdZ,
    radarFilePath: undefined,
    lowerRadarFilePath: undefined,
    thumbnailFilePath: undefined,
  };
}

const radarBlobCache = new WeakMap<File, string>();
const gridSvgCache = new Map<string, string>();

export function selectedRadarObjectUrl(mapName: string): string | null {
  const file = selectedRadarFile(mapName);
  if (!file) return null;
  let url = radarBlobCache.get(file);
  if (!url) {
    url = URL.createObjectURL(file);
    radarBlobCache.set(file, url);
  }
  return url;
}

export function tacticalGridRadarDataUri(mapName: string, radarLevel: RadarLevel = RadarLevel.Upper): string {
  const key = `${mapName}:${radarLevel}`;
  const cached = gridSvgCache.get(key);
  if (cached) return cached;

  const lines: string[] = [];
  for (let i = 0; i <= 16; i++) {
    const pos = i * 64;
    const major = i % 4 === 0;
    const stroke = major ? '#2e2e2e' : '#1d1d1d';
    const width = major ? '3' : '1.5';
    lines.push(`<line x1="${pos}" y1="0" x2="${pos}" y2="1024" stroke="${stroke}" stroke-width="${width}"/>`);
    lines.push(`<line x1="0" y1="${pos}" x2="1024" y2="${pos}" stroke="${stroke}" stroke-width="${width}"/>`);
  }
  const safeLabel = mapName.replace(/[^A-Za-z0-9_-]/g, '');
  const levelLabel = radarLevel === RadarLevel.Lower ? ' · LOWER' : '';
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">`
    + `<defs><radialGradient id="g" cx="50%" cy="50%" r="65%"><stop offset="0%" stop-color="#1c1c1c"/><stop offset="100%" stop-color="#0a0a0a"/></radialGradient></defs>`
    + `<rect width="1024" height="1024" fill="url(#g)"/>`
    + lines.join('')
    + `<rect x="176" y="192" width="240" height="224" rx="20" fill="#242424" fill-opacity="0.72" stroke="#404040" stroke-width="4"/>`
    + `<rect x="608" y="560" width="256" height="240" rx="20" fill="#242424" fill-opacity="0.72" stroke="#404040" stroke-width="4"/>`
    + `<rect x="448" y="320" width="128" height="360" rx="16" fill="#202020" fill-opacity="0.68" stroke="#363636" stroke-width="3"/>`
    + `<line x1="416" y1="304" x2="608" y2="680" stroke="#f97316" stroke-opacity="0.5" stroke-width="5" stroke-dasharray="14 10"/>`
    + `<circle cx="512" cy="512" r="96" fill="none" stroke="#4a4a4a" stroke-opacity="0.45" stroke-width="3"/>`
    + `<line x1="472" y1="512" x2="552" y2="512" stroke="#f97316" stroke-width="4"/>`
    + `<line x1="512" y1="472" x2="512" y2="552" stroke="#f97316" stroke-width="4"/>`
    + `<circle cx="512" cy="512" r="10" fill="#f97316"/>`
    + `<text x="272" y="322" fill="#b3b3b3" font-family="sans-serif" font-size="68" font-weight="700">B</text>`
    + `<text x="712" y="704" fill="#b3b3b3" font-family="sans-serif" font-size="68" font-weight="700">A</text>`
    + `<text x="28" y="54" fill="#d4d4d4" font-family="sans-serif" font-size="26" font-weight="600">${safeLabel}${levelLabel} · 1024x1024 CALIBRATED</text>`
    + `</svg>`;
  const uri = `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
  gridSvgCache.set(key, uri);
  return uri;
}

function isWebSafeSrc(src: string | undefined): src is string {
  if (!src) return false;
  return src.startsWith('data:') || src.startsWith('blob:') || src.startsWith('asset:') || src.startsWith('http://') || src.startsWith('https://');
}

export function useGetMapRadarSrc() {
  const { entities: maps } = useMapsState();

  return (mapName: string | undefined, _game: Game, radarLevel: RadarLevel = RadarLevel.Upper): string | undefined => {
    if (!mapName) return undefined;

    if (radarLevel === RadarLevel.Upper) {
      const localUrl = selectedRadarObjectUrl(mapName);
      if (localUrl) return localUrl;
    }

    const existing = maps.find((m) => m.name === mapName);
    const candidatePath = radarLevel === RadarLevel.Lower ? existing?.lowerRadarFilePath : existing?.radarFilePath;
    if (isWebSafeSrc(candidatePath)) {
      return candidatePath;
    }

    if (CALIBRATED_CS2_MAPS[mapName] || existing) {
      if (radarLevel === RadarLevel.Lower) {
        const threshold = existing?.thresholdZ ?? CALIBRATED_CS2_MAPS[mapName]?.thresholdZ ?? null;
        if (threshold === null) return undefined;
      }
      return tacticalGridRadarDataUri(mapName, radarLevel);
    }

    return undefined;
  };
}
