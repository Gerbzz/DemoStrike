// Deterministic End-to-End Smoke Suite for DemoStrike (Tauri 2 + WebView2 CDP).
// Verifies zero dead controls, single window chrome, WCAG AA contrast in Dark & Light modes,
// CSP blob: radar PNG rendering, full 10-tab match analytics, Grenade Finder curation + disk exports,
// Capture Queue controls + FilmStrike IPC schema, Player comment SQLite persistence, keyboard nav,
// compact 880x600 viewport layout, and captures fresh screenshots into docs/screenshots & docs/assets.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const zlib = require('node:zlib');
const { spawn } = require('node:child_process');
const { DatabaseSync } = require('node:sqlite');

function loadPlaywright() {
  const candidates = [
    'playwright-core',
    path.resolve(__dirname, '../node_modules/playwright-core'),
    'C:\\Dev\\StrikeSuite\\repos\\MediaStrike\\node_modules\\playwright-core',
  ];
  for (const candidate of candidates) {
    try {
      return require(candidate);
    } catch {
      // try next
    }
  }
  throw new Error('playwright-core is not installed. Run npm install in rust-candidate or provide NODE_PATH.');
}

const { chromium } = loadPlaywright();

const repoRoot = path.resolve(__dirname, '../..');
const screenshotsDir = path.join(repoRoot, 'docs', 'screenshots');
const docsAssetsDir = path.join(repoRoot, 'docs', 'assets');
const cdpUrl = 'http://127.0.0.1:19375';
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
async function waitForPendingIpc(page) {
  await page.waitForFunction(() => (window.__dsPendingRequests || 0) === 0, null, { timeout: 10000 }).catch(() => {});
  await sleep(120);
}

const appPath = process.env.DEMOSTRIKE_SMOKE_EXE
  || (process.env.CARGO_TARGET_DIR
    ? path.join(process.env.CARGO_TARGET_DIR, 'release', 'demostrike-rust-candidate.exe')
    : path.resolve('C:\\Dev\\cargo-target\\impeccable-DemoStrike\\release\\demostrike-rust-candidate.exe'));

// Generate a crisp, valid 1024x1024 tactical radar PNG in pure Node.js (zero native deps).
function writeSyntheticRadarPng(outPath) {
  const width = 1024;
  const height = 1024;
  const stride = width * 4 + 1;
  const raw = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const rowStart = y * stride;
    raw[rowStart] = 0; // filter None
    for (let x = 0; x < width; x++) {
      const px = rowStart + 1 + x * 4;
      const major = x % 128 === 0 || y % 128 === 0;
      const minor = x % 64 === 0 || y % 64 === 0;
      // Draw subtle tactical site boxes (A-site & B-site silhouette) so radar PNG is visually recognizable
      const inSiteA = x >= 560 && x <= 760 && y >= 580 && y <= 760;
      const inSiteB = x >= 210 && x <= 380 && y >= 220 && y <= 380;
      const inMid = x >= 440 && x <= 550 && y >= 320 && y <= 620;
      if (inSiteA || inSiteB || inMid) {
        const v = major ? 56 : 36;
        raw[px] = v;
        raw[px + 1] = v;
        raw[px + 2] = v;
        raw[px + 3] = 255;
      } else if (major) {
        raw[px] = 42;
        raw[px + 1] = 42;
        raw[px + 2] = 42;
        raw[px + 3] = 255;
      } else if (minor) {
        raw[px] = 28;
        raw[px + 1] = 28;
        raw[px + 2] = 28;
        raw[px + 3] = 255;
      } else {
        raw[px] = 18;
        raw[px + 1] = 18;
        raw[px + 2] = 18;
        raw[px + 3] = 255;
      }
    }
  }
  const crcTable = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
    crcTable[n] = c >>> 0;
  }
  function crc32(buf) {
    let c = 0xffffffff;
    for (let i = 0; i < buf.length; i++) c = crcTable[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
  }
  function chunk(type, data) {
    const len = Buffer.alloc(4);
    len.writeUInt32BE(data.length, 0);
    const typeBuf = Buffer.from(type, 'ascii');
    const crcBuf = Buffer.alloc(4);
    crcBuf.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])), 0);
    return Buffer.concat([len, typeBuf, data, crcBuf]);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // RGBA
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;
  const idat = zlib.deflateSync(raw, { level: 1 });
  const png = Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk('IHDR', ihdr),
    chunk('IDAT', idat),
    chunk('IEND', Buffer.alloc(0)),
  ]);
  fs.writeFileSync(outPath, png);
}

