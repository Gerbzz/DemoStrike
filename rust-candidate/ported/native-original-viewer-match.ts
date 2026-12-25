import { useMemo } from 'react';
import { Game, TeamNumber } from 'csdm/common/types/counter-strike';
import type { Match } from 'csdm/common/types/match';
import type { Round } from 'csdm/common/types/round';
import type { MatchDetail, RecordedRound, ViewerRoundMeta } from './match-data';
import { matchRouteKey } from './match-data';
import { useOptionalResolvedMatch, useSourceMatch } from './match-loader';

export function nativeSide(side: string | null): TeamNumber {
  if (side === 'CT') return TeamNumber.CT;
  if (side === 'T' || side === 'TERRORIST') return TeamNumber.T;
  return TeamNumber.UNASSIGNED;
}

function scoreBefore(detail: MatchDetail, number: number, letter: 'A' | 'B'): number {
  let score = 0;
  for (const round of detail.rounds) {
    if (round.roundNumber >= number) break;
    const side = letter === 'A' ? round.teamASide : round.teamBSide;
    if (!side || !round.winner) return Number.NaN;
    if (side === round.winner) score++;
  }
  return score;
}

export function originalRound(detail: MatchDetail, recorded: RecordedRound, meta?: ViewerRoundMeta): Round {
  const start = meta?.startTick ?? recorded.startTick ?? 0;
  const end = meta?.endTick ?? recorded.endTick ?? start;
  return {
    number: recorded.roundNumber,
    startTick: start,
    freezetimeEndTick: recorded.freezeEndTick ?? start,
    endTick: end,
    endOfficiallyTick: end,
    teamASide: nativeSide(recorded.teamASide),
    teamBSide: nativeSide(recorded.teamBSide),
    teamAScore: scoreBefore(detail, recorded.roundNumber, 'A'),
    teamBScore: scoreBefore(detail, recorded.roundNumber, 'B'),
    winnerSide: recorded.winner ? nativeSide(recorded.winner) : null,
  } as Round;
}

// Supplies the typed Match model consumed by Viewer2D, RoundsBar, playback
// controls, and upstream match analysis hooks.
export function useCurrentMatch(): Match {
  const detail = useSourceMatch();
  const resolved = useOptionalResolvedMatch();
  return useMemo(() => {
    const baseRounds = detail.rounds.map((round) => originalRound(detail, round));
    if (resolved?.csdmMatch) {
      return {
        ...(resolved.csdmMatch as unknown as Match),
        checksum: resolved.canonicalChecksum || matchRouteKey(detail.summary.id),
        demoFilePath: detail.summary.demoFilePath ?? resolved.csdmMatch.demoFilePath ?? '',
        game: Game.CS2,
        mapName: detail.summary.mapName,
        tickrate: detail.summary.tickRate ?? resolved.csdmMatch.tickrate ?? 64,
        rounds: baseRounds,
      } as Match;
    }
    return {
      checksum: matchRouteKey(detail.summary.id),
      demoFilePath: detail.summary.demoFilePath ?? '',
      game: Game.CS2,
      mapName: detail.summary.mapName,
      tickrate: detail.summary.tickRate ?? 64,
      rounds: baseRounds,
      teamA: { name: 'Team A' },
      teamB: { name: 'Team B' },
    } as Match;
  }, [detail, resolved]);
}
