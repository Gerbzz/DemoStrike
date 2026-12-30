import React, { createContext, useContext, useEffect, useMemo, useState } from 'react';
import { Link, Outlet, useParams } from 'react-router';
import { CenteredContent } from 'csdm/ui/components/content';
import { TabLinks } from 'csdm/ui/components/tabs/tab-links';
import { TabLink } from 'csdm/ui/components/tabs/tab-link';
import { describe, invoke, libraryPathKey, matchIdFromRoute, matchRouteKey } from './match-data';
import type { MatchDetail } from './match-data';
import type { CsdmMatch, ResolvedSourceMatch } from './csdm-types';

const MatchContext = createContext<MatchDetail | null>(null);
const ResolvedMatchContext = createContext<ResolvedSourceMatch | null>(null);

export function useSourceMatch(): MatchDetail {
  const detail = useContext(MatchContext);
  if (!detail) throw new Error('A local match detail is required for this route.');
  return detail;
}

export function useOptionalResolvedMatch(): ResolvedSourceMatch | null {
  return useContext(ResolvedMatchContext);
}

export function useResolvedMatch(): ResolvedSourceMatch {
  const resolved = useContext(ResolvedMatchContext);
  if (!resolved) throw new Error('A resolved match context is required for this route.');
  return resolved;
}

