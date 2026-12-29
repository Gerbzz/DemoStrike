import type { Game } from 'csdm/common/types/counter-strike';
import { selectedRadarObjectUrl, tacticalGridRadarDataUri } from './native-radar-src';

// Replaces upstream file:// map thumbnails (which produced malformed CSP-blocked
// file://data:image/svg+xml URLs) with calibrated radar blob/SVG data URIs.
export function useGetMapThumbnailSrc() {
  return (name: string, _game?: Game): string => {
    const safeName = name && name.trim().length > 0 ? name.trim() : 'unknown';
    return selectedRadarObjectUrl(safeName) ?? tacticalGridRadarDataUri(safeName);
  };
}
