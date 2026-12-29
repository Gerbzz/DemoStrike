/**
 * Tauri invoke contract for the desktop renderer. Args are the outer object
 * passed to invoke. Each reply is the fulfilled value. Rust errors reject
 * the promise with a string. Omit libraryPath for the managed SQLite library.
 *
 * Load renderer defaults with csdm_load_settings before csdm_init_application.
 * Read across matches with invoke('csdm_list_utility_events', { filter: {
 *   maps: ['de_mirage'], utilityTypes: ['flash'], sides: ['CT'], playerNames: ['name']
 * } }). Keep Steam IDs as strings. External libraries are read-only.
 * Use one spelling per filter (sides/teams and playerSteamIds/throwerSteamids).
 * csdm_capture_preflight accepts no selection, one eventId, or one requestPath.
 * A read-only report never authorizes a live launch. Queue either eventIds or
 * requests. csdm_get_capture_job reports take and radar progress separately.
 * For assembly, pass captureJobId or supply the media paths. openEditor defaults
 * to true. Website export requires curated match data and a fresh destination.
 *
 * For example, given a typed Invoke and a selected UtilityEventSummary
 *   const eventId = selected.id
 *   const status = await invoke('csdm_capture_preflight', { payload: { eventId } })
 *   const jobs = await invoke('csdm_enqueue_capture_batch', { payload: { eventIds: [eventId] } })
 *   const progress = await invoke('csdm_get_capture_job', { jobId: jobs[0].id })
 * When the three takes and radar are available, use the same lineup hold
 * (default 1200 ms) for assemble_and_open_filmstrike. The validated website
 * catalog is at publicCatalogPath in the csdm_export_dcn_handoff receipt.
 */
export type Json = null | boolean | number | string | Json[] | { [key: string]: Json }
type Call<A, R> = { args: A, reply: R }

export interface DemoStrikeIpc {
  list_matches: Call<{ path: string }, LibrarySnapshot>
  get_match_detail: Call<{ path: string, matchId: number }, MatchDetail>
  get_viewer_round: Call<{ path: string, matchId: number, roundNumber: number }, ViewerRoundMeta>
  get_viewer_frames: Call<{ path: string, matchId: number, roundNumber: number, startTick: number, endTick: number }, ViewerFrameChunk>
  get_utility_finder: Call<{ path: string, matchId: number }, Array<FinderThrow>>
  csdm_export_edit_handoff: Call<{ path: string, matchId: number, eventId: number, lineupHoldMs: number }, SavedEditHandoff>
  assemble_and_open_filmstrike: Call<{ request: AssembleAndOpenRequest }, AssembleAndOpenResult>
  open_in_filmstrike: Call<{ projectPath: string, locator?: FilmStrikeLocatorConfig | null }, OpenFilmStrikeResult>
  csdm_import_demo: Call<{ demoPath: string }, ImportReceipt>
  csdm_choose_demo: Call<Record<string, never>, string | null>
  csdm_enqueue_demo: Call<{ demoPath: string }, ImportJob>
  csdm_list_import_jobs: Call<Record<string, never>, Array<ImportJob>>
  csdm_cancel_import: Call<{ jobId: number }, ImportJob>
  csdm_load_settings: Call<{ defaults: Json }, Json>
  csdm_save_settings: Call<{ settings: Json }, null>
  csdm_request: Call<BridgeArgs, BridgeReply>
  csdm_init_application: Call<{ libraryPath?: string | null }, InitializeApplicationResponse>
  csdm_fetch_matches_table: Call<{ payload?: FetchMatchesTablePayload | null, libraryPath?: string | null }, Array<CsdmMatchTable>>
  csdm_fetch_match_by_checksum: Call<{ checksum: string, libraryPath?: string | null }, CsdmMatch>
  csdm_fetch_2d_viewer_data: Call<{ payload: Fetch2dViewerDataPayload, libraryPath?: string | null }, CsdmViewer2dData>
  csdm_fetch_match_heatmap_points: Call<{ payload: MatchHeatmapFilter, libraryPath?: string | null }, Array<HeatmapPoint>>
  csdm_fetch_player_heatmap_points: Call<{ payload: PlayerHeatmapFilter, libraryPath?: string | null }, Array<HeatmapPoint>>
  csdm_fetch_team_heatmap_points: Call<{ payload: TeamHeatmapFilter, libraryPath?: string | null }, Array<HeatmapPoint>>
  csdm_fetch_match_grenades_throw: Call<{ checksum: string, libraryPath?: string | null }, Array<CsdmGrenadeThrow>>
  csdm_fetch_players_table: Call<{ payload?: PlayersTableFilter | null, libraryPath?: string | null }, Array<CsdmPlayerTable>>
  csdm_fetch_player_stats: Call<{ payload: FetchPlayerStatsPayload, libraryPath?: string | null }, CsdmPlayerProfile>
  csdm_fetch_teams_table: Call<{ payload?: TeamsTableFilter | null, libraryPath?: string | null }, Array<CsdmTeamTable>>
  csdm_fetch_team: Call<{ payload: TeamFiltersPayload, libraryPath?: string | null }, CsdmTeamProfile>
  csdm_resolve_source_match: Call<{ checksum: string, libraryPath?: string | null }, ResolvedSourceMatch>
  csdm_list_utility_events: Call<{ filter?: EventFilter | null, libraryPath?: string | null }, Array<UtilityEventSummary>>
  csdm_list_match_utility_events: Call<{ matchId: number, favoritesOnly?: boolean | null, collectionId?: number | null, tagIds?: Array<number> | null, libraryPath?: string | null }, Array<UtilityEventSummary>>
  csdm_get_utility_event_detail: Call<{ eventId: number, libraryPath?: string | null }, UtilityInspectorPayload>
  csdm_set_utility_favorite: Call<{ eventId: number, favorite: boolean, libraryPath?: string | null }, null>
  csdm_list_utility_tags: Call<{ libraryPath?: string | null }, Array<Tag>>
  csdm_tag_utility_event: Call<{ eventId: number, tagName: string, libraryPath?: string | null }, Tag>
  csdm_untag_utility_event: Call<{ eventId: number, tagId: number, libraryPath?: string | null }, null>
  csdm_list_utility_collections: Call<{ libraryPath?: string | null }, Array<Collection>>
  csdm_create_utility_collection: Call<{ name: string, libraryPath?: string | null }, Collection>
  csdm_delete_utility_collection: Call<{ collectionId: number, libraryPath?: string | null }, null>
  csdm_add_to_utility_collection: Call<{ collectionId: number, eventIds: Array<number>, libraryPath?: string | null }, null>
  csdm_remove_from_utility_collection: Call<{ collectionId: number, eventId: number, libraryPath?: string | null }, null>
  csdm_queue_utility_for_capture: Call<{ eventIds: Array<number>, groupUtilitySets?: boolean | null, utilitySetWindow?: number | null, outputDir?: string | null, libraryPath?: string | null }, QueuedCaptureJobReceipt>
  csdm_list_utility_capture_jobs: Call<{ libraryPath?: string | null }, Array<UtilityCaptureJob>>
  csdm_window_action: Call<{ action: 'is-maximized' | 'maximize' | 'unmaximize' | 'minimize' | 'close' | 'start-dragging' }, boolean>
  csdm_choose_library: Call<Record<string, never>, string | null>
  csdm_choose_file: Call<{ title?: string | null, filterName?: string | null, extensions?: Array<string> | null }, string | null>
  csdm_choose_save_file: Call<{ defaultName?: string | null, title?: string | null, filterName?: string | null, extensions?: Array<string> | null }, string | null>
  csdm_reveal_path: Call<{ path: string }, boolean>
  csdm_path_exists: Call<{ path: string }, boolean>
  csdm_get_library_info: Call<{ libraryPath?: string | null }, LibraryInfo>
  csdm_export_dcn_catalog_json: Call<{ filename: string, contents: string, outputDir?: string | null }, SavedDcnCatalogFile>
  csdm_export_heatmap_png: Call<{ base64Png: string, filePath?: string | null, filename?: string | null }, SavedHeatmapPng>
  csdm_list_demo_files: Call<{ folder: string }, Array<DemoFile>>
  csdm_choose_demo_folder: Call<Record<string, never>, string | null>
  csdm_capture_preflight: Call<{ payload?: PreflightPayload | null }, PreflightStatus>
  csdm_locate_filmstrike: Call<{ locator?: FilmStrikeLocatorConfig | null }, LocatedFilmStrike>
  csdm_export_dcn_handoff: Call<{ request: DcnHandoffRequest }, DcnHandoffReceipt>
  csdm_render_radar_pip: Call<{ payload: RadarPayload }, RadarRenderReport>
  csdm_enqueue_capture_batch: Call<{ payload: EnqueueCaptureBatchPayload }, Array<CaptureJobRecord>>
  csdm_list_capture_jobs: Call<Record<string, never>, Array<CaptureJobRecord>>
  csdm_get_capture_job: Call<{ jobId: number }, CaptureJobDetail>
  csdm_pause_capture_job: Call<{ jobId: number }, CaptureJobRecord>
  csdm_resume_capture_job: Call<{ jobId: number }, CaptureJobDetail>
  csdm_cancel_capture_job: Call<{ jobId: number }, CaptureJobRecord>
  csdm_recover_capture_queue: Call<Record<string, never>, Array<BatchRecoveryReport>>
  csdm_upgrade_legacy_demo: Call<{ payload: UpgradeLegacyDemoPayload }, UpgradeLegacyDemoResult>
  csdm_diagnose_controlled_folder_access: Call<{ protectedPaths?: Array<string> | null, toolPaths?: Array<string> | null, recentErrorText?: string | null }, CfaDiagnosticReport>
  csdm_fallback_capability_notice: Call<Record<string, never>, FallbackProviderCapabilities>
}

