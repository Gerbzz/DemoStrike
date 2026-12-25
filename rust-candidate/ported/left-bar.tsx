import React from 'react';
import { AnalysesLink } from '../upstream/cs-demo-manager/src/ui/left-bar/analyses-link';
import { SettingsButton } from '../upstream/cs-demo-manager/src/ui/left-bar/settings-button';
import { PinnedPlayerLink } from '../upstream/cs-demo-manager/src/ui/left-bar/pinned-player-link';
import { PlayersLink } from '../upstream/cs-demo-manager/src/ui/left-bar/players-link';
import { MatchesLink } from '../upstream/cs-demo-manager/src/ui/left-bar/matches-link';
import { DemosLink } from '../upstream/cs-demo-manager/src/ui/left-bar/demos-link';
import { SearchLink } from '../upstream/cs-demo-manager/src/ui/left-bar/search-link';
import { TeamsLink } from '../upstream/cs-demo-manager/src/ui/left-bar/teams-link';
import { VideoQueueLink } from '../upstream/cs-demo-manager/src/ui/left-bar/video-queue-link';

// Online-only CS Demo Manager integrations (FACEIT / 5EPlay / Renown downloads
// and Steam VAC ban polling) are intentionally hidden in offline DemoStrike.
export function LeftBar() {
  return (
    <div className="flex no-scrollbar h-full w-[60px] flex-col items-center overflow-y-auto border-r border-r-gray-300 bg-gray-50">
      <PinnedPlayerLink />
      <div className="my-8 flex w-full px-12">
        <div className="h-px w-full bg-gray-600" />
      </div>
      <MatchesLink />
      <DemosLink />
      <PlayersLink />
      <TeamsLink />
      <SearchLink />
      <AnalysesLink />
      <VideoQueueLink />
      <SettingsButton />
    </div>
  );
}
