import React, { useEffect, useMemo, useRef, useState } from 'react';
import { getScaledCoordinateX } from 'csdm/ui/maps/get-scaled-coordinate-x';
import { getScaledCoordinateY } from 'csdm/ui/maps/get-scaled-coordinate-y';
import { useWebSocketClient } from 'csdm/ui/hooks/use-web-socket-client';
import { Content } from 'csdm/ui/components/content';
import { HeatmapRenderer } from 'csdm/ui/shared/heatmap-renderer';
import { describe } from './match-data';
import { useResolvedMatch, useSourceMatch } from './match-loader';
import { buildCalibratedMap } from './native-radar-src';
import { rememberSelectedRadar, selectedRadarFile } from './native-selected-radar';
import type { HeatmapPoint } from './csdm-types';

type HeatmapEventKey = 'kills' | 'deaths' | 'shots' | 'smoke' | 'flashbang' | 'heGrenade' | 'molotov' | 'decoy';

const EVENT_OPTIONS: { value: HeatmapEventKey; label: string }[] = [
  { value: 'kills', label: 'Kills (attacker position)' },
  { value: 'deaths', label: 'Deaths (victim position)' },
  { value: 'shots', label: 'Shots fired' },
  { value: 'smoke', label: 'Smoke detonations' },
  { value: 'flashbang', label: 'Flashbang detonations' },
  { value: 'heGrenade', label: 'HE grenade detonations' },
  { value: 'molotov', label: 'Molotov / Incendiary' },
  { value: 'decoy', label: 'Decoy detonations' },
];

