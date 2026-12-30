import React, { useCallback, useEffect, useState } from 'react';
import { describe, invoke } from './match-data';
import type { FinderThrow, MatchDetail, MatchSummary } from './match-data';
import type { CsThrowBackUtilityDetail, UtilityEventSummaryRecord } from './csdm-types';
import { IconRefresh } from './ds-icons';

export type ControlledFolderAccessMode = 'disabled' | 'enabled' | 'audit_mode' | 'unknown';
export type CfaRiskLevel = 'clear' | 'advisory' | 'likely_blocked';

export type CfaPathCheck = {
  path: string;
  inProtectedFolder: boolean;
  matchedProtectedFolder?: string | null;
  riskLevel: CfaRiskLevel;
};

export type CfaDiagnosticReport = {
  readOnlyCheck: boolean;
  mode: ControlledFolderAccessMode;
  rawModeValue?: string | null;
  protectedFolders: string[];
  allowedApplications?: string[] | null;
  accessDeniedReadingExclusions: boolean;
  targetChecks: CfaPathCheck[];
  suspectedCfaInterference: boolean;
  summary: string;
  remediationSteps: string[];
};

export type FallbackProviderCapabilities = {
  providerName: string;
  usesHlaeInjection: boolean;
  singlePovOnly: boolean;
  playerPov: boolean;
  thirdPersonCamera: boolean;
  projectileCamera: boolean;
};

export type BatchCaptureJobRecord = {
  id: number;
  matchId: number;
  demoPath: string;
  demoSha256: string;
  throwerSteamid64: string;
  throwerName: string;
  observerSlotCandidate: number;
  runtimeTier: string;
  cs2PatchTarget: string | null;
  hlaeVersionTarget: string | null;
  crosshairMode: string;
  thirdPersonPreset: string;
  jobRoot: string;
  status: 'queued' | 'running' | 'paused' | 'partially_completed' | 'completed' | 'failed' | 'canceled';
  launchCount: number;
  attemptCount: number;
  keepRawOnCrash: boolean;
  timeoutSeconds: number;
  consoleLogLimitBytes: number;
  lastError: string | null;
  createdAt: string;
  updatedAt: string;
  totalItems: number;
  finishedItems: number;
};

export type BatchCaptureQueueItem = {
  id: number;
  jobId: number;
  eventId: number;
  cameraRole: string;
  status: string;
  rawVideoPath: string;
  rawWavPath: string;
  observedStartTick?: number | null;
  lastError?: string | null;
};

export type BatchCaptureRadarTask = {
  jobId: number;
  eventId: number;
  status: string;
  lineupHoldMs: number;
  holdTick?: number | null;
  error?: string | null;
};

export type BatchCaptureJobDetail = {
  job: BatchCaptureJobRecord;
  items: BatchCaptureQueueItem[];
  radar: BatchCaptureRadarTask[];
};

export type BatchRecoveryReport = {
  jobId: number;
  status: string;
  recoveredItems: number;
  preservedPartialItems: number;
  remainingPendingItems: number;
};

export type OpenFilmStrikeResult = {
  projectPath: string;
  editorPath: string;
  editorSha256: string;
  launchedPid: number;
};

export type SavedEditHandoff = {
  eventId: number;
  directory: string;
  planPath: string;
  projectPath: string;
  requestPath: string;
  filmcraftProjectPath: string | null;
  throwTimelineMs: number;
  lineupHoldMs: number;
};

export type WindowsServiceState =
  | 'not_installed'
  | 'stopped'
  | 'running'
  | { other_active: number }
  | { unknown: string };

export type FaceitPreflightStatus = {
  serviceState: WindowsServiceState;
  driverState: WindowsServiceState;
};

export type CaptureTools = {
  cs2Exe: string;
  hlaeExe: string;
  ffmpegExe: string;
  ffprobeExe: string;
};