export type Command = keyof DemoStrikeIpc
export type Args<K extends Command> = DemoStrikeIpc[K]['args']
export type Reply<K extends Command> = DemoStrikeIpc[K]['reply']
export type Invoke = {
  <N extends keyof Bridge>(command: 'csdm_request', args: BridgeArgs<N>): Promise<Bridge[N]['reply']>
  <K extends Exclude<Command, 'csdm_request'>>(command: K, ...params:
    {} extends Args<K> ? [args?: Args<K>] : [args: Args<K>]): Promise<Reply<K>>
}

// The CSDM message bridge and the direct commands use the same response types.
type ByChecksum = string | { checksum: string }
export interface Bridge {
  'connect-database': Call<null, null>
  'init-application': Call<null, InitializeApplicationResponse>
  'fetch-matches-table': Call<FetchMatchesTablePayload | null, CsdmMatchTable[]>
  'fetch-match-by-checksum': Call<ByChecksum, CsdmMatch>
  'fetch-2d-viewer-data': Call<Fetch2dViewerDataPayload, CsdmViewer2dData>
  'fetch-match-heatmap-points': Call<MatchHeatmapFilter, HeatmapPoint[]>
  'fetch-player-heatmap-points': Call<PlayerHeatmapFilter, HeatmapPoint[]>
  'fetch-team-heatmap-points': Call<TeamHeatmapFilter, HeatmapPoint[]>
  'fetch-match-grenades-throw': Call<ByChecksum, CsdmGrenadeThrow[]>
  'fetch-players-table': Call<PlayersTableFilter | null, CsdmPlayerTable[]>
  'fetch-player-stats': Call<FetchPlayerStatsPayload, CsdmPlayerProfile>
  'fetch-teams-table': Call<TeamsTableFilter | null, CsdmTeamTable[]>
  'fetch-team': Call<TeamFiltersPayload, CsdmTeamProfile>
}
export type BridgeArgs<N extends keyof Bridge = keyof Bridge> = N extends keyof Bridge
  ? { name: N, libraryPath?: string | null } & (null extends Bridge[N]['args']
      ? { payload?: Bridge[N]['args'] } : { payload: Bridge[N]['args'] })
  : never
export type BridgeReply = Bridge[keyof Bridge]['reply']

export type LibrarySnapshot = { path: string, matches: Array<MatchSummary> }

export type MatchSummary = {
  id: number
  fileName: string
  demoFilePath: string | null
  mapName: string
  scoreCt: number
  scoreT: number
  scoreCtRelation: ScoreRelation
  scoreTRelation: ScoreRelation
  importedAt: string
  parserCapability: string
  sourceSha256: string | null
  tickRate: number | null
  durationTicks: number | null
  playerCount: number
  roundCount: number
  utilityCount: number
}

export type ScoreRelation = 'tied' | 'leading' | 'trailing'

export type MatchDetail = {
  summary: MatchSummary
  rounds: Array<RoundSummary>
  players: Array<PlayerSummary>
  utilityEvents: Array<UtilityEvent>
  utilityBreakdown: Array<UtilityCount>
  fullCombatCoverage: boolean
  observedDuels: Array<ObservedDuelPair> | null
}

export type RoundSummary = {
  roundNumber: number
  winner: string | null
  startTick: number | null
  freezeEndTick: number | null
  endTick: number | null
  endReason: string | null
  teamASide: string | null
  teamBSide: string | null
  ctEquipValue: number | null
  tEquipValue: number | null
  combat: RoundCombat | null
  deaths: Array<RoundDeath> | null
  hurts: Array<RoundHurt> | null
}

export type RoundCombat = {
  ctPlayers: number
  tPlayers: number
  unassignedPlayers: number
  enemyKills: number | null
}

export type RoundDeath = {
  sourceIndex: number
  eventOrder: number | null
  tick: number
  weapon: string | null
  attackerSteamid: string | null
  attackerSide: string | null
  victimSteamid: string
  victimSide: string | null
  assisterSteamid: string | null
}

export type RoundHurt = {
  sourceIndex: number
  eventOrder: number | null
  tick: number
  weapon: string | null
  attackerSteamid: string | null
  attackerSide: string | null
  victimSteamid: string
  victimSide: string | null
  rawDamage: number
  effectiveDamage: number | null
}

export type PlayerSummary = { steamid: string, name: string, combat: PlayerCombat | null }

export type PlayerCombat = {
  stableTeam: string | null
  enemyKills: number | null
  deaths: number
  enemyAssists: number | null
  enemyHealthDamage: number | null
  effectiveEnemyHealthDamage: number | null
  rounds: Array<PlayerRoundCombat>
}

