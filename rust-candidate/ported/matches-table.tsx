import React, { useCallback, useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { Status } from 'csdm/common/types/status';
import { Button } from 'csdm/ui/components/buttons/button';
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
import { PreflightStatusPill, useCapturePreflight } from './dcn-studio';

export const manualLibraryChangeKey = 'csdm-port-manual-library-change';
export const intendedImportJobKey = 'csdm-port-intended-import-job-id';

function canOpenRecoveredJob(job: ImportJob) {
  return localStorage.getItem(manualLibraryChangeKey) !== '1' ||
    localStorage.getItem(intendedImportJobKey) === String(job.id);
}

// Keep the original action bar, table, status bar, and route while styling the
// empty-library onboarding studio in PWDS 2026 Dark-Studio.
export function MatchesTable({ onOpenLibrary, autoOpenRecovered }: {
  onOpenLibrary: (path: string) => void; autoOpenRecovered: boolean;
}) {
  const navigate = useNavigate();
  const [path, setPath] = useState('');
  const [pickerError, setPickerError] = useState('');
  const [queued, setQueued] = useState<ImportJob | null>(null);
  const [cancelling, setCancelling] = useState(false);
  const [cancelError, setCancelError] = useState('');
  const { preflight, refreshPreflight } = useCapturePreflight();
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
    // A stale startup or poll reply may arrive after the user chooses Change
    // library. Read the current choice when opening, not only at effect mount.
    if (job.state === 'completed' && job.receipt &&
        (fromCancel || !job.recovered || canOpenRecoveredJob(job))) {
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
        job.recovered && job.state === 'completed' && job.receipt &&
        (autoOpenRecovered || canOpenRecoveredJob(job)));
      const pending = jobs.find((job) => job.state === 'queued' || job.state === 'running');
      const selected = recovered ?? pending;
      if (selected) acceptJob(selected);
    }).catch((failure) => { if (active) setPickerError(describe(failure)); });
    return () => { active = false; };
  }, [acceptJob, autoOpenRecovered]);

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
          <p className="text-gray-700">The local library could not supply the full match fields required by this screen.</p>
          <Button onClick={() => void fetchMatches()}>Try again</Button>
        </div>
      </CenteredContent>
    );
  }

  if (table.getRowCount() === 0 || localStorage.getItem(manualLibraryChangeKey) === '1') {
    return (
      <CenteredContent>
        <div className="flex w-full max-w-[600px] flex-col items-center gap-y-16 text-center">
          <div className="flex flex-col items-center gap-y-8">
            <div className="flex flex-wrap items-center justify-center gap-8">
              <span className="ds-pill ds-pill-accent">DemoStrike Studio</span>
              <PreflightStatusPill preflight={preflight} onRefresh={() => void refreshPreflight()} compact />
            </div>
            <h1 className="text-title text-gray-900">{hasActiveFilter || search ? 'No matches found' : 'Your local library is empty'}</h1>
            <p className="max-w-[520px] text-gray-700">
              {hasActiveFilter || search
                ? 'Try a different search or filter.'
                : 'Import a CS2 demo for round and player combat analysis, or open an existing DemoStrike library.'}
            </p>
          </div>
          {!hasActiveFilter && !search && (
            <div className="flex w-full flex-col gap-y-16 text-left">
              <DemoImport onStart={beginImport} onQueued={acceptNewImport} />
              {queued && (
                <div className="ds-panel flex flex-col gap-y-8 p-12">
                  <p role={queued.state === 'failed' ? 'alert' : 'status'} className="break-all text-gray-800">
                    {queued.state === 'failed' ? `Import failed: ${queued.error}` : queued.state === 'running'
                      ? queued.recovered ? 'Resuming demo analysis after restart. Large matches may take several minutes.'
                        : 'Analyzing demo in the import queue. Large matches may take several minutes.'
                      : queued.state === 'cancelled' ? 'Import cancelled. No match was saved.'
                        : queued.state === 'completed' ? queued.receipt
                          ? 'Import complete. Opening the saved library.' : 'Import complete, but its library receipt is unavailable.'
                        : queued.recovered ? 'Demo queued again after restart.' : 'Demo queued for import.'}
                  </p>
                  {queued && (queued.state === 'queued' || queued.state === 'running') && (
                    <div>
                      <Button
                        isDisabled={cancelling}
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
                      >
                        Cancel import
                      </Button>
                    </div>
                  )}
                  {cancelError && <p role="alert" className="text-red-500 select-text">{cancelError}</p>}
                </div>
              )}

              <div className="ds-panel flex w-full flex-col gap-y-10 p-16">
                <label htmlFor="local-library-path" className="text-body-strong text-gray-900">Open an existing DemoStrike SQLite library</label>
                <p className="text-caption text-gray-700">Paste the path to a library file to inspect its matches, rounds, players, and utility in read-only mode.</p>
                <input
                  id="local-library-path"
                  className="ds-mono w-full rounded-4 border border-gray-400 bg-gray-75 px-10 py-8 select-text"
                  value={path}
                  onChange={(event) => setPath(event.target.value)}
                  placeholder="C:\path\to\matches.sqlite"
                />
                {pickerError && <p role="alert" className="text-caption text-red-500 select-text">{pickerError}</p>}
                <div className="flex flex-wrap items-center gap-8">
                  <Button isDisabled={!path.trim()} onClick={() => openManually(path.trim())}>Open local library</Button>
                  <Button onClick={() => {
                    setPickerError('');
                    const requestedAt = choiceGeneration.current;
                    const native = (window as any).__TAURI_INTERNALS__;
                    if (!native?.invoke) { setPickerError('The Tauri host is unavailable.'); return; }
                    void native.invoke('csdm_choose_library').then((selected: string | null) => {
                      if (mounted.current && choiceGeneration.current === requestedAt && selected) {
                        setPath(selected); openManually(selected);
                      }
                    }).catch((error: unknown) => {
                      if (mounted.current && choiceGeneration.current === requestedAt) setPickerError(String(error));
                    });
                  }}>Browse.</Button>
                  <button
                    type="button"
                    onClick={() => void navigate('/demos')}
                    className="ds-btn-ghost ml-auto"
                  >
                    Browse demo folders →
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