export type CapturePreflightStatus = {
  state: 'ready' | 'advisory' | 'blocked';
  tools: CaptureTools;
  targetCs2Patch: string;
  targetHlaeVersion: string;
  cs2PatchVersion: string | null;
  hlaeVersion: string | null;
  ffmpegVersion: string | null;
  toolPathsPresent: boolean;
  noConflictingGameOrHlaeProcess: boolean;
  faceitStatus: FaceitPreflightStatus;
  warnings: string[];
  issues: string[];
};

export type VerifiedBinary = {
  path: string;
  sha256: string;
  manifestPath: string;
  manifestCommit?: string;
};

export type LocatedFilmStrike = {
  editor: VerifiedBinary;
  cli: VerifiedBinary;
};

// Matches Rust AssembleAndOpenRequest & AssembleAndOpenResult in edit_handoff.rs
export type AssembleAndOpenRequestPayload = {
  databasePath?: string | null;
  captureJobId?: number | null;
  matchId: number;
  eventId: number;
  lineupHoldMs: number;
  openEditor?: boolean;
  buildShort?: boolean;
  runExport?: boolean;
};

export type AssembledProject = {
  assemblyDir: string;
  projectPath: string;
  auditScripts: string[];
  throwSequenceName: string;
  throwSequenceItemId: number;
  shortSequenceName?: string;
  guideMp4?: string;
  shortMp4?: string;
};

export type AssembleAndOpenResult = {
  assembled: AssembledProject;
  editorPath: string;
  editorSha256: string;
  cliPath: string;
  cliSha256: string;
  launchedPid: number | null;
};

export type DcnHandoffReceipt = {
  schema: string;
  version: number;
  snapshotDbPath: string;
  publishingCatalogPath: string;
  publicCatalogPath: string;
  appendedMatches: number;
  appendedEvents: number;
  appendedVideos: number;
};

export type SavedDcnCatalogFile = {
  path: string;
  directory: string;
  filename: string;
  bytesWritten: number;
};

export type PreflightSnapshot = {
  state: 'checking' | 'ready' | 'advisory' | 'blocked' | 'offline';
  capture: CapturePreflightStatus | null;
  cfa: CfaDiagnosticReport | null;
  fallback: FallbackProviderCapabilities | null;
  error: string;
};

export function hasTauriHost(): boolean {
  return Boolean((window as any).__TAURI_INTERNALS__?.invoke);
}

export function describeWindowsServiceState(state: WindowsServiceState): string {
  if (typeof state === 'string') return state.replace(/_/g, ' ');
  if ('other_active' in state) return `active (${state.other_active})`;
  return state.unknown || 'unknown';
}

export async function runCapturePreflight(protectedPaths: string[] = []): Promise<PreflightSnapshot> {
  if (!hasTauriHost()) {
    return {
      state: 'offline',
      capture: null,
      cfa: null,
      fallback: null,
      error: 'Desktop Tauri host unavailable.',
    };
  }
  try {
    const [capture, cfa, fallback] = await Promise.all([
      invoke<CapturePreflightStatus>('csdm_capture_preflight', { payload: {} }).catch(() => null),
      invoke<CfaDiagnosticReport>('csdm_diagnose_controlled_folder_access', {
        protectedPaths,
        toolPaths: [],
        recentErrorText: null,
      }).catch(() => null),
      invoke<FallbackProviderCapabilities>('csdm_fallback_capability_notice').catch(() => null),
    ]);
    if (!capture && !cfa) {
      return {
        state: 'offline',
        capture: null,
        cfa: null,
        fallback,
        error: 'Capture preflight commands did not return a report.',
      };
    }
    const cfaBlocked = Boolean(cfa?.suspectedCfaInterference);
    const cfaAdvisory = Boolean(
      cfa && (cfa.mode === 'enabled' || cfa.mode === 'audit_mode' || cfa.mode === 'unknown'),
    );
    const state =
      capture?.state === 'blocked' || cfaBlocked
        ? 'blocked'
        : capture?.state === 'advisory' || cfaAdvisory
          ? 'advisory'
          : 'ready';
    return { state, capture, cfa, fallback, error: '' };
  } catch (failure) {
    return {
      state: 'offline',
      capture: null,
      cfa: null,
      fallback: null,
      error: describe(failure),
    };
  }
}