export type PlayerRoundCombat = {
  roundNumber: number
  side: string | null
  stableTeam: string | null
  enemyKills: number | null
  deaths: number
  enemyAssists: number | null
  enemyHealthDamage: number | null
  effectiveEnemyHealthDamage: number | null
}

export type UtilityEvent = {
  id: number
  roundNumber: number
  utilityType: string
  throwerName: string
  throwerTeam: string
  throwTick: number
  enemiesBlinded: number | null
  damageEnemy: number | null
}

export type UtilityCount = { utilityType: string, count: number }

export type ObservedDuelPair = {
  attackerSteamid: string
  victimSteamid: string
  events: Array<ObservedDuelEvent>
}

export type ObservedDuelEvent = { roundNumber: number, death: RoundDeath }

export type ViewerRoundMeta = {
  roundNumber: number
  startTick: number | null
  endTick: number | null
  tickRate: number | null
  mapName: string
  positionsAvailable: boolean
  playerSampleCount: number
  grenadeSampleCount: number
  utilityEvents: Array<ViewerUtilityEvent>
  bombEvents: Array<ViewerBombEvent>
  bombEventsAvailable: boolean
  observedBombSelection: ObservedBombSelection | null
}

export type ViewerUtilityEvent = {
  id: number
  utilityType: string
  throwTick: number
  detonateTick: number | null
  detonateX: number | null
  detonateY: number | null
  detonateZ: number | null
  projectileEntityId: number | null
  observedTrajectoryIndex: number | null
  throwerSteamid: string
  throwerName: string
  throwerSide: string
}

export type ViewerBombEvent = {
  sourceIndex: number
  kind: string
  tick: number
  actorSteamid: string | null
  actorName: string | null
  siteId: number | null
  x: number | null
  y: number | null
  z: number | null
}

export type ObservedBombSelection = {
  plantIndex: number | null
  explosionIndex: number | null
  defusalIndex: number | null
}

export type ViewerFrameChunk = {
  startTick: number
  endTick: number
  players: Array<ViewerPlayerFrame>
  grenades: Array<ViewerGrenadeFrame>
}

export type ViewerPlayerFrame = {
  tick: number
  steamid: string
  name: string
  side: string | null
  x: number
  y: number
  z: number
  isAlive: boolean | null
  health: number | null
  yaw: number | null
}

export type ViewerGrenadeFrame = {
  tick: number
  trajectoryIndex: number
  entityId: number
  grenadeType: string | null
  throwerSteamid: string | null
  x: number
  y: number
  z: number
}

export type FinderThrow = {
  id: number
  roundNumber: number
  utilityType: string
  throwerSteamid: string
  throwerName: string
  throwerSide: string
  throwTick: number
  throwPosition: [number, number, number]
  detonateTick: number | null
  detonatePosition: [number, number, number] | null
  trajectory: Array<TrajPoint>
}

export type SavedEditHandoff = {
  directory: string
  planPath: string
  projectPath: string
  requestPath: string
  filmcraftProjectPath: string | null
  eventId: number
  demoSha256: string
  throwTimelineMs: number
  lineupHoldMs: number
}

export type AssembleAndOpenRequest = {
  databasePath?: string | null
  captureJobId?: number | null
  matchId: number
  eventId: number
  lineupHoldMs: number
  holdTick?: number | null
  observedStartTicks?: Record<string, number>
  mediaBindings?: EditMediaBindings
  lowerThirdTemplate?: string | null
  shortTitleTemplate?: string | null
  title?: TitleMetadata
  buildShort?: boolean
  runExport?: boolean
  openEditor?: boolean
  outputParentDir?: string | null
  locator?: FilmStrikeLocatorConfig
}

export type EditMediaBindings = {
  pov?: string | null
  third?: string | null
  projectile?: string | null
  radarPip?: string | null
  povWav?: string | null
  projectileWav?: string | null
}

export type TitleMetadata = {
  callout?: string
  player?: string
  team?: string
  throwLabel?: string
  source?: string | null
}

export type FilmStrikeLocatorConfig = {
  editorPath?: string | null
  cliPath?: string | null
  appsDir?: string | null
  manifestPath?: string | null
}

export type AssembleAndOpenResult = {
  assembled: AssembledProject
  editorPath: string
  editorSha256: string
  cliPath: string
  cliSha256: string
  launchedPid: number | null
}

export type AssembledProject = {
  assemblyDir: string
  projectPath: string
  auditScripts: Array<string>
  throwSequenceName: string
  throwSequenceItemId: number
  shortSequenceName?: string
  guideMp4?: string
  shortMp4?: string
}

export type OpenFilmStrikeResult = {
  projectPath: string
  editorPath: string
  editorSha256: string
  launchedPid: number
}

export type ImportReceipt = {
  path: string
  matchId: number
  mapName: string
  playerCount: number
  roundCount: number
}

export type ImportJob = {
  id: number
  demoPath: string
  state: 'queued' | 'running' | 'completed' | 'failed' | 'cancelled'
  recovered: boolean
  receipt: ImportReceipt | null
  error: string | null
  createdAt: string
}

export type InitializeApplicationResponse = {
  matchChecksums: Array<string>
  maps: Array<CsdmMap>
  cameras: Array<Json>
  tags: Array<CsdmTag>
  settings: Json
  faceitAccounts: Array<Json>
  fiveEPlayAccounts: Array<Json>
  renownAccounts: Array<Json>
  ignoredSteamAccounts: Array<Json>
  analyses: Array<Json>
  downloads: Array<Json>
  videos: Array<Json>
  isVideoQueuePaused: boolean
}

export type CsdmMap = {
  id: string
  name: string
  game: string
  posX: number
  posY: number
  thresholdZ: number
  scale: number
  radarSize: number
  radarFilePath?: string
  lowerRadarFilePath?: string
  thumbnailFilePath?: string
}

export type CsdmTag = { id: string, name: string, color: string }

export type FetchMatchesTablePayload = {
  demoSources?: Array<string>
  games?: Array<string>
  gameModes?: Array<string>
  demoTypes?: Array<string>
  ranking?: string | null
  tagIds?: Array<string>
  maxRounds?: Array<number>
  startDate?: string | null
  endDate?: string | null
  steamId?: string | null
  teamName?: string | null
}

export type CsdmMatchTable = {
  checksum: string
  game: string
  assistCount: number
  demoFilePath: string
  killCount: number
  deathCount: number
  collateralKillCount: number
  name: string
  mapName: string
  source: string
  type: string
  clientName: string
  duration: number
  tickCount: number
  tickrate: number
  frameRate: number
  serverName: string
  analyzeDate: string
  gameMode: string
  isRanked: boolean
  comment: string
  tagIds: Array<string>
  shareCode: string
  date: string
  bannedPlayerCount: number
  teamAName: string
  teamBName: string
  teamAScore: number
  teamBScore: number
  fiveKillCount: number
  fourKillCount: number
  threeKillCount: number
  hltvRating2: number
  players: Array<CsdmMatchTablePlayer>
}

export type CsdmMatchTablePlayer = { steamId: string, name: string, teamName: string }

