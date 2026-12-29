import React from 'react';
import { CenteredContent } from 'csdm/ui/components/content';

export function UnsupportedMap() {
  return (
    <CenteredContent>
      <div className="ds-surface flex max-w-[520px] flex-col gap-y-8 p-24 text-center" role="status">
        <h2 className="text-subtitle text-gray-900">Map radar calibration unavailable</h2>
        <p className="text-gray-700">
          This map does not have verified Counter-Strike 2 coordinate calibration in DemoStrike yet.
          Calibrated radar heatmaps are built in for de_ancient, de_anubis, de_cache, de_cbble,
          de_dust2, de_inferno, de_mirage, de_nuke, de_overpass, de_train, and de_vertigo.
        </p>
      </div>
    </CenteredContent>
  );
}
