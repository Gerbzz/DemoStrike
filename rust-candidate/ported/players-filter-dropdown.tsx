import React from 'react';
import { DropdownFilter } from 'csdm/ui/components/dropdown-filter/dropdown-filter';
import { useFetchPlayers } from '../upstream/cs-demo-manager/src/ui/players/use-fetch-players';
import { usePlayersSettings } from 'csdm/ui/settings/use-players-settings';
import { PeriodFilter } from 'csdm/ui/components/dropdown-filter/period-filter';
import { formatDate, type DateRange } from 'csdm/common/date/date-range';

// Offline-only Players filter: keeps Date Period filtering and omits dead VAC Bans & empty Tags filters.
export function PlayersFilterDropdown() {
  const fetchPlayers = useFetchPlayers();
  const { startDate, endDate } = usePlayersSettings();
  const hasActiveFilter = Boolean(startDate || endDate);

  const onPeriodChange = async (range: DateRange | undefined) => {
    await fetchPlayers({
      startDate: formatDate(range?.from),
      endDate: formatDate(range?.to),
    });
  };

  return (
    <DropdownFilter hasActiveFilter={hasActiveFilter}>
      <div className="flex flex-col p-8">
        <PeriodFilter startDate={startDate} endDate={endDate} onRangeChange={onPeriodChange} />
      </div>
    </DropdownFilter>
  );
}