export type CsdmMatch = {
  framerate: number
  gameModeStr: string
  matchId: number
  parserCapability: string
  shotsRecorded: boolean
  economyRecorded: boolean
  positionsRecorded: boolean
  grenadeBuys: Array<CsdmGrenadeBuySummary>
  checksum: string
  demoFilePath: string
  game: string
  name: string
  source: string
  type: string
  serverName: string
  clientName: string
  tickCount: number
  tickrate: number
  frameRate: number
  duration: number
  gameMode: string
  isRanked: boolean
  mapName: string
  killCount: number
  deathCount: number
  assistCount: number
  collateralKillCount: number
  shotCount: number
  players: Array<CsdmMatchPlayer>
  rounds: Array<CsdmRound>
  kills: Array<CsdmKill>
  blinds: Array<Json>
  clutches: Array<Json>
  shots: Array<CsdmShot>
  bombsPlanted: Array<CsdmBombPlanted>
  bombsDefused: Array<CsdmBombDefused>
  bombsExploded: Array<CsdmBombExploded>
  chatMessages: Array<Json>
  playersEconomies: Array<CsdmPlayerEconomy>
  playerPositions: Array<CsdmPlayerPosition>
  grenadePositions: Array<CsdmGrenadePosition>
  chickenPositions: Array<Json>
  chickenDeaths: Array<Json>
  teamA: CsdmTeam
  teamB: CsdmTeam
  winnerName: string
  winnerSide: number
  maxRounds: number
  date: string
  comment: string
  analyzeDate: string
  damages: Array<CsdmDamage>
  tagIds: Array<string>
  shareCode: string
  hasVacLiveBan: boolean
  teamsEconomyStats: Array<CsdmTeamEconomyStats>
}

export type CsdmGrenadeBuySummary = {
  roundNumber: number
  steamId: string
  playerName: string
  utilityType: string
  boughtCount: number
  thrownCount: number
}

export type CsdmMatchPlayer = {
  id: string
  matchChecksum: string
  index: number
  utilityDamagePerRound: number
  steamId: string
  name: string
  killCount: number
  deathCount: number
  assistCount: number
  damageHealth: number
  damageArmor: number
  averageDamagePerRound: number
  averageKillsPerRound: number
  averageDeathsPerRound: number
  averageUtilityDamagePerRound: number
  headshotCount: number
  headshotPercentage: number
  mvpCount: number
  firstKillCount: number
  firstDeathCount: number
  rankType: number
  rank: number
  oldRank: number
  winsCount: number
  vsOneCount: number
  vsTwoCount: number
  vsThreeCount: number
  vsFourCount: number
  vsFiveCount: number
  vsOneLostCount: number
  vsTwoLostCount: number
  vsThreeLostCount: number
  vsFourLostCount: number
  vsFiveLostCount: number
  vsOneWonCount: number
  vsTwoWonCount: number
  vsThreeWonCount: number
  vsFourWonCount: number
  vsFiveWonCount: number
  bombPlantedCount: number
  bombDefusedCount: number
  killDeathRatio: number
  score: number
  teamName: string
  kast: number
  utilityDamage: number
  tradeKillCount: number
  tradeDeathCount: number
  firstTradeKillCount: number
  firstTradeDeathCount: number
  oneKillCount: number
  twoKillCount: number
  threeKillCount: number
  fourKillCount: number
  fiveKillCount: number
  collateralKillCount: number
  wallbangKillCount: number
  noScopeKillCount: number
  avatar: string | null
  hostageRescuedCount: number
  hltvRating: number
  hltvRating2: number
  lastBanDate: string | null
  crosshairShareCode: string | null
  inspectWeaponCount: number
  averageTimeToDamage: number | null
  averageTimeToKill: number | null
  deathWhileInspectingWeaponCount: number
  color: number
  tagIds: Array<string>
}

export type CsdmRound = {
  id: string
  matchChecksum: string
  number: number
  startTick: number
  startFrame: number
  freezetimeEndTick: number
  freezetimeEndFrame: number
  freezeTimeEndTick: number
  freezeTimeEndFrame: number
  endTick: number
  endFrame: number
  endOfficiallyTick: number
  endOfficiallyFrame: number
  teamAScore: number
  teamBScore: number
  teamASide: number
  teamBSide: number
  teamAStartMoney: number
  teamBStartMoney: number
  teamAMoneySpent: number
  teamBMoneySpent: number
  teamAEquipmentValue: number
  teamBEquipmentValue: number
  teamAEconomyType: string
  teamBEconomyType: string
  duration: number
  endReason: number
  winnerTeamName: string
  winnerSide: number
  tagIds: Array<string>
  tagsIds: Array<string>
  comment: string
  economyAvailable: boolean
}

export type CsdmKill = {
  id: string
  matchChecksum: string
  tick: number
  frame: number
  roundNumber: number
  killerSteamId: string
  killerName: string
  killerSide: number
  killerTeamName: string
  killerX: number
  killerY: number
  killerZ: number
  hasPositions: boolean
  isKillerAirborne: boolean
  isKillerBlinded: boolean
  victimSteamId: string
  victimName: string
  victimSide: number
  victimTeamName: string
  victimX: number
  victimY: number
  victimZ: number
  isVictimAirborne: boolean
  isVictimBlinded: boolean
  assisterSteamId: string
  assisterName: string
  assisterSide: number
  assisterTeamName: string
  assisterX: number
  assisterY: number
  assisterZ: number
  isHeadshot: boolean
  penetratedObjects: number
  isAssistedFlash: boolean
  isKillerControllingBot: boolean
  isVictimControllingBot: boolean
  isAssisterControllingBot: boolean
  isTradeKill: boolean
  isTradeDeath: boolean
  isThroughSmoke: boolean
  isNoScope: boolean
  distance: number
  weaponName: string
  weaponType: string
}

export type CsdmShot = {
  id: string
  matchChecksum: string
  tick: number
  frame: number
  roundNumber: number
  weaponName: string
  weaponId: string
  projectileId: string
  fireMode: number
  x: number
  y: number
  z: number
  playerName: string
  playerSteamId: string
  playerTeamName: string
  playerSide: number
  isPlayerControllingBot: boolean
  playerVelocityX: number
  playerVelocityY: number
  playerVelocityZ: number
  playerYaw: number
  playerPitch: number
}

export type CsdmBombPlanted = {
  id: string
  matchChecksum: string
  tick: number
  frame: number
  roundNumber: number
  site: string
  planterSteamId: string
  planterName: string
  isPlanterControllingBot: boolean
  x: number
  y: number
  z: number
}

export type CsdmBombDefused = {
  id: string
  matchChecksum: string
  tick: number
  frame: number
  roundNumber: number
  site: string
  defuserSteamId: string
  defuserName: string
  isDefuserControllingBot: boolean
  x: number
  y: number
  z: number
  ctAliveCount: number
  tAliveCount: number
}

export type CsdmBombExploded = {
  id: string
  matchChecksum: string
  tick: number
  frame: number
  roundNumber: number
  site: string
  planterSteamId: string
  planterName: string
  isPlanterControllingBot: boolean
  x: number
  y: number
  z: number
}

export type CsdmPlayerEconomy = {
  id: string
  matchChecksum: string
  roundNumber: number
  playerName: string
  playerSteamId: string
  playerSide: number
  startMoney: number
  moneySpent: number
  equipmentValue: number
  type: string
}

