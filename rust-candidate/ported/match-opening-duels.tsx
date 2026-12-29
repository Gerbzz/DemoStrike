import React, { useEffect, useMemo, useState } from 'react';
import { Link, useParams } from 'react-router';
import { getScaledCoordinateX } from 'csdm/ui/maps/get-scaled-coordinate-x';
import { getScaledCoordinateY } from 'csdm/ui/maps/get-scaled-coordinate-y';
import { Content } from 'csdm/ui/components/content';
import { useResolvedMatch, useSourceMatch } from './match-loader';
import { buildCalibratedMap } from './native-radar-src';
import { rememberSelectedRadar, selectedRadarFile } from './native-selected-radar';
import type { CsdmKill } from './csdm-types';
import { IconArrowRight } from './ds-icons';

type OpeningDuel = {
  roundNumber: number;
  kill: CsdmKill;
  killerSideLabel: 'CT' | 'T';
  victimSideLabel: 'CT' | 'T';
  roundWonByKillerSide: boolean | null;
  hasCoordinates: boolean;
};

function useOpeningDuels(): { duels: OpeningDuel[]; available: boolean } {
  const detail = useSourceMatch();
  const { csdmMatch } = useResolvedMatch();

  return useMemo(() => {
    const hasOrderedDeaths = detail.rounds.some((r) => r.deaths !== null) || csdmMatch.kills.length > 0;
    if (!hasOrderedDeaths) return { duels: [], available: false };

    const roundByNumber = new Map(csdmMatch.rounds.map((r) => [r.number, r]));
    const killsByRound = new Map<number, CsdmKill[]>();
    for (const k of csdmMatch.kills) {
      if (!k.killerSteamId) continue;
      if ((k.killerSide !== 2 && k.killerSide !== 3) || (k.victimSide !== 2 && k.victimSide !== 3)) continue;
      if (k.killerSide === k.victimSide) continue;
      const list = killsByRound.get(k.roundNumber) ?? [];
      list.push(k);
      killsByRound.set(k.roundNumber, list);
    }

    const duels: OpeningDuel[] = [];
    const sortedRounds = [...killsByRound.keys()].sort((a, b) => a - b);
    for (const rn of sortedRounds) {
      const candidates = killsByRound.get(rn)!;
      candidates.sort((a, b) => a.tick - b.tick || a.id.localeCompare(b.id));
      const first = candidates[0];
      const round = roundByNumber.get(rn);
      const roundWonByKillerSide = round && (round.winnerSide === 2 || round.winnerSide === 3)
        ? round.winnerSide === first.killerSide
        : null;
      const hasCoordinates = Number.isFinite(first.killerX)
        && Number.isFinite(first.killerY)
        && Number.isFinite(first.victimX)
        && Number.isFinite(first.victimY)
        && !(first.killerX === 0 && first.killerY === 0 && first.victimX === 0 && first.victimY === 0);

      duels.push({
        roundNumber: rn,
        kill: first,
        killerSideLabel: first.killerSide === 3 ? 'CT' : 'T',
        victimSideLabel: first.victimSide === 3 ? 'CT' : 'T',
        roundWonByKillerSide,
        hasCoordinates,
      });
    }

    return { duels, available: true };
  }, [detail.rounds, csdmMatch.kills, csdmMatch.rounds]);
}