export function MatchHeatmap() {
  const detail = useSourceMatch();
  const resolved = useResolvedMatch();
  const client = useWebSocketClient();
  const { csdmMatch, canonicalChecksum } = resolved;
  const map = useMemo(() => buildCalibratedMap(detail.summary.mapName), [detail.summary.mapName]);
  const hasTwoLevels = map !== null && map.thresholdZ !== null;

  const [event, setEvent] = useState<HeatmapEventKey>('kills');
  const [roundFilter, setRoundFilter] = useState<string>('all');
  const [sideFilter, setSideFilter] = useState<string>('all');
  const [teamFilter, setTeamFilter] = useState<string>('all');
  const [playerFilter, setPlayerFilter] = useState<string>('all');
  const [radarLevel, setRadarLevel] = useState<'upper' | 'lower'>('upper');
  const [radius, setRadius] = useState<number>(28);
  const [blur, setBlur] = useState<number>(18);
  const [alpha, setAlpha] = useState<number>(0.85);

  const [points, setPoints] = useState<HeatmapPoint[]>([]);
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<string>('');
  const [radarBitmap, setRadarBitmap] = useState<ImageBitmap | null>(null);
  const [radarError, setRadarError] = useState<string>('');
  const displayCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const thermalCanvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const file = selectedRadarFile(detail.summary.mapName);
    if (!file) {
      setRadarBitmap(null);
      return;
    }
    let active = true;
    void createImageBitmap(file).then((bmp) => {
      if (active) setRadarBitmap(bmp);
      else bmp.close();
    }).catch(() => {
      if (active) setRadarError('The selected PNG could not be decoded.');
    });
    return () => { active = false; };
  }, [detail.summary.mapName]);

  useEffect(() => {
    let active = true;
    setLoading(true);
    setError('');

    const sides = sideFilter === 'CT' ? [3] : sideFilter === 'T' ? [2] : [];
    const rounds = roundFilter === 'all' ? [] : [Number(roundFilter)];
    const teamNames = teamFilter === 'all' ? [] : [teamFilter];
    const steamIds = playerFilter === 'all' ? [] : [playerFilter];

    void client.send({
      name: 'fetch-match-heatmap-points',
      payload: {
        checksum: canonicalChecksum,
        event,
        rounds,
        sides,
        teamNames,
        steamIds,
        radarLevel,
        thresholdZ: hasTwoLevels ? map?.thresholdZ ?? null : null,
      },
    }).then((result: HeatmapPoint[]) => {
      if (!active) return;
      setPoints(Array.isArray(result) ? result : []);
      setLoading(false);
    }).catch((failure: unknown) => {
      if (!active) return;
      setError(describe(failure));
      setPoints([]);
      setLoading(false);
    });

    return () => { active = false; };
  }, [client, canonicalChecksum, event, roundFilter, sideFilter, teamFilter, playerFilter, radarLevel, hasTwoLevels, map]);

  useEffect(() => {
    const display = displayCanvasRef.current;
    if (!display || !map) return;
    const ctx = display.getContext('2d');
    if (!ctx) return;

    ctx.clearRect(0, 0, 1024, 1024);
    if (radarBitmap) {
      ctx.drawImage(radarBitmap, 0, 0, 1024, 1024);
    } else {
      ctx.fillStyle = '#161b22';
      ctx.fillRect(0, 0, 1024, 1024);
      for (let i = 0; i <= 16; i++) {
        const p = i * 64;
        ctx.strokeStyle = i % 4 === 0 ? '#334155' : '#222b38';
        ctx.lineWidth = i % 4 === 0 ? 2 : 1;
        ctx.beginPath();
        ctx.moveTo(p, 0);
        ctx.lineTo(p, 1024);
        ctx.moveTo(0, p);
        ctx.lineTo(1024, p);
        ctx.stroke();
      }
      ctx.fillStyle = '#8b99ad';
      ctx.font = '600 22px sans-serif';
      ctx.fillText(`${detail.summary.mapName}${hasTwoLevels ? ` · ${radarLevel.toUpperCase()} LEVEL` : ''} · 1024x1024 CALIBRATED GRID`, 24, 42);
    }

    if (points.length === 0) return;

    if (!thermalCanvasRef.current) {
      const offscreen = document.createElement('canvas');
      offscreen.width = 1024;
      offscreen.height = 1024;
      thermalCanvasRef.current = offscreen;
    }
    const offscreen = thermalCanvasRef.current;
    offscreen.width = 1024;
    offscreen.height = 1024;
    const renderer = new HeatmapRenderer(offscreen);
    renderer.setAlpha(alpha);
    renderer.setRadius(radius, blur);
    renderer.setPoints(
      points
        .filter((pt) => Number.isFinite(pt.x) && Number.isFinite(pt.y))
        .map((pt) => [
          getScaledCoordinateX(map, 1024, pt.x),
          getScaledCoordinateY(map, 1024, pt.y),
          1,
        ]),
    );
    renderer.draw();
    ctx.drawImage(offscreen, 0, 0);
  }, [map, points, radius, blur, alpha, radarBitmap, detail.summary.mapName, hasTwoLevels, radarLevel]);

  const chooseRadar = async (file: File | undefined) => {
    if (!file) return;
    setRadarError('');
    if (file.type !== 'image/png' || file.size > 8 * 1024 * 1024) {
      setRadarError('Choose a PNG radar smaller than 8 MB.');
      return;
    }
    try {
      const bitmap = await createImageBitmap(file);
      if (bitmap.width !== 1024 || bitmap.height !== 1024) {
        bitmap.close();
        setRadarError('This calibrated view needs a 1024 x 1024 radar PNG.');
        return;
      }
      rememberSelectedRadar(detail.summary.mapName, file);
      setRadarBitmap(bitmap);
    } catch {
      setRadarError('The selected PNG could not be decoded.');
    }
  };

  const teamOptions = useMemo(() => {
    const names = [csdmMatch.teamA.name, csdmMatch.teamB.name].filter(Boolean);
    return [...new Set(names)];
  }, [csdmMatch.teamA.name, csdmMatch.teamB.name]);

  return (
    <Content>
      <div className="mb-12 flex flex-wrap items-end justify-between gap-12">
        <div>
          <h1 className="text-title">Match heatmap</h1>
          <p className="mt-4 max-w-[760px] text-gray-700">
            Spatial density plotted from recorded DemoStrike coordinates on calibrated 1024x1024 map space. Events without recorded world coordinates are omitted rather than estimated.
          </p>
        </div>
        <div className="flex items-center gap-12">
          <span className="text-body-strong tabular-nums" data-heatmap-point-count={points.length}>
            {loading ? 'Loading points...' : `${points.length} recorded points`}
          </span>
          {map && (
            <label className="cursor-pointer rounded border border-gray-400 px-12 py-6 text-blue-600 hover:bg-gray-100">
              Choose local radar PNG
              <input
                className="sr-only"
                type="file"
                accept="image/png"
                aria-label="Choose local radar PNG"
                onChange={(e) => void chooseRadar(e.target.files?.[0])}
              />
            </label>
          )}
        </div>
      </div>

      {radarError && <p role="alert" className="mb-8 text-red-600">{radarError}</p>}
      {error && <p role="alert" className="mb-8 rounded border border-red-400 p-8 text-red-700">{error}</p>}

      {!map ? (
        <div className="rounded-8 border border-gray-300 p-24 text-gray-700" role="status">
          Map <strong>{detail.summary.mapName}</strong> has no verified CS2 radar calibration yet.
        </div>
      ) : (
        <div className="flex flex-col gap-16 lg:flex-row">
          <aside className="flex w-full shrink-0 flex-col gap-12 rounded-8 border border-gray-300 bg-gray-50 p-12 lg:w-[300px]" aria-label="Heatmap filters">
            <label className="flex flex-col gap-4 text-body-strong">
              Event stream
              <select
                aria-label="Heatmap event"
                value={event}
                onChange={(e) => setEvent(e.target.value as HeatmapEventKey)}
                className="rounded-4 border border-gray-400 bg-gray-75 p-8 font-normal"
              >
                {EVENT_OPTIONS.map((opt) => (
                  <option key={opt.value} value={opt.value}>{opt.label}</option>
                ))}
              </select>
            </label>

            <div className="grid grid-cols-2 gap-8">
              <label className="flex flex-col gap-4 text-gray-700">
                Round
                <select
                  aria-label="Round"
                  value={roundFilter}
                  onChange={(e) => setRoundFilter(e.target.value)}
                  className="rounded-4 border border-gray-400 bg-gray-75 p-8"
                >
                  <option value="all">All rounds</option>
                  {detail.rounds.map((r) => (
                    <option key={r.roundNumber} value={String(r.roundNumber)}>Round {r.roundNumber}</option>
                  ))}
                </select>
              </label>

              <label className="flex flex-col gap-4 text-gray-700">
                Side
                <select
                  aria-label="Side"
                  value={sideFilter}
                  onChange={(e) => setSideFilter(e.target.value)}
                  className="rounded-4 border border-gray-400 bg-gray-75 p-8"
                >
                  <option value="all">Both sides</option>
                  <option value="CT">CT</option>
                  <option value="T">T</option>
                </select>
              </label>
            </div>

            <label className="flex flex-col gap-4 text-gray-700">
              Team
              <select
                aria-label="Team"
                value={teamFilter}
                onChange={(e) => setTeamFilter(e.target.value)}
                className="rounded-4 border border-gray-400 bg-gray-75 p-8"
              >
                <option value="all">All teams</option>
                {teamOptions.map((name) => (
                  <option key={name} value={name}>{name}</option>
                ))}
              </select>
            </label>

            <label className="flex flex-col gap-4 text-gray-700">
              Player
              <select
                aria-label="Player"
                value={playerFilter}
                onChange={(e) => setPlayerFilter(e.target.value)}
                className="rounded-4 border border-gray-400 bg-gray-75 p-8"
              >
                <option value="all">All players</option>
                {detail.players.map((p) => (
                  <option key={p.steamid} value={p.steamid}>{p.name}</option>
                ))}
              </select>
            </label>

            {hasTwoLevels && (
              <label className="flex flex-col gap-4 text-gray-700">
                Radar level (Z split {map.thresholdZ})
                <select
                  aria-label="Radar level"
                  value={radarLevel}
                  onChange={(e) => setRadarLevel(e.target.value as 'upper' | 'lower')}
                  className="rounded-4 border border-gray-400 bg-gray-75 p-8"
                >
                  <option value="upper">Upper level</option>
                  <option value="lower">Lower level</option>
                </select>
              </label>
            )}

            <div className="border-t border-gray-300 pt-12">
              <label className="flex flex-col gap-4 text-gray-700">
                <span>Radius: <strong className="tabular-nums">{radius}px</strong></span>
                <input type="range" min={8} max={64} value={radius} onChange={(e) => setRadius(Number(e.target.value))} />
              </label>
              <label className="mt-8 flex flex-col gap-4 text-gray-700">
                <span>Blur: <strong className="tabular-nums">{blur}px</strong></span>
                <input type="range" min={4} max={48} value={blur} onChange={(e) => setBlur(Number(e.target.value))} />
              </label>
              <label className="mt-8 flex flex-col gap-4 text-gray-700">
                <span>Opacity: <strong className="tabular-nums">{Math.round(alpha * 100)}%</strong></span>
                <input type="range" min={20} max={100} value={Math.round(alpha * 100)} onChange={(e) => setAlpha(Number(e.target.value) / 100)} />
              </label>
            </div>

            <button
              type="button"
              onClick={() => {
                setRoundFilter('all');
                setSideFilter('all');
                setTeamFilter('all');
                setPlayerFilter('all');
                setRadarLevel('upper');
                setRadius(28);
                setBlur(18);
                setAlpha(0.85);
              }}
              className="rounded-4 border border-gray-400 px-12 py-8 hover:bg-gray-100"
            >
              Reset filters
            </button>
          </aside>

          <div className="flex min-w-0 flex-1 flex-col items-center justify-center rounded-8 border border-gray-300 bg-[#161b22] p-12">
            <div className="relative aspect-square w-full max-w-[680px]">
              <canvas
                ref={displayCanvasRef}
                width={1024}
                height={1024}
                className="size-full rounded-4"
                aria-label={`Match heatmap canvas for ${detail.summary.mapName}`}
              />
              {!loading && points.length === 0 && (
                <div className="pointer-events-none absolute inset-x-16 bottom-16 rounded-8 bg-[#0f172ae6] p-12 text-center text-white" role="status">
                  {event === 'shots' && !csdmMatch.shotsRecorded
                    ? 'Weapon-fire coordinates were not recorded for this import. Re-import with DemoStrike v3 to populate shot heatmaps.'
                    : (event === 'kills' || event === 'deaths') && !csdmMatch.positionsRecorded
                      ? 'No player position samples were recorded at combat ticks for these filters.'
                      : 'No recorded coordinates match the selected heatmap filters.'}
                </div>
              )}
            </div>
          </div>
        </div>
      )}
    </Content>
  );
}
