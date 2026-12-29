import React from 'react';
import type { DemoSource, DemoType, Game, GameMode } from 'csdm/common/types/counter-strike';
import { DropdownFilter } from 'csdm/ui/components/dropdown-filter/dropdown-filter';
import { FilterSeparator } from 'csdm/ui/components/dropdown-filter/filter-separator';
import { useTeamProfileSettings } from '../upstream/cs-demo-manager/src/ui/settings/use-team-profile-settings';
import { useFetchTeam } from '../upstream/cs-demo-manager/src/ui/team/use-fetch-team';
import { formatDate, type DateRange } from 'csdm/common/date/date-range';
import { PeriodFilter } from 'csdm/ui/components/dropdown-filter/period-filter';
import { SourcesFilter } from 'csdm/ui/components/dropdown-filter/sources-filter';
import { GameModesFilter } from 'csdm/ui/components/dropdown-filter/game-modes-filter';
import { MatchLengthFilter } from 'csdm/ui/components/dropdown-filter/match-length-filter';
import { useActiveTeamFilters } from '../upstream/cs-demo-manager/src/ui/team/use-active-team-filters';
import { DemoTypesFilter } from 'csdm/ui/components/dropdown-filter/demo-types-filter';
import { GameFilter } from 'csdm/ui/components/dropdown-filter/game-filter';

// Offline Team profile filter: removes empty TagsFilter.
export function TeamFilterDropdown() {
  const { demoSources, games, gameModes, maxRounds, startDate, endDate, demoTypes } = useTeamProfileSettings();
  const fetchTeam = useFetchTeam();
  const {
    hasActiveGamesFilter,
    hasActiveSourcesFilter,
    hasActiveGameModesFilter,
    hasActiveGameLengthFilter,
    hasActiveDemoTypesFilter,
  } = useActiveTeamFilters();

  const hasActiveFilter = Boolean(
    startDate ||
      endDate ||
      hasActiveGamesFilter ||
      hasActiveSourcesFilter ||
      hasActiveGameModesFilter ||
      hasActiveGameLengthFilter ||
      hasActiveDemoTypesFilter,
  );

  return (
    <DropdownFilter hasActiveFilter={hasActiveFilter}>
      <div className="flex">
        <div className="flex flex-col p-8">
          <PeriodFilter
            startDate={startDate}
            endDate={endDate}
            onRangeChange={async (range: DateRange | undefined) => {
              await fetchTeam({ startDate: formatDate(range?.from), endDate: formatDate(range?.to) });
            }}
          />
        </div>
        <div className="w-[424px] border-l border-l-gray-300">
          <div className="p-8">
            <SourcesFilter
              selectedSources={demoSources}
              onChange={async (sources: DemoSource[]) => await fetchTeam({ demoSources: sources })}
              hasActiveFilter={hasActiveSourcesFilter}
            />
          </div>
          <FilterSeparator />
          <div className="p-8">
            <GameModesFilter
              selectedGameModes={gameModes}
              onChange={async (modes: GameMode[]) => await fetchTeam({ gameModes: modes })}
              hasActiveFilter={hasActiveGameModesFilter}
            />
          </div>
          <FilterSeparator />
          <div className="p-8">
            <MatchLengthFilter
              selectedMaxRounds={maxRounds}
              onChange={async (rounds: number[]) => await fetchTeam({ maxRounds: rounds })}
              hasActiveFilter={hasActiveGameLengthFilter}
            />
          </div>
          <FilterSeparator />
          <div className="p-8">
            <DemoTypesFilter
              selectedTypes={demoTypes}
              onChange={async (types: DemoType[]) => await fetchTeam({ demoTypes: types })}
              hasActiveFilter={hasActiveDemoTypesFilter}
            />
          </div>
          <FilterSeparator />
          <div className="p-8">
            <GameFilter
              selectedGames={games}
              onChange={async (nextGames: Game[]) => await fetchTeam({ games: nextGames })}
              hasActiveFilter={hasActiveGamesFilter}
            />
          </div>
        </div>
      </div>
    </DropdownFilter>
  );
}
