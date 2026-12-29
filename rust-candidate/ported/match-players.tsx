import React, { useMemo } from 'react';
import { Link, useParams } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { Table } from 'csdm/ui/components/table/table';
import { useTable } from 'csdm/ui/components/table/use-table';
import type { Column } from 'csdm/ui/components/table/table-types';
import { useOptionalResolvedMatch, useSourceMatch } from './match-loader';
import type { MatchDetail } from './match-data';

type RecordedPlayer = MatchDetail['players'][number];
type PlayerRow = Record<string, unknown> & {
  steamid: string;
  name: string;
  kills: number | string;
  assists: number | string;
  deaths: number | string;
  damage: number | string;
  team: string;
};

const columns: Column<PlayerRow>[] = [
  {
    id: 'name',
    accessor: 'name',
    headerText: 'Player',
    headerTooltip: 'Recorded player',
    width: 280,
    allowHiding: false,
    Cell: ({ data }) => (
      <Link className="ds-link font-medium" to={encodeURIComponent(data.steamid)}>
        {data.name}
      </Link>
    ),
  },
  { id: 'team', accessor: 'team', headerText: 'Team', headerTooltip: 'Observed team assignment', width: 150 },
  { id: 'steamid', accessor: 'steamid', headerText: 'Steam ID', headerTooltip: 'Recorded Steam ID', width: 230 },
  { id: 'kills', accessor: 'kills', headerText: 'K', headerTooltip: 'Observed enemy kills', width: 110, textAlign: 'right' },
  { id: 'assists', accessor: 'assists', headerText: 'A', headerTooltip: 'Observed enemy assists', width: 110, textAlign: 'right' },
  { id: 'deaths', accessor: 'deaths', headerText: 'D', headerTooltip: 'In-match deaths', width: 110, textAlign: 'right' },
  { id: 'damage', accessor: 'damage', headerText: 'DMG', headerTooltip: 'Effective enemy health damage', width: 140, textAlign: 'right' },
];

function playerRow(player: RecordedPlayer, teamAName: string, teamBName: string): PlayerRow {
  const stable = player.combat?.stableTeam;
  const teamLabel = stable === 'A' ? teamAName : stable === 'B' ? teamBName : '—';
  return {
    steamid: player.steamid,
    name: player.name,
    team: teamLabel,
    kills: player.combat?.enemyKills ?? '—',
    assists: player.combat?.enemyAssists ?? '—',
    deaths: player.combat?.deaths ?? '—',
    damage: player.combat?.effectiveEnemyHealthDamage ?? '—',
  };
}

