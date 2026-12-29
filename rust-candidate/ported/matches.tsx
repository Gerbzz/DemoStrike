import React, { useCallback, useEffect, useRef, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { ActionBar } from 'csdm/ui/components/action-bar';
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
import { IconDownload, IconExternal, IconFilm, IconFolder, IconRefresh, IconUpload } from './ds-icons';

type LibraryProbe = {
  path: string;
  exists: boolean;
  matchCount: number;
};

const columns: readonly Column<MatchSummary>[] = [
  { id: 'fileName', accessor: 'fileName', headerText: 'Demo', headerTooltip: 'Demo file name', width: 245 },
  { id: 'mapName', accessor: 'mapName', headerText: 'Map', headerTooltip: 'Recorded map', width: 112 },
  { id: 'scoreCt', accessor: 'scoreCt', headerText: 'CT', headerTooltip: 'Recorded CT score', width: 52, textAlign: 'right' },
  { id: 'scoreT', accessor: 'scoreT', headerText: 'T', headerTooltip: 'Recorded T score', width: 52, textAlign: 'right' },
  { id: 'roundCount', accessor: 'roundCount', headerText: 'Rounds', headerTooltip: 'Recorded rounds', width: 84, textAlign: 'right' },
  { id: 'playerCount', accessor: 'playerCount', headerText: 'Players', headerTooltip: 'Recorded players', width: 84, textAlign: 'right' },
  { id: 'utilityCount', accessor: 'utilityCount', headerText: 'Utility', headerTooltip: 'Recorded utility events', width: 82, textAlign: 'right' },
  {
    id: 'duration',
    accessor: (match: MatchSummary) => durationSeconds(match) ?? 'Unavailable',
    headerText: 'Duration',
    headerTooltip: 'Duration from recorded ticks and tick rate',
    width: 96,
    formatter: (seconds: number | string) => (typeof seconds === 'number' ? `${Math.floor(seconds / 60)}m ${seconds % 60}s` : '—'),
  },
  {
    id: 'importedAt',
    accessor: 'importedAt',
    headerText: 'Imported',
    headerTooltip: 'DemoStrike import time',
    width: 175,
    formatter: (value: string) => {
      const date = new Date(value);
      return Number.isNaN(date.getTime()) ? value : date.toLocaleString();
    },
  },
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

  const pollQueue = useCallback(async () => {
    try {
      const next = await invoke<ImportJob[]>('csdm_list_import_jobs');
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
      setQueueError(describe(failure));
    }
  }, []);

  useEffect(() => {
    void pollQueue();
  }, [pollQueue, refresh]);

  // Only poll when an import job is actively queued or running (stops idle IPC churn).
  const hasActiveImports = jobs.some((job) => job.state === 'queued' || job.state === 'running');
  useEffect(() => {
    if (!hasActiveImports) return;
    const timer = window.setInterval(() => void pollQueue(), 1200);
    return () => window.clearInterval(timer);
  }, [hasActiveImports, pollQueue]);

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
      <div className="ds-matches-bar">
        <ActionBar
          start={
            <>
              <button
                type="button"
                onClick={() => setShowImport((value) => !value)}
                className="ds-btn-strike whitespace-nowrap"
              >
                <IconUpload size={14} />
                <span>{showImport ? 'Close import' : 'Import demo'}</span>
              </button>
              <button
                type="button"
                disabled={selectedId === null}
                onClick={() => {
                  if (selectedId !== null) void navigate(matchRouteKey(selectedId));
                }}
                className="ds-btn-secondary whitespace-nowrap"
              >
                Open match
              </button>
              <button
                type="button"
                disabled={exportingDcn || matches.length === 0}
                onClick={() => void handleExportDcn()}
                className="ds-btn-secondary whitespace-nowrap"
                title="Write recorded utility throws from this library to a Daily CS Nades JSON catalog file"
              >
                <IconDownload size={14} />
                <span>{exportingDcn ? 'Exporting...' : 'Export DCN'}</span>
              </button>
              <button type="button" onClick={() => setRefresh((value) => value + 1)} className="ds-btn-ghost whitespace-nowrap" title="Refresh matches">
                <IconRefresh size={14} />
                <span className="ds-hide-compact">Refresh</span>
              </button>
              <button type="button" onClick={onChangeLibrary} className="ds-btn-ghost whitespace-nowrap" title="Switch SQLite library">
                <span className="ds-hide-compact">Change library</span>
                <span className="ds-show-compact">Library</span>
              </button>
            </>
          }
          end={
            <div className="flex flex-nowrap items-center gap-8">
              <PreflightStatusPill preflight={preflight} onRefresh={() => void refreshPreflight()} compact />
              <input
                aria-label="Find match"
                placeholder="Filter matches..."
                className="ds-matches-search w-[180px] rounded-4 border border-gray-400 bg-gray-75 px-10 py-6 text-body"
                value={search}
                onChange={(event) => {
                  setSearch(event.target.value);
                  table.setFuzzySearchText(event.target.value);
                }}
              />
            </div>
          }
        />
      </div>

      {showImport && (
        <div className="border-b border-gray-300 bg-gray-75 px-16 py-12">
          <div className="max-w-[640px]">
            <DemoImport
              onQueued={(job) => {
                setJobs((current) => [job, ...current.filter((item) => item.id !== job.id)]);
              }}
            />
          </div>
        </div>
      )}

      {dcnError && (
        <div role="alert" className="ds-banner-err mx-16 mt-10 p-10 text-caption">
          DCN Catalog export failed: {dcnError}
        </div>
      )}
      {dcnReceipt && (
        <div role="status" className="ds-banner-ok mx-16 mt-10 flex flex-wrap items-center justify-between gap-8 p-10 text-caption">
          <span>
            <strong>Saved DCN Catalog:</strong> <span className="ds-mono">{dcnReceipt.savedPath}</span> · {dcnReceipt.entryCount} throw(s) across {dcnReceipt.mapCount} map(s).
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
            <button type="button" onClick={() => setDcnReceipt(null)} className="ds-btn-ghost py-2 text-caption">
              Dismiss
            </button>
          </div>
        </div>
      )}

      {(jobs.some((j) => j.state === 'queued' || j.state === 'running' || j.state === 'failed' || j.recovered) || queueError) && (
        <section className="border-b border-gray-300 bg-gray-100 px-16 py-8" aria-label="Import queue">
          <div className="flex items-center justify-between gap-8">
            <h2 className="text-caption font-semibold uppercase tracking-wide text-gray-700">Import queue</h2>
            <Link to="/analyses" className="ds-link text-caption">View all ({jobs.length})</Link>
          </div>
          {queueError && <p role="alert" className="mt-4 text-caption text-red-500">Import queue error: {queueError}</p>}
          {jobs.slice(0, 3).map((job) => (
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
                <span className="ds-mono text-caption text-gray-800">{job.demoPath}</span>
                {job.recovered ? ' · resumed after restart' : ''}{job.error ? `: ${job.error}` : ''}
              </span>
              {(job.state === 'queued' || job.state === 'running') && (
                <button
                  type="button"
                  disabled={cancellingId === job.id}
                  onClick={() => {
                    setCancellingId(job.id);
                    setQueueError('');
                    void cancelImport(job.id).then((updated) => {
                      setJobs((current) => current.map((item) => (item.id === updated.id ? updated : item)));
                    }).catch((failure) => setQueueError(describe(failure))).finally(() => setCancellingId(null));
                  }}
                  className="ds-btn-danger py-2 text-caption"
                >
                  Cancel import
                </button>
              )}
            </div>
          ))}
        </section>
      )}

      <div className="flex flex-wrap items-center justify-between gap-8 border-b border-gray-300 bg-gray-75 px-16 py-6 text-caption">
        <div className="flex flex-wrap items-center gap-x-8">
          <span className="text-body-strong text-gray-900">Library</span>
          <span className="ds-mono break-all text-gray-700">{path}</span>
        </div>
        <span className="text-gray-600">Double-click a match to inspect Overview &amp; Utility</span>
      </div>

      {status === 'loading' && <CenteredContent><p role="status">Loading recorded matches.</p></CenteredContent>}
      {status === 'error' && (
        <CenteredContent>
          <div className="ds-surface flex max-w-[520px] flex-col items-center gap-y-8 p-24 text-center" role="alert">
            <h1 className="text-subtitle text-gray-900">Could not open this library</h1>
            <p className="text-gray-700">{error}</p>
            <button type="button" onClick={() => setRefresh((value) => value + 1)} className="ds-btn-strike">
              Try again
            </button>
          </div>
        </CenteredContent>
      )}
      {status === 'ready' && matches.length === 0 && (
        <CenteredContent>
          <div className="ds-surface flex max-w-[480px] flex-col items-center gap-y-8 p-24 text-center">
            <p className="text-subtitle text-gray-900">This library has no recorded matches.</p>
            <p className="text-gray-700">Click Import demo above to parse a CS2 .dem file or demo folder.</p>
          </div>
        </CenteredContent>
      )}
      {status === 'ready' && matches.length > 0 && <Table table={table} />}
      <div className="flex items-center justify-between border-t border-gray-300 bg-gray-100 px-16 py-8 text-caption text-gray-700">
        <span>Local SQLite library</span>
        <span className="ds-mono">
          {status === 'ready' ? `${matches.length} recorded ${matches.length === 1 ? 'match' : 'matches'} · Read only` : 'Read only'}
        </span>
      </div>
    </>
  );
}