export type CsdmPlayerPosition = {
  id: string
  matchChecksum: string
  tick: number
  frame: number
  roundNumber: number
  isAlive: boolean
  x: number
  y: number
  z: number
  yaw: number
  flashDurationRemaining: number
  side: number
  money: number
  health: number
  armor: number
  hasHelmet: boolean
  hasBomb: boolean
  hasDefuseKit: boolean
  isDucking: boolean
  isAirborne: boolean
  isScoping: boolean
  isDefusing: boolean
  isPlanting: boolean
  isGrabbingHostage: boolean
  activeWeaponName: string
  equipments: string
  grenades: string
  pistols: string
  smgs: string
  rifles: string
  heavy: string
  playerSteamId: string
  playerName: string
}

export type CsdmGrenadePosition = {
  id: string
  matchChecksum: string
  tick: number
  frame: number
  roundNumber: number
  grenadeId: string
  projectileId: string
  grenadeName: string
  x: number
  y: number
  z: number
  throwerName: string
  throwerSteamId: string
  throwerTeamName: string
  throwerSide: number
  throwerVelocityX: number
  throwerVelocityY: number
  throwerVelocityZ: number
  throwerYaw: number
  throwerPitch: number
}

export type CsdmTeam = {
  id: string
  matchChecksum: string
  currentSide: number
  name: string
  letter: string
  score: number
  scoreFirstHalf: number
  scoreSecondHalf: number
}

export type CsdmDamage = {
  id: string
  matchChecksum: string
  tick: number
  frame: number
  roundNumber: number
  healthDamage: number
  rawHealthDamage: number
  armorDamage: number
  victimHealth: number
  victimNewHealth: number
  victimArmor: number
  victimNewArmor: number
  isVictimControllingBot: boolean
  hitgroup: number
  weaponName: string
  weaponType: string
  attackerSteamId: string
  attackerSide: number
  attackerTeamName: string
  isAttackerControllingBot: boolean
  victimSteamId: string
  victimSide: number
  victimTeamName: string
  weaponUniqueId: string
}

export type CsdmTeamEconomyStats = {
  matchChecksum?: string
  teamName: string
  pistolCount: number
  pistolWonCount: number
  pistolLostCount: number
  pistolWonAsCtCount: number
  pistolLostAsCtCount: number
  pistolWonAsTCount: number
  pistolLostAsTCount: number
  ecoCount: number
  ecoWonCount: number
  ecoLostCount: number
  ecoWonAsCtCount: number
  ecoLostAsCtCount: number
  ecoWonAsTCount: number
  ecoLostAsTCount: number
  semiCount: number
  semiWonCount: number
  semiLostCount: number
  semiWonAsCtCount: number
  semiLostAsCtCount: number
  semiWonAsTCount: number
  semiLostAsTCount: number
  forceBuyCount: number
  forceBuyWonCount: number
  forceBuyLostCount: number
  forceBuyWonAsCtCount: number
  forceBuyLostAsCtCount: number
  forceBuyWonAsTCount: number
  forceBuyLostAsTCount: number
  fullCount: number
  fullWonCount: number
  fullLostCount: number
  fullWonAsCtCount: number
  fullLostAsCtCount: number
  fullWonAsTCount: number
  fullLostAsTCount: number
}

export type Fetch2dViewerDataPayload = { checksum: string, roundNumber: number, demoFilePath?: string }

export type CsdmViewer2dData = {
  playerPositions: Array<CsdmPlayerPosition>
  kills: Array<CsdmKill>
  round: CsdmRound | null
  shots: Array<CsdmShot>
  grenadePositions: Array<CsdmGrenadePosition>
  infernoPositions: Array<Json>
  hostagesPickUpStart: Array<Json>
  hostagesPickedUp: Array<Json>
  hostagePositions: Array<Json>
  bombExploded: CsdmBombExploded | null
  bombPlanted: CsdmBombPlanted | null
  bombDefused: CsdmBombDefused | null
  bombsDefuseStart: Array<Json>
  bombsPlantStart: Array<Json>
  chickenPositions: Array<Json>
  heGrenadesExplode: Array<CsdmGrenadeEventPoint>
  flashbangsExplode: Array<CsdmGrenadeEventPoint>
  decoysStart: Array<CsdmGrenadeEventPoint>
  smokesStart: Array<CsdmGrenadeEventPoint>
  audioFilePath: string | null
}

export type CsdmGrenadeEventPoint = {
  id: string
  matchChecksum: string
  tick: number
  frame: number
  roundNumber: number
  grenadeId: string
  projectileId: string
  x: number
  y: number
  z: number
  throwerSteamId: string
  throwerName: string
  throwerTeamName: string
  throwerSide: number
  throwerVelocityX: number
  throwerVelocityY: number
  throwerVelocityZ: number
  throwerYaw: number
  throwerPitch: number
}

export type MatchHeatmapFilter = {
  checksum?: string
  event?: string
  rounds?: Array<number>
  sides?: Array<number>
  steamIds?: Array<string>
  teamNames?: Array<string>
  radarLevel?: string | null
  thresholdZ?: number | null
}

export type HeatmapPoint = { x: number, y: number }

export type PlayerHeatmapFilter = {
  steamId?: string
  event?: string
  mapName?: string
  sides?: Array<number>
  radarLevel?: string | null
  thresholdZ?: number | null
  startDate?: string | null
  endDate?: string | null
}

export type TeamHeatmapFilter = {
  teamName?: string
  event?: string
  mapName?: string
  sides?: Array<number>
  radarLevel?: string | null
  thresholdZ?: number | null
  startDate?: string | null
  endDate?: string | null
}

export type CsdmGrenadeThrow = {
  id: string
  tick: number
  roundNumber: number
  projectileId: string
  grenadeName: string
  positions: Array<Coordinates>
  throwerSteamId: string
  throwerName: string
  throwerSide: number
  throwerVelocityX: number
  throwerVelocityY: number
  throwerVelocityZ: number
  throwerYaw: number
  throwerPitch: number
}

export type Coordinates = { x: number, y: number, z: number }

export type PlayersTableFilter = {
  bans?: Array<string>
  startDate?: string | null
  endDate?: string | null
  tagIds?: Array<string>
}

export type CsdmPlayerTable = {
  steamId: string
  name: string
  game: string
  avatar: string | null
  matchCount: number
  killCount: number
  assistCount: number
  deathCount: number
  headshotCount: number
  mvpCount: number
  headshotPercentage: number
  utilityDamage: number
  averageDamagePerRound: number
  utilityDamagePerRound: number
  rank: number
  killDeathRatio: number
  kast: number
  threeKillCount: number
  fourKillCount: number
  fiveKillCount: number
  lastMatchDate: string
  lastBanDate: string | null
  isCommunityBanned: boolean
  isVacBanned: boolean
  isGameBanned: boolean
  hltvRating: number
  hltvRating2: number
  averageTimeToDamage: number | null
  averageTimeToKill: number | null
  comment: string
  tagIds: Array<string>
}

export type FetchPlayerStatsPayload = FetchMatchesTablePayload & { steamId: string }