function fallbackCsdmMatchFromDetail(detail: MatchDetail, routeChecksum: string): CsdmMatch {
  const checksum = detail.summary.sourceSha256 || routeChecksum || matchRouteKey(detail.summary.id);
  const tickrate = detail.summary.tickRate && detail.summary.tickRate > 0 ? detail.summary.tickRate : 64;
  const nameBySteam = new Map(detail.players.map((p) => [p.steamid, p.name]));
  const teamBySteam = new Map(detail.players.map((p) => [p.steamid, p.combat?.stableTeam === 'B' ? 'Team B' : 'Team A']));
  const sideNum = (s: string | null) => (s === 'CT' ? 3 : s === 'T' || s === 'TERRORIST' ? 2 : 0);

  const kills = detail.rounds.flatMap((round) =>
    (round.deaths ?? []).map((d) => ({
      id: `${round.roundNumber}-${d.sourceIndex}`,
      matchChecksum: checksum,
      tick: d.tick,
      frame: d.tick,
      roundNumber: round.roundNumber,
      weaponType: 'unknown',
      weaponName: d.weapon ?? 'world',
      killerName: d.attackerSteamid ? (nameBySteam.get(d.attackerSteamid) ?? d.attackerSteamid) : 'World',
      killerSide: sideNum(d.attackerSide),
      killerTeamName: d.attackerSteamid ? (teamBySteam.get(d.attackerSteamid) ?? '') : '',
      victimName: nameBySteam.get(d.victimSteamid) ?? d.victimSteamid,
      victimSide: sideNum(d.victimSide),
      victimTeamName: teamBySteam.get(d.victimSteamid) ?? '',
      assisterName: d.assisterSteamid ? (nameBySteam.get(d.assisterSteamid) ?? d.assisterSteamid) : '',
      assisterSide: 0,
      assisterTeamName: '',
      killerSteamId: d.attackerSteamid ?? '',
      victimSteamId: d.victimSteamid,
      assisterSteamId: d.assisterSteamid ?? '',
      isHeadshot: false,
      penetratedObjects: 0,
      isAssistedFlash: false,
      isKillerControllingBot: false,
      isVictimControllingBot: false,
      isAssisterControllingBot: false,
      killerX: Number.NaN,
      killerY: Number.NaN,
      killerZ: Number.NaN,
      isKillerAirborne: false,
      isKillerBlinded: false,
      victimX: Number.NaN,
      victimY: Number.NaN,
      victimZ: Number.NaN,
      isVictimAirborne: false,
      isVictimBlinded: false,
      isVictimInspectingWeapon: false,
      assisterX: Number.NaN,
      assisterY: Number.NaN,
      assisterZ: Number.NaN,
      isTradeKill: false,
      isTradeDeath: false,
      isThroughSmoke: false,
      isNoScope: false,
      distance: 0,
    })),
  );

  const damages = detail.rounds.flatMap((round) =>
    (round.hurts ?? []).map((h) => ({
      id: `${round.roundNumber}-${h.sourceIndex}`,
      matchChecksum: checksum,
      roundNumber: round.roundNumber,
      tick: h.tick,
      frame: h.tick,
      healthDamage: h.effectiveDamage ?? h.rawDamage,
      armorDamage: Math.max(0, h.rawDamage - (h.effectiveDamage ?? h.rawDamage)),
      victimNewHealth: 0,
      victimNewArmor: 0,
      victimHealth: 100,
      victimArmor: 0,
      isAttackerControllingBot: false,
      isVictimControllingBot: false,
      attackerSide: sideNum(h.attackerSide),
      attackerSteamId: h.attackerSteamid ?? '',
      attackerTeamName: h.attackerSteamid ? (teamBySteam.get(h.attackerSteamid) ?? '') : '',
      victimSide: sideNum(h.victimSide),
      victimSteamId: h.victimSteamid,
      victimTeamName: teamBySteam.get(h.victimSteamid) ?? '',
      weaponName: h.weapon ?? 'unknown',
      weaponType: 'unknown',
      hitgroup: 0,
      weaponUniqueId: '',
    })),
  );

  const economyRecorded = detail.rounds.some((r) => r.ctEquipValue !== null || r.tEquipValue !== null);
  let scoreA = 0;
  let scoreB = 0;
  const rounds = detail.rounds.map((r) => {
    const aSide = sideNum(r.teamASide) || 3;
    const bSide = sideNum(r.teamBSide) || (aSide === 3 ? 2 : 3);
    const winSide = sideNum(r.winner);
    if (winSide !== 0) {
      if (winSide === aSide) scoreA += 1;
      else if (winSide === bSide) scoreB += 1;
    }
    const aEquip = aSide === 3 ? (r.ctEquipValue ?? 0) : (r.tEquipValue ?? 0);
    const bEquip = bSide === 3 ? (r.ctEquipValue ?? 0) : (r.tEquipValue ?? 0);
    return {
      id: `${checksum}-${r.roundNumber}`,
      matchChecksum: checksum,
      number: r.roundNumber,
      startTick: r.startTick ?? 0,
      startFrame: r.startTick ?? 0,
      freezeTimeEndTick: r.freezeEndTick ?? r.startTick ?? 0,
      freezeTimeEndFrame: r.freezeEndTick ?? r.startTick ?? 0,
      endTick: r.endTick ?? r.startTick ?? 0,
      endFrame: r.endTick ?? r.startTick ?? 0,
      endOfficiallyTick: r.endTick ?? r.startTick ?? 0,
      endOfficiallyFrame: r.endTick ?? r.startTick ?? 0,
      teamAScore: scoreA,
      teamBScore: scoreB,
      teamASide: aSide,
      teamBSide: bSide,
      teamAStartMoney: 0,
      teamBStartMoney: 0,
      teamAMoneySpent: 0,
      teamBMoneySpent: 0,
      teamAEquipmentValue: aEquip,
      teamBEquipmentValue: bEquip,
      teamAEconomyType: r.roundNumber === 1 || r.roundNumber === 13 ? 'pistol' : 'full',
      teamBEconomyType: r.roundNumber === 1 || r.roundNumber === 13 ? 'pistol' : 'full',
      duration: r.startTick !== null && r.endTick !== null ? Math.max(0, (r.endTick - r.startTick) / tickrate) : 0,
      endReason: 0,
      winnerTeamName: winSide === aSide ? 'Team A' : winSide === bSide ? 'Team B' : '',
      winnerSide: winSide,
      overtimeNumber: 0,
      tagsIds: [],
    };
  });

  return {
    checksum,
    game: 'CS2',
    demoFilePath: detail.summary.demoFilePath ?? '',
    name: detail.summary.fileName,
    source: 'unknown',
    type: 'GOTV',
    mapName: detail.summary.mapName,
    tickCount: detail.summary.durationTicks ?? 0,
    date: detail.summary.importedAt,
    duration: detail.summary.durationTicks && tickrate > 0 ? detail.summary.durationTicks / tickrate : 0,
    tickrate,
    framerate: tickrate,
    serverName: '',
    clientName: '',
    analyzeDate: detail.summary.importedAt,
    gameModeStr: '5v5',
    isRanked: false,
    killCount: kills.length,
    deathCount: kills.length,
    assistCount: kills.filter((k) => Boolean(k.assisterSteamId)).length,
    shotCount: 0,
    comment: '',
    shareCode: '',
    tagIds: [],
    teamA: {
      id: `${checksum}-A`,
      matchChecksum: checksum,
      name: 'Team A',
      letter: 'A',
      score: scoreA || detail.summary.scoreCt,
      scoreFirstHalf: 0,
      scoreSecondHalf: 0,
      currentSide: 3,
    },
    teamB: {
      id: `${checksum}-B`,
      matchChecksum: checksum,
      name: 'Team B',
      letter: 'B',
      score: scoreB || detail.summary.scoreT,
      scoreFirstHalf: 0,
      scoreSecondHalf: 0,
      currentSide: 2,
    },
    teamsEconomyStats: [],
    players: detail.players.map((p, idx) => ({
      id: `${checksum}-${p.steamid}`,
      matchChecksum: checksum,
      steamId: p.steamid,
      index: idx,
      teamName: p.combat?.stableTeam === 'B' ? 'Team B' : 'Team A',
      name: p.name,
      killCount: p.combat?.enemyKills ?? 0,
      deathCount: p.combat?.deaths ?? 0,
      assistCount: p.combat?.enemyAssists ?? 0,
      killDeathRatio: p.combat?.deaths ? (p.combat.enemyKills ?? 0) / p.combat.deaths : (p.combat?.enemyKills ?? 0),
      headshotCount: 0,
      headshotPercentage: 0,
      damageHealth: p.combat?.effectiveEnemyHealthDamage ?? p.combat?.enemyHealthDamage ?? 0,
      damageArmor: 0,
      firstKillCount: 0,
      firstDeathCount: 0,
      mvpCount: 0,
      averageDamagePerRound: detail.rounds.length > 0
        ? (p.combat?.effectiveEnemyHealthDamage ?? p.combat?.enemyHealthDamage ?? 0) / detail.rounds.length
        : 0,
      averageKillsPerRound: detail.rounds.length > 0 ? (p.combat?.enemyKills ?? 0) / detail.rounds.length : 0,
      averageDeathsPerRound: detail.rounds.length > 0 ? (p.combat?.deaths ?? 0) / detail.rounds.length : 0,
      utilityDamagePerRound: 0,
      rankType: 0,
      rank: 0,
      oldRank: 0,
      winsCount: 0,
      bombPlantedCount: 0,
      bombDefusedCount: 0,
      hostageRescuedCount: 0,
      score: 0,
      kast: 0,
      utilityDamage: 0,
      tradeKillCount: 0,
      tradeDeathCount: 0,
      firstTradeKillCount: 0,
      firstTradeDeathCount: 0,
      oneKillCount: 0,
      twoKillCount: 0,
      threeKillCount: 0,
      fourKillCount: 0,
      fiveKillCount: 0,
      hltvRating: 0,
      hltvRating2: 0,
      crosshairShareCode: null,
      color: idx % 5,
      inspectWeaponCount: 0,
    })),
    rounds,
    kills,
    clutches: [],
    bombsPlanted: [],
    bombsDefused: [],
    bombsExploded: [],
    bombsPlantStart: [],
    bombsDefuseStart: [],
    playersFlashed: [],
    shots: [],
    damages,
    blinds: [],
    playersEconomies: [],
    chatMessages: [],
    hostagesPickUpStart: [],
    hostagesPickedUp: [],
    hostagesRescued: [],
    weaponInspections: [],
    chickenDeaths: [],
    grenadeBuys: [],
    shotsRecorded: false,
    economyRecorded,
    positionsRecorded: false,
  };
}

