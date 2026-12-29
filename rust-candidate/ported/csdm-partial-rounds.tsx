import React from 'react';
import { Link, useParams } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import type { MatchDetail, RecordedRound, RoundDeath, RoundHurt } from './match-data';
import { useOptionalResolvedMatch, useSourceMatch } from './match-loader';
import { IconArrowRight } from './ds-icons';

const knownSide = (side: string | null) => (side === 'CT' || side === 'T' ? side : null);
const recorded = (value: number | string | null) => (value === null ? '—' : value);

const roundReasonLabels: Record<string, string> = {
  t_killed: 'All T eliminated',
  ct_killed: 'All CT eliminated',
  bomb_defused: 'Bomb defused',
  bomb_exploded: 'Bomb exploded',
  time_ran_out: 'Time expired',
  ct_surrender: 'CT surrendered',
  t_surrender: 'T surrendered',
};

const roundReason = (reason: string | null) => (reason === null ? '—' : roundReasonLabels[reason] ?? reason);

function RoundsHistory({ rounds }: { rounds: RecordedRound[] }) {
  return (
    <section aria-label="Round history" className="ds-surface mt-16 p-16">
      <h2 className="text-subtitle text-gray-900">Round history</h2>
      <p className="mt-4 text-caption text-gray-700">
        Select any round number to inspect its full timeline, eliminations, and damage breakdown.
      </p>
      <div className="mt-12 max-w-full overflow-x-auto pb-4">
        <div
          className="grid w-max grid-flow-col grid-rows-[32px_repeat(2,34px)] gap-px border border-gray-300 bg-gray-300"
          style={{ gridTemplateColumns: `76px repeat(${rounds.length}, 46px)` }}
        >
          <div className="flex items-center bg-gray-100 px-8 text-caption font-semibold text-gray-800">Round</div>
          <div className="flex items-center bg-gray-100 px-8 text-caption font-semibold text-ct">CT</div>
          <div className="flex items-center bg-gray-100 px-8 text-caption font-semibold text-terro">T</div>
          {rounds.map((round) => (
            <React.Fragment key={round.roundNumber}>
              <Link
                className="ds-link ds-mono flex items-center justify-center bg-gray-50 text-caption hover:bg-gray-200"
                to={String(round.roundNumber)}
                aria-label={`Open round ${round.roundNumber}`}
              >
                {round.roundNumber}
              </Link>
              <div
                className="flex items-center justify-center bg-gray-50 font-semibold text-ct"
                aria-label={knownSide(round.winner) === 'CT' ? 'CT won' : undefined}
              >
                {knownSide(round.winner) === 'CT' ? 'W' : null}
              </div>
              <div
                className="flex items-center justify-center bg-gray-50 font-semibold text-terro"
                aria-label={knownSide(round.winner) === 'T' ? 'T won' : undefined}
              >
                {knownSide(round.winner) === 'T' ? 'W' : null}
              </div>
            </React.Fragment>
          ))}
        </div>
      </div>
    </section>
  );
}

function playerLabel(detail: MatchDetail, steamid: string | null) {
  if (steamid === null) return 'Unknown player';
  const player = detail.players.find((item) => item.steamid === steamid);
  return player ? player.name : steamid;
}

function DeathEntry({ death, detail }: { death: RoundDeath; detail: MatchDetail }) {
  const attacker = playerLabel(detail, death.attackerSteamid);
  const victim = playerLabel(detail, death.victimSteamid);
  return (
    <li className="grid grid-cols-[minmax(76px,auto)_1fr] items-center gap-x-12 border-t border-gray-300 py-8 first:border-t-0">
      <span className="ds-mono text-caption text-gray-700">Tick {death.tick}</span>
      <span className="flex flex-wrap items-center gap-x-6 break-words text-gray-900">
        <span>
          <strong>{attacker}</strong>
          {knownSide(death.attackerSide) && <span className="ml-4 text-caption text-gray-700">({death.attackerSide})</span>}
        </span>
        <IconArrowRight size={13} className="text-gray-600" />
        <span>
          <strong>{victim}</strong>
          {knownSide(death.victimSide) && <span className="ml-4 text-caption text-gray-700">({death.victimSide})</span>}
        </span>
        {death.weapon && <span className="ds-pill text-caption">{death.weapon}</span>}
        {death.assisterSteamid && (
          <span className="text-caption text-gray-700">assist: {playerLabel(detail, death.assisterSteamid)}</span>
        )}
      </span>
    </li>
  );
}

