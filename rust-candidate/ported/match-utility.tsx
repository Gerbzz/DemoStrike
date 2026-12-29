import React, { useMemo, useState } from 'react';
import { Link, Outlet } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { GrenadesTabs } from 'csdm/ui/match/grenades/grenades-tabs';
import { describe, invoke } from './match-data';
import { useOptionalResolvedMatch, useSourceMatch } from './match-loader';
import type { QueuedCaptureJobReceipt } from './csdm-types';
import { exportMatchDcnCatalog, PreflightStatusPill, useCapturePreflight } from './dcn-studio';
import type { DcnCatalogExportReceipt } from './dcn-studio';
import { IconArrowRight, IconDownload, IconExternal } from './ds-icons';

const UTILITY_LABELS: Record<string, string> = {
  smoke: 'Smoke',
  flash: 'Flash',
  he: 'HE',
  molotov: 'Molotov',
  incendiary: 'Incendiary',
  decoy: 'Decoy',
};

const UTILITY_COLORS: Record<string, string> = {
  smoke: '#94a3b8',
  flash: '#fde047',
  he: '#fb923c',
  molotov: '#f97316',
  incendiary: '#f59e0b',
  decoy: '#60a5fa',
};

export function MatchGrenades() {
  return <><GrenadesTabs /><Outlet /></>;
}