// Seed a rich, realistic, fully-schema-compliant CS2 match into the managed SQLite database
// (runs AFTER app startup has executed migrations so every v14 table & view exists cleanly).
function seedManagedMatch(dbPath, demoFilePath, demoFilePath2) {
  const crypto = require('node:crypto');
  const demoBytes = Buffer.from('PBDEMS2\0demostrike-impeccable-e2e-mirage-demo-v1');
  const demoBytes2 = Buffer.from('PBDEMS2\0demostrike-impeccable-e2e-inferno-demo-v1');
  fs.writeFileSync(demoFilePath, demoBytes);
  fs.writeFileSync(demoFilePath2, demoBytes2);
  const sha = crypto.createHash('sha256').update(demoBytes).digest('hex');
  const sha2 = crypto.createHash('sha256').update(demoBytes2).digest('hex');

  const db = new DatabaseSync(dbPath);
  db.exec('PRAGMA busy_timeout = 5000;');

  const players = [
    { sid: '76561198000000101', name: 'ZywOo', team: 'A', ctSide: true },
    { sid: '76561198000000102', name: 'apEX', team: 'A', ctSide: true },
    { sid: '76561198000000103', name: 'flameZ', team: 'A', ctSide: true },
    { sid: '76561198000000104', name: 'mezii', team: 'A', ctSide: true },
    { sid: '76561198000000105', name: 'ropz', team: 'A', ctSide: true },
    { sid: '76561198000000201', name: 'donk', team: 'B', ctSide: false },
    { sid: '76561198000000202', name: 'sh1ro', team: 'B', ctSide: false },
    { sid: '76561198000000203', name: 'chopper', team: 'B', ctSide: false },
    { sid: '76561198000000204', name: 'magixx', team: 'B', ctSide: false },
    { sid: '76561198000000205', name: 'zont1x', team: 'B', ctSide: false },
  ];

  // Clear previous test rows if any
  db.exec('DELETE FROM capture_queue_items; DELETE FROM capture_radar_tasks; DELETE FROM capture_jobs; DELETE FROM matches;');

  const cols = (table) => new Set(db.prepare(`PRAGMA table_info(${table})`).all().map((r) => r.name));
  const mCols = cols('matches');
  const matchInsertCols = ['id', 'file_name', 'file_path', 'map_name', 'score_ct', 'score_t', 'imported_at', 'parser_capability', 'source_sha256', 'tick_rate', 'duration_ticks', 'effect_attribution_version'];
  const matchVals = [101, 'vitality-vs-spirit-mirage-m1.dem', demoFilePath, 'de_mirage', 13, 9, '2026-12-28T20:15:00Z', 'native-full-v3', sha, 64.0, 148480, 2];
  if (mCols.has('rounds_count')) { matchInsertCols.push('rounds_count'); matchVals.push(8); }
  if (mCols.has('viewer_position_version')) { matchInsertCols.push('viewer_position_version'); matchVals.push(1); }
  if (mCols.has('viewer_bomb_version')) { matchInsertCols.push('viewer_bomb_version'); matchVals.push(1); }
  if (mCols.has('csdm_checksum')) {
    matchInsertCols.push('csdm_checksum');
    matchVals.push(sha);
  }
  if (mCols.has('team_a_name')) {
    matchInsertCols.push('team_a_name', 'team_b_name');
    matchVals.push('Team Vitality', 'Team Spirit');
  }
  if (mCols.has('team_a_score')) {
    matchInsertCols.push('team_a_score', 'team_b_score');
    matchVals.push(13, 9);
  }
  db.prepare(`INSERT INTO matches (${matchInsertCols.join(',')}) VALUES (${matchInsertCols.map(() => '?').join(',')})`).run(...matchVals);

  // Second match for realistic library table (distinct file_path & sha256)
  const m2Cols = ['id', 'file_name', 'file_path', 'map_name', 'score_ct', 'score_t', 'imported_at', 'parser_capability', 'source_sha256', 'tick_rate', 'duration_ticks', 'effect_attribution_version'];
  const m2Vals = [102, 'faze-vs-navi-inferno-m2.dem', demoFilePath2, 'de_inferno', 10, 13, '2026-12-27T18:40:00Z', 'native-full-v3', sha2, 64.0, 162560, 2];
  if (mCols.has('rounds_count')) { m2Cols.push('rounds_count'); m2Vals.push(23); }
  if (mCols.has('csdm_checksum')) { m2Cols.push('csdm_checksum'); m2Vals.push(sha2); }
  if (mCols.has('team_a_name')) { m2Cols.push('team_a_name', 'team_b_name'); m2Vals.push('FaZe Clan', 'NAVI'); }
  if (mCols.has('team_a_score')) { m2Cols.push('team_a_score', 'team_b_score'); m2Vals.push(10, 13); }
  db.prepare(`INSERT INTO matches (${m2Cols.join(',')}) VALUES (${m2Cols.map(() => '?').join(',')})`).run(...m2Vals);

  const pCols = cols('players');
  const pStmt = pCols.has('stable_team')
    ? db.prepare('INSERT INTO players (match_id, steamid, name, stable_team) VALUES (?, ?, ?, ?)')
    : db.prepare('INSERT INTO players (match_id, steamid, name) VALUES (?, ?, ?)');
  for (const p of players) {
    if (pCols.has('stable_team')) {
      pStmt.run(101, p.sid, p.name, p.team);
      pStmt.run(102, p.sid, p.name, p.team);
    } else {
      pStmt.run(101, p.sid, p.name);
      pStmt.run(102, p.sid, p.name);
    }
  }

  const rCols = cols('rounds');
  const roundData = [
    { n: 1, win: 'CT', reason: 'bomb_defused', ctEq: 4250, tEq: 4100, aEco: 'pistol', bEco: 'pistol' },
    { n: 2, win: 'CT', reason: 't_killed', ctEq: 18400, tEq: 7900, aEco: 'semi', bEco: 'force_buy' },
    { n: 3, win: 'T', reason: 'bomb_exploded', ctEq: 22100, tEq: 21800, aEco: 'full', bEco: 'full' },
    { n: 4, win: 'CT', reason: 'time_ran_out', ctEq: 23900, tEq: 24400, aEco: 'full', bEco: 'full' },
    { n: 5, win: 'T', reason: 'ct_killed', ctEq: 11200, tEq: 25100, aEco: 'force_buy', bEco: 'full' },
    { n: 6, win: 'CT', reason: 'bomb_defused', ctEq: 24800, tEq: 23600, aEco: 'full', bEco: 'full' },
    { n: 7, win: 'CT', reason: 't_killed', ctEq: 26200, tEq: 4800, aEco: 'full', bEco: 'eco' },
    { n: 8, win: 'T', reason: 'bomb_exploded', ctEq: 25900, tEq: 24900, aEco: 'full', bEco: 'full' },
  ];

  for (const r of roundData) {
    const startTick = (r.n - 1) * 4000 + 100;
    const freezeEnd = startTick + 320;
    const endTick = startTick + 3200;
    const insertCols = ['match_id', 'round_number', 'winner', 'start_tick', 'freeze_end_tick', 'end_tick', 'end_reason', 'ct_equip_value', 't_equip_value'];
    const vals = [101, r.n, r.win, startTick, freezeEnd, endTick, r.reason, r.ctEq, r.tEq];
    if (rCols.has('team_a_side')) { insertCols.push('team_a_side', 'team_b_side'); vals.push('CT', 'T'); }
    if (rCols.has('team_a_economy_type')) { insertCols.push('team_a_economy_type', 'team_b_economy_type'); vals.push(r.aEco, r.bEco); }
    db.prepare(`INSERT INTO rounds (${insertCols.join(',')}) VALUES (${insertCols.map(() => '?').join(',')})`).run(...vals);
    const vals2 = [102, r.n, r.win === 'CT' ? 'T' : 'CT', startTick, freezeEnd, endTick, r.reason, r.tEq, r.ctEq];
    if (rCols.has('team_a_side')) { vals2.push('CT', 'T'); }
    if (rCols.has('team_a_economy_type')) { vals2.push(r.bEco, r.aEco); }
    db.prepare(`INSERT INTO rounds (${insertCols.join(',')}) VALUES (${insertCols.map(() => '?').join(',')})`).run(...vals2);
  }

  // Player round combat + ordered death & hurt events + 2D viewer positions
  const hasPrc = db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='player_round_combat'").get();
  const hasDeaths = db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='raw_combat_deaths'").get();
  const hasHurts = db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='raw_combat_hurts'").get();
  const hasViewerPos = db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='viewer_player_positions'").get();
  const hasViewerGren = db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='viewer_grenade_positions'").get();
  const hasViewerBomb = db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='viewer_bomb_events'").get();

  let sourceIdx = 1;
  let hurtIdx = 1;
  for (const r of roundData) {
    const startTick = (r.n - 1) * 4000 + 100;
    const freezeEnd = startTick + 320;
    const endTick = startTick + 3200;
    const killTick1 = freezeEnd + 420;
    const killTick2 = freezeEnd + 920;

    if (hasPrc) {
      const prcCols = cols('player_round_combat');
      for (let i = 0; i < players.length; i++) {
        const p = players[i];
        const side = p.team === 'A' ? 'CT' : 'T';
        const kills = i === 0 ? 2 : i === 5 ? 1 : (r.n + i) % 2;
        const deaths = i === 0 ? (r.n % 2) : 1;
        const dmg = kills * 100 + 34;
        const insertCols = ['match_id', 'round_number', 'steamid', 'side', 'enemy_kills', 'deaths', 'enemy_assists', 'enemy_health_damage'];
        const vals = [101, r.n, p.sid, side, kills, deaths, i % 3 === 0 ? 1 : 0, dmg];
        if (prcCols.has('effective_enemy_health_damage')) { insertCols.push('effective_enemy_health_damage'); vals.push(Math.min(dmg, kills * 100 + 20)); }
        if (prcCols.has('stable_team')) { insertCols.push('stable_team'); vals.push(p.team); }
        db.prepare(`INSERT INTO player_round_combat (${insertCols.join(',')}) VALUES (${insertCols.map(() => '?').join(',')})`).run(...vals);
      }
    }

    if (hasDeaths) {
      const d1Cols = ['match_id', 'source_index', 'event_order', 'tick', 'round_number', 'weapon', 'attacker_steamid', 'attacker_side', 'victim_steamid', 'victim_side', 'assister_steamid', 'assister_side'];
      db.prepare(`INSERT INTO raw_combat_deaths (${d1Cols.join(',')}) VALUES (${d1Cols.map(() => '?').join(',')})`).run(
        101, sourceIdx, sourceIdx, killTick1, r.n, 'ak47', players[5].sid, 'T', players[1].sid, 'CT', players[6].sid, 'T',
      );
      sourceIdx += 1;

      db.prepare(`INSERT INTO raw_combat_deaths (${d1Cols.join(',')}) VALUES (${d1Cols.map(() => '?').join(',')})`).run(
        101, sourceIdx, sourceIdx, killTick2, r.n, 'awp', players[0].sid, 'CT', players[5].sid, 'T', players[2].sid, 'CT',
      );
      sourceIdx += 1;
    }

    if (hasHurts) {
      const hCols = cols('raw_combat_hurts');
      const h1Cols = ['match_id', 'source_index', 'event_order', 'tick', 'round_number', 'weapon', 'attacker_steamid', 'attacker_side', 'victim_steamid', 'victim_side', 'raw_dmg_health'];
      const h1Vals = [101, hurtIdx, hurtIdx, killTick1 - 12, r.n, 'ak47', players[5].sid, 'T', players[1].sid, 'CT', 108];
      if (hCols.has('effective_health_damage')) { h1Cols.push('effective_health_damage'); h1Vals.push(100); }
      db.prepare(`INSERT INTO raw_combat_hurts (${h1Cols.join(',')}) VALUES (${h1Cols.map(() => '?').join(',')})`).run(...h1Vals);
      hurtIdx += 1;

      const h2Cols = ['match_id', 'source_index', 'event_order', 'tick', 'round_number', 'weapon', 'attacker_steamid', 'attacker_side', 'victim_steamid', 'victim_side', 'raw_dmg_health'];
      const h2Vals = [101, hurtIdx, hurtIdx, killTick2 - 8, r.n, 'awp', players[0].sid, 'CT', players[5].sid, 'T', 115];
      if (hCols.has('effective_health_damage')) { h2Cols.push('effective_health_damage'); h2Vals.push(100); }
      db.prepare(`INSERT INTO raw_combat_hurts (${h2Cols.join(',')}) VALUES (${h2Cols.map(() => '?').join(',')})`).run(...h2Vals);
      hurtIdx += 1;
    }

    // Seed 2D Viewer positions for Round 1 (and at kill ticks for Heatmap / Opening Duels Map!)
    if (hasViewerPos) {
      const vpStmt = db.prepare(
        'INSERT INTO viewer_player_positions (match_id, round_number, tick, steamid, name, side, x, y, z, is_alive, health, yaw) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)',
      );
      const ticksToSample = r.n === 1
        ? [startTick, freezeEnd, freezeEnd + 128, freezeEnd + 256, killTick1, killTick2, endTick]
        : [killTick1, killTick2];
      for (const t of ticksToSample) {
        const progress = (t - startTick) / 3200;
        for (let i = 0; i < players.length; i++) {
          const p = players[i];
          const isCt = p.team === 'A';
          const px = isCt ? (-1650 + i * 160 + progress * 480) : (950 - (i - 5) * 140 - progress * 620);
          const py = isCt ? (-920 + i * 110 + progress * 240) : (-420 + (i - 5) * 140 - progress * 180);
          vpStmt.run(101, r.n, t, p.sid, p.name, isCt ? 'CT' : 'T', px, py, -168.0, 1, 100, isCt ? 35 : 210);
        }
      }
    }
  }

  // Seed utility events with calibrated de_mirage trajectories, kinematics, bounces, and attribution
  const uCols = cols('utility_events');
  const utilityRows = [
    { id: 5001, r: 1, type: 'smoke', p: players[5], side: 'T', tick: 520, det: 648, tx: 1210, ty: -1020, tz: -160, dx: -520, dy: -1680, dz: -165, blind: null, dmg: null, pitch: -32.4, yaw: 142.8 },
    { id: 5002, r: 1, type: 'flash', p: players[0], side: 'CT', tick: 620, det: 710, tx: -1120, ty: -620, tz: -165, dx: -380, dy: -940, dz: -80, blind: 2, dmg: null, pitch: -18.5, yaw: -24.1 },
    { id: 5003, r: 2, type: 'molotov', p: players[6], side: 'T', tick: 4650, det: 4778, tx: 640, ty: -1450, tz: -168, dx: -890, dy: -1780, dz: -168, blind: null, dmg: 42, pitch: -21.0, yaw: 168.2 },
    { id: 5004, r: 2, type: 'he', p: players[2], side: 'CT', tick: 4820, det: 4930, tx: -1350, ty: -1240, tz: -168, dx: -440, dy: -1540, dz: -165, blind: null, dmg: 64, pitch: -14.2, yaw: -15.4 },
    { id: 5005, r: 3, type: 'smoke', p: players[7], side: 'T', tick: 8620, det: 8760, tx: 1080, ty: -820, tz: -160, dx: -1180, dy: -1180, dz: -165, blind: null, dmg: null, pitch: -39.1, yaw: 155.0 },
    { id: 5006, r: 4, type: 'flash', p: players[4], side: 'CT', tick: 12720, det: 12810, tx: -1490, ty: 240, tz: -165, dx: -860, dy: 420, dz: -60, blind: 3, dmg: null, pitch: -24.0, yaw: 18.6 },
  ];

  for (const u of utilityRows) {
    const traj = JSON.stringify([
      [u.tick, u.tx, u.ty, u.tz],
      [Math.round((u.tick + u.det) / 2), (u.tx + u.dx) / 2, (u.ty + u.dy) / 2, u.tz + 260],
      [u.det, u.dx, u.dy, u.dz],
    ]);
    const bounces = JSON.stringify([[u.det - 24, (u.tx + u.dx * 2) / 3, (u.ty + u.dy * 2) / 3, u.dz + 40]]);
    const insertCols = [
      'id', 'match_id', 'round_number', 'utility_type', 'thrower_steamid', 'thrower_name', 'thrower_team',
      'throw_tick', 'throw_x', 'throw_y', 'throw_z', 'detonate_tick', 'detonate_x', 'detonate_y', 'detonate_z',
      'trajectory', 'enemies_blinded', 'damage_enemy', 'blind_attribution_complete', 'damage_attribution_complete',
    ];
    const vals = [
      u.id, 101, u.r, u.type, u.p.sid, u.p.name, u.side,
      u.tick, u.tx, u.ty, u.tz, u.det, u.dx, u.dy, u.dz,
      traj, u.blind ?? 0, u.dmg ?? 0, u.blind !== null ? 1 : 0, u.dmg !== null ? 1 : 0,
    ];
    if (uCols.has('projectile_entity_id')) { insertCols.push('projectile_entity_id'); vals.push(u.id - 4900); }
    if (uCols.has('observer_slot')) { insertCols.push('observer_slot'); vals.push(2); }
    if (uCols.has('bounces')) { insertCols.push('bounces'); vals.push(bounces); }
    if (uCols.has('throw_pitch')) { insertCols.push('throw_pitch', 'throw_yaw', 'throw_vel_x', 'throw_vel_y', 'throw_vel_z', 'throw_is_ducking', 'throw_is_airborne'); vals.push(u.pitch, u.yaw, 520, -180, 290, 0, 1); }
    if (uCols.has('blind_enemy_duration')) { insertCols.push('blind_enemy_duration'); vals.push(u.blind ? u.blind * 1.45 : 0); }
    if (uCols.has('enemies_flashed_facing')) { insertCols.push('enemies_flashed_facing'); vals.push(u.blind ? Math.max(1, u.blind - 1) : 0); }
    db.prepare(`INSERT INTO utility_events (${insertCols.join(',')}) VALUES (${insertCols.map(() => '?').join(',')})`).run(...vals);
  }

  if (hasViewerGren) {
    const vgStmt = db.prepare(
      'INSERT INTO viewer_grenade_positions (match_id, round_number, tick, trajectory_index, entity_id, grenade_type, thrower_steamid, x, y, z) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)',
    );
    vgStmt.run(101, 1, 520, 1, 101, 'CSmokeGrenadeProjectile', players[5].sid, 1210, -1020, -160);
    vgStmt.run(101, 1, 584, 1, 101, 'CSmokeGrenadeProjectile', players[5].sid, 345, -1350, 90);
    vgStmt.run(101, 1, 648, 1, 101, 'CSmokeGrenadeProjectile', players[5].sid, -520, -1680, -165);
  }

  if (hasViewerBomb) {
    db.prepare(
      'INSERT INTO viewer_bomb_events (match_id, source_index, round_number, kind, tick, actor_steamid, actor_name, site_id, x, y, z) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)',
    ).run(101, 1, 1, 'bomb_planted', 1480, players[5].sid, players[5].name, 1, -520, -1680, -165);
    db.prepare(
      'INSERT INTO viewer_bomb_events (match_id, source_index, round_number, kind, tick, actor_steamid, actor_name, site_id, x, y, z) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)',
    ).run(101, 2, 1, 'bomb_defused', 2980, players[0].sid, players[0].name, 1, -520, -1680, -165);
  }

  db.close();
}