function HurtEntry({ hurt, detail }: { hurt: RoundHurt; detail: MatchDetail }) {
  return (
    <li className="grid grid-cols-[minmax(76px,auto)_1fr] items-center gap-x-12 border-t border-gray-300 py-8 first:border-t-0">
      <span className="ds-mono text-caption text-gray-700">Tick {hurt.tick}</span>
      <span className="flex flex-wrap items-center gap-x-6 break-words text-gray-900">
        <span>
          {playerLabel(detail, hurt.attackerSteamid)}
          {knownSide(hurt.attackerSide) && <span className="ml-4 text-caption text-gray-700">({hurt.attackerSide})</span>}
        </span>
        <IconArrowRight size={13} className="text-gray-600" />
        <span>
          {playerLabel(detail, hurt.victimSteamid)}
          {knownSide(hurt.victimSide) && <span className="ml-4 text-caption text-gray-700">({hurt.victimSide})</span>}
        </span>
        <span className="tabular-nums font-medium">
          {hurt.effectiveDamage === null ? '—' : `${hurt.effectiveDamage} effective HP`}
        </span>
        <span className="text-caption tabular-nums text-gray-700">{hurt.rawDamage} raw</span>
        <span className="text-caption text-gray-700">{hurt.weapon ?? '—'}</span>
      </span>
    </li>
  );
}

function RoundEntry({
  round,
  detail,
  expanded,
  teamAName,
  teamBName,
}: {
  round: RecordedRound;
  detail: MatchDetail;
  expanded: boolean;
  teamAName: string;
  teamBName: string;
}) {
  const winner = knownSide(round.winner);
  return (
    <details className="border-b border-gray-300 py-12 last:border-b-0" open={expanded || undefined}>
      <summary className="flex cursor-pointer flex-wrap items-center gap-x-16 gap-y-4">
        <span className="min-w-[82px] text-body-strong text-gray-900">Round {round.roundNumber}</span>
        <span className={`min-w-[78px] font-medium ${winner === 'CT' ? 'text-ct' : winner === 'T' ? 'text-terro' : 'text-gray-700'}`}>
          {winner ? `${winner} win` : 'No winner'}
        </span>
        <span className="text-gray-700">{roundReason(round.endReason)}</span>
        <span className="ds-mono ml-auto text-caption text-gray-700">
          {round.startTick ?? '—'}–{round.endTick ?? '—'} ticks
        </span>
      </summary>

      <div className="mt-12 ml-12 grid gap-16 border-l border-gray-300 pl-16 lg:grid-cols-[minmax(250px,1fr)_minmax(300px,2fr)]">
        <dl className="grid grid-cols-2 content-start gap-x-12 gap-y-8 text-caption">
          <div><dt className="text-gray-600">Start tick</dt><dd className="ds-mono text-gray-900">{recorded(round.startTick)}</dd></div>
          <div><dt className="text-gray-600">Freeze end tick</dt><dd className="ds-mono text-gray-900">{recorded(round.freezeEndTick)}</dd></div>
          <div><dt className="text-gray-600">End tick</dt><dd className="ds-mono text-gray-900">{recorded(round.endTick)}</dd></div>
          <div><dt className="text-gray-600">End reason</dt><dd className="text-gray-900">{roundReason(round.endReason)}</dd></div>
          <div><dt className="text-gray-600">{teamAName} side</dt><dd className="text-gray-900">{round.teamASide ?? '—'}</dd></div>
          <div><dt className="text-gray-600">{teamBName} side</dt><dd className="text-gray-900">{round.teamBSide ?? '—'}</dd></div>
          <div><dt className="text-gray-600">CT equipment</dt><dd className="tabular-nums text-gray-900">{recorded(round.ctEquipValue)}</dd></div>
          <div><dt className="text-gray-600">T equipment</dt><dd className="tabular-nums text-gray-900">{recorded(round.tEquipValue)}</dd></div>
          <div><dt className="text-gray-600">Observed CT / T</dt><dd className="tabular-nums text-gray-900">{round.combat ? `${round.combat.ctPlayers} / ${round.combat.tPlayers}` : '—'}</dd></div>
          <div><dt className="text-gray-600">Enemy eliminations</dt><dd className="tabular-nums text-gray-900">{recorded(round.combat?.enemyKills ?? null)}</dd></div>
        </dl>

        <div>
          <h3 className="text-body-strong text-gray-900">Recorded death events</h3>
          {round.deaths === null ? (
            <p className="mt-4 text-gray-700">Ordered death events were not recorded for this import.</p>
          ) : round.deaths.length === 0 ? (
            <p className="mt-4 text-gray-700">No deaths recorded in this round.</p>
          ) : (
            <ol className="mt-8">{round.deaths.map((death) => <DeathEntry key={death.sourceIndex} death={death} detail={detail} />)}</ol>
          )}
        </div>
      </div>

      {expanded && (
        <section className="mt-16 ml-12 border-l border-gray-300 pl-16" aria-label="Round raw damage">
          <h3 className="text-body-strong text-gray-900">Recorded damage events</h3>
          <p className="mt-4 text-caption text-gray-700">
            Effective HP reflects actual health removed; raw damage may include overkill.
          </p>
          {round.hurts === null ? (
            <p className="mt-8 text-gray-700">Ordered damage events were not recorded for this import.</p>
          ) : round.hurts.length === 0 ? (
            <p className="mt-8 text-gray-700">No damage events recorded in this round.</p>
          ) : (
            <ol className="mt-8">{round.hurts.map((hurt) => <HurtEntry key={hurt.sourceIndex} hurt={hurt} detail={detail} />)}</ol>
          )}
        </section>
      )}
    </details>
  );
}

