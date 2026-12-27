import React, { useCallback, useEffect, useRef, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { Status } from 'csdm/common/types/status';
import { MatchesActionBar } from 'csdm/ui/matches/actionbar/action-bar';
import { MatchesTableStatusBar } from 'csdm/ui/matches/table/matches-status-bar';
import { MatchesTableProvider } from 'csdm/ui/matches/matches-table-provider';
import { useFetchMatches } from 'csdm/ui/matches/use-fetch-matches';
import { useMatchesStatus } from 'csdm/ui/matches/use-matches-status';
import { ActionBar } from 'csdm/ui/components/action-bar';
import { Button } from 'csdm/ui/components/buttons/button';
import { CenteredContent } from 'csdm/ui/components/content';
import { Table } from 'csdm/ui/components/table/table';
import { useTable } from 'csdm/ui/components/table/use-table';
import type { Column } from 'csdm/ui/components/table/table-types';
import { MatchesTable, intendedImportJobKey, manualLibraryChangeKey } from './matches-table';
import { describe, durationSeconds, invoke, libraryPathKey, matchRouteKey } from './match-data';
import { DemoImport, cancelImport } from './demo-import';
import type { ImportJob } from './demo-import';
import type { LibrarySnapshot, MatchSummary } from './match-data';
import { exportLibraryDcnCatalog, PreflightStatusPill, useCapturePreflight } from './dcn-studio';
import type { DcnCatalogExportReceipt } from './dcn-studio';

const columns: readonly Column<MatchSummary>[] = [
  { id: 'fileName', accessor: 'fileName', headerText: 'Demo', headerTooltip: 'Demo file name', width: 220 },
  { id: 'mapName', accessor: 'mapName', headerText: 'Map', headerTooltip: 'Recorded map', width: 130 },
  { id: 'scoreCt', accessor: 'scoreCt', headerText: 'CT', headerTooltip: 'Recorded CT score', width: 58, textAlign: 'right' },
  { id: 'scoreT', accessor: 'scoreT', headerText: 'T', headerTooltip: 'Recorded T score', width: 58, textAlign: 'right' },
  { id: 'roundCount', accessor: 'roundCount', headerText: 'Rounds', headerTooltip: 'Recorded round rows', width: 78, textAlign: 'right' },
  { id: 'playerCount', accessor: 'playerCount', headerText: 'Players', headerTooltip: 'Recorded player rows', width: 78, textAlign: 'right' },
  { id: 'utilityCount', accessor: 'utilityCount', headerText: 'Utility', headerTooltip: 'Recorded utility events', width: 76, textAlign: 'right' },
  { id: 'duration', accessor: (match: MatchSummary) => durationSeconds(match) ?? 'Unavailable',
    headerText: 'Duration', headerTooltip: 'Duration from recorded ticks and tick rate; - means unavailable', width: 105,
    formatter: (seconds: number | string) => typeof seconds === 'number' ? `${Math.floor(seconds / 60)}m ${seconds % 60}s` : '-' },
  { id: 'importedAt', accessor: 'importedAt', headerText: 'Imported', headerTooltip: 'DemoStrike import time', width: 180,
    formatter: (value: string) => {
      const date = new Date(value);
      return Number.isNaN(date.getTime()) ? value : date.toLocaleString();
    } },
];

function SourceMatches({ path, onChangeLibrary }: { path: string; onChangeLibrary: () => void; onOpenLibrary: (path: string) => void }) {
  const navigate = useNavigate();
  const [matches, setMatches] = useState<MatchSummary[]>([]);
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading');
  const [error, setError] = useState('');
  const [refresh, setRefresh] = useState(0);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [search, setSearch] = useState('');
  const [showImport, setShowImport] = useState(false);
  const [jobs, setJobs] = useState<ImportJob[]>([]);
  const [queueError, setQueueError] = useState('');
  const [cancellingId, setCancellingId] = useState<number | null>(null);
  const [exportingDcn, setExportingDcn] = useState(false);
  const [dcnReceipt, setDcnReceipt] = useState<DcnCatalogExportReceipt | null>(null);
  const [dcnError, setDcnError] = useState('');
  const { preflight, refreshPreflight } = useCapturePreflight(path);
  const seenCompleted = useRef(new Set<number>());

  const table = useTable<MatchSummary>({
    columns,
    data: matches,
    getRowId: (match) => matchRouteKey(match.id),
    rowSelection: 'single',
    fuzzySearchColumnIds: ['fileName', 'mapName'],
    sortedColumn: { id: 'importedAt', direction: 'desc' },
    onSelectionChanged: (instance) => setSelectedId(instance.getSelectedRows()[0]?.id ?? null),
    onRowDoubleClick: (match) => void navigate(matchRouteKey(match.id)),
    onSelectWithKeyboard: (match) => void navigate(matchRouteKey(match.id)),
  });

  useEffect(() => {
    let active = true;
    setStatus('loading');
    setError('');
    void invoke<LibrarySnapshot>('list_matches', { path }).then((snapshot) => {
      if (!active) return;
      setMatches(snapshot.matches);
      setSelectedId(null);
      localStorage.setItem(libraryPathKey, path);
      setStatus('ready');
    }).catch((failure) => {
      if (!active) return;
      setMatches([]);
      setError(describe(failure));
      setStatus('error');
    });
    return () => { active = false; };
  }, [path, refresh]);

  useEffect(() => {
    let active = true;
    async function pollQueue() {
      try {
        const next = await invoke<ImportJob[]>('csdm_list_import_jobs');
        if (!active) return;
        let newlyCompleted = false;
        for (const job of next) {
          if (job.state === 'completed' && !seenCompleted.current.has(job.id)) {
            seenCompleted.current.add(job.id);
            newlyCompleted = true;
          }
        }
        setJobs(next);
        setQueueError('');
        if (newlyCompleted) setRefresh((value) => value + 1);
      } catch (failure) {
        if (active) setQueueError(describe(failure));
      }
    }
    void pollQueue();
    const timer = window.setInterval(() => void pollQueue(), 1200);
    return () => { active = false; window.clearInterval(timer); };
  }, []);

  const handleExportDcn = async () => {
    if (exportingDcn || matches.length === 0) return;
    setExportingDcn(true);
    setDcnError('');
    setDcnReceipt(null);
    try {
      const receipt = await exportLibraryDcnCatalog(path, matches);
      setDcnReceipt(receipt);
    } catch (failure) {
      setDcnError(describe(failure));
    } finally {
      setExportingDcn(false);
    }
  };

  return (
    <>
      <ActionBar
        start={<>
          <button
            type="button"
            onClick={() => setShowImport((value) => !value)}
            className="ds-btn-strike"
          >
            {showImport ? 'Close import' : 'Import demo'}
          </button>
          <Button isDisabled={selectedId === null} onClick={() => {
            if (selectedId !== null) void navigate(matchRouteKey(selectedId));
          }}>Open match</Button>
          <Button onClick={() => setRefresh((value) => value + 1)}>Refresh</Button>
          <Button onClick={onChangeLibrary}>Change library</Button>
          <button
            type="button"
            disabled={exportingDcn || matches.length === 0}
            onClick={() => void handleExportDcn()}
            className="ds-btn-secondary"
            title="Export recorded utility throws from this library as a Daily CS Nades JSON catalog"
          >
            {exportingDcn ? 'Exporting DCN...' : 'Export DCN Catalog'}
          </button>
          <Link to="/videos" className="ds-btn-ghost no-underline">Capture Queue</Link>
        </>}
        end={<div className="flex flex-wrap items-center gap-8">
          <PreflightStatusPill preflight={preflight} onRefresh={() => void refreshPreflight()} compact />
          <label className="flex items-center gap-x-8">
            <span className="text-caption text-gray-700">Find match</span>
            <input
              aria-label="Find match"
              placeholder="Map or demo..."
              className="rounded-4 border border-gray-400 bg-gray-75 px-10 py-6"
              value={search}
              onChange={(event) => {
                setSearch(event.target.value);
                table.setFuzzySearchText(event.target.value);
              }}
            />
          </label>
        </div>}
      />

      {showImport && (
        <div className="border-b border-gray-300 bg-gray-75 px-16 py-12">
          <div className="max-w-[620px]">
            <DemoImport onQueued={(job) => {
              setJobs((current) => [job, ...current.filter((item) => item.id !== job.id)]);
            }} />
          </div>
        </div>
      )}

      {dcnError && (
        <div role="alert" className="border-b border-red-500/40 bg-red-500/10 px-16 py-8 text-red-400">
          DCN Catalog export failed: {dcnError}
        </div>
      )}
      {dcnReceipt && (
        <div role="status" className="flex flex-wrap items-center justify-between gap-8 border-b border-green-500/40 bg-green-500/10 px-16 py-8 text-gray-900">
          <span>
            <strong>Exported DCN Catalog:</strong> <span className="ds-mono">{dcnReceipt.filename}</span> · {dcnReceipt.entryCount} utility throw(s) across {dcnReceipt.mapCount} map(s).
          </span>
          <button type="button" onClick={() => setDcnReceipt(null)} className="ds-btn-ghost">Dismiss</button>
        </div>
      )}

      {(jobs.length > 0 || queueError) && (
        <section className="border-b border-gray-300 bg-gray-100/70 px-16 py-8" aria-label="Import queue">
          <div className="flex items-center justify-between gap-8">
            <h2 className="text-caption uppercase tracking-wide text-gray-700">Import queue</h2>
            <span className="ds-mono text-caption text-gray-600">{jobs.length} recent</span>
          </div>
          {queueError && <p role="alert" className="mt-4 text-red-500 select-text">Import queue error: {queueError}</p>}
          {jobs.slice(0, 5).map((job) => (
            <div key={job.id} className="mt-6 flex flex-wrap items-center gap-x-8 gap-y-4 text-gray-700">
              <span className="break-all" role={job.state === 'failed' ? 'alert' : 'status'}>
                <span className={
                  job.state === 'running'
                    ? 'ds-pill ds-pill-accent mr-6'
                    : job.state === 'completed'
                      ? 'ds-pill ds-pill-ok mr-6'
                      : job.state === 'failed'
                        ? 'ds-pill ds-pill-err mr-6'
                        : 'ds-pill mr-6'
                }>
                  {job.state === 'running' ? 'Analyzing' : job.state === 'completed' ? 'Imported' : job.state === 'failed' ? 'Import failed' : job.state === 'cancelled' ? 'Cancelled' : 'Queued'}
                </span>
                <span className="ds-mono text-gray-800">{job.demoPath}</span>
                {job.recovered ? ' · resumed after restart' : ''}{job.error ? `: ${job.error}` : ''}
              </span>
              {(job.state === 'queued' || job.state === 'running') && (
                <Button
                  isDisabled={cancellingId === job.id}
                  onClick={() => {
                    setCancellingId(job.id);
                    setQueueError('');
                    void cancelImport(job.id).then((updated) => {
                      setJobs((current) => current.map((item) => item.id === updated.id ? updated : item));
                    }).catch((failure) => setQueueError(describe(failure))).finally(() => setCancellingId(null));
                  }}
                >
                  Cancel import
                </Button>
              )}
            </div>
          ))}
        </section>
      )}

      <div className="flex flex-wrap items-center justify-between gap-8 border-b border-gray-300 bg-gray-75 px-16 py-6 text-caption">
        <div className="flex flex-wrap items-center gap-x-8">
          <span className="text-body-strong text-gray-900">Existing DemoStrike library</span>
          <span className="ds-mono break-all text-gray-700 select-text">{path}</span>
        </div>
        <span className="ds-mono text-gray-600">Double-click a match to open Overview &amp; Utility</span>
      </div>

      {status === 'loading' && <CenteredContent><p role="status">Loading recorded matches.</p></CenteredContent>}
      {status === 'error' && (
        <CenteredContent>
          <div className="ds-surface flex max-w-[520px] flex-col items-center gap-y-8 p-24 text-center" role="alert">
            <h1 className="text-subtitle text-gray-900">Could not open this library</h1>
            <p className="select-text text-gray-700">{error}</p>
            <Button onClick={() => setRefresh((value) => value + 1)}>Try again</Button>
          </div>
        </CenteredContent>
      )}
      {status === 'ready' && matches.length === 0 && (
        <CenteredContent>
          <div className="ds-surface flex max-w-[480px] flex-col items-center gap-y-8 p-24 text-center">
            <p className="text-subtitle text-gray-900">This library has no recorded matches.</p>
            <p className="text-gray-700">Click Import demo above to parse a CS2 .dem file or entire folder.</p>
          </div>
        </CenteredContent>
      )}
      {status === 'ready' && matches.length > 0 && <Table table={table} />}
      <div className="flex items-center justify-between border-t border-gray-300 bg-gray-100 px-16 py-8 text-caption text-gray-700">
        <span className="ds-mono text-gray-600">DemoStrike Studio · Local SQLite</span>
        <span className="ds-mono">
          {status === 'ready' ? `${matches.length} recorded ${matches.length === 1 ? 'match' : 'matches'} · Read only` : 'Read only'}
        </span>
      </div>
    </>
  );
}

function OriginalEmptyMatches({ onOpenLibrary, autoOpenRecovered }: {
  onOpenLibrary: (path: string) => void; autoOpenRecovered: boolean;
}) {
  const fetchMatches = useFetchMatches();
  const status = useMatchesStatus();
  useEffect(() => { if (status === Status.Idle) void fetchMatches(); });
  return (
    <MatchesTableProvider>
      <MatchesActionBar />
      <MatchesTable onOpenLibrary={onOpenLibrary} autoOpenRecovered={autoOpenRecovered} />
      <MatchesTableStatusBar />
    </MatchesTableProvider>
  );
}

// The original router, LeftBar, and table engine remain in use. Only fields
// actually recorded by DemoStrike appear in the populated table; CT/T scores
// are not mislabeled as CSDM Team A/B scores or invented combat statistics.
export function Matches() {
  const [path, setPath] = useState(() => localStorage.getItem(libraryPathKey) ?? '');
  const openLibrary = useCallback((selected: string) => {
    localStorage.removeItem(manualLibraryChangeKey);
    localStorage.removeItem(intendedImportJobKey);
    setPath(selected);
  }, []);
  if (!path) return <OriginalEmptyMatches onOpenLibrary={openLibrary}
    autoOpenRecovered={localStorage.getItem(manualLibraryChangeKey) !== '1'} />;
  return <SourceMatches path={path} onOpenLibrary={openLibrary} onChangeLibrary={() => {
    localStorage.setItem(manualLibraryChangeKey, '1');
    localStorage.removeItem(intendedImportJobKey);
    localStorage.removeItem(libraryPathKey);
    setPath('');
  }} />;
}