// Replaces upstream MatchesActionBar (which exposed broken WatchMatchButton and no-op RevealMatchesInExplorerButton).
function CleanEmptyMatchesActionBar() {
  const { preflight, refreshPreflight } = useCapturePreflight();
  return (
    <ActionBar
      start={
        <>
          <Link to="/demos" className="ds-btn-secondary no-underline">
            <IconFolder size={14} />
            <span>Demo folders</span>
          </Link>
          <Link to="/videos" className="ds-btn-ghost no-underline">
            <IconFilm size={14} />
            <span>Capture queue</span>
          </Link>
        </>
      }
      end={<PreflightStatusPill preflight={preflight} onRefresh={() => void refreshPreflight()} compact />}
    />
  );
}

function OriginalEmptyMatches({ onOpenLibrary, autoOpenRecovered }: {
  onOpenLibrary: (path: string) => void; autoOpenRecovered: boolean;
}) {
  return (
    <>
      <CleanEmptyMatchesActionBar />
      <MatchesTable onOpenLibrary={onOpenLibrary} autoOpenRecovered={autoOpenRecovered} />
      <div className="flex items-center justify-between border-t border-gray-300 bg-gray-100 px-16 py-8 text-caption text-gray-700">
        <span>Local SQLite library</span>
        <span className="ds-mono">Offline studio · Ready to import</span>
      </div>
    </>
  );
}