export function Rounds() {
  const detail = useSourceMatch();
  const resolved = useOptionalResolvedMatch();
  const teamAName = resolved?.csdmMatch.teamA.name || 'Team A';
  const teamBName = resolved?.csdmMatch.teamB.name || 'Team B';
  const { number } = useParams();
  const selected = number === undefined ? null : detail.rounds.find((round) => String(round.roundNumber) === number);

  if (number !== undefined && !selected) {
    return (
      <Content>
        <div className="ds-surface max-w-[520px] p-20" role="alert">
          <p className="text-body-strong text-gray-900">Round {number} is not recorded in this library.</p>
          <Link to=".." relative="path" className="ds-btn-secondary mt-12 inline-flex no-underline">All rounds</Link>
        </div>
      </Content>
    );
  }

  const selectedIndex = selected ? detail.rounds.findIndex((round) => round.roundNumber === selected.roundNumber) : -1;

  return (
    <Content>
      <div className="flex flex-wrap items-center justify-between gap-12">
        <h1 className="text-title text-gray-900">{selected ? `Round ${selected.roundNumber}` : 'Recorded rounds'}</h1>
        {selected && (
          <nav aria-label="Round navigation" className="flex flex-wrap items-center gap-8">
            {selectedIndex > 0 && (
              <Link to={'../' + detail.rounds[selectedIndex - 1].roundNumber} relative="path" className="ds-btn-secondary no-underline">
                Previous round
              </Link>
            )}
            <Link to=".." relative="path" className="ds-btn-secondary no-underline">All rounds</Link>
            {selectedIndex < detail.rounds.length - 1 && (
              <Link to={'../' + detail.rounds[selectedIndex + 1].roundNumber} relative="path" className="ds-btn-secondary no-underline">
                Next round
              </Link>
            )}
          </nav>
        )}
      </div>
      <p className="mt-4 max-w-[740px] text-gray-700">
        Recorded round winners, tick bounds, equipment values, and ordered combat logs.
      </p>

      {detail.rounds.length === 0 ? (
        <p className="mt-16 text-gray-700" role="status">No rounds were recorded for this match.</p>
      ) : (
        <>
          {!selected && <RoundsHistory rounds={detail.rounds} />}
          <section className="mt-16" aria-label="Round entries">
            <h2 className="text-subtitle text-gray-900">{selected ? 'Round details' : 'Round by round'}</h2>
            <div className="ds-surface mt-10 px-16 py-4">
              {(selected ? [selected] : detail.rounds).map((round) => (
                <RoundEntry
                  key={round.roundNumber}
                  round={round}
                  detail={detail}
                  expanded={Boolean(selected)}
                  teamAName={teamAName}
                  teamBName={teamBName}
                />
              ))}
            </div>
          </section>
        </>
      )}
    </Content>
  );
}

export const Round = Rounds;