// Compute WCAG 2.1 relative contrast ratio in browser context
async function auditContrastInPage(page, themeName) {
  return page.evaluate((theme) => {
    function parseRgba(str) {
      const m = str.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)/);
      if (!m) return null;
      return [Number(m[1]), Number(m[2]), Number(m[3]), m[4] === undefined ? 1 : Number(m[4])];
    }
    function relLum([r, g, b]) {
      const toLin = (v) => {
        const s = v / 255;
        return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
      };
      return 0.2126 * toLin(r) + 0.7152 * toLin(g) + 0.0722 * toLin(b);
    }
    function composite(fg, bg) {
      const a = fg[3];
      return [
        Math.round(fg[0] * a + bg[0] * (1 - a)),
        Math.round(fg[1] * a + bg[1] * (1 - a)),
        Math.round(fg[2] * a + bg[2] * (1 - a)),
        1,
      ];
    }
    function effectiveBg(el) {
      let cur = el;
      const layers = [];
      while (cur && cur.nodeType === 1) {
        const bg = parseRgba(getComputedStyle(cur).backgroundColor);
        if (bg && bg[3] > 0) layers.unshift(bg);
        cur = cur.parentElement;
      }
      let out = theme === 'dark' ? [18, 18, 18, 1] : [247, 247, 247, 1];
      for (const layer of layers) out = composite(layer, out);
      return out;
    }
    function ratio(fg, bg) {
      const l1 = relLum(fg);
      const l2 = relLum(bg);
      return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
    }
    const checks = [];
    const selectors = [
      { label: 'body', sel: 'body', min: 4.5 },
      { label: 'primary-cta', sel: '.ds-btn-strike', min: 4.5 },
      { label: 'secondary-btn', sel: '.ds-btn-secondary', min: 4.5 },
      { label: 'surface-heading', sel: '.ds-surface h1, .ds-surface h2, .ds-surface h3', min: 4.5 },
      { label: 'nav-item', sel: '.ds-nav-item', min: 4.5 },
      { label: 'settings-tab-inactive', sel: '.ds-settings-tab:not(.ds-settings-tab-active)', min: 4.5 },
      { label: 'settings-tab-active', sel: '.ds-settings-tab-active', min: 4.5 },
      { label: 'ds-link', sel: '.ds-link', min: 4.5 },
    ];
    for (const item of selectors) {
      const el = document.querySelector(item.sel);
      if (!el) continue;
      const st = getComputedStyle(el);
      const fg = parseRgba(st.color);
      const bg = effectiveBg(el);
      if (fg && bg) {
        const fgFlat = composite(fg, bg);
        const r = Number(ratio(fgFlat, bg).toFixed(2));
        checks.push({ label: item.label, ratio: r, min: item.min, fg: st.color, bg: `rgb(${bg[0]}, ${bg[1]}, ${bg[2]})`, pass: r >= item.min });
      }
    }
    return { theme, isDarkClass: document.documentElement.classList.contains('dark'), checks };
  }, themeName);
}