export type CsdmPlayerProfile = {
  steamId: string
  name: string
  avatar: string | null
  matchCount: number
  premierRank: number
  competitiveRank: number
  comment: string
  lostMatchCount: number
  tiedMatchCount: number
  wonMatchCount: number
  roundCount: number
  roundCountAsCt: number
  roundCountAsT: number
  killCount: number
  deathCount: number
  assistCount: number
  damageHealth: number
  damageArmor: number
  averageDamagePerRound: number
  averageKillsPerRound: number
  averageDeathsPerRound: number
  averageUtilityDamagePerRound: number
  headshotCount: number
  headshotPercentage: number
  mvpCount: number
  firstKillCount: number
  firstDeathCount: number
  bombPlantedCount: number
  bombDefusedCount: number
  killDeathRatio: number
  kast: number
  utilityDamage: number
  tradeKillCount: number
  tradeDeathCount: number
  firstTradeKillCount: number
  firstTradeDeathCount: number
  oneKillCount: number
  twoKillCount: number
  threeKillCount: number
  fourKillCount: number
  fiveKillCount: number
  collateralKillCount: number
  wallbangKillCount: number
  hostageRescuedCount: number
  hltvRating: number
  hltvRating2: number
  winsCount: number
  lastBanDate: string | null
  vacBanCount: number
  gameBanCount: number
  isCommunityBanned: boolean
  economyBan: string
  hasPrivateProfile: boolean
  inspectWeaponCount: number
  averageTimeToDamage: number | null
  averageTimeToKill: number | null
  deathWhileInspectingWeaponCount: number
  averageBlindTime: number
  averageEnemiesFlashed: number
  averageHeGrenadeDamage: number
  averageSmokesThrownPerMatch: number
  openingDuelsStats: CsdmOpeningDuelsStats
  clutches: Array<Json>
  enemyCountPerRank: Record<string, number>
  competitiveRankHistory: Array<Json>
  premierRankHistory: Array<Json>
  mapsStats: Array<CsdmMapStats>
  lastMatches: Array<CsdmLastMatch>
  matches: Array<CsdmMatchTable>
  chartsData: Array<CsdmPlayerChartsData>
  tagIds: Array<string>
}

export type CsdmOpeningDuelsStats = {
  successPercentage: number
  tradePercentage: number
  bestWeapon: string
}

export type CsdmMapStats = {
  mapName: string
  matchCount: number
  winCount: number
  lostCount: number
  tiedCount: number
  roundCount: number
  roundCountAsT: number
  roundCountAsCt: number
  roundWinCount: number
  roundLostCount: number
  roundWinCountAsCt: number
  roundWinCountAsT: number
  killDeathRatio: number
  averageDamagesPerRound: number
  kast: number
  headshotPercentage: number
}

export type CsdmLastMatch = {
  checksum: string
  game: string
  date: string
  scoreTeamA: number
  scoreTeamB: number
  mapName: string
  winnerName: string
  focusTeamName: string
}

export type CsdmPlayerChartsData = {
  matchDate: string
  killDeathRatio: number
  averageDamagePerRound: number
  headshotPercentage: number
  kast: number
  hltvRating: number
  hltvRating2: number
  clutchWonPercentage: number
}

export type TeamsTableFilter = { startDate?: string | null, endDate?: string | null }

export type CsdmTeamTable = {
  name: string
  matchCount: number
  killCount: number
  assistCount: number
  deathCount: number
  headshotCount: number
  headshotPercentage: number
  averageDamagePerRound: number
  killDeathRatio: number
  kast: number
  threeKillCount: number
  fourKillCount: number
  fiveKillCount: number
  lastMatchDate: string
  hltvRating: number
  hltvRating2: number
}

export type TeamFiltersPayload = FetchMatchesTablePayload & { name: string }

export type CsdmTeamProfile = {
  name: string
  assistCount: number
  averageDamagePerRound: number
  averageDeathsPerRound: number
  averageKillsPerRound: number
  bombDefusedCount: number
  bombPlantedCount: number
  deathCount: number
  fiveKillCount: number
  fourKillCount: number
  headshotCount: number
  headshotPercentage: number
  hostageRescuedCount: number
  kast: number
  hltvRating: number
  hltvRating2: number
  killCount: number
  collateralKillCount: number
  wallbangKillCount: number
  killDeathRatio: number
  lostMatchCount: number
  matchCount: number
  oneKillCount: number
  roundCount: number
  roundCountAsCt: number
  roundCountAsT: number
  threeKillCount: number
  tiedMatchCount: number
  twoKillCount: number
  wonMatchCount: number
  clutches: Array<Json>
  mapsStats: Array<CsdmMapStats>
  lastMatches: Array<CsdmLastMatch>
  matches: Array<CsdmMatchTable>
  economyStats: CsdmTeamEconomyStats
  sideStats: CsdmTeamMatchSideStats
  bombsStats: CsdmTeamBombsStats
}

export type CsdmTeamMatchSideStats = {
  matchCount: number
  matchCountStartedAsT: number
  matchCountStartedAsCt: number
  matchWonCountStartedAsT: number
  matchWonCountStartedAsCt: number
  matchTieCountStartedAsT: number
  matchTieCountStartedAsCt: number
}

export type CsdmTeamBombsStats = {
  plantCount: number
  plantCountSiteA: number
  plantCountSiteB: number
  roundsWonDueToBombExplosion: number
  roundsWonByPlayerDeaths: number
  roundsLostDueToDefusal: number
  roundsLostDueToBombExplosion: number
  roundsWonDueToDefusal: number
  roundsLostDueToPlayerDeaths: number
}

export type ResolvedSourceMatch = {
  libraryPath: string
  matchId: number
  canonicalChecksum: string
  writable: boolean
  detail: MatchDetail
  csdmMatch: CsdmMatch
}

export type EventFilter = {
  matchIds?: Array<number> | null
  maps?: Array<string> | null
  utilityTypes?: Array<UtilityType> | null
  throwerSteamids?: Array<string> | null
  playerSteamIds?: Array<string> | null
  playerNames?: Array<string> | null
  teams?: Array<string> | null
  sides?: Array<string> | null
  rounds?: Array<number> | null
  tagIds?: Array<number> | null
  favoritesOnly?: boolean | null
  collectionId?: number | null
  search?: string | null
  limit?: number | null
  offset?: number | null
}

export type UtilityType = 'smoke' | 'flash' | 'he' | 'molotov' | 'incendiary' | 'decoy'

export type UtilityEventSummary = {
  id: number
  matchId: number
  parserCapability: ParserCapabilities
  mapName: string
  roundNumber: number
  utilityType: UtilityType
  throwerSteamid: string
  throwerName: string
  throwerTeam: string
  throwTick: number
  throwTime: number
  throwPos: Vec3
  detonatePos: Vec3 | null
  blindEnemyDuration: number | null
  damageEnemy: number | null
  kills: number | null
  effectAttributionStatus: string
  favorite: boolean
  roundWinner: string | null
  hasTrajectory: boolean
  tags: Array<string>
}

export type ParserCapabilities = 'reference-raw-facts' | 'grenade-only-v1' | 'native-combat-flash-v1' | 'native-combat-full-v2' | 'native-full-v3' | 'cs-demo-analyzer-v1' | 'test-synthetic-combat-v1'

