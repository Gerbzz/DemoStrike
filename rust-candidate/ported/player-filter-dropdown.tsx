import React from 'react';
import type { DemoSource, DemoType, Game, GameMode } from 'csdm/common/types/counter-strike';
import { DropdownFilter } from 'csdm/ui/components/dropdown-filter/dropdown-filter';
import { FilterSeparator } from 'csdm/ui/components/dropdown-filter/filter-separator';
import { usePlayerProfileSettings } from 'csdm/ui/settings/use-player-profile-settings';
import { useFetchPlayer } from '../upstream/cs-demo-manager/src/ui/player/use-fetch-player';
import { formatDate, type DateRange } from 'csdm/common/date/date-range';
import { PeriodFilter } from 'csdm/ui/components/dropdown-filter/period-filter';
import { SourcesFilter } from 'csdm/ui/components/dropdown-filter/sources-filter';
import { GameModesFilter } from 'csdm/ui/components/dropdown-filter/game-modes-filter';
import { MatchLengthFilter } from 'csdm/ui/components/dropdown-filter/match-length-filter';
import { useActivePlayerFilters } from '../upstream/cs-demo-manager/src/ui/player/use-active-player-filters';
import { DemoTypesFilter } from 'csdm/ui/components/dropdown-filter/demo-types-filter';
import { GameFilter } from 'csdm/ui/components/dropdown-filter/game-filter';

// Offline Player profile filter: removes empty TagsFilter and online-only RankingSelect.
export function PlayerFilterDropdown() {
  const { demoSources, games, gameModes, maxRounds, startDate, endDate, demoTypes } = usePlayerProfileSettings();
  const fetchPlayer = useFetchPlayer();
  const {
    hasActiveGamesFilter,
    hasActiveSourcesFilter,
    hasActiveGameModesFilter,
    hasActiveGameLengthFilter,
    hasActiveDemoTypesFilter,
  } = useActivePlayerFilters();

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
              await fetchPlayer({ startDate: formatDate(range?.from), endDate: formatDate(range?.to) });
            }}
          />
        </div>
        <div className="w-[424px] border-l border-l-gray-300">
          <div className="p-8">
            <SourcesFilter
              selectedSources={demoSources}
              onChange={async (sources: DemoSource[]) => await fetchPlayer({ demoSources: sources })}
              hasActiveFilter={hasActiveSourcesFilter}
            />
          </div>
          <FilterSeparator />
          <div className="p-8">
            <GameModesFilter
              selectedGameModes={gameModes}
              onChange={async (modes: GameMode[]) => await fetchPlayer({ gameModes: modes })}
              hasActiveFilter={hasActiveGameModesFilter}
            />
          </div>
          <FilterSeparator />
          <div className="p-8">
            <MatchLengthFilter
              selectedMaxRounds={maxRounds}
              onChange={async (rounds: number[]) => await fetchPlayer({ maxRounds: rounds })}
              hasActiveFilter={hasActiveGameLengthFilter}
            />
          </div>
          <FilterSeparator />
          <div className="p-8">
            <DemoTypesFilter
              selectedTypes={demoTypes}
              onChange={async (types: DemoType[]) => await fetchPlayer({ demoTypes: types })}
              hasActiveFilter={hasActiveDemoTypesFilter}
            />
          </div>
          <FilterSeparator />
          <div className="p-8">
            <GameFilter
              selectedGames={games}
              onChange={async (nextGames: Game[]) => await fetchPlayer({ games: nextGames })}
              hasActiveFilter={hasActiveGamesFilter}
            />
          </div>
        </div>
      </div>
    </DropdownFilter>
  );
}
