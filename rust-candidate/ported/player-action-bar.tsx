import React from 'react';
import { ActionBar } from 'csdm/ui/components/action-bar';
import { PlayerFilterDropdown } from '../upstream/cs-demo-manager/src/ui/player/player-filter-dropdown';
import { PlayerSteamLink } from '../upstream/cs-demo-manager/src/ui/player/player-steam-link';
import { useUnsafePlayer } from '../upstream/cs-demo-manager/src/ui/player/use-unsafe-player';

// Removes unported XLSX export and Postgres tag dialogs while keeping live Steam link and filters.
export function PlayerActionBar() {
  const player = useUnsafePlayer();

  return (
    <ActionBar
      start={
        player ? (
          <div className="flex items-center gap-x-10">
            <PlayerSteamLink player={player} />
            <span className="ds-mono text-caption text-gray-700">{player.steamId}</span>
          </div>
        ) : null
      }
      end={<PlayerFilterDropdown />}
    />
  );
}
