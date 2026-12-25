import React, { useMemo, useState } from 'react';
import { Link, Outlet } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { GrenadesTabs } from 'csdm/ui/match/grenades/grenades-tabs';
import { describe, invoke } from './match-data';
import { useOptionalResolvedMatch, useSourceMatch } from './match-loader';
import type { QueuedCaptureJobReceipt } from './csdm-types';

export function MatchGrenades() {
  return <><GrenadesTabs /><Outlet /></>;
}

export function GrenadesStats() {
  const { utilityEvents } = useSourceMatch();
  const resolved = useOptionalResolvedMatch();
  const writable = resolved?.writable ?? false;
  const libraryPath = resolved?.libraryPath ?? null;
  const [search, setSearch] = useState('');
  const [groupSets, setGroupSets] = useState(true);
  const [queueingId, setQueueingId] = useState<number | 'filtered' | null>(null);
  const [queueReceipt, setQueueReceipt] = useState<QueuedCaptureJobReceipt | null>(null);
  const [queueError, setQueueError] = useState('');

  const visible = useMemo(() => utilityEvents.filter((event) =>
    `${event.utilityType} ${event.throwerName} ${event.throwerTeam} ${event.roundNumber}`
      .toLocaleLowerCase().includes(search.toLocaleLowerCase())), [utilityEvents, search]);

  const typeCounts = useMemo(() => {
    const counts: Record<string, number> = {};
    for (const ev of visible) {
      counts[ev.utilityType] = (counts[ev.utilityType] ?? 0) + 1;
    }
    return counts;
  }, [visible]);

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

  return <Content>
    <div className="flex flex-wrap items-end justify-between gap-8">
      <div>
        <h1 className="text-title">Recorded utility</h1>
        <p className="mt-4 text-gray-700">These events come from the DemoStrike import. Blind and damage totals appear only when attribution is verified.</p>
      </div>
      <div className="flex flex-wrap items-center gap-12">
        <label className="flex items-center gap-x-8">Find utility
          <input aria-label="Find utility" className="rounded-4 border border-gray-400 bg-gray-75 p-8"
            value={search} onChange={(event) => setSearch(event.target.value)} />
        </label>
        {utilityEvents.length > 0 && (
          <>
            <label className="flex items-center gap-6 text-small text-gray-700">
              <input type="checkbox" checked={groupSets} onChange={(e) => setGroupSets(e.target.checked)} />
              Group 12s burst
            </label>
            <button
              type="button"
              disabled={!writable || visible.length === 0 || queueingId !== null}
              title={writable ? 'Queue visible utility throws for 3-take HLAE capture' : 'Import into DemoStrike managed library to queue capture jobs'}
              onClick={() => void queueEvents(visible.map((e) => e.id), 'filtered')}
              className="rounded-4 bg-blue-600 px-12 py-8 text-white hover:bg-blue-700 disabled:opacity-50"
            >
              {queueingId === 'filtered' ? 'Queueing...' : `Queue for Capture (${visible.length})`}
            </button>
          </>
        )}
      </div>
    </div>

    {utilityEvents.length > 0 && (
      <div className="mt-12 flex flex-wrap items-center gap-8" role="region" aria-label="CsThrowBack utility breakdown">
        {Object.entries(typeCounts).sort(([a], [b]) => a.localeCompare(b)).map(([kind, count]) => (
          <div key={kind} className="rounded-4 border border-gray-300 bg-gray-50 px-10 py-4 text-small">
            <strong className="uppercase">{kind}</strong>: <span className="tabular-nums">{count}</span>
          </div>
        ))}
        <Link to="finder" className="ml-auto text-small text-blue-600 underline">
          Open CsThrowBack Grenade Finder &amp; Kinematics
        </Link>
      </div>
    )}

    {queueError && <p role="alert" className="mt-12 rounded-4 border border-red-400 p-8 text-red-700">{queueError}</p>}
    {queueReceipt && (
      <div role="status" className="mt-12 flex flex-wrap items-center justify-between gap-8 rounded-4 border border-green-500 p-8 text-gray-800">
        <span>
          <strong>Queued capture job #{queueReceipt.jobId}</strong> · {queueReceipt.eventIds.length} utility throw(s) staged for 3-take capture.
        </span>
        <Link to="/videos" className="text-blue-600 underline">View Capture Queue</Link>
      </div>
    )}

    {utilityEvents.length === 0 ? <p className="mt-16">No utility events were recorded for this match.</p> :
      <div className="mt-16 overflow-auto rounded-8 border border-gray-300">
        <table className="w-full text-left"><thead className="bg-gray-100"><tr>
          <th className="p-8">Round</th><th className="p-8">Type</th><th className="p-8">Thrower</th>
          <th className="p-8">Side</th><th className="p-8">Tick</th>
          <th className="p-8">Enemies blinded</th><th className="p-8">Enemy damage</th>
          <th className="p-8 text-right">Capture</th>
        </tr></thead><tbody>{visible.map((event) => <tr key={event.id} className="border-t border-gray-300">
          <td className="p-8">{event.roundNumber}</td><td className="p-8">{event.utilityType}</td>
          <td className="p-8">{event.throwerName}</td><td className="p-8">{event.throwerTeam}</td>
          <td className="p-8">{event.throwTick}</td>
          <td className="p-8">{event.enemiesBlinded ?? 'Unavailable'}</td>
          <td className="p-8">{event.damageEnemy ?? 'Unavailable'}</td>
          <td className="p-8 text-right">
            <button
              type="button"
              disabled={!writable || queueingId !== null}
              title={writable ? 'Queue this throw for capture' : 'Read-only external library'}
              onClick={() => void queueEvents([event.id], event.id)}
              className="rounded border border-gray-400 px-8 py-2 text-small hover:bg-gray-100 disabled:opacity-40"
            >
              {queueingId === event.id ? 'Queueing...' : 'Queue for Capture'}
            </button>
          </td>
        </tr>)}</tbody></table>
        {visible.length === 0 && <p className="p-12">No utility found. Try another search.</p>}
      </div>}
  </Content>;
}
