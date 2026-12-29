import React, { useMemo } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { Game } from 'csdm/common/types/counter-strike';
import { Content } from 'csdm/ui/components/content';
import { Table } from 'csdm/ui/components/table/table';
import { useTable } from 'csdm/ui/components/table/use-table';
import type { Column } from 'csdm/ui/components/table/table-types';
import { buildMatchPlayerPath } from 'csdm/ui/routes-paths';
import { durationSeconds } from './match-data';
import type { MatchDetail, MatchSummary, RecordedRound } from './match-data';
import { useSourceMatch } from './match-loader';
import { CALIBRATED_CS2_MAPS, useGetMapRadarSrc } from './native-radar-src';
import { IconArrowRight } from './ds-icons';

function TacticalMapThumbnail({ summary }: { summary: MatchSummary }) {
  const getRadarSrc = useGetMapRadarSrc();
  const radarSrc = useMemo(() => getRadarSrc(summary.mapName, Game.CS2), [getRadarSrc, summary.mapName]);
  const isCalibrated = Boolean(CALIBRATED_CS2_MAPS[summary.mapName]);

  return (
    <Link
      to="grenades/finder"
      className="group relative flex h-[136px] w-[136px] shrink-0 flex-col items-center justify-center overflow-hidden rounded-8 border border-gray-300 bg-[#0d111a] no-underline transition-colors hover:border-orange-500"
      title={`Open ${summary.mapName} in Grenade Finder`}
      aria-label={`Open ${summary.mapName} tactical radar in Grenade Finder`}
    >
      {radarSrc ? (
        <img
          src={radarSrc}
          alt={`${summary.mapName} calibrated radar`}
          className="size-full object-cover opacity-90 transition-opacity group-hover:opacity-100"
        />
      ) : (
        <div className="flex flex-col items-center gap-4 p-8 text-center">
          <span className="ds-mono text-caption text-gray-800">{summary.mapName}</span>
          <span className="text-caption text-gray-600">Uncalibrated map</span>
        </div>
      )}
      <span className="ds-mono absolute inset-x-4 bottom-4 rounded-4 bg-[#0c0f16d9] px-6 py-2 text-center text-[11px] font-semibold text-[#f3f6fc]">
        {isCalibrated ? `${summary.mapName} · Radar` : summary.mapName}
      </span>
    </Link>
  );
}

// Flat, zero-nested-card Match Information header with live calibrated radar preview.
function MatchInformation({ summary }: { summary: MatchSummary }) {
  const duration = durationSeconds(summary);
  const imported = new Date(summary.importedAt);
  return (
    <div className="ds-surface flex flex-wrap gap-20 p-20">
      <TacticalMapThumbnail summary={summary} />

      <div className="flex min-w-[200px] flex-col justify-between gap-y-8">
        <div>
          <h1 className="text-title text-gray-900">{summary.mapName}</h1>
          <p className="ds-mono mt-2 text-caption text-gray-700">{summary.fileName}</p>
        </div>
        <div>
          <p className="text-caption font-semibold uppercase tracking-wide text-gray-600">Rounds won by side</p>
          <div className="mt-4 flex flex-wrap items-baseline gap-x-20 gap-y-4">
            <div className="flex items-baseline gap-6" aria-label={`CT: ${summary.scoreCt}`}>
              <span className="text-title font-bold tabular-nums" style={{ color: 'var(--color-ct)' }}>
                {summary.scoreCt}
              </span>
              <span className="text-body-strong text-gray-800">CT</span>
            </div>
            <div className="flex items-baseline gap-6" aria-label={`T: ${summary.scoreT}`}>
              <span className="text-title font-bold tabular-nums" style={{ color: 'var(--color-terro)' }}>
                {summary.scoreT}
              </span>
              <span className="text-body-strong text-gray-800">T</span>
            </div>
          </div>
        </div>
      </div>

      <dl className="grid min-w-[260px] flex-1 grid-cols-2 content-start gap-x-20 gap-y-12 border-t border-gray-300 pt-12 lg:border-t-0 lg:border-l lg:pt-0 lg:pl-20">
        <div>
          <dt className="text-caption uppercase tracking-wide text-gray-600">Imported</dt>
          <dd className="ds-mono mt-2 text-body text-gray-900">
            {Number.isNaN(imported.getTime()) ? summary.importedAt : imported.toLocaleString()}
          </dd>
        </div>
        <div>
          <dt className="text-caption uppercase tracking-wide text-gray-600">Demo duration</dt>
          <dd className="mt-2 text-body tabular-nums text-gray-900">
            {duration === null ? '—' : `${Math.floor(duration / 60)}m ${duration % 60}s`}
          </dd>
        </div>
        <div>
          <dt className="text-caption uppercase tracking-wide text-gray-600">Tick rate</dt>
          <dd className="ds-mono mt-2 text-body text-gray-900">{summary.tickRate ?? '—'}</dd>
        </div>
        <div>
          <dt className="text-caption uppercase tracking-wide text-gray-600">Utility events</dt>
          <dd className="mt-2 flex items-center gap-10 text-body tabular-nums text-gray-900">
            <span>{summary.utilityCount}</span>
            <Link to="grenades" className="ds-link inline-flex items-center gap-4 text-caption">
              <span>Utility</span>
              <IconArrowRight size={12} />
            </Link>
          </dd>
        </div>
        <div className="col-span-2 border-t border-gray-300 pt-8">
          <dt className="text-caption uppercase tracking-wide text-gray-600">Source SHA-256</dt>
          <dd className="ds-mono mt-2 break-all text-caption text-gray-800">{summary.sourceSha256 ?? '—'}</dd>
        </div>
      </dl>
    </div>
  );
}

