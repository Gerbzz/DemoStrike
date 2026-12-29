import React, { useCallback, useEffect, useState } from 'react';
import { Link } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { describe, invoke, libraryPathKey } from './match-data';
import type { RenderJobRecord, UtilityEventSummaryRecord } from './csdm-types';
import {
  assembleAndOpenFilmStrike,
  describeWindowsServiceState,
  hasTauriHost,
  locateFilmStrike,
  openInFilmStrike,
  PreflightStatusPill,
  useCapturePreflight,
} from './dcn-studio';
import type {
  AssembleAndOpenResult,
  BatchCaptureJobDetail,
  BatchCaptureJobRecord,
  BatchRecoveryReport,
  LocatedFilmStrike,
  OpenFilmStrikeResult,
} from './dcn-studio';
import { IconExternal, IconFilm, IconFolder, IconRadar, IconRefresh } from './ds-icons';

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

const UTILITY_SHORT: Record<string, string> = {
  smoke: 'Smoke',
  flash: 'Flash',
  he: 'HE',
  molotov: 'Molotov',
  incendiary: 'Incendiary',
  decoy: 'Decoy',
};

function formatRuntimeTier(tier: string): string {
  switch (tier.toLowerCase()) {
    case 'current_live':
      return 'Live CS2';
    case 'legacy_upgrade':
      return 'Legacy Upgrade';
    case 'depot_archive':
      return 'Archived Depot';
    default:
      return tier.replace(/_/g, ' ').replace(/\b\w/g, (ch) => ch.toUpperCase());
  }
}

function formatFallbackProvider(providerName: string): string {
  switch (providerName.toLowerCase()) {
    case 'cs2_gdigrab_fallback':
      return 'Single-POV GDI Capture';
    default:
      return providerName.replace(/_/g, ' ').replace(/\b\w/g, (ch) => ch.toUpperCase());
  }
}

