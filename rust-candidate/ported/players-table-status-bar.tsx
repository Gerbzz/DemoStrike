import React from 'react';
import { TableStatusBarSeparator } from 'csdm/ui/components/table/status-bar/table-status-bar-separator';
import { TableStatusBar } from 'csdm/ui/components/table/status-bar/table-status-bar';
import { PlayerCount } from '../upstream/cs-demo-manager/src/ui/players/table/player-count';
import { SelectedPlayerCount } from '../upstream/cs-demo-manager/src/ui/players/table/selected-player-count';

// Offline-only Players status bar: omits VAC/Game/Community ban indicators.
export function PlayersTableStatusBar() {
  return (
    <TableStatusBar>
      <PlayerCount />
      <TableStatusBarSeparator />
      <SelectedPlayerCount />
    </TableStatusBar>
  );
}
