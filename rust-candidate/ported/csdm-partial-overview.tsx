import React from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { TeamScore } from 'csdm/ui/components/match/team-score';
import { Table } from 'csdm/ui/components/table/table';
import { useTable } from 'csdm/ui/components/table/use-table';
import type { Column } from 'csdm/ui/components/table/table-types';
import { buildMatchPlayerPath } from 'csdm/ui/routes-paths';
import { durationSeconds } from './match-data';
import type { MatchDetail, MatchSummary, RecordedRound } from './match-data';
import { useSourceMatch } from './match-loader';

// Adapted from pinned CSDM MatchInformation -> Scoreboard -> RoundsTimeline.
// Styled in PWDS 2026 Dark-Studio while keeping only verified recorded fields.
function MatchInformation({ summary }: { summary: MatchSummary }) {
  const duration = durationSeconds(summary);
  const imported = new Date(summary.importedAt);
  return (
    <div className="ds-surface flex flex-wrap gap-16 p-16">
      <div className="flex h-[128px] w-[168px] shrink-0 flex-col items-center justify-center gap-y-4 rounded-8 border border-gray-300 bg-gray-75 p-12 text-center">
        <span className="ds-pill ds-pill-accent ds-mono">{summary.mapName}</span>
        <span className="text-caption text-gray-600">Map preview unavailable</span>
      </div>
      <div className="flex min-w-[200px] flex-col gap-y-4">
        <h1 className="text-title text-gray-900 select-text">{summary.mapName}</h1>
        <p className="ds-mono text-caption text-gray-700 select-text">{summary.fileName}</p>
        <p className="mt-8 text-caption uppercase tracking-wide text-gray-600">Rounds won by side</p>
        <div className="flex flex-wrap gap-x-20 gap-y-4">
          <TeamScore teamName="CT" teamScore={summary.scoreCt} scoreOppositeTeam={summary.scoreT} />
          <TeamScore teamName="T" teamScore={summary.scoreT} scoreOppositeTeam={summary.scoreCt} />
        </div>
        <p className="text-caption text-gray-600">CT and T are round sides, not stable teams.</p>
      </div>
      <dl className="grid min-w-[240px] flex-1 grid-cols-1 content-start gap-12 sm:grid-cols-2">
        <div className="rounded-4 border border-gray-300 bg-gray-75 p-10">
          <dt className="text-caption uppercase tracking-wide text-gray-600">Imported</dt>
          <dd className="ds-mono mt-2 text-gray-900">{Number.isNaN(imported.getTime()) ? summary.importedAt : imported.toLocaleString()}</dd>
        </div>
        <div className="rounded-4 border border-gray-300 bg-gray-75 p-10">
          <dt className="text-caption uppercase tracking-wide text-gray-600">Demo duration</dt>
          <dd className="ds-mono mt-2 text-gray-900">{duration === null ? 'Unavailable' : `${Math.floor(duration / 60)}m ${duration % 60}s`}</dd>
        </div>
        <div className="rounded-4 border border-gray-300 bg-gray-75 p-10">
          <dt className="text-caption uppercase tracking-wide text-gray-600">Tick rate</dt>
          <dd className="ds-mono mt-2 text-gray-900">{summary.tickRate ?? 'Unavailable'}</dd>
        </div>
        <div className="rounded-4 border border-gray-300 bg-gray-75 p-10">
          <dt className="text-caption uppercase tracking-wide text-gray-600">Utility events</dt>
          <dd className="ds-mono mt-2 flex items-center justify-between text-gray-900">
            <span>{summary.utilityCount}</span>
            <Link to="grenades" className="text-caption text-orange-400 no-underline hover:underline">Open Utility →</Link>
          </dd>
        </div>
        <div className="rounded-4 border border-gray-300 bg-gray-75 p-10 sm:col-span-2">
          <dt className="text-caption uppercase tracking-wide text-gray-600">Source checksum</dt>
          <dd className="ds-mono mt-2 break-all text-caption text-gray-800 select-text">{summary.sourceSha256 ?? 'Unavailable'}</dd>
        </div>
      </dl>
    </div>
  );
}

type ScoreboardRow = {
  [key: string]: unknown;
  steamid: string; name: string;
  kills: number | null; assists: number | null; deaths: number | null;
  rawDamage: number | null; observedRounds: number | null;
};
const fact = (value: number | null) => value === null ? 'Unavailable' : value;
const columns: readonly Column<ScoreboardRow>[] = [
  { id: 'name', accessor: 'name', headerText: 'Player', headerTooltip: 'Open the recorded player', width: 280, allowHiding: false },
  { id: 'kills', accessor: (row: ScoreboardRow) => fact(row.kills), headerText: 'K', headerTooltip: 'Enemy eliminations', width: 105, textAlign: 'right' },
  { id: 'assists', accessor: (row: ScoreboardRow) => fact(row.assists), headerText: 'A', headerTooltip: 'Enemy assists', width: 105, textAlign: 'right' },
  { id: 'deaths', accessor: (row: ScoreboardRow) => fact(row.deaths), headerText: 'D', headerTooltip: 'Deaths', width: 105, textAlign: 'right' },
  { id: 'rawDamage', accessor: (row: ScoreboardRow) => fact(row.rawDamage), headerText: 'Raw DMG', headerTooltip: 'Raw enemy dmg_health; may include overkill', width: 155, textAlign: 'right' },
  { id: 'observedRounds', accessor: (row: ScoreboardRow) => fact(row.observedRounds), headerText: 'Rounds', headerTooltip: 'Rounds with observed player-side facts', width: 130, textAlign: 'right' },
];

