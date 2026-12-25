import type { MatchDetail } from './match-data';

export type CsdmTeamEconomyStats = {
  matchChecksum: string;
  teamName: string;
  pistolCount: number;
  pistolWonCount: number;
  pistolLostCount: number;
  ecoCount: number;
  ecoWonCount: number;
  ecoLostCount: number;
  semiCount: number;
  semiWonCount: number;
  semiLostCount: number;
  forceBuyCount: number;
  forceBuyWonCount: number;
  forceBuyLostCount: number;
  fullCount: number;
  fullWonCount: number;
  fullLostCount: number;
};

export type CsdmTeam = {
  id: string;
  matchChecksum: string;
  name: string;
  letter: string;
  score: number;
  scoreFirstHalf: number;
  scoreSecondHalf: number;
  currentSide: number;
};

export type CsdmMatchPlayer = {
  id: string;
  matchChecksum: string;
  steamId: string;
  index: number;
  teamName: string;
  name: string;
  killCount: number;
  deathCount: number;
  assistCount: number;
  killDeathRatio: number;
  headshotCount: number;
  headshotPercentage: number;
  damageHealth: number;
  damageArmor: number;
  firstKillCount: number;
  firstDeathCount: number;
  mvpCount: number;
  averageDamagePerRound: number;
  averageKillsPerRound: number;
  averageDeathsPerRound: number;
  utilityDamagePerRound: number;
  rankType: number;
  rank: number;
  oldRank: number;
  winsCount: number;
  bombPlantedCount: number;
  bombDefusedCount: number;
  hostageRescuedCount: number;
  score: number;
  kast: number;
  utilityDamage: number;
  tradeKillCount: number;
  tradeDeathCount: number;
  firstTradeKillCount: number;
  firstTradeDeathCount: number;
  oneKillCount: number;
  twoKillCount: number;
  threeKillCount: number;
  fourKillCount: number;
  fiveKillCount: number;
  hltvRating: number;
  hltvRating2: number;
  crosshairShareCode: string | null;
  color: number;
  inspectWeaponCount: number;
};

export type CsdmRound = {
  id: string;
  matchChecksum: string;
  number: number;
  startTick: number;
  startFrame: number;
  freezeTimeEndTick: number;
  freezeTimeEndFrame: number;
  endTick: number;
  endFrame: number;
  endOfficiallyTick: number;
  endOfficiallyFrame: number;
  teamAScore: number;
  teamBScore: number;
  teamASide: number;
  teamBSide: number;
  teamAStartMoney: number;
  teamBStartMoney: number;
  teamAMoneySpent: number;
  teamBMoneySpent: number;
  teamAEquipmentValue: number;
  teamBEquipmentValue: number;
  teamAEconomyType: string;
  teamBEconomyType: string;
  duration: number;
  endReason: number;
  winnerTeamName: string;
  winnerSide: number;
  overtimeNumber: number;
  tagsIds: string[];
};

export type CsdmKill = {
  id: string;
  matchChecksum: string;
  tick: number;
  frame: number;
  roundNumber: number;
  weaponType: string;
  weaponName: string;
  killerName: string;
  killerSide: number;
  killerTeamName: string;
  victimName: string;
  victimSide: number;
  victimTeamName: string;
  assisterName: string;
  assisterSide: number;
  assisterTeamName: string;
  killerSteamId: string;
  victimSteamId: string;
  assisterSteamId: string;
  isHeadshot: boolean;
  penetratedObjects: number;
  isAssistedFlash: boolean;
  isKillerControllingBot: boolean;
  isVictimControllingBot: boolean;
  isAssisterControllingBot: boolean;
  killerX: number;
  killerY: number;
  killerZ: number;
  isKillerAirborne: boolean;
  isKillerBlinded: boolean;
  victimX: number;
  victimY: number;
  victimZ: number;
  isVictimAirborne: boolean;
  isVictimBlinded: boolean;
  isVictimInspectingWeapon: boolean;
  assisterX: number;
  assisterY: number;
  assisterZ: number;
  isTradeKill: boolean;
  isTradeDeath: boolean;
  isThroughSmoke: boolean;
  isNoScope: boolean;
  distance: number;
};

export type CsdmDamage = {
  id: string;
  matchChecksum: string;
  roundNumber: number;
  tick: number;
  frame: number;
  healthDamage: number;
  armorDamage: number;
  victimNewHealth: number;
  victimNewArmor: number;
  victimHealth: number;
  victimArmor: number;
  isAttackerControllingBot: boolean;
  isVictimControllingBot: boolean;
  attackerSide: number;
  attackerSteamId: string;
  attackerTeamName: string;
  victimSide: number;
  victimSteamId: string;
  victimTeamName: string;
  weaponName: string;
  weaponType: string;
  hitgroup: number;
  weaponUniqueId: string;
};

export type CsdmShot = {
  id: string;
  matchChecksum: string;
  tick: number;
  frame: number;
  roundNumber: number;
  weaponName: string;
  weaponId: string;
  projectileId: string;
  x: number;
  y: number;
  z: number;
  playerName: string;
  playerSteamId: string;
  playerTeamName: string;
  playerSide: number;
  isPlayerControllingBot: boolean;
  playerVelocityX: number;
  playerVelocityY: number;
  playerVelocityZ: number;
  playerYaw: number;
  playerPitch: number;
  recoilIndex: number;
  aimPunchAngleX: number;
  aimPunchAngleY: number;
  viewPunchAngleX: number;
  viewPunchAngleY: number;
};

