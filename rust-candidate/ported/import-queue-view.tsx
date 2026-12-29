// Real DemoStrike Import Queue view (replaces upstream CSDM's permanently empty Analyses route).
import React, { useCallback, useEffect, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { DemoImport, cancelImport } from './demo-import';
import type { ImportJob } from './demo-import';
import { describe, invoke, libraryPathKey, matchRouteKey } from './match-data';
import { manualLibraryChangeKey } from './matches-table';
import { IconArrowRight, IconRefresh } from './ds-icons';

function stateBadgeClass(state: ImportJob['state']): string {
  switch (state) {
    case 'completed':
      return 'ds-pill ds-pill-ok';
    case 'running':
    case 'queued':
      return 'ds-pill ds-pill-accent';
    case 'failed':
      return 'ds-pill ds-pill-err';
    default:
      return 'ds-pill';
  }
}

function stateLabel(state: ImportJob['state']): string {
  switch (state) {
    case 'running':
      return 'Analyzing';
    case 'completed':
      return 'Imported';
    case 'failed':
      return 'Failed';
    case 'cancelled':
      return 'Cancelled';
    default:
      return 'Queued';
  }
}

export function Analyses() {
  const navigate = useNavigate();
  const [jobs, setJobs] = useState<ImportJob[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [cancellingId, setCancellingId] = useState<number | null>(null);

  const loadJobs = useCallback(async () => {
    try {
      const next = await invoke<ImportJob[]>('csdm_list_import_jobs');
      setJobs(Array.isArray(next) ? next : []);
      setError('');
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadJobs();
  }, [loadJobs]);

  const hasActiveJobs = jobs.some((job) => job.state === 'queued' || job.state === 'running');

  useEffect(() => {
    if (!hasActiveJobs) return;
    const timer = window.setInterval(() => void loadJobs(), 1200);
    return () => window.clearInterval(timer);
  }, [hasActiveJobs, loadJobs]);

  const openImportedMatch = (job: ImportJob) => {
    if (!job.receipt) return;
    localStorage.removeItem(manualLibraryChangeKey);
    localStorage.setItem(libraryPathKey, job.receipt.path);
    void navigate(`/matches/${matchRouteKey(job.receipt.matchId)}`);
  };

  return (
    <Content>
      <div className="ds-surface mb-16 flex flex-wrap items-start justify-between gap-12 p-16">
        <div>
          <h1 className="text-title text-gray-900">Demo import queue</h1>
          <p className="mt-4 max-w-[700px] text-gray-700">
            Queue local Counter-Strike 2 .dem files for native parsing into your SQLite library and track active or completed jobs.
          </p>
        </div>
        <div className="flex items-center gap-8">
          <Link
            to="/matches"
            onClick={() => {
              localStorage.removeItem(manualLibraryChangeKey);
              const latestReceiptPath = jobs.find((job) => job.state === 'completed' && job.receipt?.path)?.receipt?.path;
              if (latestReceiptPath && !localStorage.getItem(libraryPathKey)) {
                localStorage.setItem(libraryPathKey, latestReceiptPath);
              }
            }}
            className="ds-btn-secondary no-underline"
          >
            <span>Open Matches</span>
            <IconArrowRight size={14} />
          </Link>
          <button type="button" onClick={() => void loadJobs()} className="ds-btn-secondary">
            <IconRefresh size={14} />
            <span>Refresh</span>
          </button>
        </div>
      </div>

      <div className="mb-16">
        <DemoImport
          onQueued={(job) => {
            localStorage.removeItem(manualLibraryChangeKey);
            if (job.receipt?.path) {
              localStorage.setItem(libraryPathKey, job.receipt.path);
            }
            setJobs((current) => [job, ...current.filter((item) => item.id !== job.id)]);
          }}
        />
      </div>

      {error && (
        <p role="alert" className="ds-banner-err mb-12 p-12 text-body">
          Import queue error: {error}
        </p>
      )}

      <section aria-label="Recent import jobs">
        <div className="mb-8 flex items-center justify-between">
          <h2 className="text-subtitle text-gray-900">Import history</h2>
          <span className="ds-mono text-caption text-gray-700">
            {jobs.length} {jobs.length === 1 ? 'job' : 'jobs'}
            {hasActiveJobs ? ' · updating live' : ''}
          </span>
        </div>

        {loading ? (
          <p role="status" className="text-gray-700">Loading import queue...</p>
        ) : jobs.length === 0 ? (
          <div className="ds-surface p-24 text-gray-700" role="status">
            <p className="text-body-strong text-gray-900">No demo imports yet</p>
            <p className="mt-4">
              Choose a .dem file or demo folder above to parse rounds, combat stats, and utility trajectories locally.
            </p>
          </div>
        ) : (
          <div className="overflow-auto rounded-8 border border-gray-300 bg-gray-100">
            <table className="w-full text-left">
              <thead>
                <tr>
                  <th className="p-10">Job</th>
                  <th className="p-10">Status</th>
                  <th className="p-10">Demo file</th>
                  <th className="p-10">Summary</th>
                  <th className="p-10 text-right">Action</th>
                </tr>
              </thead>
              <tbody>
                {jobs.map((job) => (
                  <tr key={job.id} className="border-t border-gray-300">
                    <td className="ds-mono p-10 text-gray-900">#{job.id}</td>
                    <td className="p-10">
                      <span className={stateBadgeClass(job.state)}>{stateLabel(job.state)}</span>
                    </td>
                    <td className="ds-mono break-all p-10 text-caption text-gray-800">{job.demoPath}</td>
                    <td className="p-10 text-caption text-gray-700">
                      {job.receipt
                        ? `${job.receipt.mapName} · ${job.receipt.roundCount} rounds · ${job.receipt.playerCount} players`
                        : job.error
                          ? <span className="text-red-500">{job.error}</span>
                          : job.recovered
                            ? 'Resumed after restart'
                            : 'Waiting in queue'}
                    </td>
                    <td className="p-10 text-right">
                      {(job.state === 'queued' || job.state === 'running') && (
                        <button
                          type="button"
                          disabled={cancellingId === job.id}
                          onClick={() => {
                            setCancellingId(job.id);
                            void cancelImport(job.id)
                              .then((updated) => {
                                setJobs((current) => current.map((item) => (item.id === updated.id ? updated : item)));
                              })
                              .catch((failure) => setError(describe(failure)))
                              .finally(() => setCancellingId(null));
                          }}
                          className="ds-btn-danger text-caption"
                        >
                          Cancel
                        </button>
                      )}
                      {job.state === 'completed' && job.receipt && (
                        <button
                          type="button"
                          onClick={() => openImportedMatch(job)}
                          className="ds-btn-secondary text-caption"
                        >
                          <span>Open match</span>
                          <IconArrowRight size={13} />
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </Content>
  );
}
