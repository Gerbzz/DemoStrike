import React from 'react';
import type { MatchTable } from 'csdm/common/types/match-table';
import { useDispatch } from 'csdm/ui/store/use-dispatch';
import { useMatchesColumns } from 'csdm/ui/components/matches/use-matches-columns';
import { TableName } from 'csdm/node/settings/table/table-name';
import { selectedMatchesChanged } from '../upstream/cs-demo-manager/src/ui/player/player-actions';
import { useSelectedMatchChecksums } from '../upstream/cs-demo-manager/src/ui/player/matches/use-selected-match-checksums';
import { useContextMenu } from 'csdm/ui/components/context-menu/use-context-menu';
import { ContextMenu } from 'csdm/ui/components/context-menu/context-menu';
import { ContextMenuItem } from 'csdm/ui/components/context-menu/context-menu-item';
import { Separator } from 'csdm/ui/components/context-menu/separator';
import { useNavigateToMatch } from 'csdm/ui/hooks/use-navigate-to-match';
import type { TableInstance } from 'csdm/ui/components/table/table-types';
import { useTable } from 'csdm/ui/components/table/use-table';
import { Table } from 'csdm/ui/components/table/table';
import { usePlayer } from '../upstream/cs-demo-manager/src/ui/player/use-player';
import { MatchesFocusContext } from 'csdm/ui/components/matches/matches-focus-context';
import type { MatchesFocus } from 'csdm/ui/components/matches/matches-focus';

function getRowId(match: MatchTable) {
  return match.checksum;
}

// Offline-only match context menu: exposes ONLY verified local actions
// (Open match, Reveal demo in Explorer, Copy checksum, Copy file path).
function OfflineMatchContextMenu({
  selectedMatches,
  siblingChecksums,
  onOpenMatch,
}: {
  selectedMatches: MatchTable[];
  siblingChecksums: string[];
  onOpenMatch: (checksum: string, siblings: string[]) => void;
}) {
  if (selectedMatches.length === 0) return null;
  const primary = selectedMatches[0];
  return (
    <ContextMenu>
      <ContextMenuItem onClick={() => onOpenMatch(primary.checksum, siblingChecksums)}>
        Open match
      </ContextMenuItem>
      {primary.demoFilePath && (
        <ContextMenuItem onClick={() => window.csdm.browseToFile(primary.demoFilePath)}>
          Reveal demo in Explorer
        </ContextMenuItem>
      )}
      <Separator />
      <ContextMenuItem
        onClick={() => {
          void navigator.clipboard?.writeText(selectedMatches.map((m) => m.checksum).join('\n'));
        }}
      >
        Copy checksum
      </ContextMenuItem>
      {primary.demoFilePath && (
        <ContextMenuItem
          onClick={() => {
            void navigator.clipboard?.writeText(selectedMatches.map((m) => m.demoFilePath).filter(Boolean).join('\n'));
          }}
        >
          Copy demo path
        </ContextMenuItem>
      )}
    </ContextMenu>
  );
}

export function PlayerMatchesTable() {
  const { matches, steamId } = usePlayer();
  const dispatch = useDispatch();
  const navigateToMatch = useNavigateToMatch();
  const selectedChecksums = useSelectedMatchChecksums();
  const focus: MatchesFocus = { type: 'player', steamId };
  const columns = useMatchesColumns(focus);
  const { showContextMenu } = useContextMenu();

  const openMatch = (checksum: string, siblingChecksums: string[]) => {
    void navigateToMatch(checksum, { state: { siblingChecksums } });
  };

  const onRowDoubleClick = async (match: MatchTable) => {
    openMatch(match.checksum, table.getRowIds());
  };

  const onSelectionChanged = (instance: TableInstance<MatchTable>) => {
    dispatch(selectedMatchesChanged({ selectedChecksums: instance.getSelectedRowIds() }));
  };

  const onContextMenu = (event: MouseEvent, instance: TableInstance<MatchTable>) => {
    showContextMenu(
      event,
      <OfflineMatchContextMenu
        selectedMatches={instance.getSelectedRows()}
        siblingChecksums={instance.getRowIds()}
        onOpenMatch={openMatch}
      />,
    );
  };

  const table = useTable({
    columns,
    data: matches,
    rowSelection: 'multiple',
    selectedRowIds: selectedChecksums,
    persistStateKey: TableName.Matches,
    getRowId,
    onContextMenu,
    onSelectionChanged,
    onRowDoubleClick,
    onSelectWithKeyboard: (match) => openMatch(match.checksum, table.getRowIds()),
  });

  return (
    <MatchesFocusContext.Provider value={focus}>
      <Table<MatchTable> table={table} />
    </MatchesFocusContext.Provider>
  );
}
