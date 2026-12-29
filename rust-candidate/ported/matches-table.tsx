import React, { useCallback, useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { Status } from 'csdm/common/types/status';
import { CenteredContent } from 'csdm/ui/components/content';
import { Table } from 'csdm/ui/components/table/table';
import { useMatchesStatus } from 'csdm/ui/matches/use-matches-status';
import { useMatchesTable } from 'csdm/ui/matches/table/use-matches-table';
import { useFetchMatches } from 'csdm/ui/matches/use-fetch-matches';
import { useActiveMatchesFilters } from 'csdm/ui/matches/use-active-matches-filters';
import { useFuzzySearchText } from 'csdm/ui/matches/use-fuzzy-search-text';
import { DemoImport, cancelImport } from './demo-import';
import type { ImportJob } from './demo-import';
import { describe, invoke } from './match-data';
import { IconArrowRight, IconFolder } from './ds-icons';

export const manualLibraryChangeKey = 'csdm-port-manual-library-change';
export const intendedImportJobKey = 'csdm-port-intended-import-job-id';

function canOpenRecoveredJob(job: ImportJob) {
  return localStorage.getItem(manualLibraryChangeKey) !== '1'
    || localStorage.getItem(intendedImportJobKey) === String(job.id);
}

// Welcoming first-run studio workspace with zero kicker pills, zero nested cards, and clean native pickers.
export function MatchesTable({ onOpenLibrary, autoOpenRecovered }: {
  onOpenLibrary: (path: string) => void; autoOpenRecovered: boolean;
}) {
  const navigate = useNavigate();
  const [path, setPath] = useState('');
  const [pickerError, setPickerError] = useState('');
  const [queued, setQueued] = useState<ImportJob | null>(null);
  const [cancelling, setCancelling] = useState(false);
  const [cancelError, setCancelError] = useState('');
  const mounted = useRef(false);
  const choiceGeneration = useRef(0);
  const importRequestGeneration = useRef(0);
  const table = useMatchesTable();
  const status = useMatchesStatus();
  const fetchMatches = useFetchMatches();
  const { hasActiveFilter } = useActiveMatchesFilters();
  const search = useFuzzySearchText();

  const acceptJob = useCallback((job: ImportJob, fromCancel = false) => {
    setQueued(job);
    if (
      job.state === 'completed'
      && job.receipt
      && (fromCancel || !job.recovered || canOpenRecoveredJob(job))
    ) {
      onOpenLibrary(job.receipt.path);
    }
  }, [onOpenLibrary]);

  const beginImport = useCallback(() => {
    importRequestGeneration.current = choiceGeneration.current;
  }, []);

  const acceptNewImport = useCallback((job: ImportJob) => {
    if (!mounted.current || choiceGeneration.current !== importRequestGeneration.current) return;
    localStorage.setItem(intendedImportJobKey, String(job.id));
    acceptJob(job);
  }, [acceptJob]);

  const openManually = useCallback((selected: string) => {
    choiceGeneration.current += 1;
    onOpenLibrary(selected);
  }, [onOpenLibrary]);

  useEffect(() => {
    mounted.current = true;
    return () => { mounted.current = false; };
  }, []);

  useEffect(() => {
    let active = true;
    void invoke<ImportJob[]>('csdm_list_import_jobs').then((jobs) => {
      if (!active) return;
      const recovered = jobs.find((job) =>
        job.recovered && job.state === 'completed' && job.receipt
        && (autoOpenRecovered || canOpenRecoveredJob(job)));
      const pending = jobs.find((job) => job.state === 'queued' || job.state === 'running');
      const selected = recovered ?? pending;
      if (selected) acceptJob(selected);
    }).catch((failure) => { if (active) setPickerError(describe(failure)); });
    return () => { active = false; };
  }, [acceptJob, autoOpenRecovered]);

  // Only poll while an import job is actively queued or running.
  useEffect(() => {
    if (!queued || queued.state === 'completed' || queued.state === 'failed' || queued.state === 'cancelled') return;
    let active = true;
    async function poll() {
      try {
        const jobs = await invoke<ImportJob[]>('csdm_list_import_jobs');
        const latest = jobs.find((job) => job.id === queued?.id);
        if (!active || !latest) return;
        acceptJob(latest);
      } catch (failure) {
        if (active) setPickerError(describe(failure));
      }
    }
    void poll();
    const timer = window.setInterval(() => void poll(), 1200);
    return () => { active = false; window.clearInterval(timer); };
  }, [queued?.id, queued?.state, acceptJob]);

  if (status === Status.Idle || status === Status.Loading || !table.isReady()) {
    return <CenteredContent><p className="text-subtitle">Loading matches.</p></CenteredContent>;
  }

  if (status === Status.Error) {
    return (
      <CenteredContent>
        <div className="ds-surface flex max-w-[480px] flex-col items-center gap-y-12 p-24 text-center">
          <h1 className="text-subtitle text-gray-900">Could not load matches</h1>
          <p className="text-gray-700">The local library could not load match records. Try reloading.</p>
          <button type="button" onClick={() => void fetchMatches()} className="ds-btn-strike">Try again</button>
        </div>
      </CenteredContent>
    );
  }

  if (table.getRowCount() === 0 || localStorage.getItem(manualLibraryChangeKey) === '1') {
    return (
      <CenteredContent>
        <div className="flex w-full max-w-[640px] flex-col gap-y-20 py-16 text-left">
          <div className="flex flex-col gap-y-6">
            <h1 className="text-title text-gray-900">
              {hasActiveFilter || search ? 'No matches found' : 'Your local library is empty'}
            </h1>
            <p className="max-w-[560px] text-gray-700">
              {hasActiveFilter || search
                ? 'Try a different search or filter.'
                : 'Import a CS2 demo for round and player combat analysis, or open an existing DemoStrike library.'}
            </p>
          </div>

          {!hasActiveFilter && !search && (
            <div className="flex w-full flex-col gap-y-16">
              <DemoImport onStart={beginImport} onQueued={acceptNewImport} />

              {queued && (
                <div className="ds-panel flex flex-col gap-y-8 p-16">
                  <p role={queued.state === 'failed' ? 'alert' : 'status'} className="break-all text-gray-800">
                    {queued.state === 'failed'
                      ? `Import failed: ${queued.error}`
                      : queued.state === 'running'
                        ? queued.recovered
                          ? 'Resuming demo analysis after restart. Large matches may take several minutes.'
                          : 'Analyzing demo in the import queue. Large matches may take several minutes.'
                        : queued.state === 'cancelled'
                          ? 'Import cancelled. No match was saved.'
                          : queued.state === 'completed'
                            ? queued.receipt
                              ? 'Import complete. Opening the saved library.'
                              : 'Import complete, but its library receipt is unavailable.'
                            : queued.recovered
                              ? 'Demo queued again after restart.'
                              : 'Demo queued for import.'}
                  </p>
                  {(queued.state === 'queued' || queued.state === 'running') && (
                    <div>
                      <button
                        type="button"
                        disabled={cancelling}
                        onClick={() => {
                          const requestedAt = choiceGeneration.current;
                          setCancelling(true);
                          setCancelError('');
                          void cancelImport(queued.id).then((job) => {
                            if (mounted.current && choiceGeneration.current === requestedAt) acceptJob(job, true);
                          }).catch((failure) => {
                            if (mounted.current && choiceGeneration.current === requestedAt) setCancelError(describe(failure));
                          }).finally(() => { if (mounted.current) setCancelling(false); });
                        }}
                        className="ds-btn-danger"
                      >
                        Cancel import
                      </button>
                    </div>
                  )}
                  {cancelError && <p role="alert" className="text-caption text-red-500">{cancelError}</p>}
                </div>
              )}

              <div className="ds-surface flex w-full flex-col gap-y-10 p-16">
                <label htmlFor="local-library-path" className="text-body-strong text-gray-900">
                  Open an existing DemoStrike SQLite library
                </label>
                <p className="text-caption text-gray-700">
                  Choose or paste the path to a saved SQLite library to inspect matches, rounds, players, and utility read-only.
                </p>
                <input
                  id="local-library-path"
                  className="ds-mono w-full rounded-4 border border-gray-400 bg-gray-75 px-10 py-8"
                  value={path}
                  onChange={(event) => setPath(event.target.value)}
                  onKeyDown={(event) => { if (event.key === 'Enter' && path.trim()) openManually(path.trim()); }}
                  placeholder="C:\path\to\matches.sqlite"
                />
                {pickerError && <p role="alert" className="text-caption text-red-500">{pickerError}</p>}
                <div className="flex flex-wrap items-center gap-8">
                  <button
                    type="button"
                    disabled={!path.trim()}
                    onClick={() => openManually(path.trim())}
                    className="ds-btn-secondary"
                  >
                    Open local library
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      setPickerError('');
                      const requestedAt = choiceGeneration.current;
                      const native = (window as any).__TAURI_INTERNALS__;
                      if (!native?.invoke) { setPickerError('The Tauri host is unavailable.'); return; }
                      void native.invoke('csdm_choose_library').then((selected: string | null) => {
                        if (mounted.current && choiceGeneration.current === requestedAt && selected) {
                          setPath(selected);
                          openManually(selected);
                        }
                      }).catch((error: unknown) => {
                        if (mounted.current && choiceGeneration.current === requestedAt) setPickerError(String(error));
                      });
                    }}
                    className="ds-btn-secondary"
                  >
                    <IconFolder size={14} />
                    <span>Browse library</span>
                  </button>
                  <button
                    type="button"
                    onClick={() => void navigate('/demos')}
                    className="ds-btn-ghost ml-auto"
                  >
                    <span>Browse demo folders</span>
                    <IconArrowRight size={14} />
                  </button>
                </div>
              </div>
            </div>
          )}
        </div>
      </CenteredContent>
    );
  }

  return <Table table={table} />;
}