type ScoreboardRow = {
  [key: string]: unknown;
  steamid: string;
  name: string;
  kills: number | null;
  assists: number | null;
  deaths: number | null;
  rawDamage: number | null;
  observedRounds: number | null;
};

const fact = (value: number | null) => (value === null ? '—' : value);
const columns: readonly Column<ScoreboardRow>[] = [
  { id: 'name', accessor: 'name', headerText: 'Player', headerTooltip: 'Open the recorded player', width: 380, allowHiding: false },
  { id: 'kills', accessor: (row: ScoreboardRow) => fact(row.kills), headerText: 'K', headerTooltip: 'Enemy eliminations', width: 120, textAlign: 'right' },
  { id: 'assists', accessor: (row: ScoreboardRow) => fact(row.assists), headerText: 'A', headerTooltip: 'Enemy assists', width: 120, textAlign: 'right' },
  { id: 'deaths', accessor: (row: ScoreboardRow) => fact(row.deaths), headerText: 'D', headerTooltip: 'Deaths', width: 120, textAlign: 'right' },
  { id: 'rawDamage', accessor: (row: ScoreboardRow) => fact(row.rawDamage), headerText: 'Raw DMG', headerTooltip: 'Raw enemy health damage (includes overkill)', width: 180, textAlign: 'right' },
  { id: 'observedRounds', accessor: (row: ScoreboardRow) => fact(row.observedRounds), headerText: 'Rounds', headerTooltip: 'Rounds with observed player-side facts', width: 160, textAlign: 'right' },
];

function Scoreboard({ detail }: { detail: MatchDetail }) {
  const navigate = useNavigate();
  const { checksum } = useParams();
  const rows: ScoreboardRow[] = detail.players.map((player) => ({
    steamid: player.steamid,
    name: player.name,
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
    columns,
    data: rows,
    getRowId: (row) => row.steamid,
    rowSelection: 'single',
    sortedColumn: { id: 'name', direction: 'asc' },
    onRowDoubleClick: openPlayer,
    onSelectWithKeyboard: openPlayer,
  });
  return (
    <section className="mt-20" aria-label="Recorded player scoreboard">
      <div className="flex flex-wrap items-baseline justify-between gap-x-16 gap-y-4">
        <h2 className="text-subtitle text-gray-900">Recorded players</h2>
        <p className="text-caption tabular-nums text-gray-700">
          {detail.players.length} players · Double-click or press Enter to inspect
        </p>
      </div>
      {rows.length === 0 ? (
        <p className="mt-12 text-gray-700" role="status">No players were recorded for this match.</p>
      ) : (
        <div className="mt-10 h-[clamp(320px,45vh,560px)] overflow-hidden rounded-8 border border-gray-300 bg-gray-100">
          <Table<ScoreboardRow> table={table} />
        </div>
      )}
      <p className="mt-8 text-caption text-gray-600">
        Raw DMG reflects total enemy health damage including overkill. Missing fields appear as — rather than estimated values.
      </p>
    </section>
  );
}

function RoundsTimeline({ rounds }: { rounds: RecordedRound[] }) {
  return (
    <section className="ds-surface mt-16 p-16" aria-label="Round winners by observed side">
      <div className="flex flex-wrap items-baseline justify-between gap-x-16 gap-y-4">
        <h2 className="text-subtitle text-gray-900">Round timeline</h2>
        <Link to="rounds" className="ds-link inline-flex items-center gap-4 text-caption">
          <span>All rounds</span>
          <IconArrowRight size={12} />
        </Link>
      </div>
      {rounds.length === 0 ? (
        <p className="mt-8 text-gray-700" role="status">No rounds were recorded for this match.</p>
      ) : (
        <div className="mt-12 flex gap-x-6 overflow-x-auto pb-4">
          {rounds.map((round) => {
            const winner = round.winner === 'CT' || round.winner === 'T' ? round.winner : null;
            const tileStyle: React.CSSProperties = winner === 'CT'
              ? { backgroundColor: 'rgba(96, 165, 250, 0.12)', borderColor: 'rgba(96, 165, 250, 0.35)' }
              : winner === 'T'
                ? { backgroundColor: 'rgba(245, 158, 11, 0.12)', borderColor: 'rgba(245, 158, 11, 0.35)' }
                : {};
            const dotColor = winner === 'CT' ? 'var(--color-ct)' : winner === 'T' ? 'var(--color-terro)' : 'var(--gray-500)';
            return (
              <Link
                key={round.roundNumber}
                to={`rounds/${round.roundNumber}`}
                className="flex min-w-[44px] flex-1 items-center justify-center gap-6 rounded-6 border border-gray-300 bg-gray-75 px-8 py-6 text-center no-underline transition-colors hover:border-gray-400 hover:bg-gray-200"
                style={tileStyle}
                title={`Round ${round.roundNumber}: ${winner ?? 'winner not recorded'}`}
                aria-label={`Round ${round.roundNumber}, ${winner ? `${winner} win` : 'winner not recorded'}`}
              >
                <span
                  aria-hidden="true"
                  className="inline-block size-8 shrink-0 rounded-full"
                  style={{ backgroundColor: dotColor }}
                />
                <span className="ds-mono text-caption font-semibold tabular-nums text-gray-900">{round.roundNumber}</span>
              </Link>
            );
          })}
        </div>
      )}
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
      {detail.summary.parserCapability === 'test-synthetic-combat-v1' && (
        <p className="mt-16 text-caption text-gray-600">
          Synthetic CI facts bypassed the CS2 decoder; combat values on this match are fixture data.
        </p>
      )}
    </Content>
  );
}
