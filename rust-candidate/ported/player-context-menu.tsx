import React from 'react';
import { ContextMenu } from 'csdm/ui/components/context-menu/context-menu';
import { NavigateToPlayerItem } from '../upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-player-item';
import { PinPlayerItem } from 'csdm/ui/components/context-menu/items/pin-player-item';
import { CopySteamIdItem } from 'csdm/ui/components/context-menu/items/copy-steamid-item';
import { OpenSteamProfileItem } from 'csdm/ui/components/context-menu/items/open-steam-profile-item';
import { CommentItem } from 'csdm/ui/components/context-menu/items/comment-item';
import { Separator } from 'csdm/ui/components/context-menu/separator';
import { lastArrayItem } from 'csdm/common/array/last-array-item';
import type { PlayerTable } from 'csdm/common/types/player-table';

type Props = {
  players: PlayerTable[];
  onCommentClick: () => void;
};

// Exposes only working local SQLite actions (omits unported XLSX export, tags CRUD, and name override).
export function PlayerContextMenu({ players, onCommentClick }: Props) {
  if (players.length === 0) {
    return null;
  }

  const playerSteamIds = players.map((player) => player.steamId);
  const selectedPlayerSteamId = lastArrayItem(playerSteamIds);
  const isMultipleSelection = playerSteamIds.length > 1;

  return (
    <ContextMenu>
      <NavigateToPlayerItem steamId={selectedPlayerSteamId} />
      <Separator />
      {!isMultipleSelection && <CommentItem onClick={onCommentClick} />}
      <CopySteamIdItem steamIds={playerSteamIds} />
      <OpenSteamProfileItem steamIds={playerSteamIds} />
      <PinPlayerItem steamId={selectedPlayerSteamId} />
    </ContextMenu>
  );
}