export type Vec3 = { x: number, y: number, z: number }

export type UtilityInspectorPayload = UtilityEventDetail & {
  throwCalloutName: string | null
  landingCalloutName: string | null
  collectionIds: Array<number>
}

export type UtilityEventDetail = UtilityEventSummary & {
  detonateTick: number | null
  landPos: Vec3 | null
  trajectory: Array<TrajPoint>
  bounces: Array<TrajPoint>
  blindTeamDuration: number | null
  enemiesBlinded: number | null
  enemiesFlashedFacing: number | null
  teammatesBlinded: number | null
  damageTeam: number | null
  flashAssists: number | null
  nearbyPlayers: Array<NearbyPlayer>
  roundEndReason: string | null
  ctEquipValue: number | null
  tEquipValue: number | null
  tickRate: number
  demoPath: string
  observerSlot: number | null
  stableEventKey: string | null
  throwPitch: number | null
  throwYaw: number | null
  throwVelX: number | null
  throwVelY: number | null
  throwVelZ: number | null
  throwIsDucking: boolean | null
  throwIsAirborne: boolean | null
  throwCalloutId: string | null
  landingCalloutId: string | null
}

export type TrajPoint = [number, number, number, number]

export type NearbyPlayer = { steamid: string, name: string, team: string, distance: number }

export type Tag = { id: number, name: string }

export type Collection = { id: number, name: string, createdAt: string, eventCount: number }

export type QueuedCaptureJobReceipt = {
  jobId: number
  jobIds: Array<number>
  eventIds: Array<number>
  requestedEventIds: Array<number>
  status: string
  outputDir: string
  writableLibrary: boolean
}

export type UtilityCaptureJob = {
  id: number
  status: string
  progress: number
  eventIds: Array<number>
  outputDir: string
  error: string | null
  createdAt: string
  legacyRenderJobId: number | null
  settings: RenderSettings | null
}

export type RenderSettings = {
  width: number
  height: number
  fps: number
  leadIn: number
  leadOut: number
  renderer: string
  groupUtilitySets: boolean
  utilitySetWindow: number
}

export type DemoFile = { name: string, path: string, sizeBytes: number, modifiedAt: number | null }

export type PreflightPayload = (
  | { eventId?: number | null, requestPath?: null }
  | { requestPath: string, eventId?: null }
) & {
  tools?: CaptureTools | null
  libraryPath?: string | null
  runtimeTier?: RuntimeTierSelection
}

export type CaptureTools = { cs2Exe: string, hlaeExe: string, ffmpegExe: string, ffprobeExe: string }

export type RuntimeTierSelection = { tier: 'current_live' } | { tier: 'historical_archival', cs2_patch_version?: string | null }

export type PreflightStatus = CapturePreflight & {
  state: PreflightState
  tools: CaptureTools
  targetCs2Patch: string
  targetHlaeVersion: string
}

export type PreflightState = 'ready' | 'advisory' | 'blocked'

export type CapturePreflight = {
  eventId: number | null
  demoSha256: string | null
  cs2PatchVersion: string | null
  hlaeVersion: string | null
  ffmpegVersion: string | null
  ffmpegIniTarget: string | null
  demoNetworkProtocol: number | null
  demoPatchHint: string | null
  demoCompatibilityTier: DemoCompatibilityTier | null
  demoRequiresSupervisedTest: boolean
  faceitStatus: FaceitPreflightStatus
  localRuntimeProvenance: string | null
  documentedPairReference: string | null
  offlineHlaeRequiresInsecureLaunchFlag: boolean
  toolPathsPresent: boolean
  noConflictingGameOrHlaeProcess: boolean
  warnings: Array<string>
  issues: Array<string>
}

export type DemoCompatibilityTier = 'd1_direct' | 'd1_requires_supervised_test' | 'd2_requires_upgrade' | 'd3_pinned_historical_runtime' | 'unsupported'

export type FaceitPreflightStatus = {
  serviceState: WindowsServiceState
  driverState: WindowsServiceState
}

export type WindowsServiceState = 'not_installed' | 'stopped' | 'running' | { other_active: number } | { unknown: string }

export type LocatedFilmStrike = { editor: VerifiedBinary, cli: VerifiedBinary }

export type VerifiedBinary = {
  path: string
  sha256: string
  manifestPath: string
  manifestCommit?: string
}

export type DcnHandoffRequest = {
  sourceDbPath?: string
  outputDir?: string
  channelId?: string | null
  baselineCatalogPath?: string | null
  vrfCliPath?: string | null
  cs2Root?: string | null
  mapVpks?: Record<string, string>
  includeDeCbbleInMapPool?: boolean
  matches: Array<MatchHandoffSpec>
  guides?: Array<GuideHandoffSpec>
}

export type MatchHandoffSpec = {
  matchId: number
  teamA: string
  teamB: string
  mapOrder: number
  playerOrganizations?: Record<string, string>
  landingOverrides?: Record<string, CalloutOverride>
  throwOverrides?: Record<string, CalloutOverride>
  placeIndex?: MapPlaceIndex | null
  placeIndexPath?: string | null
  finalizedSegments?: Record<string, string>
  requireFullTenPlayers?: boolean
  requireAllLandingsResolved?: boolean
}

export type CalloutOverride = {
  placeName: string
  displayName?: string | null
  broadArea?: string | null
}

export type MapPlaceIndex = { mapId: string, extractor: string, places: Array<PlaceVolume> }

export type PlaceVolume = {
  placeName: string
  displayName: string
  broadArea?: string | null
  origin: Vec3
  angles?: [number, number, number]
  scales?: [number, number, number]
  modelPath?: string | null
  hulls?: Array<ConvexHull>
  worldBounds?: Aabb | null
}

export type ConvexHull = { bounds: Aabb, planes?: Array<HullPlane> }

export type Aabb = { min: Vec3, max: Vec3 }

export type HullPlane = { nx: number, ny: number, nz: number, dist: number }

export type GuideHandoffSpec = {
  longformProjectPath?: string | null
  longformProject?: DcnLongformProject | null
  publish: GuidePublishInput
}

export type DcnLongformProject = {
  player: string
  map: string
  match: string
  cards: DcnLongformCards
  events: Array<DcnLongformEvent>
  output: DcnLongformOutput
}

export type DcnLongformCards = { introDuration: number, outroDuration: number }

export type DcnLongformEvent = { eventId: number, renderedDurationSeconds: number }

export type DcnLongformOutput = { sha256: string, plannedDurationSeconds: number }

export type GuidePublishInput = {
  youtubeVideoId: string
  privacyStatus?: string
  durationClass?: string
  contentClass?: string
  selectedTitle?: string | null
  publishedAt?: string | null
  teamAtMatchId?: string | null
  expectedMp4Sha256?: string | null
  verifyMp4Path?: string | null
  visible?: boolean
}

export type DcnHandoffReceipt = {
  schema: string
  version: number
  snapshotDbPath: string
  publishingCatalogPath: string
  publicCatalogPath: string
  pathBBaselineUsed: boolean
  baselineMatchesPreserved: number
  baselineEventsPreserved: number
  baselineVideosPreserved: number
  appendedMatches: number
  appendedEvents: number
  appendedVideos: number
  matches: Array<ExportedMatchSummary>
  longformProjectPaths: Array<string>
  gates: PreflightGateReport
}

