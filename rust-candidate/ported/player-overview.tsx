import React from 'react';
import { WeaponName } from 'csdm/common/types/counter-strike';
import { Content } from 'csdm/ui/components/content';
import { LastMatch } from 'csdm/ui/components/last-match';
import { WEAPONS_ICONS } from 'csdm/ui/components/weapons-icons';
import { PlayerClutches } from 'csdm/ui/player/overview/player-clutches';
import { PlayerCommentInput } from 'csdm/ui/player/overview/player-comment-input';
import { usePlayer } from 'csdm/ui/player/use-player';

function formatRate(value: number): string {
  return Number.isFinite(value) ? String(value) : '—';
}

// Structured studio Player Overview matching Match Overview's calm visual hierarchy:
// eliminates 24 fragmented bordered boxes, permanently-zero Weapon Inspections, and offline VAC/Rank panels.
export function PlayerOverview() {
  const {
    matchCount,
    wonMatchCount,
    lostMatchCount,
    tiedMatchCount,
    killDeathRatio,
    killCount,
    deathCount,
    assistCount,
    kast,
    hltvRating2,
    headshotCount,
    headshotPercentage,
    averageKillsPerRound,
    averageDeathsPerRound,
    averageDamagePerRound,
    roundCount,
    roundCountAsCt,
    roundCountAsT,
    averageBlindTime,
    averageEnemiesFlashed,
    averageHeGrenadeDamage,
    averageSmokesThrownPerMatch,
    averageTimeToDamage,
    averageTimeToKill,
    oneKillCount,
    twoKillCount,
    threeKillCount,
    fourKillCount,
    fiveKillCount,
    openingDuelsStats,
    bombPlantedCount,
    bombDefusedCount,
    clutches,
    lastMatches,
  } = usePlayer();

  const winRatio = matchCount > 0 ? Math.round((wonMatchCount / matchCount) * 100) : 0;
  const bestWeapon = openingDuelsStats.bestWeapon;
  const BestWeaponIcon = bestWeapon && bestWeapon !== WeaponName.Unknown ? WEAPONS_ICONS[bestWeapon] : undefined;

  const multiKills = [
    { label: '5K', count: fiveKillCount },
    { label: '4K', count: fourKillCount },
    { label: '3K', count: threeKillCount },
    { label: '2K', count: twoKillCount },
    { label: '1K', count: oneKillCount },
  ];

  return (
    <Content>
      <div className="flex flex-col gap-y-16">
        {/* Band 1: Match Record & Primary Combat Summary */}
        <section className="ds-surface flex flex-wrap gap-20 p-20" aria-label="Player combat summary">
          <div className="flex min-w-[210px] flex-col justify-between gap-y-12">
            <div>
              <p className="text-caption font-semibold uppercase tracking-wide text-gray-600">Win ratio</p>
              <p className="mt-4 text-title font-bold tabular-nums text-gray-900">{winRatio}%</p>
              <div className="mt-6 flex flex-wrap items-center gap-x-12 gap-y-4 text-caption tabular-nums text-gray-700">
                <span>{matchCount} {matchCount === 1 ? 'match' : 'matches'}</span>
                <span className="font-semibold text-green-500">{wonMatchCount}W</span>
                {tiedMatchCount > 0 && <span className="font-semibold text-blue-500">{tiedMatchCount}T</span>}
                <span className="font-semibold text-red-500">{lostMatchCount}L</span>
              </div>
            </div>
            <div className="border-t border-gray-300 pt-10">
              <p className="text-caption font-semibold uppercase tracking-wide text-gray-600">Rounds recorded</p>
              <div className="mt-4 flex flex-wrap items-baseline gap-x-12 gap-y-2 text-body tabular-nums">
                <span className="font-semibold text-gray-900">{roundCount}</span>
                <span className="text-caption font-semibold text-ct">{roundCountAsCt} CT</span>
                <span className="text-caption font-semibold text-terro">{roundCountAsT} T</span>
              </div>
            </div>
          </div>

          <dl className="grid min-w-[280px] flex-1 grid-cols-2 content-start gap-x-20 gap-y-14 border-t border-gray-300 pt-12 sm:grid-cols-3 lg:border-t-0 lg:border-l lg:pt-0 lg:pl-20">
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">K/D ratio</dt>
              <dd className="mt-2 text-title font-bold tabular-nums text-gray-900">{formatRate(killDeathRatio)}</dd>
            </div>
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">ADR</dt>
              <dd className="mt-2 text-title font-bold tabular-nums text-gray-900">{formatRate(averageDamagePerRound)}</dd>
            </div>
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">Headshot %</dt>
              <dd className="mt-2 flex items-baseline gap-x-8 tabular-nums">
                <span className="text-title font-bold text-gray-900">{headshotPercentage}%</span>
                <span className="text-caption text-gray-600">({headshotCount})</span>
              </dd>
            </div>
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">Kills / round</dt>
              <dd className="mt-2 text-subtitle font-semibold tabular-nums text-gray-900">{formatRate(averageKillsPerRound)}</dd>
            </div>
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">Deaths / round</dt>
              <dd className="mt-2 text-subtitle font-semibold tabular-nums text-gray-900">{formatRate(averageDeathsPerRound)}</dd>
            </div>
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">K / D / A</dt>
              <dd className="mt-2 text-subtitle font-semibold tabular-nums text-gray-900">
                {killCount} / {deathCount} / {assistCount}
              </dd>
            </div>
            {hltvRating2 > 0 && (
              <div>
                <dt className="text-caption uppercase tracking-wide text-gray-600">Rating 2.0</dt>
                <dd className="mt-2 text-subtitle font-semibold tabular-nums text-gray-900">{formatRate(hltvRating2)}</dd>
              </div>
            )}
            {kast > 0 && (
              <div>
                <dt className="text-caption uppercase tracking-wide text-gray-600">KAST</dt>
                <dd className="mt-2 text-subtitle font-semibold tabular-nums text-gray-900">{kast}%</dd>
              </div>
            )}
            {averageTimeToDamage !== null && averageTimeToDamage !== undefined && (
              <div>
                <dt className="text-caption uppercase tracking-wide text-gray-600">Avg time to damage</dt>
                <dd className="mt-2 text-subtitle font-semibold tabular-nums text-gray-900">{Math.round(averageTimeToDamage)}ms</dd>
              </div>
            )}
            {averageTimeToKill !== null && averageTimeToKill !== undefined && (
              <div>
                <dt className="text-caption uppercase tracking-wide text-gray-600">Avg time to kill</dt>
                <dd className="mt-2 text-subtitle font-semibold tabular-nums text-gray-900">{Math.round(averageTimeToKill)}ms</dd>
              </div>
            )}
          </dl>
        </section>

        {/* Band 2: Utility Impact, Multi-Kills & Opening/Objectives */}
        <section
          className="ds-surface grid grid-cols-1 gap-16 p-16 lg:grid-cols-3 lg:gap-0 lg:divide-x lg:divide-gray-300"
          aria-label="Utility, multi-kills, and objectives"
        >
          <div className="lg:pr-16">
            <h2 className="text-body-strong text-gray-900">Utility impact</h2>
            <dl className="mt-10 grid grid-cols-2 gap-x-12 gap-y-8 text-caption">
              <div>
                <dt className="text-gray-600">Avg blind time</dt>
                <dd className="mt-2 text-body font-semibold tabular-nums text-gray-900">{averageBlindTime}s</dd>
              </div>
              <div>
                <dt className="text-gray-600">Enemies flashed</dt>
                <dd className="mt-2 text-body font-semibold tabular-nums text-gray-900">{averageEnemiesFlashed}</dd>
              </div>
              <div>
                <dt className="text-gray-600">Avg HE damage</dt>
                <dd className="mt-2 text-body font-semibold tabular-nums text-gray-900">{averageHeGrenadeDamage}</dd>
              </div>
              <div>
                <dt className="text-gray-600">Avg smokes / match</dt>
                <dd className="mt-2 text-body font-semibold tabular-nums text-gray-900">{averageSmokesThrownPerMatch}</dd>
              </div>
            </dl>
          </div>

          <div className="border-t border-gray-300 pt-12 lg:border-t-0 lg:px-16 lg:pt-0">
            <h2 className="text-body-strong text-gray-900">Multi-kills</h2>
            <dl className="mt-10 grid grid-cols-5 gap-8 text-center">
              {multiKills.map((item) => (
                <div key={item.label} className="rounded-6 bg-gray-75 px-6 py-8">
                  <dt className="text-caption font-semibold text-gray-600">{item.label}</dt>
                  <dd className={`mt-4 text-subtitle tabular-nums ${item.count > 0 ? 'font-bold text-gray-900' : 'text-gray-500'}`}>
                    {item.count}
                  </dd>
                </div>
              ))}
            </dl>
          </div>

          <div className="border-t border-gray-300 pt-12 lg:border-t-0 lg:pl-16 lg:pt-0">
            <h2 className="text-body-strong text-gray-900">Opening duels &amp; objectives</h2>
            <dl className="mt-10 grid grid-cols-2 gap-x-12 gap-y-8 text-caption">
              <div>
                <dt className="text-gray-600">Opening win rate</dt>
                <dd className="mt-2 text-body font-semibold tabular-nums text-gray-900">{openingDuelsStats.successPercentage}%</dd>
              </div>
              <div>
                <dt className="text-gray-600">Best opening weapon</dt>
                <dd className="mt-2 flex items-center text-body font-semibold text-gray-900">
                  {BestWeaponIcon ? <BestWeaponIcon className="h-20" /> : '—'}
                </dd>
              </div>
              <div>
                <dt className="text-gray-600">Bombs planted</dt>
                <dd className="mt-2 text-body font-semibold tabular-nums text-gray-900">{bombPlantedCount}</dd>
              </div>
              <div>
                <dt className="text-gray-600">Bombs defused</dt>
                <dd className="mt-2 text-body font-semibold tabular-nums text-gray-900">{bombDefusedCount}</dd>
              </div>
            </dl>
          </div>
        </section>

        {/* Clutches rendered only when clutch records exist in the local library */}
        {clutches.length > 0 && (
          <div>
            <PlayerClutches />
          </div>
        )}

        {/* Band 3: Recent Matches + Persistent Player Notes side-by-side */}
        <div className="grid grid-cols-1 gap-16 lg:grid-cols-[minmax(0,1.4fr)_minmax(280px,1fr)]">
          <section className="ds-surface flex flex-col gap-y-12 p-16" aria-label="Recent matches">
            <div className="flex items-baseline justify-between gap-8">
              <h2 className="text-subtitle text-gray-900">Recent matches</h2>
              <span className="text-caption tabular-nums text-gray-600">
                {lastMatches.length} {lastMatches.length === 1 ? 'match' : 'matches'}
              </span>
            </div>
            {lastMatches.length === 0 ? (
              <p className="text-gray-700">No recorded matches for the current filters.</p>
            ) : (
              <div className="flex flex-wrap gap-12">
                {lastMatches.map((match) => (
                  <div
                    key={match.checksum}
                    className="rounded-6 border border-gray-300 bg-gray-75 p-8 transition-colors hover:border-gray-400 hover:bg-gray-200"
                  >
                    <LastMatch match={match} />
                  </div>
                ))}
              </div>
            )}
          </section>

          <section className="ds-surface flex flex-col gap-y-10 p-16" aria-label="Player notes">
            <div>
              <h2 className="text-subtitle text-gray-900">Player notes</h2>
              <p className="mt-2 text-caption text-gray-600">Saved locally in SQLite when focus leaves the editor.</p>
            </div>
            <div className="min-h-[128px] w-full">
              <PlayerCommentInput />
            </div>
          </section>
        </div>
      </div>
    </Content>
  );
}
