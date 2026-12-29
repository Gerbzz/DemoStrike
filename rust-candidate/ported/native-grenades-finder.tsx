import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { Link, useParams } from 'react-router';
import { Game } from 'csdm/common/types/counter-strike';
import type { Map as CsdmMap } from 'csdm/common/types/map';
import { getScaledCoordinateX } from 'csdm/ui/maps/get-scaled-coordinate-x';
import { getScaledCoordinateY } from 'csdm/ui/maps/get-scaled-coordinate-y';
import { Content } from 'csdm/ui/components/content';
import { describe, invoke, libraryPathKey, matchIdFromRoute } from './match-data';
import type { FinderThrow } from './match-data';
import { useOptionalResolvedMatch, useSourceMatch } from './match-loader';
import { rememberSelectedRadar, selectedRadarFile } from './native-selected-radar';
import { CALIBRATED_CS2_MAPS } from './native-radar-src';
import type {
  CsThrowBackUtilityDetail,
  QueuedCaptureJobReceipt,
  UtilityCollectionRecord,
  UtilityEventSummaryRecord,
  UtilityTagRecord,
} from './csdm-types';
import {
  exportMatchDcnCatalog,
  openInFilmStrike,
  PreflightStatusPill,
  useCapturePreflight,
} from './dcn-studio';
import type { DcnCatalogExportReceipt, OpenFilmStrikeResult, SavedEditHandoff } from './dcn-studio';
import {
  IconArrowRight,
  IconCheck,
  IconClose,
  IconDownload,
  IconExternal,
  IconFilm,
  IconMinus,
  IconPlus,
  IconSliders,
  IconStar,
} from './ds-icons';

const labels: Record<string, string> = {
  smoke: 'Smoke',
  flash: 'Flashbang',
  he: 'HE grenade',
  molotov: 'Molotov',
  incendiary: 'Incendiary',
  decoy: 'Decoy',
};

const colors: Record<string, string> = {
  smoke: '#cbd5e1',
  flash: '#fde047',
  he: '#fb923c',
  molotov: '#f97316',
  incendiary: '#f59e0b',
  decoy: '#60a5fa',
};

const pathFor = (event: FinderThrow) =>
  event.trajectory.length >= 2 ? event.trajectory.filter((point) => point.every(Number.isFinite)) : [];