export type ExportedMatchSummary = {
  matchId: number
  mapId: string
  canonicalFileName: string
  matchSlug: string
  seriesSlug: string
  playerCount: number
  resolvedEventCount: number
  nearestFallbackCount: number
  captureManifestPath: string
  calloutAuditPath: string
}

export type PreflightGateReport = {
  mapsCount: number
  deCbbleSupported: boolean
  matchesCount: number
  utilityEventsCount: number
  videosCount: number
  radarPointsChecked: number
  blockedBrandTermsFound: number
  localPathLeaksFound: number
}

export type RadarPayload = {
  jobId: number
  eventId: number
  lineupHoldMs?: number | null
  holdTick?: number | null
  mapsDir?: string | null
}

export type RadarRenderReport = {
  outputPath: string
  width: number
  height: number
  fps: number
  totalFrames: number
  holdStartFrame: number
  holdEndFrame: number
  releaseFrame: number
  detonateFrame: number
  usedRadarImage: boolean
  usedLowerRadar: boolean
}

export type EnqueueCaptureBatchPayload = (
  | { eventIds: number[], requests?: [] }
  | { requests: CaptureRequest[], eventIds?: [] }
) & {
  libraryPath?: string | null
  batchRoot?: string | null
  runtimeTier?: RuntimeTierSelection
  demoNetworkProtocol?: number | null
  keepRawOnCrash?: boolean
  crosshairMode?: CrosshairMode
  thirdPersonPreset?: ThirdPersonPreset
  effectTailSecsOverride?: number | null
}

export type CaptureRequest = {
  version: number
  demoPath: string
  demoSha256: string
  demoBytes: number
  matchId: number
  eventId: number
  map: string
  round: number
  playerSteamid64: string
  utilityType: string
  projectileEntityId: number
  observerSlotCandidate: number
  tickRate: number
  throwTick: number
  detonateTick: number
  throwPosition: Vec3
  detonatePosition: Vec3
  flightSamples: Array<TrajPoint>
  takes: Array<PlannedTake>
  throwYaw?: number | null
  crosshairMode?: CrosshairMode
  thirdPersonPreset?: ThirdPersonPreset
  effectTailSecs?: number | null
  spareEndTicks?: number
}

export type PlannedTake = { cameraRole: string, startTick: number, endTick: number }

export type CrosshairMode = 'screen_stream' | 'clean_before_ui' | 'overlay'

export type ThirdPersonPreset = 'behind_right' | 'behind_left' | 'front_3q'

export type CaptureJobRecord = {
  id: number
  matchId: number
  demoPath: string
  demoSha256: string
  throwerSteamid64: string
  throwerName: string
  observerSlotCandidate: number
  runtimeTier: string
  cs2PatchTarget: string | null
  hlaeVersionTarget: string | null
  crosshairMode: CrosshairMode
  thirdPersonPreset: ThirdPersonPreset
  jobRoot: string
  status: QueueJobStatus
  launchCount: number
  attemptCount: number
  keepRawOnCrash: boolean
  timeoutSeconds: number
  consoleLogLimitBytes: number
  lastError: string | null
  createdAt: string
  updatedAt: string
  totalItems: number
  finishedItems: number
}

export type QueueJobStatus = 'queued' | 'running' | 'paused' | 'partially_completed' | 'completed' | 'failed' | 'canceled'

export type CaptureJobDetail = {
  job: CaptureJobRecord
  items: Array<CaptureQueueItem>
  radar: Array<RadarTask>
}

export type CaptureQueueItem = {
  id: number
  jobId: number
  eventId: number
  roundNumber: number
  throwTick: number
  detonateTick: number
  cameraRole: string
  phaseOrder: number
  startTick: number
  endTick: number
  rawDir: string
  rawVideoPath: string
  rawWavPath: string
  requestJsonPath: string
  status: QueueItemStatus
  observedStartTick: number | null
  observedEndTick: number | null
  rawVideoSha256: string | null
  rawWavSha256: string | null
  attempts: number
  lastError: string | null
  updatedAt: string
}

export type QueueItemStatus = 'pending' | 'in_progress' | 'captured' | 'qc_passed' | 'failed' | 'canceled'

export type RadarTask = {
  eventId: number
  status: 'queued' | 'rendering' | 'completed' | 'failed'
  lineupHoldMs: number
  holdTick: number | null
  report: RadarRenderReport | null
  error: string | null
}

export type BatchRecoveryReport = {
  jobId: number
  status: QueueJobStatus
  recoveredItems: number
  preservedPartialItems: number
  remainingPendingItems: number
}

export type UpgradeLegacyDemoPayload = {
  inputDemo: string
  toolExe: string
  userConsented: boolean
  outputDir?: string | null
  overwriteExisting?: boolean
  upgradeToolLabel?: string | null
  timeoutSeconds?: number | null
}

export type UpgradeLegacyDemoResult = { manifest: DemoUpgradeManifest, manifestPath: string }

export type DemoUpgradeManifest = {
  version: number
  upgradeTool: string
  parentDemoPath: string
  parentDemoSha256: string
  parentDemoBytes: number
  parentNetworkProtocol: number
  derivedDemoPath: string
  derivedDemoSha256: string
  derivedDemoBytes: number
  derivedNetworkProtocol?: number
  upgradedAt: string
  toolOutput: DemoUpgradeToolOutput
}

export type DemoUpgradeToolOutput = {
  success?: boolean
  protocolBefore?: number
  protocolAfter?: number
  message?: string
  warnings?: Array<string>
  rawJson: Json
}

export type CfaDiagnosticReport = {
  readOnlyCheck: boolean
  mode: ControlledFolderAccessMode
  rawModeValue?: string
  protectedFolders: Array<string>
  allowedApplications?: Array<string>
  accessDeniedReadingExclusions: boolean
  targetChecks: Array<CfaPathCheck>
  blockedEvents: Array<CfaBlockedEvent>
  suspectedCfaInterference: boolean
  summary: string
  remediationSteps: Array<string>
}

export type ControlledFolderAccessMode = 'disabled' | 'enabled' | 'audit_mode' | 'unknown'

export type CfaPathCheck = {
  path: string
  inProtectedFolder: boolean
  matchedProtectedFolder?: string
  riskLevel: CfaRiskLevel
}

export type CfaRiskLevel = 'clear' | 'advisory' | 'likely_blocked'

export type CfaBlockedEvent = {
  eventId?: number
  processName?: string
  targetPath?: string
  rawExcerpt: string
}

export type FallbackProviderCapabilities = {
  providerName: string
  usesHlaeInjection: boolean
  singlePovOnly: boolean
  playerPov: boolean
  thirdPersonCamera: boolean
  projectileCamera: boolean
}

export type LibraryInfo = {
  path: string
  exists: boolean
  writable: boolean
  sizeBytes: number
  journalMode: string
  matchCount: number
  utilityEventCount: number
  captureJobCount: number
}

export type SavedDcnCatalogFile = {
  path: string
  directory: string
  filename: string
  bytesWritten: number
}

export type SavedHeatmapPng = {
  path: string
  directory: string
  filename: string
  bytesWritten: number
}