export type CsdmPlayerEconomy = {
  id: string;
  matchChecksum: string;
  roundNumber: number;
  playerSteamId: string;
  playerName: string;
  playerSide: number;
  startMoney: number;
  moneySpent: number;
  equipmentValue: number;
  type: string;
};

export type CsdmGrenadeBuySummary = {
  roundNumber: number;
  playerName: string;
  steamId: string;
  utilityType: string;
  boughtCount: number;
  thrownCount: number;
};

export type CsdmChatMessage = {
  id: string;
  matchChecksum: string;
  roundNumber: number;
  tick: number;
  frame: number;
  message: string;
  senderIsAlive: boolean;
  senderSteamId: string;
  senderName: string;
  senderSide: number;
};

export type CsdmMatch = {
  checksum: string;
  game: string;
  demoFilePath: string;
  name: string;
  source: string;
  type: string;
  mapName: string;
  tickCount: number;
  date: string;
  duration: number;
  tickrate: number;
  framerate: number;
  serverName: string;
  clientName: string;
  analyzeDate: string;
  gameModeStr: string;
  isRanked: boolean;
  killCount: number;
  deathCount: number;
  assistCount: number;
  shotCount: number;
  comment: string;
  shareCode: string;
  tagIds: string[];
  teamA: CsdmTeam;
  teamB: CsdmTeam;
  teamsEconomyStats: CsdmTeamEconomyStats[];
  players: CsdmMatchPlayer[];
  rounds: CsdmRound[];
  kills: CsdmKill[];
  clutches: unknown[];
  bombsPlanted: unknown[];
  bombsDefused: unknown[];
  bombsExploded: unknown[];
  bombsPlantStart: unknown[];
  bombsDefuseStart: unknown[];
  playersFlashed: unknown[];
  shots: CsdmShot[];
  damages: CsdmDamage[];
  blinds: unknown[];
  playersEconomies: CsdmPlayerEconomy[];
  chatMessages: CsdmChatMessage[];
  hostagesPickUpStart: unknown[];
  hostagesPickedUp: unknown[];
  hostagesRescued: unknown[];
  weaponInspections: unknown[];
  chickenDeaths: unknown[];
  grenadeBuys: CsdmGrenadeBuySummary[];
  shotsRecorded: boolean;
  economyRecorded: boolean;
  positionsRecorded: boolean;
};

export type ResolvedSourceMatch = {
  libraryPath: string;
  matchId: number;
  canonicalChecksum: string;
  writable: boolean;
  detail: MatchDetail;
  csdmMatch: CsdmMatch;
};

export type HeatmapPoint = {
  x: number;
  y: number;
};

export type UtilityTagRecord = {
  id: number;
  name: string;
};

export type UtilityCollectionRecord = {
  id: number;
  name: string;
  createdAt: string;
  eventCount: number;
};

export type UtilityNearbyPlayer = {
  steamid: string;
  name: string;
  team: string;
  distance: number;
};

export type UtilityEventSummaryRecord = {
  id: number;
  matchId: number;
  mapName: string;
  roundNumber: number;
  utilityType: string;
  throwerSteamid: string;
  throwerName: string;
  throwerTeam: string;
  throwTick: number;
  throwTime: number;
  blindEnemyDuration: number | null;
  damageEnemy: number | null;
  kills: number | null;
  effectAttributionStatus: string;
  favorite: boolean;
  roundWinner: string | null;
  hasTrajectory: boolean;
  tags: string[];
};

export type CsThrowBackUtilityDetail = UtilityEventSummaryRecord & {
  detonateTick: number | null;
  trajectory: [number, number, number, number][];
  bounces: [number, number, number, number][];
  blindTeamDuration: number | null;
  enemiesBlinded: number | null;
  teammatesBlinded: number | null;
  damageTeam: number | null;
  flashAssists: number | null;
  nearbyPlayers: UtilityNearbyPlayer[];
  roundEndReason: string | null;
  ctEquipValue: number | null;
  tEquipValue: number | null;
  tickRate: number;
  demoPath: string;
  observerSlot: number | null;
  stableEventKey: string | null;
  throwPitch: number | null;
  throwYaw: number | null;
  throwVelX: number | null;
  throwVelY: number | null;
  throwVelZ: number | null;
  throwIsDucking: boolean | null;
  throwIsAirborne: boolean | null;
  throwCalloutId: string | null;
  landingCalloutId: string | null;
  enemiesFlashedFacing: number | null;
  throwCalloutName: string | null;
  landingCalloutName: string | null;
  collectionIds: number[];
};

export type QueuedCaptureJobReceipt = {
  jobId: number;
  eventIds: number[];
  requestedEventIds: number[];
  status: string;
  outputDir: string;
  writableLibrary: boolean;
};

export type RenderJobRecord = {
  id: number;
  status: string;
  progress: number;
  eventIds: number[];
  outputDir: string;
  error: string | null;
  createdAt: string;
};
