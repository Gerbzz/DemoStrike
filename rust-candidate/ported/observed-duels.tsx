import React, { useState } from 'react';
import { Link } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { useSourceMatch } from './match-loader';
import type { ObservedDuelEvent } from './match-data';
import { IconArrowRight } from './ds-icons';

export function PlayersDuelsMatrix() {
  const detail = useSourceMatch();
  const [roundFilter, setRoundFilter] = useState('all');
  const [selectedPair, setSelectedPair] = useState<string | null>(null);
  const available = detail.observedDuels !== null;
  const filteredEvents = (events: ObservedDuelEvent[]) =>
    roundFilter === 'all' ? events : events.filter((event) => String(event.roundNumber) === roundFilter);
  const players = detail.players;
  const name = (steamid: string) => players.find((player) => player.steamid === steamid)?.name ?? steamid;
  const pairKey = (attacker: string, victim: string) => `${attacker}:${victim}`;
  const pairByKey = new Map((detail.observedDuels ?? []).map((pair) => [pairKey(pair.attackerSteamid, pair.victimSteamid), pair]));
  const pairEvents = selectedPair === null ? [] : filteredEvents(pairByKey.get(selectedPair)?.events ?? []);
  const selectedPairPlayers = selectedPair === null ? null : (() => {
    const event = pairEvents[0]?.death;
    return event ? { attacker: name(event.attackerSteamid!), victim: name(event.victimSteamid) } : null;
  })();

  return (
    <Content>
      <div className="flex flex-wrap items-end justify-between gap-12">
        <div>
          <h1 className="text-title text-gray-900">Recorded duels</h1>
          <p className="mt-4 max-w-[740px] text-gray-700">
            Rows represent attackers and columns represent victims. Select any non-zero cell to inspect the underlying round eliminations.
          </p>
        </div>
        <label className="flex items-center gap-8 text-caption font-semibold uppercase tracking-wide text-gray-600">
          Round
          <select
            aria-label="Round filter"
            className="rounded-4 border border-gray-400 bg-gray-75 px-8 py-6 text-body font-normal"
            value={roundFilter}
            onChange={(event) => {
              setRoundFilter(event.target.value);
              setSelectedPair(null);
            }}
          >
            <option value="all">All recorded rounds</option>
            {detail.rounds.map((round) => (
              <option key={round.roundNumber} value={round.roundNumber}>Round {round.roundNumber}</option>
            ))}
          </select>
        </label>
      </div>

      {!available ? (
        <p className="ds-surface mt-16 p-16 text-gray-700" role="status">
          Ordered death events were not recorded in this import.
        </p>
      ) : players.length === 0 ? (
        <p className="ds-surface mt-16 p-16 text-gray-700" role="status">No players were recorded for this match.</p>
      ) : (
        <section className="mt-16" aria-label="Observed duel matrix">
          <div className="max-w-full overflow-x-auto rounded-8 border border-gray-300 bg-gray-100">
            <table className="w-full min-w-max border-collapse text-body">
              <caption className="sr-only">Opposing-side death events by attacker and victim</caption>
              <thead>
                <tr>
                  <th scope="col" className="sticky left-0 border-b border-r border-gray-300 bg-gray-100 px-12 py-8 text-left">
                    Attacker / victim
                  </th>
                  {players.map((player) => (
                    <th scope="col" key={player.steamid} title={player.name} className="max-w-[116px] border-b border-gray-300 px-8 py-8 text-center">
                      <span className="block truncate">{player.name}</span>
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {players.map((attacker) => (
                  <tr key={attacker.steamid} className="border-t border-gray-300">
                    <th scope="row" title={attacker.name} className="sticky left-0 max-w-[160px] border-r border-gray-300 bg-gray-100 px-12 py-8 text-left font-medium text-gray-900">
                      <span className="block truncate">{attacker.name}</span>
                    </th>
                    {players.map((victim) => {
                      const pair = pairKey(attacker.steamid, victim.steamid);
                      const count = filteredEvents(pairByKey.get(pair)?.events ?? []).length;
                      const isSel = selectedPair === pair;
                      return (
                        <td key={victim.steamid} className="min-w-[68px] px-4 py-4 text-center tabular-nums">
                          <button
                            type="button"
                            disabled={count === 0}
                            onClick={() => setSelectedPair(pair)}
                            aria-label={`${attacker.name} eliminated ${victim.name}: ${count}`}
                            aria-pressed={isSel}
                            className={`w-full rounded-4 px-8 py-4 transition-colors ${
                              isSel
                                ? 'ds-selected-row font-semibold text-gray-900'
                                : count > 0
                                  ? 'ds-link cursor-pointer hover:bg-gray-200'
                                  : 'cursor-default text-gray-500'
                            }`}
                          >
                            {count}
                          </button>
                        </td>
                      );
                    })}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="mt-8 text-caption text-gray-600">
            Self deaths and same-side eliminations are excluded. Full round timelines are available under Rounds.
          </p>
        </section>
      )}

      {selectedPair !== null && (
        <section className="ds-surface mt-20 p-16" aria-label="Selected duel events">
          <h2 className="flex items-center gap-8 text-subtitle text-gray-900">
            {selectedPairPlayers ? (
              <>
                <span>{selectedPairPlayers.attacker}</span>
                <IconArrowRight size={16} />
                <span>{selectedPairPlayers.victim}</span>
              </>
            ) : (
              'Selected duel'
            )}
          </h2>
          {pairEvents.length === 0 ? (
            <p className="mt-8 text-gray-700" role="status">No observed duels in this round filter.</p>
          ) : (
            <ol className="mt-8 divide-y divide-gray-300">
              {pairEvents.map(({ death, roundNumber }) => (
                <li key={death.sourceIndex} className="flex flex-wrap items-center gap-x-12 gap-y-4 py-8">
                  <Link className="ds-link text-body-strong" to={`../rounds/${roundNumber}`} relative="path">
                    Round {roundNumber}
                  </Link>
                  <span className="ds-mono text-caption text-gray-800">Tick {death.tick}</span>
                  <span className="ds-pill text-caption">{death.weapon ?? '—'}</span>
                  {death.assisterSteamid && (
                    <span className="text-caption text-gray-700">Assist: {name(death.assisterSteamid)}</span>
                  )}
                </li>
              ))}
            </ol>
          )}
        </section>
      )}
    </Content>
  );
}