export function MatchLoader() {
  const { checksum } = useParams();
  const matchId = matchIdFromRoute(checksum);
  const selectedLibraryPath = localStorage.getItem(libraryPathKey);
  const [resolved, setResolved] = useState<ResolvedSourceMatch | null>(null);
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading');
  const [error, setError] = useState('');

  useEffect(() => {
    if (!checksum || !checksum.trim()) {
      setStatus('error');
      setError('This match link is missing a checksum or local match ID.');
      return;
    }

    let active = true;
    setResolved(null);
    setStatus('loading');
    setError('');

    const load = async () => {
      try {
        const result = await invoke<ResolvedSourceMatch>('csdm_resolve_source_match', {
          checksum,
          libraryPath: selectedLibraryPath || null,
        });
        if (!active) return;
        setResolved(result);
        setStatus('ready');
      } catch (primaryFailure) {
        if (matchId !== null && selectedLibraryPath) {
          try {
            const detail = await invoke<MatchDetail>('get_match_detail', {
              path: selectedLibraryPath,
              matchId,
            });
            if (!active) return;
            setResolved({
              libraryPath: selectedLibraryPath,
              matchId,
              canonicalChecksum: detail.summary.sourceSha256 || checksum,
              writable: false,
              detail,
              csdmMatch: fallbackCsdmMatchFromDetail(detail, checksum),
            });
            setStatus('ready');
            return;
          } catch (fallbackFailure) {
            if (!active) return;
            setError(describe(fallbackFailure));
            setStatus('error');
            return;
          }
        }
        if (!active) return;
        setError(describe(primaryFailure));
        setStatus('error');
      }
    };

    void load();
    return () => { active = false; };
  }, [checksum, matchId, selectedLibraryPath]);

  const detail = resolved?.detail ?? null;
  const headerScoreLabel = useMemo(() => {
    if (!resolved) return null;
    const { teamA, teamB } = resolved.csdmMatch;
    if (teamA.name && teamB.name && (teamA.name !== 'Team A' || teamB.name !== 'Team B')) {
      return `${teamA.name} ${teamA.score} : ${teamB.score} ${teamB.name}`;
    }
    return null;
  }, [resolved]);

  if (status === 'loading') return <CenteredContent><p role="status">Loading recorded match.</p></CenteredContent>;
  if (status === 'error' || !detail || !resolved) {
    return (
      <CenteredContent>
        <div className="ds-surface flex max-w-[520px] flex-col items-center gap-y-10 p-24 text-center" role="alert">
          <h1 className="text-subtitle text-gray-900">Could not open match</h1>
          <p className="text-gray-700">{error}</p>
          <Link to="/matches" className="ds-btn-strike no-underline">Back to Matches</Link>
        </div>
      </CenteredContent>
    );
  }

  return (
    <ResolvedMatchContext.Provider value={resolved}>
      <MatchContext.Provider value={detail}>
        <div className="flex flex-wrap items-center justify-between gap-8 border-b border-gray-300 bg-gray-100 px-16 py-8">
          <div className="flex flex-wrap items-center gap-x-8 gap-y-4">
            <Link to="/matches" className="ds-link text-body-strong no-underline hover:underline">Matches</Link>
            <span className="text-gray-500">/</span>
            <span className="ds-mono text-body-strong text-gray-900">{detail.summary.mapName}</span>
            {headerScoreLabel && (
              <>
                <span className="text-gray-500">·</span>
                <span className="ds-mono text-caption text-gray-700">{headerScoreLabel}</span>
              </>
            )}
          </div>
          <div className="flex flex-wrap items-center gap-8">
            <Link to="grenades/finder" className="ds-btn-ghost text-caption no-underline">Grenade Finder</Link>
            <Link to="/videos" className="ds-btn-ghost text-caption no-underline">Capture Queue</Link>
            {!resolved.writable && (
              <span className="ds-mono text-caption text-gray-600">Read only</span>
            )}
          </div>
        </div>
        {detail.summary.parserCapability === 'test-synthetic-combat-v1' && (
          <p role="note" className="border-b border-gray-300 bg-gray-75 px-16 py-8 text-caption text-gray-700">
            Synthetic CI fixture: combat facts bypassed the CS2 demo decoder. These rows test import and display only.
          </p>
        )}
        <TabLinks>
          <TabLink url="">Overview</TabLink>
          <TabLink url="rounds" end={false}>Rounds</TabLink>
          <TabLink url="players" end={false}>Players</TabLink>
          <TabLink url="heatmap" end={false}>Heatmap</TabLink>
          <TabLink url="weapons" end={false}>Weapons</TabLink>
          <TabLink url="duels" end={false}>Duels</TabLink>
          <TabLink url="grenades" end={false}>Utility</TabLink>
          <TabLink url="economy" end={false}>Economy</TabLink>
          <TabLink url="viewer-2d" end={false}>2D Viewer</TabLink>
          <TabLink url="chat" end={false}>Chat</TabLink>
        </TabLinks>
        <Outlet />
      </MatchContext.Provider>
    </ResolvedMatchContext.Provider>
  );
}