export function Matches() {
  const [path, setPath] = useState(() => localStorage.getItem(libraryPathKey) ?? '');
  const [probing, setProbing] = useState(
    () => !localStorage.getItem(libraryPathKey) && localStorage.getItem(manualLibraryChangeKey) !== '1',
  );

  const openLibrary = useCallback((selected: string) => {
    localStorage.removeItem(manualLibraryChangeKey);
    localStorage.removeItem(intendedImportJobKey);
    localStorage.setItem(libraryPathKey, selected);
    setProbing(false);
    setPath(selected);
  }, []);

  useEffect(() => {
    if (path || localStorage.getItem(manualLibraryChangeKey) === '1') {
      setProbing(false);
      return;
    }
    let active = true;
    setProbing(true);
    void invoke<LibraryProbe>('csdm_get_library_info', { libraryPath: null })
      .then((info) => {
        if (!active) return;
        if (info.exists && info.matchCount > 0 && info.path) {
          openLibrary(info.path);
          return;
        }
        setProbing(false);
      })
      .catch(() => {
        if (active) setProbing(false);
      });
    return () => { active = false; };
  }, [path, openLibrary]);

  if (!path) {
    if (probing) {
      return (
        <>
          <CleanEmptyMatchesActionBar />
          <CenteredContent>
            <p role="status" className="text-subtitle text-gray-800">Checking local library…</p>
          </CenteredContent>
          <div className="flex items-center justify-between border-t border-gray-300 bg-gray-100 px-16 py-8 text-caption text-gray-700">
            <span>Local SQLite library</span>
            <span className="ds-mono">Offline studio · Ready to import</span>
          </div>
        </>
      );
    }
    return (
      <OriginalEmptyMatches
        onOpenLibrary={openLibrary}
        autoOpenRecovered={localStorage.getItem(manualLibraryChangeKey) !== '1'}
      />
    );
  }
  return (
    <SourceMatches
      path={path}
      onOpenLibrary={openLibrary}
      onChangeLibrary={() => {
        localStorage.setItem(manualLibraryChangeKey, '1');
        localStorage.removeItem(intendedImportJobKey);
        localStorage.removeItem(libraryPathKey);
        setProbing(false);
        setPath('');
      }}
    />
  );
}