export function MatchPlayers() {
  const { players, fullCombatCoverage } = useSourceMatch();
  const resolved = useOptionalResolvedMatch();
  const teamAName = resolved?.csdmMatch.teamA.name || 'Team A';
  const teamBName = resolved?.csdmMatch.teamB.name || 'Team B';
  const { steamId } = useParams();
  const selected = steamId === undefined ? null : players.find((player) => player.steamid === steamId);
  const rows = useMemo(() => players.map((p) => playerRow(p, teamAName, teamBName)), [players, teamAName, teamBName]);
  const table = useTable<PlayerRow>({
    columns,
    data: rows,
    getRowId: (player) => player.steamid,
    rowSelection: 'none',
    sortedColumn: { id: 'kills', direction: 'desc' },
  });

  if (steamId !== undefined && !selected) {
    return (
      <Content>
        <div className="ds-surface max-w-[520px] p-20" role="alert">
          <p className="text-body-strong text-gray-900">This player is not recorded in the selected match.</p>
          <Link to=".." relative="path" className="ds-btn-secondary mt-12 inline-flex no-underline">All players</Link>
        </div>
      </Content>
    );
  }

  return (
    <Content>
      <div className="flex flex-wrap items-center justify-between gap-12">
        <div>
          <h1 className="text-title text-gray-900">{selected ? selected.name : 'Recorded players'}</h1>
          <p className="mt-4 max-w-[740px] text-gray-700">
            {fullCombatCoverage
              ? 'DMG measures effective enemy HP removed; raw damage retains total hit values including overkill.'
              : 'Player identities are recorded. Per-player combat statistics were not included in this import.'}
          </p>
        </div>
        {selected && (
          <Link to=".." relative="path" className="ds-btn-secondary no-underline">
            All players
          </Link>
        )}
      </div>

      {players.length === 0 ? (
        <p className="mt-16 text-gray-700">No players were recorded for this match.</p>
      ) : !selected ? (
        <div
          className="mt-16 h-[clamp(340px,52vh,640px)] min-w-0 overflow-hidden rounded-8 border border-gray-300 bg-gray-100"
          aria-label="Recorded player scoreboard"
        >
          <Table table={table} />
        </div>
      ) : (
        <div className="mt-16 shrink-0 overflow-auto rounded-8 border border-gray-300 bg-gray-100">
          <table className="w-full text-left">
            <thead>
              <tr>
                <th className="p-8">Player</th>
                <th className="p-8">Team</th>
                <th className="p-8">Steam ID</th>
                <th className="p-8 text-right">Enemy kills</th>
                <th className="p-8 text-right">Assists</th>
                <th className="p-8 text-right">Deaths</th>
                <th className="p-8 text-right">Effective DMG</th>
                <th className="p-8 text-right">Raw DMG</th>
              </tr>
            </thead>
            <tbody>
              {[selected].map((player) => (
                <tr key={player.steamid} className="border-t border-gray-300">
                  <td className="p-8 font-medium text-gray-900">{player.name}</td>
                  <td className="p-8 text-gray-800">
                    {player.combat?.stableTeam === 'A' ? teamAName : player.combat?.stableTeam === 'B' ? teamBName : '—'}
                  </td>
                  <td className="ds-mono p-8 text-caption text-gray-700">{player.steamid}</td>
                  <td className="p-8 text-right tabular-nums text-gray-900">{player.combat?.enemyKills ?? '—'}</td>
                  <td className="p-8 text-right tabular-nums text-gray-900">{player.combat?.enemyAssists ?? '—'}</td>
                  <td className="p-8 text-right tabular-nums text-gray-900">{player.combat?.deaths ?? '—'}</td>
                  <td className="p-8 text-right tabular-nums text-gray-900">{player.combat?.effectiveEnemyHealthDamage ?? '—'}</td>
                  <td className="p-8 text-right tabular-nums text-gray-700">{player.combat?.enemyHealthDamage ?? '—'}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {selected?.combat && (
        <section className="mt-24 shrink-0" aria-label="Player rounds">
          <h2 className="text-subtitle text-gray-900">Round by round</h2>
          <div className="mt-12 overflow-auto rounded-8 border border-gray-300 bg-gray-100">
            <table className="w-full text-left">
              <thead>
                <tr>
                  <th className="p-8">Round</th>
                  <th className="p-8">Team</th>
                  <th className="p-8">Observed side</th>
                  <th className="p-8 text-right">Enemy kills</th>
                  <th className="p-8 text-right">Assists</th>
                  <th className="p-8 text-right">Deaths</th>
                  <th className="p-8 text-right">Effective DMG</th>
                  <th className="p-8 text-right">Raw DMG</th>
                </tr>
              </thead>
              <tbody>
                {selected.combat.rounds.map((round) => (
                  <tr key={round.roundNumber} className="border-t border-gray-300">
                    <td className="p-8 tabular-nums text-gray-900">R{round.roundNumber}</td>
                    <td className="p-8 text-gray-800">
                      {round.stableTeam === 'A' ? teamAName : round.stableTeam === 'B' ? teamBName : '—'}
                    </td>
                    <td className="p-8">
                      <span className={round.side === 'CT' ? 'text-ct font-semibold' : round.side === 'T' ? 'text-terro font-semibold' : 'text-gray-700'}>
                        {round.side ?? '—'}
                      </span>
                    </td>
                    <td className="p-8 text-right tabular-nums text-gray-900">{round.enemyKills ?? '—'}</td>
                    <td className="p-8 text-right tabular-nums text-gray-900">{round.enemyAssists ?? '—'}</td>
                    <td className="p-8 text-right tabular-nums text-gray-900">{round.deaths}</td>
                    <td className="p-8 text-right tabular-nums text-gray-900">{round.effectiveEnemyHealthDamage ?? '—'}</td>
                    <td className="p-8 text-right tabular-nums text-gray-700">{round.enemyHealthDamage ?? '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
    </Content>
  );
}

export const MatchPlayersLoader = MatchPlayers;