export function useCapturePreflight(protectedPathsKey = '') {
  const [snapshot, setSnapshot] = useState<PreflightSnapshot>({
    state: 'checking',
    capture: null,
    cfa: null,
    fallback: null,
    error: '',
  });

  const refresh = useCallback(async () => {
    setSnapshot((current) => ({ ...current, state: 'checking', error: '' }));
    const paths = protectedPathsKey ? protectedPathsKey.split('|').filter(Boolean) : [];
    const next = await runCapturePreflight(paths);
    setSnapshot(next);
  }, [protectedPathsKey]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return { preflight: snapshot, refreshPreflight: refresh };
}

export function PreflightStatusPill({
  preflight,
  onRefresh,
  compact = false,
}: {
  preflight: PreflightSnapshot;
  onRefresh?: () => void;
  compact?: boolean;
}) {
  const pillClass =
    preflight.state === 'ready'
      ? 'ds-pill ds-pill-ok'
      : preflight.state === 'advisory'
        ? 'ds-pill ds-pill-warn'
        : preflight.state === 'blocked'
          ? 'ds-pill ds-pill-err'
          : 'ds-pill';

  const dotColor =
    preflight.state === 'ready'
      ? '#10b981'
      : preflight.state === 'advisory'
        ? '#f59e0b'
        : preflight.state === 'blocked'
          ? '#ef4444'
          : '#727272';

  const hlaeTag = preflight.capture?.hlaeVersion ? `HLAE ${preflight.capture.hlaeVersion}` : 'HLAE Preflight';
  const label =
    preflight.state === 'checking'
      ? 'Preflight: Checking...'
      : preflight.state === 'ready'
        ? compact ? `${hlaeTag} Ready` : `${hlaeTag}: Ready`
        : preflight.state === 'advisory'
          ? compact
            ? 'Preflight: Advisory'
            : `${hlaeTag}: Advisory (${preflight.capture?.warnings.length || 1})`
          : preflight.state === 'blocked'
            ? compact
              ? 'Preflight: Blocked'
              : `${hlaeTag}: Blocked (${preflight.capture?.issues.length || 1})`
            : 'Preflight: Offline';

  const summaryParts = [
    ...(preflight.capture?.issues ?? []),
    ...(preflight.capture?.warnings ?? []),
    preflight.cfa?.summary ?? '',
    preflight.error,
  ].filter(Boolean);
  const title = summaryParts.join(' · ') || 'Checking capture environment preflight';

  return (
    <span className={pillClass} title={title} data-preflight-state={preflight.state}>
      <span
        aria-hidden="true"
        style={{ width: 7, height: 7, borderRadius: '9999px', backgroundColor: dotColor, display: 'inline-block' }}
      />
      <span>{label}</span>
      {onRefresh && (
        <button
          type="button"
          onClick={onRefresh}
          aria-label="Refresh capture preflight"
          className="ml-2 inline-flex cursor-pointer items-center border-0 bg-transparent p-0 text-current opacity-80 hover:opacity-100"
          title="Re-run read-only capture preflight check"
        >
          <IconRefresh size={12} />
        </button>
      )}
    </span>
  );
}

export function openInFilmStrike(projectPath: string): Promise<OpenFilmStrikeResult> {
  return invoke<OpenFilmStrikeResult>('open_in_filmstrike', { projectPath });
}

export function locateFilmStrike(): Promise<LocatedFilmStrike> {
  return invoke<LocatedFilmStrike>('csdm_locate_filmstrike', { locator: null });
}

export function assembleAndOpenFilmStrike(
  payload: AssembleAndOpenRequestPayload,
): Promise<AssembleAndOpenResult> {
  return invoke<AssembleAndOpenResult>('assemble_and_open_filmstrike', {
    request: {
      databasePath: payload.databasePath ?? null,
      captureJobId: payload.captureJobId ?? null,
      matchId: payload.matchId,
      eventId: payload.eventId,
      lineupHoldMs: payload.lineupHoldMs,
      openEditor: payload.openEditor ?? true,
      buildShort: payload.buildShort ?? true,
      runExport: payload.runExport ?? false,
    },
  });
}

export function exportValidatedDcnHandoff(request: Record<string, unknown>): Promise<DcnHandoffReceipt> {
  return invoke<DcnHandoffReceipt>('csdm_export_dcn_handoff', { request });
}

export function shortMapSlug(mapName: string): string {
  return mapName
    .trim()
    .toLowerCase()
    .replace(/^(de_|cs_|ar_)/, '')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '') || 'unknown';
}

