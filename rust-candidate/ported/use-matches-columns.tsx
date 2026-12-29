import { useMemo } from 'react';
import type { MatchesFocus } from 'csdm/ui/components/matches/matches-focus';
import { useMatchesColumns as useUpstreamMatchesColumns } from '../upstream/cs-demo-manager/src/ui/components/matches/use-matches-columns';

const OFFLINE_REMOVED_COLUMN_IDS = new Set(['tags', 'bans']);

// Strips offline-dead always-empty Tags and Bans columns from Player & Team Matches tables.
export function useMatchesColumns(focus: MatchesFocus) {
  const upstreamColumns = useUpstreamMatchesColumns(focus);
  return useMemo(
    () => upstreamColumns.filter((column) => !OFFLINE_REMOVED_COLUMN_IDS.has(column.id)),
    [upstreamColumns],
  );
}
