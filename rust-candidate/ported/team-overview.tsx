import React from 'react';
import { Content } from 'csdm/ui/components/content';
import { LastMatch } from 'csdm/ui/components/last-match';
import { TeamClutches } from 'csdm/ui/team/overview/team-clutches';
import { useTeam } from 'csdm/ui/team/use-team';

function formatRate(value: number): string {
  return Number.isFinite(value) ? String(value) : '—';
}

// Structured studio Team Overview matching Match Overview's calm visual hierarchy:
// consolidates fragmented bordered panels into 3 scannable studio bands and omits empty zero-only widgets.
export function TeamOverview() {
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
    oneKillCount,
    twoKillCount,
    threeKillCount,
    fourKillCount,
    fiveKillCount,
    bombPlantedCount,
    bombDefusedCount,
    clutches,
    lastMatches,
  } = useTeam();

  const winRatio = matchCount > 0 ? Math.round((wonMatchCount / matchCount) * 100) : 0;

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
        {/* Band 1: Team Match Record & Primary Combat Summary */}
        <section className="ds-surface flex flex-wrap gap-20 p-20" aria-label="Team combat summary">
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
          </dl>
        </section>

        {/* Band 2: Multi-Kills & Bomb Objectives */}
        <section
          className="ds-surface grid grid-cols-1 gap-16 p-16 lg:grid-cols-[minmax(0,1.5fr)_minmax(240px,1fr)] lg:gap-0 lg:divide-x lg:divide-gray-300"
          aria-label="Multi-kills and objectives"
        >
          <div className="lg:pr-16">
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
            <h2 className="text-body-strong text-gray-900">Bomb objectives</h2>
            <dl className="mt-10 grid grid-cols-2 gap-12 text-caption">
              <div className="rounded-6 bg-gray-75 px-12 py-8">
                <dt className="text-gray-600">Bombs planted</dt>
                <dd className="mt-4 text-subtitle font-semibold tabular-nums text-gray-900">{bombPlantedCount}</dd>
              </div>
              <div className="rounded-6 bg-gray-75 px-12 py-8">
                <dt className="text-gray-600">Bombs defused</dt>
                <dd className="mt-4 text-subtitle font-semibold tabular-nums text-gray-900">{bombDefusedCount}</dd>
              </div>
            </dl>
          </div>
        </section>

        {/* Clutches rendered only when clutch records exist in the local library */}
        {clutches.length > 0 && (
          <div>
            <TeamClutches />
          </div>
        )}

        {/* Band 3: Recent Matches */}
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
      </div>
    </Content>
  );
}
