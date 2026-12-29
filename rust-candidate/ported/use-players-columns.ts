import { useMemo } from 'react';
import { usePlayersColumns as useUpstreamPlayersColumns } from '../upstream/cs-demo-manager/src/ui/players/table/use-players-columns';

const OFFLINE_REMOVED_COLUMN_IDS = new Set(['tags', 'rank', 'bans', 'last-ban-date']);

// Strips offline-dead always-empty Tags, Rank (synthetic badge), Bans, and Last ban date columns.
export function usePlayersColumns() {
  const upstreamColumns = useUpstreamPlayersColumns();
  return useMemo(
    () => upstreamColumns.filter((column) => !OFFLINE_REMOVED_COLUMN_IDS.has(column.id)),
    [upstreamColumns],
  );
}