async function persistCatalogJson(filename: string, payload: unknown, outputDir?: string | null): Promise<SavedDcnCatalogFile> {
  const contents = `${JSON.stringify(payload, null, 2)}\n`;
  if (hasTauriHost()) {
    return invoke<SavedDcnCatalogFile>('csdm_export_dcn_catalog_json', {
      filename,
      contents,
      outputDir: outputDir ?? null,
    });
  }
  const blob = new Blob([contents], { type: 'application/json;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
  return {
    path: filename,
    directory: '',
    filename,
    bytesWritten: contents.length,
  };
}

export type DcnCatalogExportReceipt = {
  filename: string;
  savedPath: string;
  directory: string;
  entryCount: number;
  mapCount: number;
};

export async function exportMatchDcnCatalog({
  summary,
  libraryPath,
  matchId,
  eventIds,
  throws,
  eventMeta,
  activeDetail,
  outputDir,
}: {
  summary: MatchSummary;
  libraryPath: string | null;
  matchId: number;
  eventIds?: number[];
  throws?: FinderThrow[];
  eventMeta?: Record<number, UtilityEventSummaryRecord>;
  activeDetail?: CsThrowBackUtilityDetail | null;
  outputDir?: string | null;
}): Promise<DcnCatalogExportReceipt> {
  let finderThrows = throws ?? [];
  if (finderThrows.length === 0 && libraryPath) {
    finderThrows = await invoke<FinderThrow[]>('get_utility_finder', { path: libraryPath, matchId }).catch(() => []);
  }
  let metaMap = eventMeta ?? {};
  if (Object.keys(metaMap).length === 0) {
    const events = await invoke<UtilityEventSummaryRecord[]>('csdm_list_match_utility_events', {
      matchId,
      libraryPath,
    }).catch(() => []);
    metaMap = Object.fromEntries(events.map((ev) => [ev.id, ev]));
  }

  const allowedIds = eventIds && eventIds.length > 0 ? new Set(eventIds) : null;
  const filteredThrows = allowedIds
    ? finderThrows.filter((ev) => allowedIds.has(ev.id))
    : finderThrows;

  const entries = filteredThrows.map((ev) => {
    const meta = metaMap[ev.id];
    const detail = activeDetail && activeDetail.id === ev.id ? activeDetail : null;
    return {
      eventId: ev.id,
      matchId,
      map: summary.mapName,
      mapSlug: shortMapSlug(summary.mapName),
      round: ev.roundNumber,
      utilityType: ev.utilityType,
      side: ev.throwerSide || meta?.throwerTeam || null,
      thrower: {
        name: ev.throwerName,
        steamid: ev.throwerSteamid,
      },
      throwTick: ev.throwTick,
      detonateTick: ev.detonateTick,
      throwPosition: ev.throwPosition,
      detonatePosition: ev.detonatePosition,
      trajectoryPoints: ev.trajectory.length,
      favorite: meta?.favorite ?? detail?.favorite ?? false,
      tags: meta?.tags ?? detail?.tags ?? [],
      callouts: detail
        ? {
            throw: detail.throwCalloutName,
            landing: detail.landingCalloutName,
          }
        : undefined,
      attribution: meta
        ? {
            status: meta.effectAttributionStatus,
            blindEnemyDuration: meta.blindEnemyDuration,
            damageEnemy: meta.damageEnemy,
            kills: meta.kills,
          }
        : undefined,
    };
  });

  const slug = shortMapSlug(summary.mapName);
  const filename = `dcn-catalog-${slug}-m${matchId}-${entries.length}throws.json`;
  const catalog = {
    schema: 'pwds.dcn.catalog.v1',
    exportedAt: new Date().toISOString(),
    generator: 'DemoStrike 0.3.0',
    source: {
      matchId,
      fileName: summary.fileName,
      mapName: summary.mapName,
      mapSlug: slug,
      sourceSha256: summary.sourceSha256,
      tickRate: summary.tickRate,
      scoreCt: summary.scoreCt,
      scoreT: summary.scoreT,
    },
    count: entries.length,
    entries,
  };
  const saved = await persistCatalogJson(filename, catalog, outputDir);
  return {
    filename: saved.filename,
    savedPath: saved.path,
    directory: saved.directory,
    entryCount: entries.length,
    mapCount: 1,
  };
}

export async function exportLibraryDcnCatalog(
  libraryPath: string,
  matches: MatchSummary[],
  outputDir?: string | null,
): Promise<DcnCatalogExportReceipt> {
  const maps = new Set<string>();
  const exportedMatches: unknown[] = [];
  let totalEntries = 0;

  for (const match of matches) {
    maps.add(match.mapName);
    const [detail, throws] = await Promise.all([
      invoke<MatchDetail>('get_match_detail', { path: libraryPath, matchId: match.id }).catch(() => null),
      invoke<FinderThrow[]>('get_utility_finder', { path: libraryPath, matchId: match.id }).catch(() => []),
    ]);
    const entries = throws.map((ev) => ({
      eventId: ev.id,
      round: ev.roundNumber,
      utilityType: ev.utilityType,
      side: ev.throwerSide || null,
      throwerName: ev.throwerName,
      throwerSteamid: ev.throwerSteamid,
      throwTick: ev.throwTick,
      detonateTick: ev.detonateTick,
      throwPosition: ev.throwPosition,
      detonatePosition: ev.detonatePosition,
      trajectoryPoints: ev.trajectory.length,
    }));
    totalEntries += entries.length;
    exportedMatches.push({
      matchId: match.id,
      fileName: match.fileName,
      mapName: match.mapName,
      mapSlug: shortMapSlug(match.mapName),
      sourceSha256: match.sourceSha256,
      tickRate: match.tickRate,
      scoreCt: match.scoreCt,
      scoreT: match.scoreT,
      players: detail?.players.map((p) => ({ steamid: p.steamid, name: p.name })) ?? [],
      utilityCount: entries.length,
      entries,
    });
  }

  const stamp = new Date().toISOString().slice(0, 10);
  const filename = `dcn-catalog-library-${stamp}-${totalEntries}throws.json`;
  const saved = await persistCatalogJson(
    filename,
    {
      schema: 'pwds.dcn.catalog.v1',
      exportedAt: new Date().toISOString(),
      generator: 'DemoStrike 0.3.0',
      libraryPath,
      matchCount: exportedMatches.length,
      totalUtilityEntries: totalEntries,
      matches: exportedMatches,
    },
    outputDir,
  );
  return {
    filename: saved.filename,
    savedPath: saved.path,
    directory: saved.directory,
    entryCount: totalEntries,
    mapCount: maps.size,
  };
}