export function GrenadesStats() {
  const { summary, utilityEvents } = useSourceMatch();
  const resolved = useOptionalResolvedMatch();
  const writable = resolved?.writable ?? false;
  const libraryPath = resolved?.libraryPath ?? null;
  const matchId = resolved?.matchId ?? summary.id;

  const [search, setSearch] = useState('');
  const [typeFilter, setTypeFilter] = useState('all');
  const [sideFilter, setSideFilter] = useState('all');
  const [playerFilter, setPlayerFilter] = useState('all');
  const [roundFilter, setRoundFilter] = useState('all');
  const [groupSets, setGroupSets] = useState(true);
  const [queueingId, setQueueingId] = useState<number | 'filtered' | null>(null);
  const [queueReceipt, setQueueReceipt] = useState<QueuedCaptureJobReceipt | null>(null);
  const [queueError, setQueueError] = useState('');
  const [exportingDcn, setExportingDcn] = useState(false);
  const [dcnReceipt, setDcnReceipt] = useState<DcnCatalogExportReceipt | null>(null);
  const [dcnError, setDcnError] = useState('');

  const { preflight, refreshPreflight } = useCapturePreflight(libraryPath ?? '');

  const availableTypes = useMemo(
    () => [...new Set(utilityEvents.map((e) => e.utilityType))].sort(),
    [utilityEvents],
  );
  const availablePlayers = useMemo(
    () => [...new Set(utilityEvents.map((e) => e.throwerName))].sort((a, b) => a.localeCompare(b)),
    [utilityEvents],
  );
  const availableRounds = useMemo(
    () => [...new Set(utilityEvents.map((e) => e.roundNumber))].sort((a, b) => a - b),
    [utilityEvents],
  );

  const visible = useMemo(() => utilityEvents.filter((event) => {
    if (typeFilter !== 'all' && event.utilityType !== typeFilter) return false;
    if (sideFilter !== 'all' && event.throwerTeam !== sideFilter) return false;
    if (playerFilter !== 'all' && event.throwerName !== playerFilter) return false;
    if (roundFilter !== 'all' && event.roundNumber !== Number(roundFilter)) return false;
    if (!search.trim()) return true;
    return `${event.utilityType} ${event.throwerName} ${event.throwerTeam} ${event.roundNumber}`
      .toLocaleLowerCase()
      .includes(search.toLocaleLowerCase());
  }), [utilityEvents, typeFilter, sideFilter, playerFilter, roundFilter, search]);

  const typeCounts = useMemo(() => {
    const counts: Record<string, number> = {};
    for (const ev of visible) {
      counts[ev.utilityType] = (counts[ev.utilityType] ?? 0) + 1;
    }
    return counts;
  }, [visible]);

  const hasActiveFilters = typeFilter !== 'all' || sideFilter !== 'all' || playerFilter !== 'all' || roundFilter !== 'all' || search.trim().length > 0;

  const queueEvents = async (eventIds: number[], token: number | 'filtered') => {
    if (eventIds.length === 0 || queueingId !== null) return;
    setQueueingId(token);
    setQueueError('');
    setQueueReceipt(null);
    try {
      const receipt = await invoke<QueuedCaptureJobReceipt>('csdm_queue_utility_for_capture', {
        eventIds,
        groupUtilitySets: groupSets,
        utilitySetWindow: 12.0,
        libraryPath,
      });
      setQueueReceipt(receipt);
    } catch (failure) {
      setQueueError(describe(failure));
    } finally {
      setQueueingId(null);
    }
  };

  const handleExportDcn = async () => {
    if (exportingDcn || visible.length === 0) return;
    setExportingDcn(true);
    setDcnError('');
    setDcnReceipt(null);
    try {
      const receipt = await exportMatchDcnCatalog({
        summary,
        libraryPath,
        matchId,
        eventIds: visible.map((e) => e.id),
      });
      setDcnReceipt(receipt);
    } catch (failure) {
      setDcnError(describe(failure));
    } finally {
      setExportingDcn(false);
    }
  };

  return (
    <Content>
      <div className="ds-surface flex flex-wrap items-start justify-between gap-12 p-16">
        <div>
          <div className="flex flex-wrap items-center gap-8">
            <h1 className="text-title text-gray-900">Recorded utility</h1>
            <span className="ds-pill ds-mono">{summary.mapName}</span>
            <PreflightStatusPill preflight={preflight} onRefresh={() => void refreshPreflight()} compact />
          </div>
          <p className="mt-4 max-w-[680px] text-gray-700">
            Filter throws by type, side, player, or round, then stage 3-take HLAE captures or export a DCN catalog.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-8">
          <Link to="finder" className="ds-btn-secondary no-underline">
            <span>Grenade Finder</span>
            <IconArrowRight size={14} />
          </Link>
          {utilityEvents.length > 0 && (
            <>
              <button
                type="button"
                disabled={exportingDcn || visible.length === 0}
                onClick={() => void handleExportDcn()}
                className="ds-btn-secondary"
                title="Write filtered throws as a Daily CS Nades JSON catalog file"
              >
                <IconDownload size={14} />
                <span>{exportingDcn ? 'Exporting...' : `Export DCN (${visible.length})`}</span>
              </button>
              <button
                type="button"
                disabled={!writable || visible.length === 0 || queueingId !== null}
                title={writable ? 'Queue visible utility throws for 3-take HLAE capture' : 'Import into managed library to queue capture jobs'}
                onClick={() => void queueEvents(visible.map((e) => e.id), 'filtered')}
                className="ds-btn-strike"
              >
                {queueingId === 'filtered' ? 'Queueing...' : `Queue for Capture (${visible.length})`}
              </button>
            </>
          )}
        </div>
      </div>

      {utilityEvents.length > 0 && (
        <div className="ds-panel mt-12 flex flex-col gap-y-10 p-12" role="region" aria-label="Utility filters">
          <div className="flex flex-wrap items-center gap-8">
            <button
              type="button"
              onClick={() => setTypeFilter('all')}
              className={typeFilter === 'all' ? 'ds-chip ds-chip-active' : 'ds-chip'}
            >
              All <span className="tabular-nums opacity-80">{utilityEvents.length}</span>
            </button>
            {availableTypes.map((kind) => (
              <button
                key={kind}
                type="button"
                onClick={() => setTypeFilter(typeFilter === kind ? 'all' : kind)}
                className={typeFilter === kind ? 'ds-chip ds-chip-active' : 'ds-chip'}
              >
                <span
                  aria-hidden="true"
                  style={{ width: 8, height: 8, borderRadius: '9999px', backgroundColor: UTILITY_COLORS[kind] ?? '#94a3b8' }}
                />
                <span>{UTILITY_LABELS[kind] ?? kind}</span>
                <span className="tabular-nums opacity-80">{typeCounts[kind] ?? 0}</span>
              </button>
            ))}

            <label className="ml-auto flex items-center gap-6 text-caption text-gray-700">
              <input type="checkbox" checked={groupSets} onChange={(e) => setGroupSets(e.target.checked)} />
              Group 12s burst
            </label>
          </div>

          <div className="grid grid-cols-1 gap-8 sm:grid-cols-2 lg:grid-cols-5">
            <label className="flex flex-col gap-4 text-caption text-gray-700">
              Find utility
              <input
                aria-label="Find utility"
                placeholder="Search thrower, type, round..."
                className="rounded-4 border border-gray-400 bg-gray-75 px-8 py-6 text-body"
                value={search}
                onChange={(event) => setSearch(event.target.value)}
              />
            </label>
            <label className="flex flex-col gap-4 text-caption text-gray-700">
              Side
              <select
                aria-label="Filter by side"
                value={sideFilter}
                onChange={(e) => setSideFilter(e.target.value)}
                className="rounded-4 border border-gray-400 bg-gray-75 px-8 py-6 text-body"
              >
                <option value="all">Both sides</option>
                <option value="CT">CT</option>
                <option value="T">T</option>
              </select>
            </label>
            <label className="flex flex-col gap-4 text-caption text-gray-700">
              Player
              <select
                aria-label="Filter by player"
                value={playerFilter}
                onChange={(e) => setPlayerFilter(e.target.value)}
                className="rounded-4 border border-gray-400 bg-gray-75 px-8 py-6 text-body"
              >
                <option value="all">All players ({availablePlayers.length})</option>
                {availablePlayers.map((player) => <option key={player} value={player}>{player}</option>)}
              </select>
            </label>
            <label className="flex flex-col gap-4 text-caption text-gray-700">
              Round
              <select
                aria-label="Filter by round"
                value={roundFilter}
                onChange={(e) => setRoundFilter(e.target.value)}
                className="rounded-4 border border-gray-400 bg-gray-75 px-8 py-6 text-body"
              >
                <option value="all">All rounds</option>
                {availableRounds.map((rn) => <option key={rn} value={String(rn)}>Round {rn}</option>)}
              </select>
            </label>
            <div className="flex items-end justify-between gap-8">
              <span className="text-caption tabular-nums text-gray-700">
                Showing <strong className="text-gray-900">{visible.length}</strong> / {utilityEvents.length}
              </span>
              {hasActiveFilters && (
                <button
                  type="button"
                  onClick={() => {
                    setSearch('');
                    setTypeFilter('all');
                    setSideFilter('all');
                    setPlayerFilter('all');
                    setRoundFilter('all');
                  }}
                  className="ds-btn-ghost text-caption"
                >
                  Clear filters
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      {queueError && <p role="alert" className="ds-banner-err mt-12 p-10 text-caption">{queueError}</p>}
      {queueReceipt && (
        <div role="status" className="ds-banner-ok mt-12 flex flex-wrap items-center justify-between gap-8 p-10 text-caption">
          <span>
            <strong>Queued capture job #{queueReceipt.jobId}</strong> · {queueReceipt.eventIds.length} throw(s) staged.
          </span>
          <Link to="/videos" className="ds-link inline-flex items-center gap-4">
            <span>View Capture Queue</span>
            <IconArrowRight size={12} />
          </Link>
        </div>
      )}
      {dcnError && <p role="alert" className="ds-banner-err mt-12 p-10 text-caption">{dcnError}</p>}
      {dcnReceipt && (
        <div role="status" className="ds-banner-ok mt-12 flex flex-wrap items-center justify-between gap-8 p-10 text-caption">
          <span>
            <strong>Saved DCN Catalog:</strong> <span className="ds-mono">{dcnReceipt.savedPath}</span> · {dcnReceipt.entryCount} throw(s).
          </span>
          <div className="flex items-center gap-6">
            {dcnReceipt.savedPath && (
              <button
                type="button"
                onClick={() => void invoke('csdm_reveal_path', { path: dcnReceipt.savedPath }).catch(() => {})}
                className="ds-btn-secondary py-2 text-caption"
              >
                <IconExternal size={12} />
                <span>Reveal file</span>
              </button>
            )}
            <button type="button" onClick={() => setDcnReceipt(null)} className="ds-btn-ghost py-2 text-caption">Dismiss</button>
          </div>
        </div>
      )}

      {utilityEvents.length === 0 ? (
        <div className="ds-surface mt-16 p-20 text-gray-700" role="status">
          No utility events were recorded for this match.
        </div>
      ) : (
        <div className="mt-16 overflow-auto rounded-8 border border-gray-300 bg-gray-100">
          <table className="w-full text-left">
            <thead>
              <tr>
                <th className="p-8">Round</th>
                <th className="p-8">Type</th>
                <th className="p-8">Thrower</th>
                <th className="p-8">Side</th>
                <th className="p-8 text-right">Tick</th>
                <th className="p-8 text-right">Enemies blinded</th>
                <th className="p-8 text-right">Enemy damage</th>
                <th className="p-8 text-right">Capture</th>
              </tr>
            </thead>
            <tbody>
              {visible.map((event) => (
                <tr key={event.id} className="border-t border-gray-300">
                  <td className="p-8 tabular-nums text-gray-900">R{event.roundNumber}</td>
                  <td className="p-8">
                    <span className="inline-flex items-center gap-x-6">
                      <span
                        aria-hidden="true"
                        style={{ width: 8, height: 8, borderRadius: '9999px', backgroundColor: UTILITY_COLORS[event.utilityType] ?? '#94a3b8' }}
                      />
                      <span className="text-gray-900">{UTILITY_LABELS[event.utilityType] ?? event.utilityType}</span>
                    </span>
                  </td>
                  <td className="p-8 font-medium text-gray-900">{event.throwerName}</td>
                  <td className="p-8">
                    <span className={event.throwerTeam === 'CT' ? 'text-ct font-semibold' : event.throwerTeam === 'T' ? 'text-terro font-semibold' : 'text-gray-700'}>
                      {event.throwerTeam || '—'}
                    </span>
                  </td>
                  <td className="ds-mono p-8 text-right text-gray-700">{event.throwTick}</td>
                  <td className="p-8 text-right tabular-nums text-gray-700" title={event.enemiesBlinded === null ? 'Not attributed' : undefined}>
                    {event.enemiesBlinded ?? '—'}
                  </td>
                  <td className="p-8 text-right tabular-nums text-gray-700" title={event.damageEnemy === null ? 'Not attributed' : undefined}>
                    {event.damageEnemy ?? '—'}
                  </td>
                  <td className="p-8 text-right">
                    <button
                      type="button"
                      disabled={!writable || queueingId !== null}
                      title={writable ? 'Queue this throw for 3-take HLAE capture' : 'Read-only external library'}
                      onClick={() => void queueEvents([event.id], event.id)}
                      className="ds-btn-secondary py-4 text-caption"
                    >
                      {queueingId === event.id ? 'Queueing...' : 'Queue for Capture'}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {visible.length === 0 && <p className="p-16 text-gray-700">No utility found. Try another search or clear filters.</p>}
        </div>
      )}
    </Content>
  );
}