export function OpeningDuelsStats() {
  const detail = useSourceMatch();
  const { csdmMatch } = useResolvedMatch();
  const { checksum } = useParams();
  const { duels, available } = useOpeningDuels();
  const [sideFilter, setSideFilter] = useState<'all' | 'CT' | 'T'>('all');

  const filteredDuels = useMemo(
    () => (sideFilter === 'all' ? duels : duels.filter((d) => d.killerSideLabel === sideFilter)),
    [duels, sideFilter],
  );

  const sideBreakdown = useMemo(() => {
    const ctWins = duels.filter((d) => d.killerSideLabel === 'CT');
    const tWins = duels.filter((d) => d.killerSideLabel === 'T');
    const ctConverted = ctWins.filter((d) => d.roundWonByKillerSide === true).length;
    const tConverted = tWins.filter((d) => d.roundWonByKillerSide === true).length;
    return { ctCount: ctWins.length, tCount: tWins.length, ctConverted, tConverted };
  }, [duels]);

  const playerRows = useMemo(() => {
    const totalRounds = Math.max(1, detail.rounds.length);
    return detail.players.map((p) => {
      let openingKills = 0;
      let openingDeaths = 0;
      let roundsConverted = 0;
      const weapons = new Map<string, number>();

      for (const d of duels) {
        const kSideMatch = sideFilter === 'all' || d.killerSideLabel === sideFilter;
        const vSideMatch = sideFilter === 'all' || d.victimSideLabel === sideFilter;
        if (d.kill.killerSteamId === p.steamid && kSideMatch) {
          openingKills += 1;
          if (d.roundWonByKillerSide === true) roundsConverted += 1;
          weapons.set(d.kill.weaponName, (weapons.get(d.kill.weaponName) ?? 0) + 1);
        }
        if (d.kill.victimSteamId === p.steamid && vSideMatch) {
          openingDeaths += 1;
        }
      }

      let bestWeapon = '—';
      let bestCount = 0;
      for (const [w, count] of weapons.entries()) {
        if (count > bestCount) {
          bestCount = count;
          bestWeapon = w;
        }
      }

      const attempts = openingKills + openingDeaths;
      const teamName = csdmMatch.players.find((cp) => cp.steamId === p.steamid)?.teamName ?? (p.combat?.stableTeam ?? '—');
      return {
        steamid: p.steamid,
        name: p.name,
        teamName,
        openingKills,
        openingDeaths,
        diff: openingKills - openingDeaths,
        attempts,
        attemptPct: (attempts / totalRounds) * 100,
        successPct: attempts > 0 ? (openingKills / attempts) * 100 : null,
        conversionPct: openingKills > 0 ? (roundsConverted / openingKills) * 100 : null,
        bestWeapon,
      };
    }).sort((a, b) => b.openingKills - a.openingKills || b.diff - a.diff || a.name.localeCompare(b.name));
  }, [detail.players, detail.rounds.length, csdmMatch.players, duels, sideFilter]);

  return (
    <Content>
      <div className="mb-16 flex flex-wrap items-end justify-between gap-12">
        <div>
          <h1 className="text-title text-gray-900">Opening duels statistics</h1>
          <p className="mt-4 max-w-[740px] text-gray-700">
            First opposing-side elimination of each round, round-win conversion rate, and per-player entry efficiency.
          </p>
        </div>
        <label className="flex items-center gap-8 text-caption font-semibold uppercase tracking-wide text-gray-600">
          Side
          <select
            aria-label="Opening duel side filter"
            value={sideFilter}
            onChange={(e) => setSideFilter(e.target.value as 'all' | 'CT' | 'T')}
            className="rounded-4 border border-gray-400 bg-gray-75 px-8 py-6 text-body font-normal"
          >
            <option value="all">Both sides</option>
            <option value="CT">CT side</option>
            <option value="T">T side</option>
          </select>
        </label>
      </div>

      {!available ? (
        <p role="status" className="ds-surface p-16 text-gray-700">
          Ordered death events were not recorded in this import.
        </p>
      ) : duels.length === 0 ? (
        <p role="status" className="ds-surface p-16 text-gray-700">
          No opposing-side opening eliminations were recorded in this match.
        </p>
      ) : (
        <div className="flex flex-col gap-20">
          <section aria-label="Side opening duel summary" className="ds-surface grid grid-cols-1 divide-y divide-gray-300 sm:grid-cols-3 sm:divide-x sm:divide-y-0">
            <div className="p-16">
              <div className="text-caption uppercase tracking-wide text-gray-600">Rounds with opening duel</div>
              <div className="mt-4 text-subtitle tabular-nums text-gray-900">{duels.length} / {detail.rounds.length}</div>
            </div>
            <div className="p-16">
              <div className="text-caption uppercase tracking-wide text-gray-600">CT opening kills · Conversion</div>
              <div className="mt-4 text-subtitle tabular-nums text-ct">
                {sideBreakdown.ctCount} ({duels.length > 0 ? Math.round((sideBreakdown.ctCount / duels.length) * 100) : 0}%)
                <span className="ml-8 text-caption font-normal text-gray-700">
                  · {sideBreakdown.ctCount > 0 ? `${Math.round((sideBreakdown.ctConverted / sideBreakdown.ctCount) * 100)}% won` : '—'}
                </span>
              </div>
            </div>
            <div className="p-16">
              <div className="text-caption uppercase tracking-wide text-gray-600">T opening kills · Conversion</div>
              <div className="mt-4 text-subtitle tabular-nums text-terro">
                {sideBreakdown.tCount} ({duels.length > 0 ? Math.round((sideBreakdown.tCount / duels.length) * 100) : 0}%)
                <span className="ml-8 text-caption font-normal text-gray-700">
                  · {sideBreakdown.tCount > 0 ? `${Math.round((sideBreakdown.tConverted / sideBreakdown.tCount) * 100)}% won` : '—'}
                </span>
              </div>
            </div>
          </section>

          <section aria-label="Player opening duel leaderboard" className="overflow-auto rounded-8 border border-gray-300 bg-gray-100">
            <table className="w-full text-left">
              <thead>
                <tr>
                  <th className="p-8">Player</th>
                  <th className="p-8">Team</th>
                  <th className="p-8 text-right">Opening K</th>
                  <th className="p-8 text-right">Opening D</th>
                  <th className="p-8 text-right">Diff</th>
                  <th className="p-8 text-right">Attempt %</th>
                  <th className="p-8 text-right">Success %</th>
                  <th className="p-8 text-right">Round Win %</th>
                  <th className="p-8">Top weapon</th>
                </tr>
              </thead>
              <tbody>
                {playerRows.map((row) => (
                  <tr key={row.steamid} className="border-t border-gray-300">
                    <td className="p-8 font-medium text-gray-900">{row.name}</td>
                    <td className="p-8 text-gray-700">{row.teamName}</td>
                    <td className="p-8 text-right tabular-nums text-gray-900">{row.openingKills}</td>
                    <td className="p-8 text-right tabular-nums text-gray-800">{row.openingDeaths}</td>
                    <td className="p-8 text-right tabular-nums text-gray-900">{row.diff > 0 ? `+${row.diff}` : row.diff}</td>
                    <td className="p-8 text-right tabular-nums text-gray-800">{row.attemptPct.toFixed(0)}%</td>
                    <td className="p-8 text-right tabular-nums text-gray-800">{row.successPct !== null ? `${row.successPct.toFixed(0)}%` : '—'}</td>
                    <td className="p-8 text-right tabular-nums text-gray-800">{row.conversionPct !== null ? `${row.conversionPct.toFixed(0)}%` : '—'}</td>
                    <td className="p-8 text-gray-700">{row.bestWeapon}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>

          <section aria-label="Round by round opening duels" className="ds-surface p-16">
            <h2 className="text-subtitle text-gray-900">Round-by-round opening eliminations</h2>
            <ol className="mt-8 divide-y divide-gray-300">
              {filteredDuels.map((d) => (
                <li key={d.roundNumber} className="flex flex-wrap items-center gap-x-12 gap-y-4 py-8">
                  <Link to={`/matches/${checksum}/rounds/${d.roundNumber}`} className="ds-link min-w-[74px] text-body-strong">
                    Round {d.roundNumber}
                  </Link>
                  <span className="ds-mono text-caption text-gray-700">Tick {d.kill.tick}</span>
                  <span className="inline-flex items-center gap-6 text-gray-900">
                    <span><strong>{d.kill.killerName}</strong> ({d.killerSideLabel})</span>
                    <IconArrowRight size={13} className="text-gray-600" />
                    <span><strong>{d.kill.victimName}</strong> ({d.victimSideLabel})</span>
                  </span>
                  <span className="ds-pill text-caption">{d.kill.weaponName}</span>
                  <Link
                    to={`/matches/${checksum}/viewer-2d/${d.roundNumber}?tick=${d.kill.tick}`}
                    className="ds-link ml-auto text-caption"
                  >
                    Open in 2D Viewer
                  </Link>
                </li>
              ))}
            </ol>
          </section>
        </div>
      )}
    </Content>
  );
}

export function OpeningDuelsMapLoader() {
  const detail = useSourceMatch();
  const { checksum } = useParams();
  const { duels, available } = useOpeningDuels();
  const map = useMemo(() => buildCalibratedMap(detail.summary.mapName), [detail.summary.mapName]);

  const [sideFilter, setSideFilter] = useState<'all' | 'CT' | 'T'>('all');
  const [playerFilter, setPlayerFilter] = useState<string>('all');
  const [selectedRound, setSelectedRound] = useState<number | null>(null);
  const [radarUrl, setRadarUrl] = useState<string | null>(() => {
    const file = selectedRadarFile(detail.summary.mapName);
    return file ? URL.createObjectURL(file) : null;
  });
  const [radarError, setRadarError] = useState<string>('');

  useEffect(() => () => {
    if (radarUrl) URL.revokeObjectURL(radarUrl);
  }, [radarUrl]);

  const plotted = useMemo(
    () =>
      duels.filter((d) =>
        d.hasCoordinates
        && (sideFilter === 'all' || d.killerSideLabel === sideFilter)
        && (playerFilter === 'all' || d.kill.killerSteamId === playerFilter || d.kill.victimSteamId === playerFilter),
      ),
    [duels, sideFilter, playerFilter],
  );

  const selected = plotted.find((d) => d.roundNumber === selectedRound) ?? plotted[0] ?? null;

  const chooseRadar = (file: File | undefined) => {
    if (!file) return;
    setRadarError('');
    if (file.type !== 'image/png' || file.size > 8 * 1024 * 1024) {
      setRadarError('Choose a PNG radar smaller than 8 MB.');
      return;
    }
    void createImageBitmap(file).then((bmp) => {
      const valid = bmp.width === 1024 && bmp.height === 1024;
      bmp.close();
      if (!valid) {
        setRadarError('This calibrated view needs a 1024 x 1024 radar PNG.');
        return;
      }
      rememberSelectedRadar(detail.summary.mapName, file);
      setRadarUrl(URL.createObjectURL(file));
    }).catch(() => setRadarError('The selected PNG could not be decoded.'));
  };

  return (
    <Content>
      <div className="ds-surface mb-12 flex flex-wrap items-center justify-between gap-12 p-16">
        <div>
          <h1 className="text-title text-gray-900">Opening duels map</h1>
          <p className="mt-4 max-w-[700px] text-gray-700">
            Calibrated sightlines from opening killer (filled circle) to opening victim (cross) across recorded rounds.
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-12">
          <span className="ds-mono text-caption text-gray-700">{plotted.length} of {duels.length} duels with coordinates</span>
          {map && (
            <label className="ds-btn-secondary cursor-pointer">
              Choose local radar PNG
              <input
                className="sr-only"
                type="file"
                accept="image/png"
                aria-label="Choose local radar PNG"
                onChange={(e) => chooseRadar(e.target.files?.[0])}
              />
            </label>
          )}
        </div>
      </div>

      {radarError && <p role="alert" className="ds-banner-err mb-8 p-10 text-caption">{radarError}</p>}

      {!available ? (
        <p role="status" className="ds-surface p-16 text-gray-700">Ordered death events are unavailable for this import.</p>
      ) : !map ? (
        <p role="status" className="ds-surface p-16 text-gray-700">
          Map <strong>{detail.summary.mapName}</strong> has no verified CS2 radar calibration yet.
        </p>
      ) : (
        <div className="flex flex-col gap-16 lg:flex-row">
          <div className="ds-surface flex w-full shrink-0 flex-col gap-12 p-12 lg:w-[320px]">
            <div className="grid grid-cols-2 gap-8">
              <label className="flex flex-col gap-4 text-caption text-gray-700">
                Winner side
                <select
                  aria-label="Winner side"
                  value={sideFilter}
                  onChange={(e) => setSideFilter(e.target.value as 'all' | 'CT' | 'T')}
                  className="rounded-4 border border-gray-400 bg-gray-75 p-8 text-body"
                >
                  <option value="all">Both</option>
                  <option value="CT">CT</option>
                  <option value="T">T</option>
                </select>
              </label>
              <label className="flex flex-col gap-4 text-caption text-gray-700">
                Player
                <select
                  aria-label="Player"
                  value={playerFilter}
                  onChange={(e) => setPlayerFilter(e.target.value)}
                  className="rounded-4 border border-gray-400 bg-gray-75 p-8 text-body"
                >
                  <option value="all">All players</option>
                  {detail.players.map((p) => <option key={p.steamid} value={p.steamid}>{p.name}</option>)}
                </select>
              </label>
            </div>

            <div className="max-h-[420px] flex-1 overflow-auto border-t border-gray-300 pt-8">
              {plotted.length === 0 ? (
                <p className="p-12 text-gray-700">
                  {duels.length > 0
                    ? 'Player coordinates at kill ticks were not recorded for these opening duels.'
                    : 'No opening duels match these filters.'}
                </p>
              ) : (
                <div className="flex flex-col gap-2">
                  {plotted.map((d) => (
                    <button
                      key={d.roundNumber}
                      type="button"
                      onClick={() => setSelectedRound(d.roundNumber)}
                      className={`flex w-full cursor-pointer flex-col gap-2 rounded-6 p-8 text-left transition-colors hover:bg-gray-200 ${
                        selected?.roundNumber === d.roundNumber ? 'ds-selected-row' : ''
                      }`}
                    >
                      <span className="text-body-strong text-gray-900">Round {d.roundNumber} · {d.kill.weaponName}</span>
                      <span className="inline-flex items-center gap-4 text-caption text-gray-700">
                        <span>{d.kill.killerName} ({d.killerSideLabel})</span>
                        <IconArrowRight size={11} />
                        <span>{d.kill.victimName} ({d.victimSideLabel})</span>
                      </span>
                    </button>
                  ))}
                </div>
              )}
            </div>

            {selected && (
              <div className="border-t border-gray-300 pt-12">
                <div className="ds-mono text-body-strong text-gray-900">Round {selected.roundNumber} · Tick {selected.kill.tick}</div>
                <p className="mt-4 text-caption text-gray-700">
                  {selected.kill.killerName} ({selected.killerSideLabel}) eliminated {selected.kill.victimName} ({selected.victimSideLabel}) with {selected.kill.weaponName}
                  {selected.kill.distance > 0 ? ` (${selected.kill.distance.toFixed(1)}m)` : ''}.
                </p>
                <Link
                  to={`/matches/${checksum}/viewer-2d/${selected.roundNumber}?tick=${selected.kill.tick}`}
                  className="ds-link mt-8 inline-block text-caption"
                >
                  Open exact tick in 2D Viewer
                </Link>
              </div>
            )}
          </div>

          <div className="flex min-w-0 flex-1 items-center justify-center rounded-8 border border-gray-300 bg-[#0d1017] p-12">
            <svg viewBox="0 0 1024 1024" className="aspect-square w-full max-w-[660px]" role="img" aria-label="Opening duels map">
              {radarUrl ? (
                <image href={radarUrl} width="1024" height="1024" />
              ) : (
                <>
                  <rect width="1024" height="1024" fill="#0d1017" />
                  {Array.from({ length: 17 }, (_, idx) => (
                    <g key={idx} stroke={idx % 4 === 0 ? '#263147' : '#182030'} strokeWidth={idx % 4 === 0 ? '2' : '1'}>
                      <path d={`M ${idx * 64} 0 V 1024 M 0 ${idx * 64} H 1024`} />
                    </g>
                  ))}
                </>
              )}
              {plotted.map((d) => {
                const kx = getScaledCoordinateX(map, 1024, d.kill.killerX);
                const ky = getScaledCoordinateY(map, 1024, d.kill.killerY);
                const vx = getScaledCoordinateX(map, 1024, d.kill.victimX);
                const vy = getScaledCoordinateY(map, 1024, d.kill.victimY);
                const isSel = selected?.roundNumber === d.roundNumber;
                const killerColor = d.killerSideLabel === 'CT' ? '#60a5fa' : '#f59e0b';
                const victimColor = d.victimSideLabel === 'CT' ? '#60a5fa' : '#f59e0b';
                return (
                  <g key={d.roundNumber} opacity={isSel ? 1 : 0.45} className="cursor-pointer" onClick={() => setSelectedRound(d.roundNumber)}>
                    <line x1={kx} y1={ky} x2={vx} y2={vy} stroke={killerColor} strokeWidth={isSel ? 4 : 2} strokeDasharray={isSel ? undefined : '6 4'} />
                    <circle cx={kx} cy={ky} r={isSel ? 11 : 7} fill={killerColor} stroke="#0f172a" strokeWidth="3" />
                    <g stroke={victimColor} strokeWidth={isSel ? 4 : 3}>
                      <line x1={vx - 8} y1={vy - 8} x2={vx + 8} y2={vy + 8} />
                      <line x1={vx + 8} y1={vy - 8} x2={vx - 8} y2={vy + 8} />
                    </g>
                  </g>
                );
              })}
            </svg>
          </div>
        </div>
      )}
    </Content>
  );
}