export function Videos() {
  const [stagedJobs, setStagedJobs] = useState<RenderJobRecord[]>([]);
  const [batchJobs, setBatchJobs] = useState<BatchCaptureJobRecord[]>([]);
  const [eventSummaryById, setEventSummaryById] = useState<Record<number, UtilityEventSummaryRecord>>({});
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<string>('');
  const [actionBusyId, setActionBusyId] = useState<number | 'recover' | null>(null);
  const [radarBusyId, setRadarBusyId] = useState<number | null>(null);
  const [radarNotice, setRadarNotice] = useState('');
  const [recoveryReports, setRecoveryReports] = useState<BatchRecoveryReport[] | null>(null);
  const [projectPathInput, setProjectPathInput] = useState('');
  const [filmStrikeBusy, setFilmStrikeBusy] = useState(false);
  const [filmStrikeError, setFilmStrikeError] = useState('');
  const [filmStrikeResult, setFilmStrikeResult] = useState<OpenFilmStrikeResult | null>(null);
  const [filmStrikeInfo, setFilmStrikeInfo] = useState<LocatedFilmStrike | null>(null);
  const [assembledResult, setAssembledResult] = useState<AssembleAndOpenResult | null>(null);

  const libraryPath = localStorage.getItem(libraryPathKey) || null;
  const { preflight, refreshPreflight } = useCapturePreflight(libraryPath ?? '');

  const loadJobs = useCallback(async () => {
    setError('');
    if (!hasTauriHost()) {
      setStagedJobs([]);
      setBatchJobs([]);
      setLoading(false);
      return;
    }
    try {
      const [staged, batch, events] = await Promise.all([
        invoke<RenderJobRecord[]>('csdm_list_utility_capture_jobs', { libraryPath }).catch(() => []),
        invoke<BatchCaptureJobRecord[]>('csdm_list_capture_jobs').catch(() => []),
        invoke<UtilityEventSummaryRecord[]>('csdm_list_utility_events', { filter: null, libraryPath }).catch(() => []),
      ]);
      setStagedJobs(Array.isArray(staged) ? staged : []);
      setBatchJobs(Array.isArray(batch) ? batch : []);
      if (Array.isArray(events)) {
        const mapped: Record<number, UtilityEventSummaryRecord> = {};
        for (const ev of events) mapped[ev.id] = ev;
        setEventSummaryById(mapped);
      }
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setLoading(false);
    }
  }, [libraryPath]);

  useEffect(() => {
    void loadJobs();
    if (hasTauriHost()) {
      void locateFilmStrike().then(setFilmStrikeInfo).catch(() => setFilmStrikeInfo(null));
    }
  }, [loadJobs]);

  // Live polling only while a batch or staged job is actively queued or running (zero idle churn).
  const hasActiveJobs =
    batchJobs.some((j) => j.status === 'queued' || j.status === 'running')
    || stagedJobs.some((j) => j.status === 'queued' || j.status === 'running');

  useEffect(() => {
    if (!hasActiveJobs) return;
    const timer = window.setInterval(() => void loadJobs(), 2500);
    return () => window.clearInterval(timer);
  }, [hasActiveJobs, loadJobs]);

  const runBatchAction = async (
    jobId: number,
    command: 'csdm_pause_capture_job' | 'csdm_resume_capture_job' | 'csdm_cancel_capture_job',
  ) => {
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

  const handleBrowseProject = async () => {
    setFilmStrikeError('');
    try {
      const picked = await invoke<string | null>('csdm_choose_file', {
        title: 'Choose FilmStrike project',
        filterName: 'FilmStrike or ClipStrike project',
        extensions: ['fcproj', 'cstrike'],
      });
      if (picked) setProjectPathInput(picked);
    } catch (failure) {
      setFilmStrikeError(describe(failure));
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

  const handleAssembleBatchJob = async (job: BatchCaptureJobRecord) => {
    if (actionBusyId !== null) return;
    setActionBusyId(job.id);
    setFilmStrikeError('');
    setAssembledResult(null);
    try {
      const detail = await invoke<BatchCaptureJobDetail>('csdm_get_capture_job', { jobId: job.id });
      const firstEventId = detail.items[0]?.eventId ?? detail.radar[0]?.eventId;
      if (typeof firstEventId !== 'number') {
        throw new Error(`Capture job #${job.id} has no recorded utility event IDs to assemble.`);
      }
      const result = await assembleAndOpenFilmStrike({
        databasePath: libraryPath,
        captureJobId: job.id,
        matchId: job.matchId,
        eventId: firstEventId,
        lineupHoldMs: 1200,
        openEditor: true,
      });
      setAssembledResult(result);
      setProjectPathInput(result.assembled.projectPath);
    } catch (failure) {
      setFilmStrikeError(describe(failure));
    } finally {
      setActionBusyId(null);
    }
  };

  const handleRenderRadarPip = async (job: BatchCaptureJobRecord) => {
    if (radarBusyId !== null) return;
    setRadarBusyId(job.id);
    setError('');
    setRadarNotice('');
    try {
      const detail = await invoke<BatchCaptureJobDetail>('csdm_get_capture_job', { jobId: job.id });
      const firstEventId = detail.radar[0]?.eventId ?? detail.items[0]?.eventId;
      if (typeof firstEventId !== 'number') {
        throw new Error(`Capture job #${job.id} has no event queued for radar PiP rendering.`);
      }
      await invoke('csdm_render_radar_pip', {
        payload: {
          jobId: job.id,
          eventId: firstEventId,
          lineupHoldMs: 1200,
        },
      });
      setRadarNotice(`Rendered radar PiP overlay for job #${job.id} (event #${firstEventId}).`);
      await loadJobs();
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setRadarBusyId(null);
    }
  };

  const revealOutputDir = async (dir: string) => {
    setError('');
    try {
      await invoke<boolean>('csdm_reveal_path', { path: dir });
    } catch (failure) {
      setError(describe(failure));
    }
  };

  const formatThrowSummary = (eventIds: number[]): string => {
    if (eventIds.length === 0) return '—';
    const labels = eventIds.slice(0, 3).map((id) => {
      const meta = eventSummaryById[id];
      if (!meta) return `Throw #${id}`;
      const kind = UTILITY_SHORT[meta.utilityType] ?? meta.utilityType;
      return `${meta.mapName} · R${meta.roundNumber} ${kind} (${meta.throwerName})`;
    });
    return eventIds.length > 3 ? `${labels.join('; ')} +${eventIds.length - 3} more` : labels.join('; ');
  };

  return (
    <Content>
      <div className="ds-surface mb-16 flex flex-wrap items-start justify-between gap-12 p-16">
        <div>
          <div className="flex flex-wrap items-center gap-8">
            <h1 className="text-title text-gray-900">Capture queue</h1>
            <PreflightStatusPill preflight={preflight} onRefresh={() => void refreshPreflight()} />
          </div>
          <p className="mt-4 max-w-[740px] text-gray-700">
            Supervised 3-take HLAE recording queue (player POV, third-person reference, and projectile camera), live Windows Controlled Folder Access diagnostics, and direct FilmStrike handoff.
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
          <button
            type="button"
            onClick={() => {
              void loadJobs();
              void refreshPreflight();
            }}
            className="ds-btn-secondary"
          >
            <IconRefresh size={14} />
            <span>Refresh</span>
          </button>
        </div>
      </div>

      {/* Live Preflight & Fallback Capability Panel */}
      <section aria-label="Capture preflight status" className="ds-panel mb-16 p-16">
        <div className="flex flex-wrap items-center justify-between gap-8">
          <h2 className="text-subtitle text-gray-900">Environment preflight</h2>
          {preflight.fallback && (
            <span className="text-caption text-gray-700">
              Fallback: <strong className="font-medium text-gray-900">{formatFallbackProvider(preflight.fallback.providerName)}</strong>{' '}
              ({preflight.fallback.singlePovOnly ? 'single player POV only' : 'multi-cam'})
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
        <p className="mt-8 text-gray-700">
          {preflight.cfa?.summary ?? (preflight.error || 'Checking HLAE, FACEIT, and Windows Controlled Folder Access...')}
        </p>
        {preflight.capture && preflight.capture.issues.length > 0 && (
          <ul role="alert" className="ds-banner-err mt-8 list-disc space-y-4 p-10 pl-24 text-caption">
            {preflight.capture.issues.map((issue, idx) => (
              <li key={idx}>{issue}</li>
            ))}
          </ul>
        )}
        {preflight.capture && preflight.capture.warnings.length > 0 && (
          <ul className="ds-banner-warn mt-8 list-disc space-y-4 p-10 pl-24 text-caption">
            {preflight.capture.warnings.map((warning, idx) => (
              <li key={idx}>{warning}</li>
            ))}
          </ul>
        )}
        {preflight.cfa && preflight.cfa.remediationSteps.length > 0 && (
          <details className="ds-banner-warn mt-8 p-10">
            <summary className="cursor-pointer font-medium">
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

      {error && <p role="alert" className="ds-banner-err mb-12 p-12 text-body">{error}</p>}
      {radarNotice && <p role="status" className="ds-banner-ok mb-12 p-12 text-body">{radarNotice}</p>}
      {recoveryReports !== null && (
        <div role="status" className="ds-banner-ok mb-12 p-12 text-body">
          <strong>Queue recovery complete:</strong>{' '}
          {recoveryReports.length === 0
            ? 'No interrupted capture jobs needed reconciliation.'
            : `${recoveryReports.length} job(s) reconciled.`}
        </div>
      )}

      {/* Unified Capture Jobs Table (merges HLAE 3-take batch jobs with staged throw metadata by job.id) */}
      <section aria-label="Capture jobs" className="mb-20">
        {(() => {
          const stagedById = new Map(stagedJobs.map((s) => [s.id, s]));
          const batchIdSet = new Set(batchJobs.map((b) => b.id));
          const legacyOnlyStaged = stagedJobs.filter((s) => !batchIdSet.has(s.id));
          const totalJobs = batchJobs.length + legacyOnlyStaged.length;

          return (
            <>
              <div className="mb-8 flex items-center justify-between">
                <h2 className="text-subtitle text-gray-900">Capture jobs</h2>
                <span className="ds-mono text-caption text-gray-700">
                  {totalJobs} {totalJobs === 1 ? 'job' : 'jobs'}
                  {hasActiveJobs ? ' · updating live' : ''}
                </span>
              </div>

              {loading ? (
                <p role="status" className="text-gray-700">Loading queued capture jobs...</p>
              ) : totalJobs === 0 ? (
                <div role="status" className="ds-surface p-24">
                  <h3 className="text-subtitle text-gray-900">No utility capture jobs queued</h3>
                  <p className="mt-8 max-w-[640px] text-gray-700">
                    Open any match in your DemoStrike managed library, open <strong>Utility</strong> or <strong>Grenade finder</strong>, and click <strong>Queue for Capture</strong> to stage 3-take utility recordings.
                  </p>
                  <div className="mt-12 flex flex-wrap gap-8">
                    <Link to="/matches" className="ds-btn-strike no-underline">Go to Matches</Link>
                    <Link to="/demos" className="ds-btn-secondary no-underline">Browse Demo Folders</Link>
                  </div>
                </div>
              ) : (
                <div className="overflow-auto rounded-8 border border-gray-300 bg-gray-100">
                  <table className="w-full text-left">
                    <thead>
                      <tr>
                        <th className="p-8">Job</th>
                        <th className="p-8">Queued throws</th>
                        <th className="p-8">Runtime</th>
                        <th className="p-8">Status</th>
                        <th className="p-8">Progress</th>
                        <th className="p-8">Output folder</th>
                        <th className="p-8 text-right">Controls</th>
                      </tr>
                    </thead>
                    <tbody>
                      {batchJobs.map((job) => {
                        const staged = stagedById.get(job.id);
                        const pct = job.totalItems > 0 ? Math.round((job.finishedItems / job.totalItems) * 100) : 0;
                        const busy = actionBusyId === job.id;
                        const radarBusy = radarBusyId === job.id;
                        const throwSummary = staged && staged.eventIds.length > 0
                          ? formatThrowSummary(staged.eventIds)
                          : `${job.throwerName} (${job.totalItems} ${job.totalItems === 1 ? 'take' : 'takes'})`;
                        return (
                          <tr key={job.id} className="border-t border-gray-300">
                            <td className="ds-mono p-8 font-medium text-gray-900">#{job.id}</td>
                            <td className="p-8 text-caption font-medium text-gray-900">{throwSummary}</td>
                            <td className="p-8">
                              <span className="ds-pill">{formatRuntimeTier(job.runtimeTier)}</span>
                            </td>
                            <td className="p-8">
                              <span className={statusPillClass(job.status)}>{job.status}</span>
                            </td>
                            <td className="p-8">
                              <div className="flex min-w-[110px] items-center gap-8">
                                <div className="h-[6px] flex-1 overflow-hidden rounded-full bg-gray-300">
                                  <div className="h-full bg-orange-500" style={{ width: `${pct}%` }} />
                                </div>
                                <span className="ds-mono text-caption text-gray-800">
                                  {job.finishedItems}/{job.totalItems}
                                </span>
                              </div>
                            </td>
                            <td className="ds-mono max-w-[260px] truncate p-8 text-caption text-gray-700" title={job.jobRoot}>
                              {job.jobRoot}
                            </td>
                            <td className="p-8 text-right">
                              <div className="flex flex-nowrap items-center justify-end gap-6 whitespace-nowrap">
                                <button
                                  type="button"
                                  onClick={() => void revealOutputDir(job.jobRoot)}
                                  className="ds-btn-ghost py-4 text-caption"
                                  title="Reveal output folder in Explorer"
                                >
                                  <IconExternal size={13} />
                                  <span>Folder</span>
                                </button>
                                {(job.status === 'queued' || job.status === 'running') && (
                                  <button
                                    type="button"
                                    disabled={busy}
                                    onClick={() => void runBatchAction(job.id, 'csdm_pause_capture_job')}
                                    className="ds-btn-secondary py-4 text-caption"
                                  >
                                    Pause
                                  </button>
                                )}
                                {(job.status === 'paused' || job.status === 'partially_completed' || job.status === 'failed') && (
                                  <button
                                    type="button"
                                    disabled={busy}
                                    onClick={() => void runBatchAction(job.id, 'csdm_resume_capture_job')}
                                    className="ds-btn-strike py-4 text-caption"
                                  >
                                    Resume
                                  </button>
                                )}
                                {job.status !== 'canceled' && (
                                  <button
                                    type="button"
                                    disabled={radarBusy}
                                    onClick={() => void handleRenderRadarPip(job)}
                                    title="Render or retry the 2D radar picture-in-picture clip"
                                    className="ds-btn-secondary py-4 text-caption"
                                  >
                                    <IconRadar size={13} />
                                    <span>{radarBusy ? 'Rendering...' : 'Radar PiP'}</span>
                                  </button>
                                )}
                                {job.status === 'completed' && (
                                  <button
                                    type="button"
                                    disabled={busy}
                                    onClick={() => void handleAssembleBatchJob(job)}
                                    className="ds-btn-strike py-4 text-caption"
                                  >
                                    <IconFilm size={13} />
                                    <span>{busy ? 'Assembling...' : 'Assemble in FilmStrike'}</span>
                                  </button>
                                )}
                                {job.status !== 'completed' && job.status !== 'canceled' && (
                                  <button
                                    type="button"
                                    disabled={busy}
                                    onClick={() => void runBatchAction(job.id, 'csdm_cancel_capture_job')}
                                    className="ds-btn-danger py-4 text-caption"
                                  >
                                    Cancel
                                  </button>
                                )}
                              </div>
                            </td>
                          </tr>
                        );
                      })}
                      {legacyOnlyStaged.map((job) => (
                        <tr key={job.id} className="border-t border-gray-300">
                          <td className="ds-mono p-8 font-medium text-gray-900">#{Math.abs(job.id)}</td>
                          <td className="p-8 text-caption font-medium text-gray-900">{formatThrowSummary(job.eventIds)}</td>
                          <td className="p-8">
                            <span className="ds-pill">Staged</span>
                          </td>
                          <td className="p-8">
                            <span className={statusPillClass(job.status)}>{job.status}</span>
                          </td>
                          <td className="p-8 text-caption tabular-nums text-gray-700">
                            {job.eventIds.length} {job.eventIds.length === 1 ? 'throw' : 'throws'}
                          </td>
                          <td className="ds-mono max-w-[260px] truncate p-8 text-caption text-gray-700" title={job.outputDir}>
                            {job.outputDir}
                          </td>
                          <td className="p-8 text-right">
                            <div className="flex flex-nowrap items-center justify-end gap-6 whitespace-nowrap">
                              <button
                                type="button"
                                onClick={() => void revealOutputDir(job.outputDir)}
                                className="ds-btn-ghost py-4 text-caption"
                                title="Reveal output folder in Explorer"
                              >
                                <IconExternal size={13} />
                                <span>Folder</span>
                              </button>
                            </div>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </>
          );
        })()}
      </section>

      {/* Direct FilmStrike Project Handoff */}
      <section aria-label="Open project in FilmStrike" className="ds-panel p-16">
        <div className="flex flex-wrap items-center justify-between gap-8">
          <div>
            <h2 className="text-subtitle text-gray-900">FilmStrike editorial handoff</h2>
            <p className="mt-4 text-caption text-gray-700">
              Open any exported <code>.fcproj</code> or <code>.cstrike</code> timeline directly in FilmStrike with SHA-256 binary verification.
            </p>
          </div>
          {filmStrikeInfo && (
            <span className="ds-pill ds-pill-ok" title={filmStrikeInfo.editor.path}>
              FilmStrike Verified
            </span>
          )}
        </div>
        <div className="mt-12 flex flex-wrap items-center gap-8">
          <input
            aria-label="FilmStrike project path"
            value={projectPathInput}
            onChange={(e) => setProjectPathInput(e.target.value)}
            placeholder="C:\path\to\offline-edit.fcproj"
            className="ds-mono min-w-[260px] flex-1 rounded-4 border border-gray-400 bg-gray-75 px-10 py-8"
          />
          <button
            type="button"
            disabled={!hasTauriHost()}
            onClick={() => void handleBrowseProject()}
            className={projectPathInput.trim() ? 'ds-btn-secondary' : 'ds-btn-strike'}
          >
            <IconFolder size={14} />
            <span>Browse project</span>
          </button>
          <button
            type="button"
            disabled={!projectPathInput.trim() || filmStrikeBusy || !hasTauriHost()}
            onClick={() => void handleOpenFilmStrike()}
            className={projectPathInput.trim() ? 'ds-btn-strike' : 'ds-btn-secondary'}
          >
            <IconFilm size={14} />
            <span>{filmStrikeBusy ? 'Launching...' : 'Open in FilmStrike'}</span>
          </button>
        </div>
        {filmStrikeError && <p role="alert" className="ds-banner-err mt-8 p-10 text-caption">{filmStrikeError}</p>}
        {filmStrikeResult && (
          <p role="status" className="ds-banner-ok mt-8 p-10 text-caption">
            Launched FilmStrike (PID <span className="ds-mono">{filmStrikeResult.launchedPid}</span>) with{' '}
            <span className="ds-mono break-all">{filmStrikeResult.projectPath}</span>.
          </p>
        )}
        {assembledResult && (
          <p role="status" className="ds-banner-ok mt-8 p-10 text-caption">
            Assembled FilmStrike project at{' '}
            <span className="ds-mono break-all">{assembledResult.assembled.projectPath}</span>
            {assembledResult.assembled.guideMp4 ? (
              <> · Guide MP4: <span className="ds-mono break-all">{assembledResult.assembled.guideMp4}</span></>
            ) : null}
          </p>
        )}
      </section>
    </Content>
  );
}