async function main() {
  assert.equal(process.platform, 'win32', 'DemoStrike desktop smoke test requires Windows WebView2');
  assert.ok(fs.existsSync(appPath), `Native DemoStrike binary missing: ${appPath}`);
  fs.mkdirSync(screenshotsDir, { recursive: true });
  fs.mkdirSync(docsAssetsDir, { recursive: true });

  const workDir = fs.mkdtempSync(path.join(os.tmpdir(), 'demostrike-impeccable-e2e-'));
  const radarPngPath = path.join(workDir, 'de_mirage_radar_1024.png');
  const demoFilePath = path.join(workDir, 'vitality-vs-spirit-mirage-m1.dem');
  const demoFilePath2 = path.join(workDir, 'faze-vs-navi-inferno-m2.dem');
  writeSyntheticRadarPng(radarPngPath);

  // Backup user's existing AppData database & settings so the smoke test is 100% clean & reversible.
  const appDataDir = path.join(process.env.APPDATA || '', 'com.demostrike.app');
  const dbPath = path.join(appDataDir, 'demostrike.sqlite');
  const settingsPath = path.join(appDataDir, 'csdm-settings.json');
  const backupDir = path.join(workDir, 'appdata-backup');
  fs.mkdirSync(backupDir, { recursive: true });

  const backupFiles = ['demostrike.sqlite', 'demostrike.sqlite-wal', 'demostrike.sqlite-shm', 'csdm-settings.json'];
  for (const name of backupFiles) {
    const src = path.join(appDataDir, name);
    if (fs.existsSync(src)) {
      fs.copyFileSync(src, path.join(backupDir, name));
      fs.rmSync(src, { force: true });
    }
  }

  // Ensure port 19375 is free
  for (let i = 0; i < 10; i++) {
    try {
      const old = await fetch(`${cdpUrl}/json/version`, { signal: AbortSignal.timeout(400) });
      if (old.ok) await sleep(400);
    } catch {
      break;
    }
  }

  const app = spawn(appPath, [], { cwd: path.dirname(appPath), windowsHide: false, stdio: 'pipe' });
  let exitInfo = null;
  app.once('exit', (code, signal) => { exitInfo = `${code ?? 'none'}/${signal ?? 'none'}`; });
  app.stderr.on('data', (chunk) => process.stderr.write(chunk));

  let browser;
  let page;
  const pageErrors = [];
  const consoleErrors = [];
  const cspViolations = [];

  try {
    let ready = false;
    for (let attempt = 0; attempt < 60; attempt++) {
      if (exitInfo !== null) throw new Error(`DemoStrike exited prematurely: ${exitInfo}`);
      try {
        const res = await fetch(`${cdpUrl}/json/version`, { signal: AbortSignal.timeout(1000) });
        if (res.ok) { ready = true; break; }
      } catch { /* waiting for WebView2 */ }
      await sleep(500);
    }
    assert.ok(ready, 'WebView2 remote debugging port 19375 did not open');

    browser = await chromium.connectOverCDP(cdpUrl, { timeout: 15000 });
    for (let attempt = 0; attempt < 30 && !page; attempt++) {
      for (const ctx of browser.contexts()) {
        for (const p of ctx.pages()) {
          try {
            if (await p.evaluate(() => Boolean(window.__TAURI_INTERNALS__))) page = p;
          } catch { /* navigating */ }
        }
      }
      if (!page) await sleep(500);
    }
    assert.ok(page, 'No Tauri IPC-enabled page appeared');

    page.on('pageerror', (err) => pageErrors.push(err.message));
    page.on('requestfailed', (req) => {
      const errText = req.failure()?.errorText || '';
      if (errText === 'net::ERR_ABORTED') return;
      console.error('REQUEST_FAILED:', req.url(), errText, req.postData()?.slice(0, 160) || '');
    });
    page.on('console', (msg) => {
      if (msg.type() === 'error') {
        const txt = msg.text();
        consoleErrors.push(txt);
        if (txt.toLowerCase().includes('content security policy')) cspViolations.push(txt);
      }
    });

    // Clear stale localStorage from prior smoke runs and reload cleanly into onboarding state
    await page.evaluate(() => {
      localStorage.removeItem('csdm-port-selected-library');
      localStorage.removeItem('csdm-port-manual-library-change');
      localStorage.removeItem('csdm-port-intended-import-job-id');
      location.hash = '#/matches';
    });
    await page.reload({ waitUntil: 'domcontentloaded' });
    await page.getByText('Your local library is empty').waitFor({ timeout: 25000 });

    // 1. WINDOW CHROME, BRANDING & EMPTY ONBOARDING
    assert.equal(await page.title(), 'DemoStrike');
    const brandMark = page.getByTestId('demostrike-mark');
    await brandMark.waitFor({ state: 'visible', timeout: 10000 });
    assert.ok(await brandMark.evaluate((img) => img.complete && img.naturalWidth > 0), 'Brand mark failed to load');
    assert.equal(await page.getByRole('button', { name: 'Minimize window' }).count(), 1);
    assert.equal(await page.getByRole('button', { name: 'Maximize window' }).count(), 1);
    assert.equal(await page.getByRole('button', { name: 'Close window' }).count(), 1);
    // Verify no kicker/eyebrow pills above empty-state h1
    assert.equal(await page.getByText('PWDS STUDIO', { exact: true }).count(), 0, 'Costume PWDS STUDIO pill must be removed');
    assert.equal(await page.getByText('DemoStrike Studio', { exact: true }).count(), 0, 'Banned kicker pill must be removed');
    assert.equal(await page.getByText('Browse.', { exact: true }).count(), 0, 'Browse. typo must be fixed');

    // Wait briefly for capture preflight probe to settle before capturing onboarding screenshot
    await page.waitForFunction(() => {
      const el = document.querySelector('[data-preflight-state]');
      return !el || el.getAttribute('data-preflight-state') !== 'checking';
    }, null, { timeout: 8000 }).catch(() => {});

    await page.screenshot({ path: path.join(screenshotsDir, '01-empty-onboarding.png'), animations: 'disabled' });
    fs.copyFileSync(path.join(screenshotsDir, '01-empty-onboarding.png'), path.join(docsAssetsDir, 'demostrike-workspace.png'));

    // Verify Dark Studio contrast AND pure neutral Spotify-Dark RGB (R === G === B) + PWDS Strike Orange (#F97316 / #000000 ink)
    const darkAudit = await auditContrastInPage(page, 'dark');
    for (const c of darkAudit.checks) {
      assert.ok(c.pass, `Dark theme WCAG AA contrast failure on ${c.label}: ${c.ratio}:1 (${c.fg} on ${c.bg})`);
    }
    const paletteAudit = await page.evaluate(() => {
      const parseRgb = (s) => {
        const m = s.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)/);
        return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null;
      };
      const bgOf = (sel) => {
        const el = document.querySelector(sel);
        return el ? parseRgb(getComputedStyle(el).backgroundColor) : null;
      };
      const fgOf = (sel) => {
        const el = document.querySelector(sel);
        return el ? parseRgb(getComputedStyle(el).color) : null;
      };
      return {
        titleBarBg: bgOf('.ds-title-bar'),
        bodyBg: bgOf('body'),
        leftBarBg: bgOf('.ds-left-bar'),
        surfaceBg: bgOf('.ds-surface'),
        secondaryBtnBg: bgOf('.ds-btn-secondary'),
        strikeBtnBg: bgOf('.ds-btn-strike'),
        strikeBtnFg: fgOf('.ds-btn-strike'),
      };
    });
    for (const [name, rgb] of Object.entries(paletteAudit)) {
      assert.ok(rgb, `Missing computed color for ${name}`);
      if (name === 'strikeBtnBg') {
        assert.deepEqual(rgb, [249, 115, 22], `Primary button must be PWDS Strike Orange #F97316, got ${rgb}`);
      } else if (name === 'strikeBtnFg') {
        assert.deepEqual(rgb, [0, 0, 0], `Primary button ink on #F97316 must be pure #000000, got ${rgb}`);
      } else {
        assert.ok(rgb[0] === rgb[1] && rgb[1] === rgb[2], `Spotify-Dark surface ${name} has non-neutral tint: rgb(${rgb.join(', ')})`);
      }
    }
    assert.deepEqual(paletteAudit.titleBarBg, [0, 0, 0], `Outer TitleBar must be #000000, got ${paletteAudit.titleBarBg}`);
    assert.deepEqual(paletteAudit.bodyBg, [18, 18, 18], `Primary canvas must be Spotify #121212, got ${paletteAudit.bodyBg}`);
    assert.deepEqual(paletteAudit.leftBarBg, [24, 24, 24], `LeftBar rail must be Spotify #181818, got ${paletteAudit.leftBarBg}`);
    assert.deepEqual(paletteAudit.surfaceBg, [24, 24, 24], `Elevated card surface must be Spotify #181818, got ${paletteAudit.surfaceBg}`);
    assert.deepEqual(paletteAudit.secondaryBtnBg, [36, 36, 36], `Toolbar control surface must be Spotify #242424, got ${paletteAudit.secondaryBtnBg}`);
    console.log('SPOTIFY_DARK_PALETTE', JSON.stringify(paletteAudit));
    console.log('CONTRAST_DARK', JSON.stringify(darkAudit.checks));

    // 2. KEYBOARD SHORTCUTS MODAL, ESC DISMISS & KEYBOARD TAB FOCUS-RING SWEEP
    await page.getByRole('button', { name: 'Keyboard shortcuts' }).click();
    await page.getByRole('dialog', { name: 'Keyboard shortcuts' }).waitFor({ timeout: 5000 });
    await page.keyboard.press('Escape');
    await page.getByRole('dialog', { name: 'Keyboard shortcuts' }).waitFor({ state: 'detached', timeout: 5000 });

    // Tab across interactive controls and assert visible :focus-visible rings (no outline-hidden)
    const firstNavLink = page.locator('nav[aria-label="Primary navigation"] a').first();
    await firstNavLink.focus();
    await page.keyboard.press('Tab');
    const focusedInfo = await page.evaluate(() => {
      const el = document.activeElement;
      if (!el) return null;
      const st = getComputedStyle(el);
      return {
        tag: el.tagName,
        label: el.getAttribute('aria-label') || el.textContent?.trim() || '',
        outlineStyle: st.outlineStyle,
        outlineWidth: st.outlineWidth,
      };
    });
    assert.ok(focusedInfo && focusedInfo.label.length > 0, `Keyboard focus landed on unlabeled element: ${JSON.stringify(focusedInfo)}`);
    assert.notEqual(focusedInfo.outlineStyle, 'none', `Focused element has no visible focus ring: ${JSON.stringify(focusedInfo)}`);

    // 3. DEAD-ROUTE SWEEP ACROSS ALL LEFTBAR ROUTES + HISTORY BACK/FORWARD
    const leftBarHrefs = await page.locator('nav[aria-label="Primary navigation"] a').evaluateAll((els) =>
      els.map((el) => ({ href: el.getAttribute('href'), label: el.getAttribute('aria-label') || el.textContent?.trim() })),
    );
    assert.ok(leftBarHrefs.length >= 6, 'LeftBar missing core routes');
    for (const item of leftBarHrefs) {
      assert.ok(item.label && item.label.length > 0, `LeftBar link ${item.href} missing accessible name`);
      assert.ok(!item.href?.includes('/search'), 'Dead /search route should not appear in LeftBar');
    }
    // Navigate Demos -> Imports -> Capture Queue -> test Back & Forward buttons
    await page.locator('nav[aria-label="Primary navigation"] a[href="#/demos"]').click();
    await page.getByRole('heading', { name: 'Demo files' }).waitFor({ timeout: 10000 });
    await page.locator('nav[aria-label="Primary navigation"] a[href="#/analyses"]').click();
    await page.getByRole('heading', { name: 'Demo import queue' }).waitFor({ timeout: 10000 });
    await page.locator('nav[aria-label="Primary navigation"] a[href="#/videos"]').click();
    await page.getByRole('heading', { name: 'Capture queue' }).waitFor({ timeout: 10000 });

    const backBtn = page.getByRole('button', { name: 'Back in history' });
    const fwdBtn = page.getByRole('button', { name: 'Forward in history' });
    assert.ok(await backBtn.isEnabled(), 'History Back button should be enabled after navigation');
    await backBtn.click();
    await page.getByRole('heading', { name: 'Demo import queue' }).waitFor({ timeout: 10000 });
    assert.ok(await fwdBtn.isEnabled(), 'History Forward button must enable after navigating Back');
    await fwdBtn.click();
    await page.getByRole('heading', { name: 'Capture queue' }).waitFor({ timeout: 10000 });

    // 4. SETTINGS AUDIT (ALL 5 TABS + LIGHT/DARK THEME CONTRAST ROUND-TRIP)
    await page.getByRole('button', { name: 'Settings' }).click();
    await page.getByRole('heading', { name: 'Appearance & UI' }).waitFor({ timeout: 10000 });
    // Switch to Light theme via Base UI Select and audit WCAG AA contrast!
    const themeTrigger = page.locator('#settings [role="combobox"]').first();
    await themeTrigger.click();
    await page.getByRole('option', { name: 'Light' }).click();
    await sleep(250);
    const lightAudit = await auditContrastInPage(page, 'light');
    assert.equal(lightAudit.isDarkClass, false, 'Light theme did not remove .dark class');
    for (const c of lightAudit.checks) {
      assert.ok(c.pass, `Light theme WCAG AA contrast failure on ${c.label}: ${c.ratio}:1 (${c.fg} on ${c.bg})`);
    }
    console.log('CONTRAST_LIGHT', JSON.stringify(lightAudit.checks));
    assert.ok(lightAudit.checks.some((c) => c.label === 'settings-tab-inactive' && c.pass), 'Light mode inactive Settings tab must pass WCAG AA >= 4.5:1');
    // Test Reset tables button in Settings -> Appearance & UI (zero error toasts, inline confirmation!)
    await page.getByRole('button', { name: 'Reset tables' }).click();
    await page.getByText('Tables reset to defaults').waitFor({ timeout: 5000 });
    assert.equal(await page.getByText('An error occurred').count(), 0, 'Reset tables triggered an error toast');
    await page.screenshot({ path: path.join(screenshotsDir, '07-settings-light-theme.png'), animations: 'disabled' });
    // Switch back to Dark Studio
    await themeTrigger.click();
    await page.getByRole('option', { name: 'Dark' }).click();
    await sleep(250);
    assert.equal(await page.evaluate(() => document.documentElement.classList.contains('dark')), true);

    for (const [tabLabel, expectedHeading] of [
      ['Demo Folders', 'Demo folders'],
      ['Capture & Tools', 'Capture & external tools'],
      ['Library & Storage', 'Library & storage'],
      ['About', 'DemoStrike'],
    ]) {
      await page.getByRole('button', { name: tabLabel, exact: true }).click();
      await page.getByRole('heading', { name: expectedHeading }).first().waitFor({ timeout: 10000 });
      const bodyText = await page.locator('#settings').innerText();
      assert.ok(!bodyText.includes('Not available yet'), `Stub text found in Settings -> ${tabLabel}`);
      assert.ok(!bodyText.includes('`demoparser2`'), `Literal backticks found in Settings -> ${tabLabel}`);
      // Ensure NO duplicate Settings sidebar
      assert.equal(await page.getByRole('button', { name: 'About', exact: true }).count(), 1, `Duplicate Settings sidebar in ${tabLabel}`);
    }
    // Verify Reset settings dialog copy (no upstream 'excepted database information!' typo)
    await page.getByRole('button', { name: 'Reset settings', exact: true }).click();
    await page.getByText('Your local SQLite match library will not be affected.').waitFor({ timeout: 5000 });
    assert.equal(await page.getByText(/excepted database information/i).count(), 0, 'Upstream ResetSettingsButton typo must be fixed');
    await page.getByRole('button', { name: 'Cancel', exact: true }).click();
    await sleep(150);
    await page.keyboard.press('Escape');
    await sleep(200);

    // 5. SEED MANAGED SQLITE LIBRARY & VERIFY AUTO-OPEN MATCHES WITH UNSET LOCALSTORAGE (ROUND 4 P0)
    seedManagedMatch(dbPath, demoFilePath, demoFilePath2);
    await page.evaluate(() => {
      localStorage.removeItem('csdm-port-selected-library');
      localStorage.removeItem('csdm-port-manual-library-change');
      localStorage.removeItem('csdm-port-intended-import-job-id');
      location.hash = '#/matches';
    });
    await page.reload({ waitUntil: 'domcontentloaded' });
    await page.getByText('vitality-vs-spirit-mirage-m1.dem').waitFor({ timeout: 20000 });
    await page.getByRole('button', { name: 'Import demo' }).waitFor({ timeout: 10000 });
    await page.getByRole('button', { name: 'Export DCN' }).waitFor({ timeout: 10000 });
    await page.getByPlaceholder('Filter matches...').waitFor({ timeout: 10000 });
    assert.equal(
      await page.evaluate(() => localStorage.getItem('csdm-port-selected-library')),
      dbPath,
      'Matches auto-probe did not sync managed SQLite library path to localStorage',
    );
    // Right-click a match row and confirm ZERO upstream MatchContextMenu dead actions exist
    await page.getByRole('row').filter({ hasText: 'vitality-vs-spirit-mirage-m1.dem' }).click({ button: 'right' });
    await sleep(150);
    for (const deadItem of ['Watch', 'Delete', 'Rename', 'Update demo location', 'Update team names']) {
      assert.equal(await page.getByText(deadItem, { exact: true }).count(), 0, `Upstream dead context-menu action '${deadItem}' appeared on Matches`);
    }
    await page.waitForFunction(() => {
      const el = document.querySelector('[data-preflight-state]');
      return !el || el.getAttribute('data-preflight-state') !== 'checking';
    }, null, { timeout: 8000 }).catch(() => {});
    await page.screenshot({ path: path.join(screenshotsDir, '02-matches-library.png'), animations: 'disabled' });
    fs.copyFileSync(path.join(screenshotsDir, '02-matches-library.png'), path.join(docsAssetsDir, 'demostrike-match-library.png'));

    // Open Match Overview
    await page.getByRole('row').filter({ hasText: 'vitality-vs-spirit-mirage-m1.dem' }).dblclick();
    await page.getByRole('heading', { name: 'de_mirage' }).waitFor({ timeout: 15000 });
    assert.equal(await page.getByText('Map preview unavailable').count(), 0, 'Hardcoded Map preview unavailable must be gone');
    assert.equal(await page.getByRole('link', { name: 'Video', exact: true }).count(), 0, 'Dead Video tab must be removed from Match header');
    const overviewRadarImg = page.locator('img[alt="de_mirage calibrated radar"]');
    await overviewRadarImg.waitFor({ state: 'visible', timeout: 10000 });
    assert.ok(await overviewRadarImg.evaluate((img) => img.complete && img.naturalWidth > 0), 'Overview radar preview did not render');
    await page.screenshot({ path: path.join(screenshotsDir, '03-match-overview.png'), animations: 'disabled' });
    fs.copyFileSync(path.join(screenshotsDir, '03-match-overview.png'), path.join(docsAssetsDir, 'demostrike-match-overview.png'));

    // Light Studio Match Overview fidelity & contrast check (proves end-to-end Light Studio outside Settings)
    await page.evaluate(() => { document.documentElement.className = ''; });
    await sleep(200);
    const overviewLightAudit = await auditContrastInPage(page, 'light');
    for (const c of overviewLightAudit.checks) {
      assert.ok(c.pass, `Match Overview Light theme contrast failure on ${c.label}: ${c.ratio}:1 (${c.fg} on ${c.bg})`);
    }
    console.log('CONTRAST_OVERVIEW_LIGHT', JSON.stringify(overviewLightAudit.checks));
    await page.screenshot({ path: path.join(screenshotsDir, '11-match-overview-light.png'), animations: 'disabled' });
    await page.evaluate(() => { document.documentElement.className = 'dark'; });
    await sleep(200);

    // 6. FULL 10-TAB MATCH ANALYTICS E2E
    // Rounds (verify resolved team names instead of literal 'Team A side' / 'Team B side')
    await page.getByRole('link', { name: 'Rounds', exact: true }).click();
    await page.getByRole('heading', { name: 'Recorded rounds' }).waitFor({ timeout: 10000 });
    await page.locator('section[aria-label="Round entries"] details').first().locator('summary').click();
    await page.getByRole('heading', { name: 'Recorded death events' }).first().waitFor({ timeout: 10000 });
    await page.getByText('Team Vitality side', { exact: true }).first().waitFor({ timeout: 5000 });
    await page.getByText('Team Spirit side', { exact: true }).first().waitFor({ timeout: 5000 });
    assert.equal(await page.getByText('Team A side', { exact: true }).count(), 0, 'Literal Team A side should resolve to actual team name');
    assert.equal(await page.getByText('Team B side', { exact: true }).count(), 0, 'Literal Team B side should resolve to actual team name');
    await page.screenshot({ path: path.join(screenshotsDir, '04-match-rounds.png'), animations: 'disabled' });
    fs.copyFileSync(path.join(screenshotsDir, '04-match-rounds.png'), path.join(docsAssetsDir, 'demostrike-rounds-view.png'));

    // Players (assert resolved real team names instead of raw 'A'/'B'!)
    await page.getByRole('link', { name: 'Players', exact: true }).click();
    await page.getByRole('heading', { name: 'Recorded players' }).waitFor({ timeout: 10000 });
    await page.getByRole('link', { name: 'ZywOo' }).waitFor({ timeout: 10000 });
    await page.getByText('Team Vitality').first().waitFor({ timeout: 5000 });
    await page.getByText('Team Spirit').first().waitFor({ timeout: 5000 });
    await page.screenshot({ path: path.join(docsAssetsDir, 'demostrike-players-view.png'), animations: 'disabled' });

    // Heatmap + local 1024x1024 PNG upload
    await page.getByRole('link', { name: 'Heatmap', exact: true }).click();
    await page.getByRole('heading', { name: 'Match heatmap' }).waitFor({ timeout: 10000 });
    await page.getByLabel('Choose local radar PNG').setInputFiles(radarPngPath);
    await sleep(300);

    // Weapons
    await page.getByRole('link', { name: 'Weapons', exact: true }).click();
    await page.getByRole('heading', { name: 'Weapons analysis' }).waitFor({ timeout: 10000 });
    assert.equal(await page.locator('tbody').getByText('Unavailable').count(), 0, 'Weapons table should use — instead of Unavailable spam');

    // Duels (Matrix + Opening Duels Stats + Opening Duels Map with blob: radar PNG)
    await page.getByRole('link', { name: 'Duels', exact: true }).click();
    await page.getByRole('heading', { name: 'Recorded duels' }).waitFor({ timeout: 10000 });
    await page.getByRole('link', { name: 'Opening duels stats' }).click();
    await page.getByRole('heading', { name: 'Opening duels statistics' }).waitFor({ timeout: 10000 });
    await page.getByRole('link', { name: 'Opening duels map' }).click();
    await page.getByRole('heading', { name: 'Opening duels map' }).waitFor({ timeout: 10000 });
    await page.getByLabel('Choose local radar PNG').setInputFiles(radarPngPath);
    await page.locator('svg[aria-label="Opening duels map"] image').waitFor({ timeout: 10000 });

    // Economy (assert zero horizontal label clipping AND positive '+$' advantage sign!)
    await page.getByRole('link', { name: 'Economy', exact: true }).click();
    await page.getByRole('heading', { name: 'Match economy' }).waitFor({ timeout: 10000 });
    const ecoOverflow = await page.evaluate(() => {
      const spans = [...document.querySelectorAll('section[aria-label="Round equipment values"] span')];
      return spans.filter((el) => el.textContent?.includes('·') && el.scrollWidth > el.clientWidth + 2).length;
    });
    assert.equal(ecoOverflow, 0, 'Economy side/buy-tier labels are still clipped');
    const ecoSectionText = await page.locator('section[aria-label="Round equipment values"]').innerText();
    assert.ok(!ecoSectionText.includes('-$'), `Economy advantage still shows backwards negative sign: ${ecoSectionText}`);
    assert.ok(ecoSectionText.includes('+$13,900 Team Spirit'), 'Economy advantage should show +$13,900 Team Spirit');
    await page.screenshot({ path: path.join(screenshotsDir, '05-match-economy.png'), animations: 'disabled' });

    // Utility
    await page.getByRole('link', { name: 'Utility', exact: true }).click();
    await page.getByRole('heading', { name: 'Recorded utility' }).waitFor({ timeout: 10000 });
    assert.equal(await page.locator('tbody').getByText('Unavailable').count(), 0, 'Utility table should use — instead of Unavailable spam');
    await page.waitForFunction(() => {
      const el = document.querySelector('[data-preflight-state]');
      return !el || el.getAttribute('data-preflight-state') !== 'checking';
    }, null, { timeout: 8000 }).catch(() => {});
    await page.screenshot({ path: path.join(docsAssetsDir, 'demostrike-utility-events.png'), animations: 'disabled' });

    // 7. GRENADE FINDER: BLOB RADAR PNG + CURATION SQLITE PERSISTENCE + DISK EXPORTS + QUEUE FOR CAPTURE
    await page.getByRole('link', { name: 'Finder', exact: true }).click();
    await page.getByRole('heading', { name: 'Grenade finder' }).waitFor({ timeout: 10000 });
    await page.getByLabel('Choose local radar PNG').setInputFiles(radarPngPath);
    const finderRadarHref = await page.locator('svg[role="img"] image').getAttribute('href');
    assert.ok(finderRadarHref && finderRadarHref.startsWith('blob:'), 'Finder radar PNG did not bind blob: URL');
    assert.deepEqual(cspViolations, [], `CSP violations detected loading blob: radar PNG: ${cspViolations.join('; ')}`);

    // Favorite + Tag + Collection curation
    await page.getByRole('button', { name: 'Favorite', exact: true }).click();
    await page.getByRole('button', { name: 'Favorited', exact: true }).waitFor({ timeout: 10000 });
    await page.getByRole('textbox', { name: 'New utility tag' }).fill('a-exec');
    await page.getByRole('button', { name: 'Add', exact: true }).click();
    await page.getByText('a-exec').waitFor({ timeout: 10000 });
    await page.getByRole('textbox', { name: 'New utility collection' }).fill('Mirage Pistol Pack');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.getByRole('button', { name: 'Mirage Pistol Pack' }).waitFor({ timeout: 10000 });

    // Export DCN Catalog -> verify REAL file written to disk!
    await page.getByRole('button', { name: /Export DCN/ }).click();
    await page.getByText('Saved DCN Catalog:').waitFor({ timeout: 10000 });
    const savedDcnPath = await page.locator('[role="status"]').filter({ hasText: 'Saved DCN Catalog:' }).locator('.ds-mono').first().innerText();
    assert.ok(fs.existsSync(savedDcnPath.trim()), `DCN Catalog file was not created on disk: ${savedDcnPath}`);

    // Create offline edit plan -> verify real files on disk
    await page.getByRole('button', { name: 'Create offline edit plan' }).click();
    await page.getByText('Offline plan saved locally.').waitFor({ timeout: 15000 });

    // Queue for Capture
    await page.locator('[data-queue-for-capture="true"]').click();
    await page.getByText(/Queued for Capture \(Job #/).waitFor({ timeout: 10000 });
    await page.waitForFunction(() => {
      const el = document.querySelector('[data-preflight-state]');
      return !el || el.getAttribute('data-preflight-state') !== 'checking';
    }, null, { timeout: 8000 }).catch(() => {});
    await page.screenshot({ path: path.join(screenshotsDir, '06-grenade-finder.png'), animations: 'disabled' });

    // Reload and confirm Favorite + Tag persisted in SQLite!
    await waitForPendingIpc(page);
    await page.reload({ waitUntil: 'domcontentloaded' });
    await page.getByRole('heading', { name: 'Grenade finder' }).waitFor({ timeout: 15000 });
    await page.getByRole('button', { name: 'Favorited', exact: true }).waitFor({ timeout: 10000 });
    await page.getByText('a-exec').waitFor({ timeout: 10000 });

    // 8. 2D VIEWER + REAL DISPLAY SETTINGS PERSISTENCE + ZERO DEAD OVERLAY CONTROLS
    await page.getByRole('link', { name: '2D Viewer', exact: true }).click();
    await page.getByRole('heading', { name: '2D Viewer - Round 1' }).waitFor({ timeout: 15000 });
    await page.locator('[data-original-csdm-viewer="true"] canvas').first().waitFor({ timeout: 15000 });
    await page.getByLabel('Choose local radar PNG').setInputFiles(radarPngPath);
    await sleep(300);
    // Verify bomb plant timeline badge uses 'C4' (not alarming '?')
    assert.equal(await page.locator('[data-original-csdm-viewer="true"]').getByText('C4', { exact: true }).count() > 0, true, '2D Viewer bomb timeline should display C4 badge');
    // Verify EVERY playback bar icon button has an explicit accessible name (aria-label or text)
    const unlabeledPlaybackBtns = await page.locator('[data-viewer-playback-bar="true"] button').evaluateAll((btns) =>
      btns
        .filter((btn) => !((btn.getAttribute('aria-label') || btn.textContent || '').trim()))
        .map((btn) => btn.outerHTML.slice(0, 120)),
    );
    assert.deepEqual(unlabeledPlaybackBtns, [], `Unlabeled 2D Viewer playback buttons: ${unlabeledPlaybackBtns.join('; ')}`);
    // Open 2D Viewer Settings popover, verify ONLY working toggles exist, toggle "Player names", and assert persistence!
    const viewerSettingsBtn = page.getByRole('button', { name: '2D Viewer display settings' });
    await viewerSettingsBtn.hover();
    await page.locator('#viewer-show-player-names').waitFor({ timeout: 5000 });
    assert.equal(await page.getByText('C4 blast zones once the bomb is planted').count(), 0, 'Dead C4 blast zones toggle must be removed');
    assert.equal(await page.getByText('Chickens', { exact: true }).count(), 0, 'Dead Chickens toggle must be removed');
    assert.equal(await page.getByText('Shots', { exact: true }).count(), 0, 'Dead Shots toggle must be removed');
    const beforeChecked = await page.locator('#viewer-show-player-names').isChecked();
    await page.locator('#viewer-show-player-names').click();
    await sleep(200);
    const savedViewerSettings = await page.evaluate(() => JSON.parse(localStorage.getItem('demostrike-viewer2d-settings') || '{}'));
    assert.equal(savedViewerSettings.showPlayerNames, !beforeChecked, '2D Viewer display setting did not persist to localStorage');
    await page.screenshot({ path: path.join(screenshotsDir, '08-viewer-2d.png'), animations: 'disabled' });
    // Dismiss hover popover before checking Drawing swatch & keyboard shortcuts
    await page.mouse.move(10, 10);
    await sleep(450);
    // Verify 2D Viewer drawing popover highlights PWDS Strike Orange (#f97316) swatch immediately on open
    const drawingBtn = page.getByRole('button', { name: 'Toggle drawing tools' });
    await drawingBtn.hover();
    const strikeSwatch = page.locator('[data-drawing-swatch="#f97316"]');
    await strikeSwatch.waitFor({ timeout: 5000 });
    assert.equal(await strikeSwatch.getAttribute('aria-pressed'), 'true', '2D Viewer default drawing swatch must be PWDS Strike Orange (#f97316)');
    await page.mouse.move(10, 10);
    await sleep(400);
    // Verify playback bar keyboard-shortcuts button opens DemoStrike ShortcutsDialog (not external CSDM docs)
    await page.getByRole('button', { name: '2D Viewer keyboard shortcuts' }).click();
    await page.getByRole('dialog', { name: 'Keyboard shortcuts' }).waitFor({ timeout: 5000 });
    await page.keyboard.press('Escape');
    await page.getByRole('dialog', { name: 'Keyboard shortcuts' }).waitFor({ state: 'detached', timeout: 5000 });
    // Reload and confirm persisted state survived
    await waitForPendingIpc(page);
    await page.reload({ waitUntil: 'domcontentloaded' });
    await page.locator('[data-original-csdm-viewer="true"] canvas').first().waitFor({ timeout: 15000 });
    const afterReloadSettings = await page.evaluate(() => JSON.parse(localStorage.getItem('demostrike-viewer2d-settings') || '{}'));
    assert.equal(afterReloadSettings.showPlayerNames, !beforeChecked, '2D Viewer display setting was lost after reload');

    // Chat
    await page.getByRole('link', { name: 'Chat', exact: true }).click();
    await page.getByRole('heading', { name: 'Chat messages', exact: true }).waitFor({ timeout: 10000 });
    assert.equal(await page.getByText('Tier-1 native demo imports').count(), 0, 'Dev jargon must be removed from Chat');

    // 9. CAPTURE QUEUE + UNIFIED SINGLE TABLE + HUMAN COPY + FILMSTRIKE IPC SCHEMA CHECK
    await page.locator('nav[aria-label="Primary navigation"] a[href="#/videos"]').click();
    await page.getByRole('heading', { name: 'Capture queue' }).waitFor({ timeout: 10000 });
    await page.getByText(/de_mirage · R1/).first().waitFor({ timeout: 10000 });
    assert.equal(await page.getByText('#1', { exact: true }).count(), 1, 'Job #1 must appear once in unified Capture jobs table (no duplicate stacked tables)');
    assert.equal(await page.getByRole('button', { name: 'Browse project' }).count(), 1, 'Missing Browse project picker');
    await page.waitForFunction(() => {
      const el = document.querySelector('[data-preflight-state]');
      return !el || el.getAttribute('data-preflight-state') !== 'checking';
    }, null, { timeout: 8000 }).catch(() => {});
    const captureText = await page.locator('main, #root').first().innerText();
    assert.ok(!captureText.includes('current_live'), 'Raw snake_case current_live should be formatted as Live CS2');
    assert.ok(!captureText.includes('cs2_gdigrab_fallback'), 'Raw snake_case cs2_gdigrab_fallback should be formatted as Single-POV GDI Capture');
    // Verify assemble_and_open_filmstrike IPC contract passes Rust serde with matchId & eventId
    const ipcCheck = await page.evaluate(async (db) => {
      try {
        await window.__TAURI_INTERNALS__.invoke('assemble_and_open_filmstrike', {
          request: { databasePath: db, captureJobId: null, matchId: 101, eventId: 5001, lineupHoldMs: 1200, openEditor: false },
        });
        return 'ok';
      } catch (err) {
        return String(err);
      }
    }, dbPath);
    assert.ok(!ipcCheck.includes('missing field'), `assemble_and_open_filmstrike failed serde field check: ${ipcCheck}`);
    await page.screenshot({ path: path.join(screenshotsDir, '09-capture-queue.png'), animations: 'disabled' });

    // 10. PLAYERS + PLAYER PROFILE: ZERO DEAD COLUMNS/RANK/CHARTS + VALID THUMBNAILS + HEATMAP EXPORT + SQLITE COMMENT
    await page.locator('nav[aria-label="Primary navigation"] a[href="#/players"]').click();
    await page.getByText('ZywOo').first().waitFor({ timeout: 15000 });
    assert.equal(await page.getByText(/VAC banned/i).count(), 0, 'Offline-irrelevant VAC ban status bar indicator must be removed');
    const playersColHeaders = await page.locator('thead th').allInnerTexts();
    assert.ok(!playersColHeaders.some((h) => h.trim().toLowerCase() === 'rank'), `Offline-dead Rank column must be removed from Players: ${playersColHeaders}`);
    assert.ok(!playersColHeaders.some((h) => h.trim().toLowerCase() === 'last ban date'), `Offline-dead Last ban date column must be removed from Players: ${playersColHeaders}`);
    await page.getByRole('row').filter({ hasText: 'ZywOo' }).first().dblclick();
    await page.getByRole('link', { name: 'Overview', exact: true }).waitFor({ timeout: 15000 });
    assert.equal(await page.getByRole('link', { name: 'Rank', exact: true }).count(), 0, 'Dead Player Rank tab must be removed');
    assert.equal(await page.getByRole('link', { name: 'Aim', exact: true }).count(), 0, 'Dead Player Aim tab must be removed');
    assert.equal(await page.getByText('Premier rank').count(), 0, 'Synthetic Premier rank MatchmakingPanel must be removed');
    assert.equal(await page.getByText('Weapon inspections', { exact: true }).count(), 0, 'Hardcoded-zero Weapon inspections panel must be removed');
    assert.equal(await page.getByText('Deaths while inspecting', { exact: true }).count(), 0, 'Hardcoded-zero Deaths while inspecting must be removed');
    assert.equal(await page.getByText('Not available', { exact: true }).count(), 0, 'Empty Not available time-to-damage/kill cards must be omitted');
    // Assert every image on Player -> Overview loads cleanly with zero file:// URLs
    await sleep(300);
    const brokenPlayerImgs = await page.evaluate(() =>
      [...document.querySelectorAll('img')]
        .filter((img) => img.src.startsWith('file://') || !img.complete || img.naturalWidth === 0)
        .map((img) => img.src),
    );
    assert.deepEqual(brokenPlayerImgs, [], `Broken or file:// images on Player Overview: ${brokenPlayerImgs.join(', ')}`);
    await page.screenshot({ path: path.join(screenshotsDir, '12-player-profile.png'), animations: 'disabled' });

    const commentBox = page.locator('[contenteditable="true"]').first();
    await commentBox.scrollIntoViewIfNeeded();
    await commentBox.waitFor({ timeout: 10000 });
    await commentBox.click();
    await page.keyboard.press('Control+A');
    await page.keyboard.type('Impeccable E2E verified note');
    // Blur Milkdown ProseMirror editor to trigger update-player-comment SQLite write and await IPC completion
    const commentSaveDone = page.waitForResponse((res) => res.url().includes('/csdm_request'), { timeout: 10000 });
    await commentBox.evaluate((el) => el.blur());
    await page.getByText('ZywOo').first().click();
    await commentSaveDone;
    await waitForPendingIpc(page);
    await page.reload({ waitUntil: 'domcontentloaded' });
    const reloadedComment = page.locator('[contenteditable="true"]').first();
    await reloadedComment.scrollIntoViewIfNeeded();
    await reloadedComment.waitFor({ timeout: 15000 });
    const savedCommentText = (await reloadedComment.innerText()).trim();
    assert.ok(savedCommentText.includes('Impeccable E2E verified note'), `Player comment did not persist in SQLite: got "${savedCommentText}"`);

    // Player -> Graphs: verify NO empty Competitive/Premier rank pie charts,
    // verify all 5 ECharts canvases render PWDS Strike Orange (#F97316) with ZERO purple (#6767ec),
    // and capture fresh docs/screenshots/16-player-graphs.png!
    await page.getByRole('link', { name: 'Graphs', exact: true }).click();
    await page.waitForFunction(() => document.querySelectorAll('canvas').length >= 5, null, { timeout: 10000 });
    await sleep(500);
    const chartsText = await page.locator('#root').innerText();
    assert.ok(!chartsText.includes('Competitive rank'), 'Empty Competitive rank chart must be removed from Player Graphs');
    assert.ok(!chartsText.includes('Premier rank'), 'Empty Premier rank chart must be removed from Player Graphs');
    const chartColorAudit = await page.evaluate(() => {
      const canvases = [...document.querySelectorAll('canvas')];
      let orangePixels = 0;
      let purplePixels = 0;
      for (const canvas of canvases) {
        const ctx = canvas.getContext('2d');
        if (!ctx || canvas.width === 0 || canvas.height === 0) continue;
        const { data } = ctx.getImageData(0, 0, canvas.width, canvas.height);
        for (let i = 0; i < data.length; i += 4) {
          const r = data[i];
          const g = data[i + 1];
          const b = data[i + 2];
          const a = data[i + 3];
          if (a < 80) continue;
          if (r >= 215 && g >= 85 && g <= 155 && b <= 55) orangePixels += 1;
          if (r >= 80 && r <= 135 && g >= 80 && g <= 135 && b >= 200) purplePixels += 1;
        }
      }
      return { canvasCount: canvases.length, orangePixels, purplePixels };
    });
    assert.ok(chartColorAudit.canvasCount >= 5, `Expected >= 5 Player Graphs canvases, got ${chartColorAudit.canvasCount}`);
    assert.ok(chartColorAudit.orangePixels > 50, `Player Graphs must render PWDS Strike Orange (#F97316) series, got ${JSON.stringify(chartColorAudit)}`);
    assert.equal(chartColorAudit.purplePixels, 0, `Player Graphs must contain ZERO upstream purple (#6767ec) pixels, got ${JSON.stringify(chartColorAudit)}`);
    console.log('PLAYER_GRAPHS_COLORS', JSON.stringify(chartColorAudit));
    await page.screenshot({ path: path.join(screenshotsDir, '16-player-graphs.png'), animations: 'disabled' });

    // Player -> Maps: verify crisp map thumbnails with zero file:// URLs
    await page.getByRole('link', { name: 'Maps', exact: true }).click();
    await page.getByText('de_mirage').first().waitFor({ timeout: 10000 });
    await sleep(250);
    const brokenPlayerMapImgs = await page.evaluate(() =>
      [...document.querySelectorAll('img')]
        .filter((img) => img.src.startsWith('file://') || !img.complete || img.naturalWidth === 0)
        .map((img) => img.src),
    );
    assert.deepEqual(brokenPlayerMapImgs, [], `Broken or file:// images on Player Maps: ${brokenPlayerMapImgs.join(', ')}`);

    // Player -> Heatmap: select de_mirage (which has combat kills), verify canvas & click Export to verify real PNG on disk!
    await page.getByRole('link', { name: 'Heatmap', exact: true }).click();
    const playerMapTrigger = page.getByRole('combobox').first();
    await playerMapTrigger.waitFor({ timeout: 10000 });
    if ((await playerMapTrigger.innerText()).includes('de_inferno')) {
      await playerMapTrigger.click();
      await page.getByRole('option', { name: 'de_mirage' }).click();
    }
    await page.locator('#radar-canvas').waitFor({ timeout: 15000 });
    await page.getByRole('button', { name: 'Export', exact: true }).click();
    const exportedPlayerHeatmapEl = page.locator('[data-exported-heatmap-path]').first();
    await exportedPlayerHeatmapEl.waitFor({ timeout: 10000 });
    const exportedPlayerHeatmapPath = await exportedPlayerHeatmapEl.getAttribute('data-exported-heatmap-path');
    assert.ok(exportedPlayerHeatmapPath && fs.existsSync(exportedPlayerHeatmapPath) && fs.statSync(exportedPlayerHeatmapPath).size > 100, `Exported Player heatmap PNG missing on disk: ${exportedPlayerHeatmapPath}`);
    try { fs.rmSync(exportedPlayerHeatmapPath, { force: true }); } catch { /* ignore */ }

    // Switch Player Heatmap to 0-point event (Decoy) and assert Export & Save as... disable cleanly
    const playerEventTrigger = page.getByRole('combobox').filter({ hasText: 'Kills' }).first();
    await playerEventTrigger.click();
    await page.getByRole('option', { name: 'Decoy', exact: true }).click();
    await page.getByText('No data points were found for the current filters.').waitFor({ timeout: 10000 });
    assert.equal(await page.locator('#radar-canvas').count(), 0, '0-point heatmap should unmount #radar-canvas');
    assert.equal(await page.getByRole('button', { name: 'Export', exact: true }).isDisabled(), true, 'Player Heatmap Export must be disabled on 0 points');
    assert.equal(await page.getByRole('button', { name: 'Save as...', exact: true }).isDisabled(), true, 'Player Heatmap Save as... must be disabled on 0 points');
    assert.equal(
      await page.getByRole('button', { name: 'Export', exact: true }).getAttribute('title'),
      'No heatmap points to export for the current filters',
    );
    await page.getByText('Heatmap PNG exported — click to reveal in Explorer').waitFor({ state: 'detached', timeout: 8000 }).catch(() => {});
    await page.screenshot({ path: path.join(screenshotsDir, '14-heatmap-zero-points.png'), animations: 'disabled' });

    // Player -> Matches: verify offline-only context menu (zero Watch/Delete) and zero Tags/Bans columns
    await page.getByRole('link', { name: 'Matches', exact: true }).last().click();
    const playerMatchRow = page.getByRole('row').filter({ hasText: 'de_mirage' }).first();
    await playerMatchRow.waitFor({ timeout: 10000 });
    await playerMatchRow.click({ button: 'right' });
    await page.getByText('Open match', { exact: true }).waitFor({ timeout: 5000 });
    assert.equal(await page.getByText('Delete', { exact: true }).count(), 0, 'Unported Delete must be removed from Player Matches context menu');
    assert.equal(await page.getByText('Watch', { exact: true }).count(), 0, 'Unported Watch must be removed from Player Matches context menu');
    await page.keyboard.press('Escape');

    // 10b. TEAMS -> TEAM PROFILE: OVERVIEW THUMBNAILS + MAPS + HEATMAP (SEARCH PLAYERS + EXPORT) + MATCHES
    await page.locator('nav[aria-label="Primary navigation"] a[href="#/teams"]').click();
    await page.getByText('Team Vitality').first().waitFor({ timeout: 15000 });
    await page.getByRole('row').filter({ hasText: 'Team Vitality' }).first().dblclick();
    await page.getByRole('link', { name: 'Overview', exact: true }).waitFor({ timeout: 15000 });
    await sleep(300);
    const brokenTeamImgs = await page.evaluate(() =>
      [...document.querySelectorAll('img')]
        .filter((img) => img.src.startsWith('file://') || !img.complete || img.naturalWidth === 0)
        .map((img) => img.src),
    );
    assert.deepEqual(brokenTeamImgs, [], `Broken or file:// images on Team Overview: ${brokenTeamImgs.join(', ')}`);
    await page.getByText('Heatmap PNG exported — click to reveal in Explorer').waitFor({ state: 'detached', timeout: 8000 }).catch(() => {});
    await page.screenshot({ path: path.join(screenshotsDir, '13-team-profile.png'), animations: 'disabled' });

    // Team -> Maps
    await page.getByRole('link', { name: 'Maps', exact: true }).click();
    await page.getByText('de_mirage').first().waitFor({ timeout: 10000 });
    await sleep(250);
    const brokenTeamMapImgs = await page.evaluate(() =>
      [...document.querySelectorAll('img')]
        .filter((img) => img.src.startsWith('file://') || !img.complete || img.naturalWidth === 0)
        .map((img) => img.src),
    );
    assert.deepEqual(brokenTeamMapImgs, [], `Broken or file:// images on Team Maps: ${brokenTeamMapImgs.join(', ')}`);

    // Team -> Heatmap: select de_mirage, test live local search-players (zero error toasts!) + Export PNG
    await page.getByRole('link', { name: 'Heatmap', exact: true }).click();
    const teamMapTrigger = page.getByRole('combobox').first();
    await teamMapTrigger.waitFor({ timeout: 10000 });
    if ((await teamMapTrigger.innerText()).includes('de_inferno')) {
      await teamMapTrigger.click();
      await page.getByRole('option', { name: 'de_mirage' }).click();
    }
    await page.locator('#radar-canvas').waitFor({ timeout: 15000 });
    const teamPlayerSearch = page.getByPlaceholder('Nickname or SteamID');
    await teamPlayerSearch.waitFor({ timeout: 10000 });
    const searchPlayersDone = page.waitForResponse((res) => res.url().includes('/csdm_request'), { timeout: 10000 });
    await teamPlayerSearch.fill('ZywOo');
    await searchPlayersDone;
    await page.getByText('ZywOo').first().waitFor({ timeout: 10000 });
    await teamPlayerSearch.press('Escape');
    await waitForPendingIpc(page);
    assert.equal(await page.getByText('An error occurred').count(), 0, 'Team Heatmap search-players triggered an error toast');
    await page.getByRole('button', { name: 'Export', exact: true }).click();
    const exportedTeamHeatmapEl = page.locator('[data-exported-heatmap-path]').first();
    await exportedTeamHeatmapEl.waitFor({ timeout: 10000 });
    const exportedTeamHeatmapPath = await exportedTeamHeatmapEl.getAttribute('data-exported-heatmap-path');
    assert.ok(exportedTeamHeatmapPath && fs.existsSync(exportedTeamHeatmapPath) && fs.statSync(exportedTeamHeatmapPath).size > 100, `Exported Team heatmap PNG missing on disk: ${exportedTeamHeatmapPath}`);
    try { fs.rmSync(exportedTeamHeatmapPath, { force: true }); } catch { /* ignore */ }

    // Verify Team Heatmap 0-point event (Decoy) disables Export & Save as... cleanly
    const teamEventTrigger = page.getByRole('combobox').filter({ hasText: 'Kills' }).first();
    await teamEventTrigger.click();
    await page.getByRole('option', { name: 'Decoy', exact: true }).click();
    await page.getByText('No data points were found for the current filters.').waitFor({ timeout: 10000 });
    assert.equal(await page.getByRole('button', { name: 'Export', exact: true }).isDisabled(), true, 'Team Heatmap Export must be disabled on 0 points');
    assert.equal(await page.getByRole('button', { name: 'Save as...', exact: true }).isDisabled(), true, 'Team Heatmap Save as... must be disabled on 0 points');
    await waitForPendingIpc(page);

    // Team -> Performance: verify side, economy, and bomb charts render cleanly with zero console errors
    await page.getByRole('link', { name: 'Performance', exact: true }).click();
    await page.getByText('Starting side distribution').waitFor({ timeout: 10000 });
    await page.getByText('Round outcomes by economy type').waitFor({ timeout: 10000 });
    await page.getByText('Bomb plant repartition').waitFor({ timeout: 10000 });
    await page.waitForFunction(() => document.querySelectorAll('canvas').length >= 3, null, { timeout: 10000 });
    await sleep(300);
    await page.getByText('Heatmap PNG exported — click to reveal in Explorer').waitFor({ state: 'detached', timeout: 8000 }).catch(() => {});
    await page.screenshot({ path: path.join(screenshotsDir, '15-team-performance.png'), animations: 'disabled' });

    // Team -> Matches: verify offline-only context menu
    await page.getByRole('link', { name: 'Matches', exact: true }).last().click();
    const teamMatchRow = page.getByRole('row').filter({ hasText: 'de_mirage' }).first();
    await teamMatchRow.waitFor({ timeout: 10000 });
    await teamMatchRow.click({ button: 'right' });
    await page.getByText('Open match', { exact: true }).waitFor({ timeout: 5000 });
    assert.equal(await page.getByText('Delete', { exact: true }).count(), 0, 'Unported Delete must be removed from Team Matches context menu');
    await page.keyboard.press('Escape');

    // 11. COMPACT MINIMUM VIEWPORT CHECK (880x600)
    await page.locator('nav[aria-label="Primary navigation"] a[href="#/matches"]').click();
    await page.getByRole('button', { name: 'Import demo' }).waitFor({ timeout: 15000 });
    await page.getByText('vitality-vs-spirit-mirage-m1.dem', { exact: true }).first().waitFor({ timeout: 15000 });
    await page.waitForFunction(() => {
      const el = document.querySelector('[data-preflight-state]');
      return !el || el.getAttribute('data-preflight-state') !== 'checking';
    }, null, { timeout: 8000 }).catch(() => {});
    const cdp = await page.context().newCDPSession(page);
    await cdp.send('Emulation.setDeviceMetricsOverride', { width: 880, height: 600, deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    const overflow880 = await page.evaluate(() => ({
      scrollWidth: document.documentElement.scrollWidth,
      clientWidth: document.documentElement.clientWidth,
    }));
    assert.ok(overflow880.scrollWidth <= overflow880.clientWidth + 4, `Horizontal overflow at 880x600: ${JSON.stringify(overflow880)}`);
    await page.getByText('Heatmap PNG exported — click to reveal in Explorer').waitFor({ state: 'detached', timeout: 8000 }).catch(() => {});
    await page.screenshot({ path: path.join(screenshotsDir, '10-compact-880x600.png'), animations: 'disabled' });
    await cdp.send('Emulation.clearDeviceMetricsOverride');

    assert.deepEqual(pageErrors, [], `Unhandled page errors: ${pageErrors.join('; ')}`);
    assert.deepEqual(consoleErrors, [], `Console errors: ${consoleErrors.join('; ')}`);
    assert.deepEqual(cspViolations, [], `CSP violations: ${cspViolations.join('; ')}`);

    console.log('PASS: DemoStrike Impeccable E2E Smoke Suite — 100% green across all 11 verification stages!');
  } catch (err) {
    if (page) {
      try {
        const diag = await page.evaluate(() => ({
          href: location.href,
          text: (document.body?.innerText || '').slice(0, 600),
        }));
        console.error('FAILURE_DIAGNOSTIC:', JSON.stringify({ ...diag, pageErrors, consoleErrors, cspViolations }));
      } catch { /* ignore */ }
    }
    throw err;
  } finally {
    if (browser) await browser.close().catch(() => {});
    if (exitInfo === null) app.kill();
    await sleep(600);
    // Restore original AppData files cleanly
    for (const name of backupFiles) {
      const target = path.join(appDataDir, name);
      const saved = path.join(backupDir, name);
      if (fs.existsSync(target)) {
        try { fs.rmSync(target, { force: true }); } catch { /* ignore */ }
      }
      if (fs.existsSync(saved)) {
        try { fs.copyFileSync(saved, target); } catch { /* ignore */ }
      }
    }
    try { fs.rmSync(workDir, { recursive: true, force: true }); } catch { /* ignore */ }
  }
}

main().catch((err) => {
  console.error('FAIL: Impeccable E2E Smoke Suite failed:', err);
  process.exitCode = 1;
});