export function GrenadesFinderLoader() {
  const detail = useSourceMatch();
  const resolved = useOptionalResolvedMatch();
  const { checksum } = useParams();
  const matchId = resolved?.matchId ?? matchIdFromRoute(checksum) ?? detail.summary.id;
  const libraryPath = resolved?.libraryPath || localStorage.getItem(libraryPathKey);
  const writable = resolved?.writable ?? false;

  const [throws, setThrows] = useState<FinderThrow[]>([]);
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading');
  const [error, setError] = useState('');
  const [search, setSearch] = useState('');
  const [type, setType] = useState('all');
  const [round, setRound] = useState('all');
  const [side, setSide] = useState('all');
  const [playerFilter, setPlayerFilter] = useState('all');
  const [favoritesOnly, setFavoritesOnly] = useState(false);
  const [tagFilter, setTagFilter] = useState('all');
  const [collectionFilter, setCollectionFilter] = useState('all');
  const [showMoreFilters, setShowMoreFilters] = useState(false);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [manualZoom, setManualZoom] = useState<number | null>(null);
  const [radarUrl, setRadarUrl] = useState<string | null>(() => {
    const file = selectedRadarFile(detail.summary.mapName);
    return file ? URL.createObjectURL(file) : null;
  });
  const [radarError, setRadarError] = useState('');

  // Offline FilmStrike / ClipStrike edit handoff state
  const [handoffBusy, setHandoffBusy] = useState(false);
  const [lineupHoldMs, setLineupHoldMs] = useState(1200);
  const [handoffError, setHandoffError] = useState('');
  const [handoff, setHandoff] = useState<SavedEditHandoff | null>(null);
  const [filmStrikeBusy, setFilmStrikeBusy] = useState(false);
  const [filmStrikeError, setFilmStrikeError] = useState('');
  const [filmStrikeLaunch, setFilmStrikeLaunch] = useState<OpenFilmStrikeResult | null>(null);

  // DCN catalog export state
  const [exportingDcn, setExportingDcn] = useState(false);
  const [dcnReceipt, setDcnReceipt] = useState<DcnCatalogExportReceipt | null>(null);
  const [dcnError, setDcnError] = useState('');

  // CsThrowBack metadata, tags, collections & Queue for Capture state
  const [eventMeta, setEventMeta] = useState<Record<number, UtilityEventSummaryRecord>>({});
  const [allTags, setAllTags] = useState<UtilityTagRecord[]>([]);
  const [collections, setCollections] = useState<UtilityCollectionRecord[]>([]);
  const [collectionEventIds, setCollectionEventIds] = useState<Set<number> | null>(null);
  const [throwDetail, setThrowDetail] = useState<CsThrowBackUtilityDetail | null>(null);
  const [newTagInput, setNewTagInput] = useState('');
  const [newCollectionInput, setNewCollectionInput] = useState('');
  const [curationError, setCurationError] = useState('');
  const [groupUtilitySets, setGroupUtilitySets] = useState(true);
  const [captureBusy, setCaptureBusy] = useState(false);
  const [captureError, setCaptureError] = useState('');
  const [captureReceipt, setCaptureReceipt] = useState<QueuedCaptureJobReceipt | null>(null);

  const { preflight, refreshPreflight } = useCapturePreflight(libraryPath ?? '');
  const mapInfo = CALIBRATED_CS2_MAPS[detail.summary.mapName];

  const reloadMetadata = useCallback(async () => {
    if (matchId === null) return;
    try {
      const [events, tags, cols] = await Promise.all([
        invoke<UtilityEventSummaryRecord[]>('csdm_list_match_utility_events', { matchId, libraryPath }).catch(() => []),
        invoke<UtilityTagRecord[]>('csdm_list_utility_tags', { libraryPath }).catch(() => []),
        invoke<UtilityCollectionRecord[]>('csdm_list_utility_collections', { libraryPath }).catch(() => []),
      ]);
      const byId: Record<number, UtilityEventSummaryRecord> = {};
      for (const item of events) byId[item.id] = item;
      setEventMeta(byId);
      setAllTags(tags);
      setCollections(cols);
    } catch {
      // Optional metadata tables may be absent in minimal v6 test fixtures.
    }
  }, [matchId, libraryPath]);

  useEffect(() => {
    if (matchId === null || !libraryPath) {
      setStatus('error');
      setError('Choose a recorded match and library first.');
      return;
    }
    let active = true;
    setStatus('loading');
    setError('');
    setThrows([]);
    void invoke<FinderThrow[]>('get_utility_finder', { path: libraryPath, matchId })
      .then((result) => {
        if (!active) return;
        setThrows(result);
        setStatus('ready');
        void reloadMetadata();
      })
      .catch((failure) => {
        if (active) {
          setError(describe(failure));
          setStatus('error');
        }
      });
    return () => { active = false; };
  }, [matchId, libraryPath, reloadMetadata]);

  useEffect(() => {
    if (collectionFilter === 'all' || matchId === null) {
      setCollectionEventIds(null);
      return;
    }
    let active = true;
    void invoke<UtilityEventSummaryRecord[]>('csdm_list_match_utility_events', {
      matchId,
      collectionId: Number(collectionFilter),
      libraryPath,
    }).then((items) => {
      if (active) setCollectionEventIds(new Set(items.map((e) => e.id)));
    }).catch(() => {
      if (active) setCollectionEventIds(new Set());
    });
    return () => { active = false; };
  }, [collectionFilter, matchId, libraryPath]);

  useEffect(() => () => { if (radarUrl) URL.revokeObjectURL(radarUrl); }, [radarUrl]);

  const availablePlayers = useMemo(
    () => [...new Set(throws.map((event) => event.throwerName))].sort((a, b) => a.localeCompare(b)),
    [throws],
  );

  const secondaryFilterCount =
    (playerFilter !== 'all' ? 1 : 0)
    + (tagFilter !== 'all' ? 1 : 0)
    + (collectionFilter !== 'all' ? 1 : 0)
    + (favoritesOnly ? 1 : 0);

  const visible = useMemo(() => throws.filter((event) => {
    if (type !== 'all' && event.utilityType !== type) return false;
    if (round !== 'all' && event.roundNumber !== Number(round)) return false;
    if (side !== 'all' && event.throwerSide !== side) return false;
    if (playerFilter !== 'all' && event.throwerName !== playerFilter) return false;
    const meta = eventMeta[event.id];
    if (favoritesOnly && !meta?.favorite) return false;
    if (tagFilter !== 'all' && !(meta?.tags ?? []).includes(tagFilter)) return false;
    if (collectionEventIds !== null && !collectionEventIds.has(event.id)) return false;
    const callouts = throwDetail?.id === event.id
      ? `${throwDetail.throwCalloutName ?? ''} ${throwDetail.landingCalloutName ?? ''}` : '';
    const tagNames = (meta?.tags ?? []).join(' ');
    return `${event.throwerName} ${event.utilityType} ${event.roundNumber} ${tagNames} ${callouts}`
      .toLocaleLowerCase()
      .includes(search.toLocaleLowerCase());
  }), [throws, type, round, side, playerFilter, favoritesOnly, tagFilter, collectionEventIds, eventMeta, throwDetail, search]);

  const selected = visible.find((event) => event.id === selectedId) ?? visible[0] ?? null;

  useEffect(() => {
    if (!selected) {
      setThrowDetail(null);
      return;
    }
    let active = true;
    void invoke<CsThrowBackUtilityDetail>('csdm_get_utility_event_detail', {
      eventId: selected.id,
      libraryPath,
    }).then((result) => {
      if (active) setThrowDetail(result);
    }).catch(() => {
      if (active) setThrowDetail(null);
    });
    return () => { active = false; };
  }, [selected?.id, libraryPath]);

  const selectedPath = selected ? pathFor(selected) : [];
  const selectedRound = detail.rounds.find((item) => item.roundNumber === selected?.roundNumber);
  const canSeek = selected !== null
    && selectedRound?.startTick !== null
    && selectedRound?.endTick !== null
    && typeof selectedRound?.startTick === 'number'
    && typeof selectedRound?.endTick === 'number'
    && selected.throwTick >= selectedRound.startTick
    && selected.throwTick <= selectedRound.endTick;

  const map: CsdmMap | null = mapInfo ? {
    id: detail.summary.mapName,
    name: detail.summary.mapName,
    game: Game.CS2,
    ...mapInfo,
    thresholdZ: Number.NEGATIVE_INFINITY,
    radarFilePath: undefined,
    lowerRadarFilePath: undefined,
    thumbnailFilePath: undefined,
  } : null;

  const x = (world: number) => getScaledCoordinateX(map!, 1024, world);
  const y = (world: number) => getScaledCoordinateY(map!, 1024, world);
  const pathPixels = map ? selectedPath.map((point) => [x(point[1]), y(point[2])]) : [];
  const extent = pathPixels.length >= 2 ? {
    minX: Math.min(...pathPixels.map((point) => point[0])),
    maxX: Math.max(...pathPixels.map((point) => point[0])),
    minY: Math.min(...pathPixels.map((point) => point[1])),
    maxY: Math.max(...pathPixels.map((point) => point[1])),
  } : null;
  const fitZoom = extent
    ? Math.max(1, Math.min(3.5, 640 / Math.max(180, extent.maxX - extent.minX, extent.maxY - extent.minY)))
    : 1;
  const zoom = manualZoom ?? fitZoom;
  const viewSize = 1024 / zoom;
  const centerX = zoom === 1 || !extent ? 512 : (extent.minX + extent.maxX) / 2;
  const centerY = zoom === 1 || !extent ? 512 : (extent.minY + extent.maxY) / 2;
  const viewX = Math.max(0, Math.min(1024 - viewSize, centerX - viewSize / 2));
  const viewY = Math.max(0, Math.min(1024 - viewSize, centerY - viewSize / 2));

  const chooseRadar = (file: File | undefined) => {
    if (!file) return;
    setRadarError('');
    if (file.type !== 'image/png' || file.size > 8 * 1024 * 1024) {
      setRadarError('Choose a PNG radar smaller than 8 MB.');
      return;
    }
    void createImageBitmap(file).then((bitmap) => {
      const valid = bitmap.width === 1024 && bitmap.height === 1024;
      bitmap.close();
      if (!valid) {
        setRadarError('This calibrated view needs a 1024 x 1024 radar PNG.');
        return;
      }
      rememberSelectedRadar(detail.summary.mapName, file);
      setRadarUrl(URL.createObjectURL(file));
    }).catch(() => setRadarError('The selected PNG could not be decoded.'));
  };

  const createHandoff = async (): Promise<SavedEditHandoff | null> => {
    if (!selected || !libraryPath || matchId === null || handoffBusy) return null;
    if (!Number.isInteger(lineupHoldMs) || lineupHoldMs < 250 || lineupHoldMs > 5000) {
      setHandoffError('Choose a lineup pause between 250 and 5000 ms.');
      return null;
    }
    setHandoffBusy(true);
    setHandoff(null);
    setHandoffError('');
    setFilmStrikeLaunch(null);
    setFilmStrikeError('');
    try {
      const saved = await invoke<SavedEditHandoff>('csdm_export_edit_handoff', {
        path: libraryPath,
        matchId,
        eventId: selected.id,
        lineupHoldMs,
      });
      setHandoff(saved);
      return saved;
    } catch (failure) {
      setHandoffError(describe(failure));
      return null;
    } finally {
      setHandoffBusy(false);
    }
  };

  const handleOpenInFilmStrike = async () => {
    if (!selected || filmStrikeBusy) return;
    setFilmStrikeBusy(true);
    setFilmStrikeError('');
    setFilmStrikeLaunch(null);
    try {
      let activeHandoff = handoff && handoff.eventId === selected.id ? handoff : null;
      if (!activeHandoff) {
        activeHandoff = await createHandoff();
      }
      if (!activeHandoff) return;
      const targetProject = activeHandoff.filmcraftProjectPath || activeHandoff.projectPath;
      const launched = await openInFilmStrike(targetProject);
      setFilmStrikeLaunch(launched);
    } catch (failure) {
      setFilmStrikeError(describe(failure));
    } finally {
      setFilmStrikeBusy(false);
    }
  };

  const handleExportDcn = async () => {
    if (exportingDcn || visible.length === 0) return;
    setExportingDcn(true);
    setDcnError('');
    setDcnReceipt(null);
    try {
      const receipt = await exportMatchDcnCatalog({
        summary: detail.summary,
        libraryPath,
        matchId,
        throws: visible,
        eventMeta,
        activeDetail: throwDetail,
      });
      setDcnReceipt(receipt);
    } catch (failure) {
      setDcnError(describe(failure));
    } finally {
      setExportingDcn(false);
    }
  };

  const queueSelectedForCapture = async () => {
    if (!selected || captureBusy) return;
    setCaptureBusy(true);
    setCaptureError('');
    setCaptureReceipt(null);
    try {
      const receipt = await invoke<QueuedCaptureJobReceipt>('csdm_queue_utility_for_capture', {
        eventIds: [selected.id],
        groupUtilitySets,
        utilitySetWindow: 12.0,
        libraryPath,
      });
      setCaptureReceipt(receipt);
    } catch (failure) {
      setCaptureError(describe(failure));
    } finally {
      setCaptureBusy(false);
    }
  };

  const refreshSelectedDetail = async (eventId: number) => {
    await reloadMetadata();
    try {
      const updated = await invoke<CsThrowBackUtilityDetail>('csdm_get_utility_event_detail', {
        eventId,
        libraryPath,
      });
      setThrowDetail(updated);
    } catch {
      // ignore
    }
  };

  const toggleFavorite = async () => {
    if (!selected || !writable) return;
    setCurationError('');
    const current = throwDetail?.favorite ?? eventMeta[selected.id]?.favorite ?? false;
    try {
      await invoke('csdm_set_utility_favorite', {
        eventId: selected.id,
        favorite: !current,
        libraryPath,
      });
      await refreshSelectedDetail(selected.id);
    } catch (failure) {
      setCurationError(describe(failure));
    }
  };

  const addTag = async () => {
    const trimmed = newTagInput.trim();
    if (!selected || !writable || !trimmed) return;
    setCurationError('');
    try {
      await invoke('csdm_tag_utility_event', {
        eventId: selected.id,
        tagName: trimmed,
        libraryPath,
      });
      setNewTagInput('');
      await refreshSelectedDetail(selected.id);
    } catch (failure) {
      setCurationError(describe(failure));
    }
  };

  const removeTagByName = async (tagName: string) => {
    if (!selected || !writable) return;
    const matched = allTags.find((t) => t.name === tagName);
    if (!matched) return;
    setCurationError('');
    try {
      await invoke('csdm_untag_utility_event', {
        eventId: selected.id,
        tagId: matched.id,
        libraryPath,
      });
      await refreshSelectedDetail(selected.id);
    } catch (failure) {
      setCurationError(describe(failure));
    }
  };

  const toggleCollectionMembership = async (collectionId: number, isMember: boolean) => {
    if (!selected || !writable) return;
    setCurationError('');
    try {
      if (isMember) {
        await invoke('csdm_remove_from_utility_collection', {
          collectionId,
          eventId: selected.id,
          libraryPath,
        });
      } else {
        await invoke('csdm_add_to_utility_collection', {
          collectionId,
          eventIds: [selected.id],
          libraryPath,
        });
      }
      await refreshSelectedDetail(selected.id);
    } catch (failure) {
      setCurationError(describe(failure));
    }
  };

  const createCollectionAndAssign = async () => {
    const trimmed = newCollectionInput.trim();
    if (!selected || !writable || !trimmed) return;
    setCurationError('');
    try {
      const created = await invoke<UtilityCollectionRecord>('csdm_create_utility_collection', {
        name: trimmed,
        libraryPath,
      });
      await invoke('csdm_add_to_utility_collection', {
        collectionId: created.id,
        eventIds: [selected.id],
        libraryPath,
      });
      setNewCollectionInput('');
      await refreshSelectedDetail(selected.id);
    } catch (failure) {
      setCurationError(describe(failure));
    }
  };

  if (status === 'loading') return <Content><p role="status">Loading recorded utility paths...</p></Content>;
  if (status === 'error') {
    return (
      <Content>
        <div className="ds-surface p-20" role="alert">
          <h1 className="text-subtitle text-gray-900">Could not open grenade finder</h1>
          <p className="mt-8 text-gray-700">{error}</p>
          <Link to=".." className="ds-link mt-8 inline-block">Back to utility</Link>
        </div>
      </Content>
    );
  }

  const activeDetail = throwDetail && throwDetail.id === selected?.id ? throwDetail : null;
  const isFav = activeDetail?.favorite ?? (selected ? eventMeta[selected.id]?.favorite ?? false : false);
  const selectedTagNames = activeDetail?.tags ?? (selected ? eventMeta[selected.id]?.tags ?? [] : []);
  const selectedBounces = activeDetail?.bounces ?? [];
  const throwSpeed = activeDetail && activeDetail.throwVelX !== null && activeDetail.throwVelY !== null && activeDetail.throwVelZ !== null
    ? Math.hypot(activeDetail.throwVelX, activeDetail.throwVelY, activeDetail.throwVelZ)
    : null;

  return (
    <Content>
      <div className="ds-surface mb-12 flex flex-wrap items-center justify-between gap-12 p-16">
        <div>
          <div className="flex flex-wrap items-center gap-8">
            <h1 className="text-title text-gray-900">Grenade finder</h1>
            <span className="ds-pill ds-mono">{detail.summary.mapName}</span>
            <PreflightStatusPill preflight={preflight} onRefresh={() => void refreshPreflight()} compact />
          </div>
          <p className="mt-4 max-w-[660px] text-gray-700">
            Inspect recorded trajectories, kinematics, and callouts, stage 3-take HLAE captures, or export to FilmStrike and Daily CS Nades.
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-10">
          <button
            type="button"
            disabled={exportingDcn || visible.length === 0}
            onClick={() => void handleExportDcn()}
            className="ds-btn-secondary"
          >
            <IconDownload size={14} />
            <span>{exportingDcn ? 'Exporting...' : `Export DCN (${visible.length})`}</span>
          </button>
          <p className="ds-mono text-caption text-gray-700" data-finder-count={visible.length}>
            {visible.length} of {throws.length} throws
          </p>
        </div>
      </div>

      {dcnError && <p role="alert" className="ds-banner-err mb-12 p-10 text-caption">{dcnError}</p>}
      {dcnReceipt && (
        <div role="status" className="ds-banner-ok mb-12 flex flex-wrap items-center justify-between gap-8 p-10 text-caption">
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
            <button type="button" onClick={() => setDcnReceipt(null)} className="ds-btn-ghost py-2 text-caption">
              Dismiss
            </button>
          </div>
        </div>
      )}

      {throws.length === 0 ? (
        <div className="ds-surface p-24 text-gray-700" role="status">
          No utility throws were recorded in this match. Import a CS2 demo with native utility events to use the finder.
        </div>
      ) : (
        <div className="flex min-h-[520px] flex-col gap-12 lg:flex-row">
          <aside className="ds-surface flex min-h-0 w-full shrink-0 flex-col gap-10 p-12 lg:w-[356px]" aria-label="Throw filters and list">
            <label className="text-caption font-semibold uppercase tracking-wide text-gray-600">
              Search throw
              <input
                aria-label="Search player or grenade"
                placeholder="Player, callout, tag..."
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                className="mt-4 w-full rounded-4 border border-gray-400 bg-gray-75 px-8 py-6 text-body font-normal"
              />
            </label>

            <div className="grid grid-cols-3 gap-6">
              <label className="text-caption text-gray-700">
                Grenade
                <select
                  aria-label="Grenade type"
                  value={type}
                  onChange={(event) => setType(event.target.value)}
                  className="mt-4 w-full rounded-4 border border-gray-400 bg-gray-75 px-6 py-6 text-body"
                >
                  <option value="all">All</option>
                  {[...new Set(throws.map((event) => event.utilityType))].sort().map((item) => (
                    <option key={item} value={item}>{labels[item] ?? item}</option>
                  ))}
                </select>
              </label>
              <label className="text-caption text-gray-700">
                Round
                <select
                  aria-label="Round"
                  value={round}
                  onChange={(event) => setRound(event.target.value)}
                  className="mt-4 w-full rounded-4 border border-gray-400 bg-gray-75 px-6 py-6 text-body"
                >
                  <option value="all">All</option>
                  {[...new Set(throws.map((event) => event.roundNumber))].sort((a, b) => a - b).map((item) => (
                    <option key={item} value={item}>{item}</option>
                  ))}
                </select>
              </label>
              <label className="text-caption text-gray-700">
                Side
                <select
                  aria-label="Side"
                  value={side}
                  onChange={(event) => setSide(event.target.value)}
                  className="mt-4 w-full rounded-4 border border-gray-400 bg-gray-75 px-6 py-6 text-body"
                >
                  <option value="all">All</option>
                  <option value="CT">CT</option>
                  <option value="T">T</option>
                </select>
              </label>
            </div>

            <div className="flex items-center justify-between gap-8">
              <button
                type="button"
                aria-expanded={showMoreFilters}
                onClick={() => setShowMoreFilters((prev) => !prev)}
                className={secondaryFilterCount > 0 ? 'ds-chip ds-chip-active' : 'ds-chip'}
              >
                <IconSliders size={13} />
                <span>More filters{secondaryFilterCount > 0 ? ` (${secondaryFilterCount})` : ''}</span>
              </button>
              <label className="flex cursor-pointer items-center gap-6 text-caption text-gray-700">
                <input type="checkbox" checked={favoritesOnly} onChange={(e) => setFavoritesOnly(e.target.checked)} />
                Favorites only
              </label>
            </div>

            {showMoreFilters && (
              <div className="flex flex-col gap-8 border-t border-gray-300 pt-8">
                <label className="text-caption text-gray-700">
                  Player
                  <select
                    aria-label="Player"
                    value={playerFilter}
                    onChange={(e) => setPlayerFilter(e.target.value)}
                    className="mt-4 w-full rounded-4 border border-gray-400 bg-gray-75 px-6 py-6 text-body"
                  >
                    <option value="all">All players ({availablePlayers.length})</option>
                    {availablePlayers.map((p) => <option key={p} value={p}>{p}</option>)}
                  </select>
                </label>
                <div className="grid grid-cols-2 gap-6">
                  <label className="text-caption text-gray-700">
                    Tag
                    <select
                      aria-label="Tag filter"
                      value={tagFilter}
                      onChange={(e) => setTagFilter(e.target.value)}
                      className="mt-4 w-full rounded-4 border border-gray-400 bg-gray-75 px-6 py-6 text-body"
                    >
                      <option value="all">All tags</option>
                      {allTags.map((tag) => <option key={tag.id} value={tag.name}>{tag.name}</option>)}
                    </select>
                  </label>
                  <label className="text-caption text-gray-700">
                    Collection
                    <select
                      aria-label="Collection filter"
                      value={collectionFilter}
                      onChange={(e) => setCollectionFilter(e.target.value)}
                      className="mt-4 w-full rounded-4 border border-gray-400 bg-gray-75 px-6 py-6 text-body"
                    >
                      <option value="all">All collections</option>
                      {collections.map((col) => (
                        <option key={col.id} value={String(col.id)}>{col.name} ({col.eventCount})</option>
                      ))}
                    </select>
                  </label>
                </div>
              </div>
            )}

            <div className="min-h-[300px] flex-1 overflow-auto border-t border-gray-300 pt-6" role="listbox" aria-label="Recorded grenade throws">
              {visible.length === 0 ? (
                <p className="p-16 text-gray-700">No throws match these filters. Clear a filter or try another player.</p>
              ) : (
                <div className="flex flex-col gap-2">
                  {visible.map((event) => {
                    const meta = eventMeta[event.id];
                    const isSel = selected?.id === event.id;
                    return (
                      <button
                        key={event.id}
                        type="button"
                        role="option"
                        aria-selected={isSel}
                        onClick={() => {
                          setSelectedId(event.id);
                          setManualZoom(null);
                          setHandoff(null);
                          setHandoffError('');
                          setCaptureReceipt(null);
                          setCaptureError('');
                          setFilmStrikeLaunch(null);
                          setFilmStrikeError('');
                        }}
                        data-throw-id={event.id}
                        className={`flex w-full cursor-pointer items-center gap-8 rounded-6 px-8 py-8 text-left transition-colors hover:bg-gray-200 ${
                          isSel ? 'ds-selected-row' : ''
                        }`}
                      >
                        <span
                          className="h-8 w-8 shrink-0 rounded-full"
                          style={{ background: colors[event.utilityType] ?? '#94a3b8' }}
                          aria-hidden="true"
                        />
                        <span className="min-w-0 flex-1">
                          <span className="flex items-center gap-4">
                            {meta?.favorite && <IconStar size={12} filled className="text-orange-400" />}
                            <strong className="block truncate text-gray-900">{event.throwerName}</strong>
                          </span>
                          <span className="text-caption text-gray-700">
                            {labels[event.utilityType] ?? event.utilityType} · R{event.roundNumber} · {event.throwerSide || '—'}
                          </span>
                        </span>
                        <span className="ds-mono text-caption text-gray-700">{event.throwTick}</span>
                      </button>
                    );
                  })}
                </div>
              )}
            </div>
          </aside>

          <div className="ds-surface flex min-w-0 flex-1 flex-col gap-12 p-16" data-selected-throw={selected?.id ?? ''}>
            {selected && (
              <div className="flex flex-wrap items-start justify-between gap-10 border-b border-gray-300 pb-12">
                <div>
                  <div className="flex flex-wrap items-center gap-8">
                    <h2 className="text-subtitle text-gray-900">
                      {labels[selected.utilityType] ?? selected.utilityType} · Round {selected.roundNumber}
                    </h2>
                    <button
                      type="button"
                      disabled={!writable}
                      title={writable ? 'Toggle favorite throw' : 'Import into managed library to save favorites'}
                      onClick={() => void toggleFavorite()}
                      className={isFav ? 'ds-chip ds-chip-active' : 'ds-chip'}
                    >
                      <IconStar size={13} filled={isFav} />
                      <span>{isFav ? 'Favorited' : 'Favorite'}</span>
                    </button>
                  </div>
                  <p className="ds-mono mt-4 flex flex-wrap items-center gap-6 text-caption text-gray-700">
                    <span>{selected.throwerName} · tick {selected.throwTick}</span>
                    {selected.detonateTick !== null && <span>· detonation {selected.detonateTick}</span>}
                    {(activeDetail?.throwCalloutName || activeDetail?.landingCalloutName) && (
                      <span className="inline-flex items-center gap-4">
                        · {activeDetail?.throwCalloutName ?? 'Origin'}
                        <IconArrowRight size={12} />
                        {activeDetail?.landingCalloutName ?? 'Target'}
                      </span>
                    )}
                  </p>
                </div>

                {/* Focused primary throw actions (no toolbar clutter) */}
                <div className="flex flex-wrap items-center gap-8">
                  {canSeek ? (
                    <Link
                      className="ds-btn-secondary no-underline"
                      to={`/matches/${checksum}/viewer-2d/${selected.roundNumber}?tick=${selected.throwTick}`}
                    >
                      Open at throw in 2D Viewer
                    </Link>
                  ) : (
                    <span className="text-caption text-gray-600">Tick outside recorded replay</span>
                  )}

                  <label className="flex items-center gap-6 text-caption text-gray-700">
                    <input type="checkbox" checked={groupUtilitySets} onChange={(e) => setGroupUtilitySets(e.target.checked)} />
                    Group 12s burst
                  </label>

                  <button
                    type="button"
                    data-queue-for-capture="true"
                    disabled={!writable || captureBusy}
                    title={writable ? 'Queue throw for 3-take HLAE capture' : 'External SQLite libraries open read-only'}
                    onClick={() => void queueSelectedForCapture()}
                    className="ds-btn-strike"
                  >
                    {captureBusy ? 'Queueing...' : 'Queue for Capture'}
                  </button>
                </div>
              </div>
            )}

            {captureError && <p role="alert" className="ds-banner-err p-10 text-caption">{captureError}</p>}
            {captureReceipt && (
              <div role="status" className="ds-banner-ok flex flex-wrap items-center justify-between gap-8 p-10 text-caption">
                <span>
                  <strong>Queued for Capture (Job #{captureReceipt.jobId}).</strong> {captureReceipt.eventIds.length} throw(s) staged.
                </span>
                <Link to="/videos" className="ds-link inline-flex items-center gap-4">
                  <span>Open Capture Queue</span>
                  <IconArrowRight size={12} />
                </Link>
              </div>
            )}

            {!map ? (
              <div className="flex min-h-[340px] items-center justify-center rounded-8 border border-gray-300 bg-gray-75 p-16 text-center text-gray-700">
                This map has no verified coordinate calibration. Throw details remain available in the list.
              </div>
            ) : (
              <div className="relative min-h-[360px] flex-1 overflow-hidden rounded-8 border border-gray-300 bg-[#0d1017]">
                <svg
                  viewBox={`${viewX} ${viewY} ${viewSize} ${viewSize}`}
                  className="absolute size-full"
                  role="img"
                  aria-label={selectedPath.length >= 2 ? `Recorded ${selected?.utilityType} trajectory` : 'Radar with no recorded path'}
                >
                  {radarUrl ? (
                    <image href={radarUrl} width="1024" height="1024" />
                  ) : (
                    <>
                      <rect width="1024" height="1024" fill="#0d1017" />
                      {Array.from({ length: 17 }, (_, index) => (
                        <g key={index} stroke={index % 4 === 0 ? '#263147' : '#182030'} strokeWidth={index % 4 === 0 ? '2' : '1'}>
                          <path d={`M ${index * 64} 0 V 1024 M 0 ${index * 64} H 1024`} />
                        </g>
                      ))}
                    </>
                  )}
                  {visible.filter((event) => event.id !== selected?.id).map((event) => (
                    <circle
                      key={event.id}
                      cx={x(event.throwPosition[0])}
                      cy={y(event.throwPosition[1])}
                      r="7"
                      fill={colors[event.utilityType] ?? '#94a3b8'}
                      opacity=".45"
                    />
                  ))}
                  {selectedPath.length >= 2 && (
                    <>
                      <polyline
                        fill="none"
                        stroke="#0d1017"
                        strokeWidth="15"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        points={pathPixels.map((point) => point.join(',')).join(' ')}
                      />
                      <polyline
                        fill="none"
                        stroke={colors[selected!.utilityType] ?? '#f97316'}
                        strokeWidth="8"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        points={pathPixels.map((point) => point.join(',')).join(' ')}
                      />
                    </>
                  )}
                  {selectedBounces.map((bounce, idx) => (
                    <circle
                      key={`bounce-${idx}-${bounce[0]}`}
                      cx={x(bounce[1])}
                      cy={y(bounce[2])}
                      r="8"
                      fill="#f97316"
                      stroke="#0d1017"
                      strokeWidth="3"
                    />
                  ))}
                  {selected && (
                    <>
                      <circle
                        cx={x(selected.throwPosition[0])}
                        cy={y(selected.throwPosition[1])}
                        r="13"
                        fill="#ffffff"
                        stroke="#0d1017"
                        strokeWidth="4"
                      />
                      {selectedPath.length >= 2 && (
                        <circle
                          cx={x(selectedPath.at(-1)![1])}
                          cy={y(selectedPath.at(-1)![2])}
                          r="13"
                          fill={colors[selected.utilityType] ?? '#f97316'}
                          stroke="#0d1017"
                          strokeWidth="4"
                        />
                      )}
                    </>
                  )}
                </svg>

                {selectedPath.length >= 2 && (
                  <div
                    className="absolute right-8 top-8 flex items-center gap-4 rounded-8 border border-[#323d56] bg-[#0d1017eb] p-4 text-[#f3f6fc]"
                    aria-label="Map zoom controls"
                  >
                    <button
                      type="button"
                      aria-label="Zoom out"
                      className="inline-flex cursor-pointer items-center rounded-4 px-8 py-4 text-[#f3f6fc] hover:bg-[#1e2638]"
                      onClick={() => setManualZoom(Math.max(1, zoom / 1.4))}
                    >
                      <IconMinus size={14} />
                    </button>
                    <button
                      type="button"
                      aria-label="Fit selected path"
                      className="cursor-pointer rounded-4 px-8 py-4 text-caption font-medium text-[#f3f6fc] hover:bg-[#1e2638]"
                      onClick={() => setManualZoom(null)}
                    >
                      Fit path
                    </button>
                    <button
                      type="button"
                      aria-label="Full map"
                      className="cursor-pointer rounded-4 px-8 py-4 text-caption font-medium text-[#f3f6fc] hover:bg-[#1e2638]"
                      onClick={() => setManualZoom(1)}
                    >
                      Full map
                    </button>
                    <button
                      type="button"
                      aria-label="Zoom in"
                      className="inline-flex cursor-pointer items-center rounded-4 px-8 py-4 text-[#f3f6fc] hover:bg-[#1e2638]"
                      onClick={() => setManualZoom(Math.min(4, zoom * 1.4))}
                    >
                      <IconPlus size={14} />
                    </button>
                  </div>
                )}

                {!radarUrl && (
                  <p className="ds-mono absolute bottom-8 left-8 rounded-4 border border-[#323d56] bg-[#0d1017e0] px-10 py-4 text-caption text-[#d8e0ee]">
                    Calibrated coordinate grid · attach 1024x1024 radar PNG below
                  </p>
                )}
              </div>
            )}

            {selected && (
              <div className="flex flex-wrap items-center justify-between gap-8 text-caption text-gray-700">
                <span>
                  {selectedPath.length >= 2
                    ? `${selectedPath.length} measured points${selectedBounces.length > 0 ? ` · ${selectedBounces.length} bounce(s)` : ''} · white = throw · colored = landing`
                    : 'No trajectory samples were recorded for this throw.'}
                </span>
                {map && (
                  <label className="ds-link cursor-pointer">
                    Choose local radar PNG
                    <input
                      className="sr-only"
                      type="file"
                      accept="image/png"
                      aria-label="Choose local radar PNG"
                      onChange={(event) => chooseRadar(event.target.files?.[0])}
                    />
                  </label>
                )}
              </div>
            )}
            {radarError && <p role="alert" className="ds-banner-err p-8 text-caption">{radarError}</p>}

            {/* Editorial handoff bar (cleanly separated from map actions) */}
            {selected && (
              <section aria-label="FilmStrike editorial handoff" className="border-t border-gray-300 pt-12">
                <div className="flex flex-wrap items-center justify-between gap-10">
                  <div className="flex flex-wrap items-center gap-8">
                    <span className="text-caption font-semibold uppercase tracking-wide text-gray-600">
                      Editorial handoff
                    </span>
                    <label className="flex items-center gap-6 text-caption text-gray-700">
                      Lineup pause (ms)
                      <input
                        aria-label="Lineup pause (ms)"
                        type="number"
                        min="250"
                        max="5000"
                        step="250"
                        value={lineupHoldMs}
                        onChange={(event) => {
                          setLineupHoldMs(Number(event.target.value));
                          setHandoff(null);
                          setHandoffError('');
                        }}
                        className="ds-mono w-[82px] rounded-4 border border-gray-400 bg-gray-75 px-6 py-4 text-body"
                      />
                    </label>
                  </div>
                  <div className="flex flex-wrap items-center gap-8">
                    <button
                      type="button"
                      onClick={() => void createHandoff()}
                      disabled={handoffBusy}
                      className="ds-btn-secondary"
                    >
                      {handoffBusy ? 'Verifying source...' : 'Create offline edit plan'}
                    </button>
                    <button
                      type="button"
                      onClick={() => void handleOpenInFilmStrike()}
                      disabled={filmStrikeBusy || handoffBusy}
                      title="Export edit plan if needed and launch FilmStrike desktop editor"
                      className="ds-btn-secondary"
                    >
                      <IconFilm size={14} />
                      <span>{filmStrikeBusy ? 'Launching...' : 'Open in FilmStrike'}</span>
                    </button>
                  </div>
                </div>

                {filmStrikeError && <p role="alert" className="ds-banner-err mt-8 p-10 text-caption">FilmStrike handoff failed: {filmStrikeError}</p>}
                {filmStrikeLaunch && (
                  <div role="status" className="ds-banner-ok mt-8 p-10 text-caption">
                    <strong>Launched FilmStrike</strong> (PID <span className="ds-mono">{filmStrikeLaunch.launchedPid}</span>) with{' '}
                    <span className="ds-mono break-all">{filmStrikeLaunch.projectPath}</span>.
                  </div>
                )}
                {handoffError && <p role="alert" className="ds-banner-err mt-8 p-10 text-caption">{handoffError}</p>}
                {handoff && handoff.eventId === selected?.id && (
                  <div role="status" className="ds-banner-ok mt-8 p-10 text-caption">
                    <strong>Offline plan saved locally.</strong> POV and third-person lanes share a {handoff.lineupHoldMs / 1000}s lineup pause.
                    <details className="mt-6">
                      <summary className="ds-link cursor-pointer">Show saved file paths</summary>
                      <div className="ds-mono mt-4 break-all">CSthrowback request: {handoff.requestPath}</div>
                      <div className="ds-mono break-all">Plan: {handoff.planPath}</div>
                      <div className="ds-mono break-all">Project: {handoff.projectPath}</div>
                      {handoff.filmcraftProjectPath && <div className="ds-mono break-all">FilmCraft: {handoff.filmcraftProjectPath}</div>}
                    </details>
                  </div>
                )}
              </section>
            )}

            {/* Flat kinematics & curation strip (no nested bordered card) */}
            {selected && (
              <section aria-label="CsThrowBack throw inspector" className="grid grid-cols-1 gap-16 border-t border-gray-300 pt-12 lg:grid-cols-2">
                <div>
                  <h3 className="text-caption font-semibold uppercase tracking-wide text-gray-600">
                    Kinematics &amp; impact
                  </h3>
                  <dl className="mt-8 grid grid-cols-2 gap-x-12 gap-y-8 text-caption">
                    <div>
                      <dt className="text-gray-600">Pitch / Yaw</dt>
                      <dd className="ds-mono text-gray-900">
                        {activeDetail?.throwPitch !== null && activeDetail?.throwPitch !== undefined
                          ? `${activeDetail.throwPitch.toFixed(2)}° / ${(activeDetail.throwYaw ?? 0).toFixed(2)}°`
                          : '—'}
                      </dd>
                    </div>
                    <div>
                      <dt className="text-gray-600">Release speed</dt>
                      <dd className="ds-mono text-gray-900">
                        {throwSpeed !== null ? `${throwSpeed.toFixed(1)} u/s` : '—'}
                      </dd>
                    </div>
                    <div>
                      <dt className="text-gray-600">Throw stance</dt>
                      <dd className="text-gray-900">
                        {activeDetail && (activeDetail.throwIsDucking !== null || activeDetail.throwIsAirborne !== null)
                          ? `${activeDetail.throwIsDucking ? 'Crouched' : 'Standing'} · ${activeDetail.throwIsAirborne ? 'Jump-throw' : 'Grounded'}`
                          : '—'}
                      </dd>
                    </div>
                    <div>
                      <dt className="text-gray-600">Callout route</dt>
                      <dd className="text-gray-900">
                        {activeDetail?.throwCalloutName || activeDetail?.landingCalloutName
                          ? `${activeDetail?.throwCalloutName ?? '—'} to ${activeDetail?.landingCalloutName ?? '—'}`
                          : '—'}
                      </dd>
                    </div>
                    <div>
                      <dt className="text-gray-600">Enemies blinded</dt>
                      <dd className="tabular-nums text-gray-900">
                        {activeDetail?.enemiesBlinded ?? '—'}
                        {activeDetail?.enemiesFlashedFacing !== null && activeDetail?.enemiesFlashedFacing !== undefined
                          ? ` (${activeDetail.enemiesFlashedFacing} facing)`
                          : ''}
                      </dd>
                    </div>
                    <div>
                      <dt className="text-gray-600">Blind duration / DMG</dt>
                      <dd className="tabular-nums text-gray-900">
                        {activeDetail?.blindEnemyDuration !== null && activeDetail?.blindEnemyDuration !== undefined
                          ? `${activeDetail.blindEnemyDuration.toFixed(2)}s`
                          : '—'}
                        {' / '}
                        {activeDetail?.damageEnemy ?? '—'}
                      </dd>
                    </div>
                  </dl>
                </div>

                <div className="flex flex-col gap-8">
                  <h3 className="text-caption font-semibold uppercase tracking-wide text-gray-600">
                    Tags &amp; collections {!writable && <span className="normal-case font-normal text-gray-600">(read-only library)</span>}
                  </h3>
                  {curationError && <p role="alert" className="text-caption text-red-500">{curationError}</p>}
                  <div className="flex flex-wrap items-center gap-6">
                    {selectedTagNames.map((tagName) => (
                      <span key={tagName} className="ds-pill">
                        <span>{tagName}</span>
                        {writable && (
                          <button
                            type="button"
                            aria-label={`Remove tag ${tagName}`}
                            onClick={() => void removeTagByName(tagName)}
                            className="ml-2 inline-flex cursor-pointer items-center border-0 bg-transparent text-current opacity-75 hover:opacity-100"
                          >
                            <IconClose size={11} />
                          </button>
                        )}
                      </span>
                    ))}
                    {writable && (
                      <div className="flex items-center gap-4">
                        <input
                          aria-label="New utility tag"
                          placeholder="Add tag..."
                          value={newTagInput}
                          onChange={(e) => setNewTagInput(e.target.value)}
                          onKeyDown={(e) => { if (e.key === 'Enter') void addTag(); }}
                          className="w-[120px] rounded-4 border border-gray-400 bg-gray-75 px-6 py-4 text-caption"
                        />
                        <button type="button" onClick={() => void addTag()} className="ds-btn-secondary py-4 text-caption">
                          Add
                        </button>
                      </div>
                    )}
                  </div>

                  {writable && (
                    <div className="flex flex-wrap items-center gap-6 text-caption">
                      {collections.map((col) => {
                        const isMember = (activeDetail?.collectionIds ?? []).includes(col.id);
                        return (
                          <button
                            key={col.id}
                            type="button"
                            onClick={() => void toggleCollectionMembership(col.id, isMember)}
                            className={isMember ? 'ds-chip ds-chip-active' : 'ds-chip'}
                          >
                            {isMember ? <IconCheck size={12} /> : <IconPlus size={12} />}
                            <span>{col.name}</span>
                          </button>
                        );
                      })}
                      <input
                        aria-label="New utility collection"
                        placeholder="New collection..."
                        value={newCollectionInput}
                        onChange={(e) => setNewCollectionInput(e.target.value)}
                        onKeyDown={(e) => { if (e.key === 'Enter') void createCollectionAndAssign(); }}
                        className="w-[140px] rounded-4 border border-gray-400 bg-gray-75 px-6 py-4 text-caption"
                      />
                      <button type="button" onClick={() => void createCollectionAndAssign()} className="ds-btn-secondary py-4 text-caption">
                        Create
                      </button>
                    </div>
                  )}
                </div>
              </section>
            )}
          </div>
        </div>
      )}
    </Content>
  );
}