function Scoreboard({ detail }: { detail: MatchDetail }) {
  const navigate = useNavigate();
  const { checksum } = useParams();
  const rows: ScoreboardRow[] = detail.players.map((player) => ({
    steamid: player.steamid, name: player.name,
    kills: detail.fullCombatCoverage ? player.combat?.enemyKills ?? null : null,
    assists: detail.fullCombatCoverage ? player.combat?.enemyAssists ?? null : null,
    deaths: detail.fullCombatCoverage ? player.combat?.deaths ?? null : null,
    rawDamage: detail.fullCombatCoverage ? player.combat?.enemyHealthDamage ?? null : null,
    observedRounds: detail.fullCombatCoverage ? player.combat?.rounds.length ?? null : null,
  }));
  const openPlayer = (player: ScoreboardRow) => {
    if (checksum) void navigate(buildMatchPlayerPath(checksum, encodeURIComponent(player.steamid)));
  };
  const table = useTable<ScoreboardRow>({
    columns, data: rows, getRowId: (row) => row.steamid, rowSelection: 'single',
    sortedColumn: { id: 'name', direction: 'asc' },
    onRowDoubleClick: openPlayer, onSelectWithKeyboard: openPlayer,
  });
  return (
    <section className="mt-20" aria-label="Recorded player scoreboard">
      <div className="flex flex-wrap items-baseline justify-between gap-x-16 gap-y-4">
        <h2 className="text-subtitle text-gray-900">Recorded players</h2>
        <p className="ds-mono text-caption text-gray-700">{detail.players.length} players | Double-click or press Enter to open a player</p>
      </div>
      <p className="mt-4 max-w-[760px] text-gray-700">The original CSDM scoreboard groups stable teams and includes ratings. This import records players and observed combat, without verified stable teams or ratings.</p>
      {rows.length === 0 ? <p className="mt-12" role="status">No players were recorded for this match.</p> :
        <div className="mt-12 h-[400px] overflow-hidden rounded-8 border border-gray-300 bg-gray-100"><Table<ScoreboardRow> table={table} /></div>}
      <p className="mt-8 text-caption text-gray-700">Raw DMG sums enemy <code>dmg_health</code> events and may include overkill. It is not effective HP removed. Unavailable values were not recorded by this import.</p>
    </section>
  );
}

function RoundsTimeline({ rounds }: { rounds: RecordedRound[] }) {
  return (
    <section className="ds-surface mt-16 p-16" aria-label="Round winners by observed side">
      <div className="flex flex-wrap items-baseline justify-between gap-x-16 gap-y-4">
        <h2 className="text-subtitle text-gray-900">Round winners by observed side</h2>
        <Link to="rounds" className="text-orange-400 no-underline hover:underline focus-visible:outline">All rounds →</Link>
      </div>
      {rounds.length === 0 ? <p className="mt-8" role="status">No rounds were recorded for this match.</p> :
        <div className="mt-12 flex gap-x-4 overflow-x-auto pb-8">
          {rounds.map((round) => {
            const winner = round.winner === 'CT' || round.winner === 'T' ? round.winner : null;
            return (
              <Link
                key={round.roundNumber}
                to={`rounds/${round.roundNumber}`}
                className="flex min-w-[34px] flex-1 flex-col gap-y-4 rounded-4 border border-gray-300 bg-gray-75 p-4 text-center no-underline transition-colors hover:border-gray-400 hover:bg-gray-200 focus-visible:outline focus-visible:outline-2 focus-visible:outline-orange-500"
                title={`Round ${round.roundNumber}: ${winner ?? 'winner unavailable'}`}
                aria-label={`Round ${round.roundNumber}, ${winner ? `${winner} win` : 'winner unavailable'}`}
              >
                <span className="h-[4px] w-full rounded-full" style={{ backgroundColor: winner === 'CT' ? '#60a5fa' : winner === 'T' ? '#f59e0b' : '#55617a' }} />
                <span className="ds-mono text-caption text-gray-800">{round.roundNumber}</span>
              </Link>
            );
          })}
        </div>}
    </section>
  );
}

export function MatchOverview() {
  const detail = useSourceMatch();
  return (
    <Content>
      <MatchInformation summary={detail.summary} />
      <RoundsTimeline rounds={detail.rounds} />
      <Scoreboard detail={detail} />
      <section className="mt-24 border-t border-gray-300 pt-12 text-caption text-gray-700" aria-label="Coverage limits">
        <h2 className="text-body-strong text-gray-800">Not recorded by this import</h2>
        <p className="mt-4 max-w-[760px]">Stable Team A/B identity, ratings, KAST, full economy, match date, server and client details, comments, and playback controls remain unavailable. They are not estimated from CT/T sides or substituted with zeros.</p>
        {detail.summary.parserCapability === 'test-synthetic-combat-v1' && <p className="mt-8">Synthetic CI facts bypassed the CS2 decoder; combat values on this match are fixture data.</p>}
      </section>
    </Content>
  );
}
