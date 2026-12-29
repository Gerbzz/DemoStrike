import React, { useMemo } from 'react';
import { Link } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { useResolvedMatch } from './match-loader';
import type { CsdmTeamEconomyStats } from './csdm-types';

const ECONOMY_TIERS: {
  label: string;
  totalKey: keyof CsdmTeamEconomyStats;
  wonKey: keyof CsdmTeamEconomyStats;
  lostKey: keyof CsdmTeamEconomyStats;
}[] = [
  { label: 'Pistol', totalKey: 'pistolCount', wonKey: 'pistolWonCount', lostKey: 'pistolLostCount' },
  { label: 'Eco (<$5k)', totalKey: 'ecoCount', wonKey: 'ecoWonCount', lostKey: 'ecoLostCount' },
  { label: 'Semi-buy', totalKey: 'semiCount', wonKey: 'semiWonCount', lostKey: 'semiLostCount' },
  { label: 'Force-buy', totalKey: 'forceBuyCount', wonKey: 'forceBuyWonCount', lostKey: 'forceBuyLostCount' },
  { label: 'Full buy (>=$20k)', totalKey: 'fullCount', wonKey: 'fullWonCount', lostKey: 'fullLostCount' },
];

function sideLabel(side: number): string {
  if (side === 3) return 'CT';
  if (side === 2) return 'T';
  return '—';
}

