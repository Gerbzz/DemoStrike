import React, { useCallback, useEffect, useState } from 'react';
import { Link } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { Button } from 'csdm/ui/components/buttons/button';
import { describe, invoke, libraryPathKey } from './match-data';
import type { RenderJobRecord } from './csdm-types';
import {
  assembleAndOpenFilmStrike,
  describeWindowsServiceState,
  hasTauriHost,
  openInFilmStrike,
  PreflightStatusPill,
  useCapturePreflight,
} from './dcn-studio';
import type {
  AssembleAndOpenResult,
  BatchCaptureJobRecord,
  BatchRecoveryReport,
  OpenFilmStrikeResult,
} from './dcn-studio';

function statusPillClass(status: string): string {
  switch (status.toLowerCase()) {
    case 'completed':
    case 'qc_passed':
      return 'ds-pill ds-pill-ok';
    case 'running':
    case 'in_progress':
    case 'queued':
      return 'ds-pill ds-pill-accent';
    case 'paused':
    case 'partially_completed':
      return 'ds-pill ds-pill-warn';
    case 'failed':
    case 'canceled':
    case 'cancelled':
      return 'ds-pill ds-pill-err';
    default:
      return 'ds-pill';
  }
}

export function Videos() {
  const [stagedJobs, setStagedJobs] = useState<RenderJobRecord[]>([]);
  const [batchJobs, setBatchJobs] = useState<BatchCaptureJobRecord[]>([]);
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<string>('');
  const [actionBusyId, setActionBusyId] = useState<number | 'recover' | null>(null);
  const [recoveryReports, setRecoveryReports] = useState<BatchRecoveryReport[] | null>(null);
  const [projectPathInput, setProjectPathInput] = useState('');
  const [filmStrikeBusy, setFilmStrikeBusy] = useState(false);
  const [filmStrikeError, setFilmStrikeError] = useState('');
  const [filmStrikeResult, setFilmStrikeResult] = useState<OpenFilmStrikeResult | null>(null);
  const [assembledResult, setAssembledResult] = useState<AssembleAndOpenResult | null>(null);

  const libraryPath = localStorage.getItem(libraryPathKey) || null;
  const { preflight, refreshPreflight } = useCapturePreflight(libraryPath ?? '');

  const loadJobs = useCallback(async () => {
    setLoading(true);
    setError('');
    if (!hasTauriHost()) {
      setStagedJobs([]);
      setBatchJobs([]);
      setLoading(false);
      return;
    }
    try {
      const [staged, batch] = await Promise.all([
        invoke<RenderJobRecord[]>('csdm_list_utility_capture_jobs', { libraryPath }).catch(() => []),
        invoke<BatchCaptureJobRecord[]>('csdm_list_capture_jobs').catch(() => []),
      ]);
      setStagedJobs(Array.isArray(staged) ? staged : []);
      setBatchJobs(Array.isArray(batch) ? batch : []);
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setLoading(false);
    }
  }, [libraryPath]);

  useEffect(() => {
    void loadJobs();
  }, [loadJobs]);

  const runBatchAction = async (jobId: number, command: 'csdm_pause_capture_job' | 'csdm_resume_capture_job' | 'csdm_cancel_capture_job') => {
    setActionBusyId(jobId);
    setError('');
    try {
      await invoke(command, { jobId });
      await loadJobs();
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setActionBusyId(null);
    }
  };

  const recoverQueue = async () => {
    setActionBusyId('recover');
    setError('');
    setRecoveryReports(null);
    try {
      const reports = await invoke<BatchRecoveryReport[]>('csdm_recover_capture_queue');
      setRecoveryReports(Array.isArray(reports) ? reports : []);
      await loadJobs();
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setActionBusyId(null);
    }
  };

  const handleOpenFilmStrike = async () => {
    const trimmed = projectPathInput.trim();
    if (!trimmed || filmStrikeBusy) return;
    setFilmStrikeBusy(true);
    setFilmStrikeError('');
    setFilmStrikeResult(null);
    try {
      const launched = await openInFilmStrike(trimmed);
      setFilmStrikeResult(launched);
    } catch (failure) {
      setFilmStrikeError(describe(failure));
    } finally {
      setFilmStrikeBusy(false);
    }
  };

  const handleAssembleBatchJob = async (jobId: number) => {
    if (actionBusyId !== null) return;
    setActionBusyId(jobId);
    setFilmStrikeError('');
    setAssembledResult(null);
    try {
      const assembled = await assembleAndOpenFilmStrike(jobId, 1200, true);
      setAssembledResult(assembled);
      setProjectPathInput(assembled.projectPath);
    } catch (failure) {
      setFilmStrikeError(describe(failure));
    } finally {
      setActionBusyId(null);
    }
  };

  return (
    <Content>
      <div className="ds-surface mb-16 flex flex-wrap items-start justify-between gap-12 p-16">
        <div>
          <div className="flex flex-wrap items-center gap-8">
            <h1 className="text-title text-gray-900">Capture queue</h1>
            <PreflightStatusPill preflight={preflight} onRefresh={() => void refreshPreflight()} />
          </div>
          <p className="mt-4 max-w-[760px] text-gray-700">
            CsThrowBack 3-take HLAE capture queue (`player_pov`, `third_person_reference`, `projectile`), live Windows CFA preflight diagnostics, and direct FilmStrike handoff.
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-8">
          <button
            type="button"
            disabled={actionBusyId !== null || !hasTauriHost()}
            onClick={() => void recoverQueue()}
            className="ds-btn-secondary"
            title="Reconcile interrupted capture takes from disk and resume pending items"
          >
            {actionBusyId === 'recover' ? 'Recovering...' : 'Recover queue'}
          </button>
          <Button onClick={() => { void loadJobs(); void refreshPreflight(); }}>Refresh queue</Button>
        </div>
      </div>

      {/* Live Preflight & Fallback Capability Panel */}
      <section aria-label="Capture preflight status" className="ds-panel mb-16 p-16">
        <div className="flex flex-wrap items-center justify-between gap-8">
          <h2 className="text-subtitle text-gray-900">HLAE &amp; Windows Preflight</h2>
          {preflight.fallback && (
            <span className="ds-mono text-caption text-gray-700">
              Fallback: {preflight.fallback.providerName} ({preflight.fallback.singlePovOnly ? 'single player_pov only' : 'multi-cam'})
            </span>
          )}
        </div>
        {preflight.capture && (
          <div className="mt-8 flex flex-wrap gap-8 text-caption">
            <span className="ds-pill ds-mono">
              HLAE: {preflight.capture.hlaeVersion ?? 'not detected'} (target {preflight.capture.targetHlaeVersion})
            </span>
            <span className="ds-pill ds-mono">
              CS2: {preflight.capture.cs2PatchVersion ?? 'not detected'}
            </span>
            <span className="ds-pill ds-mono">
              FFmpeg: {preflight.capture.ffmpegVersion ?? 'not detected'}
            </span>
            <span className="ds-pill ds-mono">
              FACEIT Driver: {describeWindowsServiceState(preflight.capture.faceitStatus.driverState)}
            </span>
          </div>
        )}
        <p className="mt-6 text-gray-700">
          {preflight.cfa?.summary ?? (preflight.error || 'Probing read-only HLAE, FACEIT, and Windows Controlled Folder Access preflight...')}
        </p>
        {preflight.capture && preflight.capture.issues.length > 0 && (
          <ul role="alert" className="mt-8 list-disc space-y-4 rounded-4 border border-red-500/40 bg-red-500/10 p-10 pl-24 text-caption text-red-400">
            {preflight.capture.issues.map((issue, idx) => (
              <li key={idx}>{issue}</li>
            ))}
          </ul>
        )}
        {preflight.capture && preflight.capture.warnings.length > 0 && (
          <ul className="mt-8 list-disc space-y-4 rounded-4 border border-orange-500/30 bg-orange-500/10 p-10 pl-24 text-caption text-orange-300">
            {preflight.capture.warnings.map((warning, idx) => (
              <li key={idx}>{warning}</li>
            ))}
          </ul>
        )}
        {preflight.cfa && preflight.cfa.remediationSteps.length > 0 && (
          <details className="mt-8 rounded-4 border border-orange-500/30 bg-orange-500/10 p-10">
            <summary className="cursor-pointer font-medium text-orange-400">
              Show Controlled Folder Access remediation steps ({preflight.cfa.remediationSteps.length})
            </summary>
            <ul className="mt-8 list-disc space-y-4 pl-20 text-caption text-gray-800">
              {preflight.cfa.remediationSteps.map((step, idx) => (
                <li key={idx}>{step}</li>
              ))}
            </ul>
          </details>
        )}
      </section>

      {error && <p role="alert" className="mb-12 rounded-8 border border-red-500/40 bg-red-500/10 p-10 text-red-400">{error}</p>}
      {recoveryReports !== null && (
        <div role="status" className="mb-12 rounded-8 border border-green-500/40 bg-green-500/10 p-10 text-gray-900">
          <strong>Queue recovery complete:</strong>{' '}
          {recoveryReports.length === 0
            ? 'No interrupted capture jobs needed reconciliation.'
            : `${recoveryReports.length} job(s) reconciled.`}
        </div>
      )}

      {/* Wave 5A Resumable Batch Capture Queue */}
      {batchJobs.length > 0 && (
        <section aria-label="Resumable batch capture jobs" className="mb-20">
          <div className="mb-8 flex items-center justify-between">
            <h2 className="text-subtitle text-gray-900">HLAE 3-Take Batch Jobs</h2>
            <span className="ds-mono text-caption text-gray-700">{batchJobs.length} job(s)</span>
          </div>
          <div className="overflow-auto rounded-8 border border-gray-300 bg-gray-100">
            <table className="w-full text-left">
              <thead>
                <tr>
                  <th className="p-8">Job</th>
                  <th className="p-8">Thrower</th>
                  <th className="p-8">Tier</th>
                  <th className="p-8">Status</th>
                  <th className="p-8">Progress</th>
                  <th className="p-8">Job root</th>
                  <th className="p-8 text-right">Controls</th>
                </tr>
              </thead>
              <tbody>
                {batchJobs.map((job) => {
                  const pct = job.totalItems > 0 ? Math.round((job.finishedItems / job.totalItems) * 100) : 0;
                  const busy = actionBusyId === job.id;
                  const handleAssembleBatchJob = async (jobId: number) => {
    if (actionBusyId !== null) return;
    setActionBusyId(jobId);
    setFilmStrikeError('');
    setAssembledResult(null);
    try {
      const assembled = await assembleAndOpenFilmStrike(jobId, 1200, true);
      setAssembledResult(assembled);
      setProjectPathInput(assembled.projectPath);
    } catch (failure) {
      setFilmStrikeError(describe(failure));
    } finally {
      setActionBusyId(null);
    }
  };

  return (
                    <tr key={job.id} className="border-t border-gray-300">
                      <td className="p-8 font-medium tabular-nums text-gray-900">#{job.id}</td>
                      <td className="p-8 text-gray-900">{job.throwerName}</td>
                      <td className="p-8">
                        <span className="ds-pill ds-mono">{job.runtimeTier}</span>
                      </td>
                      <td className="p-8">
                        <span className={statusPillClass(job.status)}>{job.status}</span>
                      </td>
                      <td className="p-8">
                        <div className="flex min-w-[120px] items-center gap-8">
                          <div className="h-[6px] flex-1 overflow-hidden rounded-full bg-gray-300">
                            <div className="h-full bg-orange-500" style={{ width: `${pct}%` }} />
                          </div>
                          <span className="ds-mono text-caption text-gray-800">{job.finishedItems}/{job.totalItems}</span>
                        </div>
                      </td>
                      <td className="ds-mono p-8 break-all text-caption text-gray-700 select-text">{job.jobRoot}</td>
                      <td className="p-8 text-right">
                        <div className="flex justify-end gap-6">
                          {(job.status === 'queued' || job.status === 'running') && (
                            <button type="button" disabled={busy} onClick={() => void runBatchAction(job.id, 'csdm_pause_capture_job')} className="ds-btn-secondary py-2 text-caption">
                              Pause
                            </button>
                          )}
                          {(job.status === 'paused' || job.status === 'partially_completed' || job.status === 'failed') && (
                            <button type="button" disabled={busy} onClick={() => void runBatchAction(job.id, 'csdm_resume_capture_job')} className="ds-btn-strike py-2 text-caption">
                              Resume
                            </button>
                          )}
                          {job.status === 'completed' && (
                            <button
                              type="button"
                              disabled={busy}
                              onClick={() => void handleAssembleBatchJob(job.id)}
                              className="ds-btn-strike py-2 text-caption"
                            >
                              {busy ? 'Assembling...' : 'Assemble in FilmStrike'}
                            </button>
                          )}
                          {job.status !== 'completed' && job.status !== 'canceled' && (
                            <button type="button" disabled={busy} onClick={() => void runBatchAction(job.id, 'csdm_cancel_capture_job')} className="ds-btn-ghost py-2 text-caption text-red-400">
                              Cancel
                            </button>
                          )}
                        </div>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        </section>
      )}

      {/* Staged Utility Render Jobs */}
      <section aria-label="Staged utility capture jobs" className="mb-20">
        <div className="mb-8 flex items-center justify-between">
          <h2 className="text-subtitle text-gray-900">Staged Utility Capture Jobs</h2>
          <span className="ds-mono text-caption text-gray-700">{stagedJobs.length} staged</span>
        </div>

        {loading ? (
          <p role="status" className="text-gray-700">Loading queued capture jobs...</p>
        ) : stagedJobs.length === 0 ? (
          <div role="status" className="ds-surface p-24">
            <h3 className="text-subtitle text-gray-900">No utility capture jobs queued</h3>
            <p className="mt-8 max-w-[640px] text-gray-700">
              Open any match in your DemoStrike managed library, navigate to <strong>Utility</strong> or <strong>Grenade finder</strong>, and click <strong>Queue for Capture</strong> to stage 3-take utility recordings.
            </p>
            <div className="mt-12 flex flex-wrap gap-8">
              <Link to="/matches" className="ds-btn-strike no-underline">Go to Matches</Link>
              <Link to="/demos" className="ds-btn-secondary no-underline">Browse Local Demos</Link>
            </div>
          </div>
        ) : (
          <div className="overflow-auto rounded-8 border border-gray-300 bg-gray-100">
            <table className="w-full text-left">
              <thead>
                <tr>
                  <th className="p-8">Job</th>
                  <th className="p-8">Status</th>
                  <th className="p-8 text-right">Throws</th>
                  <th className="p-8">Event IDs</th>
                  <th className="p-8">Output directory</th>
                  <th className="p-8">Created</th>
                </tr>
              </thead>
              <tbody>
                {stagedJobs.map((job) => (
                  <tr key={job.id} className="border-t border-gray-300">
                    <td className="p-8 font-medium tabular-nums text-gray-900">#{job.id}</td>
                    <td className="p-8">
                      <span className={statusPillClass(job.status)}>{job.status}</span>
                    </td>
                    <td className="p-8 text-right tabular-nums text-gray-900">{job.eventIds.length}</td>
                    <td className="ds-mono p-8 text-caption text-gray-700">
                      {job.eventIds.slice(0, 5).join(', ')}{job.eventIds.length > 5 ? '…' : ''}
                    </td>
                    <td className="ds-mono p-8 break-all text-caption text-gray-700 select-text">{job.outputDir}</td>
                    <td className="ds-mono p-8 text-caption text-gray-700">{job.createdAt}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>

      {/* Direct FilmStrike Project Handoff */}
      <section aria-label="Open project in FilmStrike" className="ds-panel p-16">
        <div className="flex flex-wrap items-center justify-between gap-8">
          <div>
            <h2 className="text-subtitle text-gray-900">FilmStrike Editorial Handoff</h2>
            <p className="mt-4 text-caption text-gray-700">
              Open any exported `.fcproj` or `.cstrike` timeline directly in FilmStrike with SHA-256 binary verification.
            </p>
          </div>
          <span className="ds-pill ds-pill-accent">FilmStrike IPC</span>
        </div>
        <div className="mt-12 flex flex-wrap items-center gap-8">
          <input
            aria-label="FilmStrike project path"
            value={projectPathInput}
            onChange={(e) => setProjectPathInput(e.target.value)}
            placeholder="C:\path\to\offline-edit.fcproj"
            className="ds-mono min-w-[280px] flex-1 rounded-4 border border-gray-400 bg-gray-75 px-10 py-8 select-text"
          />
          <button
            type="button"
            disabled={!projectPathInput.trim() || filmStrikeBusy || !hasTauriHost()}
            onClick={() => void handleOpenFilmStrike()}
            className="ds-btn-strike"
          >
            {filmStrikeBusy ? 'Launching...' : 'Open in FilmStrike'}
          </button>
        </div>
        {filmStrikeError && <p role="alert" className="mt-8 text-caption text-red-400">{filmStrikeError}</p>}
        {filmStrikeResult && (
          <p role="status" className="mt-8 text-caption text-green-400">
            Launched FilmStrike (PID {filmStrikeResult.launchedPid}) with {filmStrikeResult.projectPath}.
          </p>
        )}
        {assembledResult && (
          <p role="status" className="mt-8 text-caption text-green-400">
            Assembled FilmStrike project at {assembledResult.projectPath} (guide: {assembledResult.guideOutputPath}).
          </p>
        )}
      </section>
    </Content>
  );
}