export function Economy() {
  const { csdmMatch } = useResolvedMatch();
  const { teamA, teamB, rounds, teamsEconomyStats, grenadeBuys, economyRecorded } = csdmMatch;

  const maxEquip = useMemo(() => {
    let max = 25000;
    for (const r of rounds) {
      max = Math.max(max, r.teamAEquipmentValue, r.teamBEquipmentValue);
    }
    return max;
  }, [rounds]);

  const maxDelta = useMemo(() => {
    let max = 5000;
    for (const r of rounds) {
      max = Math.max(max, Math.abs(r.teamAEquipmentValue - r.teamBEquipmentValue));
    }
    return max;
  }, [rounds]);

  const statsByTeam = useMemo(
    () => new Map(teamsEconomyStats.map((s) => [s.teamName, s])),
    [teamsEconomyStats],
  );

  return (
    <Content>
      <div className="mb-16">
        <h1 className="text-title text-gray-900">Match economy</h1>
        <p className="mt-4 max-w-[760px] text-gray-700">
          Freeze-end team equipment values, round economy advantage, buy-tier win rates, and utility purchases versus throws.
        </p>
      </div>

      {!economyRecorded ? (
        <div role="status" className="ds-surface p-20 text-gray-700">
          <h2 className="text-subtitle text-gray-900">Freeze-end economy not recorded</h2>
          <p className="mt-8 max-w-[660px]">
            Equipment values and item purchases were not included in this import. Re-import the demo to populate round equipment bars and buy classifications.
          </p>
        </div>
      ) : (
        <div className="flex flex-col gap-24">
          <section aria-label="Round equipment values" className="ds-surface p-16">
            <div className="mb-12 flex flex-wrap items-center justify-between gap-8">
              <h2 className="text-subtitle text-gray-900">Team equipment value by round</h2>
              <div className="flex items-center gap-16 text-caption text-gray-800">
                <span className="flex items-center gap-6">
                  <span className="inline-block h-10 w-10 rounded-full" style={{ backgroundColor: 'var(--color-ct)' }} />
                  {teamA.name}
                </span>
                <span className="flex items-center gap-6">
                  <span className="inline-block h-10 w-10 rounded-full" style={{ backgroundColor: 'var(--color-terro)' }} />
                  {teamB.name}
                </span>
              </div>
            </div>
            <div className="flex flex-col gap-8">
              {rounds.map((r) => {
                const aPct = Math.round((r.teamAEquipmentValue / maxEquip) * 100);
                const bPct = Math.round((r.teamBEquipmentValue / maxEquip) * 100);
                const delta = r.teamAEquipmentValue - r.teamBEquipmentValue;
                const deltaPct = Math.min(50, Math.round((Math.abs(delta) / maxDelta) * 50));
                return (
                  <div
                    key={r.number}
                    className="grid grid-cols-1 items-center gap-10 border-t border-gray-300 pt-8 first:border-t-0 first:pt-0 lg:grid-cols-[100px_1fr_170px_140px]"
                  >
                    <div className="flex items-center gap-6">
                      <Link to={`../rounds/${r.number}`} relative="path" className="ds-link text-body-strong tabular-nums">
                        R{r.number}
                      </Link>
                      <span className="truncate text-caption text-gray-700">
                        {r.winnerTeamName ? r.winnerTeamName : ''}
                      </span>
                    </div>

                    <div className="flex flex-col gap-4">
                      <div className="flex items-center gap-8">
                        <span className="min-w-[118px] shrink-0 whitespace-nowrap text-caption text-gray-700">
                          {sideLabel(r.teamASide)} · {r.teamAEconomyType}
                        </span>
                        <div className="h-[10px] flex-1 overflow-hidden rounded bg-gray-200">
                          <div className="h-full" style={{ width: `${aPct}%`, backgroundColor: 'var(--color-ct)' }} />
                        </div>
                        <span className="w-[74px] text-right text-caption tabular-nums text-gray-900">
                          ${r.teamAEquipmentValue.toLocaleString()}
                        </span>
                      </div>
                      <div className="flex items-center gap-8">
                        <span className="min-w-[118px] shrink-0 whitespace-nowrap text-caption text-gray-700">
                          {sideLabel(r.teamBSide)} · {r.teamBEconomyType}
                        </span>
                        <div className="h-[10px] flex-1 overflow-hidden rounded bg-gray-200">
                          <div className="h-full" style={{ width: `${bPct}%`, backgroundColor: 'var(--color-terro)' }} />
                        </div>
                        <span className="w-[74px] text-right text-caption tabular-nums text-gray-900">
                          ${r.teamBEquipmentValue.toLocaleString()}
                        </span>
                      </div>
                    </div>

                    <div className="flex items-center gap-6" title="Equipment advantage">
                      <div className="relative h-[12px] flex-1 rounded bg-gray-200">
                        <div className="absolute top-0 bottom-0 left-1/2 w-px bg-gray-500" />
                        {delta >= 0 ? (
                          <div
                            className="absolute top-0 bottom-0"
                            style={{ left: '50%', width: `${deltaPct}%`, backgroundColor: 'var(--color-ct)' }}
                          />
                        ) : (
                          <div
                            className="absolute top-0 bottom-0"
                            style={{ left: `${50 - deltaPct}%`, width: `${deltaPct}%`, backgroundColor: 'var(--color-terro)' }}
                          />
                        )}
                      </div>
                    </div>

                    <div
                      className="text-right text-caption font-medium tabular-nums"
                      style={{ color: delta === 0 ? 'var(--ds-text-muted)' : delta > 0 ? 'var(--color-ct)' : 'var(--color-terro)' }}
                    >
                      {delta === 0
                        ? 'Even'
                        : `+$${Math.abs(delta).toLocaleString()} ${delta > 0 ? teamA.name : teamB.name}`}
                    </div>
                  </div>
                );
              })}
            </div>
          </section>

          {teamsEconomyStats.length > 0 && (
            <section aria-label="Economy tier outcomes" className="grid grid-cols-1 gap-16 lg:grid-cols-2">
              {[teamA.name, teamB.name].map((teamName) => {
                const stats = statsByTeam.get(teamName);
                if (!stats) return null;
                return (
                  <div key={teamName} className="overflow-auto rounded-8 border border-gray-300 bg-gray-100">
                    <div className="border-b border-gray-300 bg-gray-75 px-12 py-8 text-body-strong text-gray-900">
                      {teamName} · Buy-tier outcomes
                    </div>
                    <table className="w-full text-left">
                      <thead>
                        <tr>
                          <th className="p-8">Buy tier</th>
                          <th className="p-8 text-right">Rounds</th>
                          <th className="p-8 text-right">Won</th>
                          <th className="p-8 text-right">Lost</th>
                          <th className="p-8 text-right">Win %</th>
                        </tr>
                      </thead>
                      <tbody>
                        {ECONOMY_TIERS.map((tier) => {
                          const total = Number(stats[tier.totalKey] ?? 0);
                          const won = Number(stats[tier.wonKey] ?? 0);
                          const lost = Number(stats[tier.lostKey] ?? 0);
                          return (
                            <tr key={tier.label} className="border-t border-gray-300">
                              <td className="p-8 text-gray-900">{tier.label}</td>
                              <td className="p-8 text-right tabular-nums text-gray-800">{total}</td>
                              <td className="p-8 text-right tabular-nums text-gray-800">{won}</td>
                              <td className="p-8 text-right tabular-nums text-gray-800">{lost}</td>
                              <td className="p-8 text-right tabular-nums text-gray-900">
                                {total > 0 ? `${Math.round((won / total) * 100)}%` : '—'}
                              </td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  </div>
                );
              })}
            </section>
          )}

          {/* Flat section without nested bordered card */}
          <section aria-label="Utility purchases versus throws">
            <h2 className="mb-10 text-subtitle text-gray-900">Utility bought vs thrown</h2>
            {grenadeBuys.length === 0 ? (
              <div className="ds-surface p-16 text-gray-700">
                Item-purchase grenade events were not recorded in this demo import. Thrown utility remains available under the Utility tab.
              </div>
            ) : (
              <div className="overflow-auto rounded-8 border border-gray-300 bg-gray-100">
                <table className="w-full text-left">
                  <thead>
                    <tr>
                      <th className="p-8">Round</th>
                      <th className="p-8">Player</th>
                      <th className="p-8">Utility</th>
                      <th className="p-8 text-right">Bought</th>
                      <th className="p-8 text-right">Thrown</th>
                      <th className="p-8 text-right">Unused</th>
                    </tr>
                  </thead>
                  <tbody>
                    {grenadeBuys.map((row, idx) => (
                      <tr key={`${row.roundNumber}-${row.steamId}-${row.utilityType}-${idx}`} className="border-t border-gray-300">
                        <td className="p-8 tabular-nums text-gray-900">R{row.roundNumber}</td>
                        <td className="p-8 text-gray-900">{row.playerName || row.steamId}</td>
                        <td className="p-8 text-gray-800">{row.utilityType}</td>
                        <td className="p-8 text-right tabular-nums text-gray-800">{row.boughtCount}</td>
                        <td className="p-8 text-right tabular-nums text-gray-800">{row.thrownCount}</td>
                        <td className="p-8 text-right tabular-nums text-gray-900">
                          {Math.max(0, row.boughtCount - row.thrownCount)}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>
        </div>
      )}
    </Content>
  );
}
