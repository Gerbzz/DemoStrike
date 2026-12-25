import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const testsDir = path.dirname(fileURLToPath(import.meta.url));
const candidateRoot = path.resolve(testsDir, '..');
const portedDir = path.join(candidateRoot, 'ported');
const tauriSrcDir = path.join(candidateRoot, 'src-tauri', 'src');

test('Wave 4C typed CSDM Tauri handlers are implemented and registered without duplicate symbols', () => {
  const csdmRs = fs.readFileSync(path.join(tauriSrcDir, 'csdm.rs'), 'utf8');
  const libRs = fs.readFileSync(path.join(tauriSrcDir, 'lib.rs'), 'utf8');

  const requiredMessages = [
    'init-application',
    'fetch-matches-table',
    'fetch-match-by-checksum',
    'fetch-2d-viewer-data',
    'fetch-match-heatmap-points',
    'fetch-match-grenades-throw',
    'fetch-players-table',
    'fetch-player-stats',
    'fetch-teams-table',
    'fetch-team',
  ];
  for (const msg of requiredMessages) {
    assert.ok(csdmRs.includes(`"${msg}"`), `csdm.rs missing dispatch for ${msg}`);
  }

  const requiredCommands = [
    'csdm_init_application',
    'csdm_fetch_matches_table',
    'csdm_fetch_match_by_checksum',
    'csdm_fetch_2d_viewer_data',
    'csdm_fetch_match_heatmap_points',
    'csdm_fetch_player_heatmap_points',
    'csdm_fetch_team_heatmap_points',
    'csdm_fetch_match_grenades_throw',
    'csdm_fetch_players_table',
    'csdm_fetch_player_stats',
    'csdm_fetch_teams_table',
    'csdm_fetch_team',
    'csdm_resolve_source_match',
    'csdm_get_utility_event_detail',
    'csdm_queue_utility_for_capture',
    'csdm_list_utility_capture_jobs',
  ];
  for (const cmd of requiredCommands) {
    assert.ok(csdmRs.includes(`pub fn ${cmd}`), `csdm.rs missing #[tauri::command] ${cmd}`);
    assert.ok(libRs.includes(`csdm::${cmd}`), `lib.rs missing generate_handler registration for csdm::${cmd}`);
  }

  const handlerBlock = libRs.match(/tauri::generate_handler!\[([\s\S]*?)\]/);
  assert.ok(handlerBlock, 'lib.rs missing tauri::generate_handler! block');
  const registeredSymbols = handlerBlock[1]
    .split(',')
    .map((entry) => entry.trim())
    .filter(Boolean)
    .map((entry) => entry.split('::').pop());
  const seen = new Set();
  for (const sym of registeredSymbols) {
    assert.ok(!seen.has(sym), `Duplicate Tauri command symbol in lib.rs: ${sym}`);
    seen.add(sym);
  }
});

test('Wave 4C WebSocketClient routes all 10 CSDM queries to typed Tauri commands with csdm_request fallback', () => {
  const wsClient = fs.readFileSync(path.join(portedDir, 'web-socket-client.ts'), 'utf8');
  const pairs = [
    ['init-application', 'csdm_init_application'],
    ['fetch-matches-table', 'csdm_fetch_matches_table'],
    ['fetch-match-by-checksum', 'csdm_fetch_match_by_checksum'],
    ['fetch-2d-viewer-data', 'csdm_fetch_2d_viewer_data'],
    ['fetch-match-heatmap-points', 'csdm_fetch_match_heatmap_points'],
    ['fetch-player-heatmap-points', 'csdm_fetch_player_heatmap_points'],
    ['fetch-team-heatmap-points', 'csdm_fetch_team_heatmap_points'],
    ['fetch-match-grenades-throw', 'csdm_fetch_match_grenades_throw'],
    ['fetch-players-table', 'csdm_fetch_players_table'],
    ['fetch-player-stats', 'csdm_fetch_player_stats'],
    ['fetch-teams-table', 'csdm_fetch_teams_table'],
    ['fetch-team', 'csdm_fetch_team'],
  ];
  for (const [msg, cmd] of pairs) {
    assert.ok(wsClient.includes(`'${msg}'`), `web-socket-client.ts missing case '${msg}'`);
    assert.ok(wsClient.includes(`'${cmd}'`), `web-socket-client.ts missing invoke('${cmd}')`);
  }
  assert.ok(wsClient.includes("'csdm_request'"), 'web-socket-client.ts must preserve csdm_request fallback');
});

test('Wave 4C calibrated map dictionary includes all 11 CS2 maps with corrected de_cbble and 2-level Z thresholds', () => {
  const radarSrc = fs.readFileSync(path.join(portedDir, 'native-radar-src.ts'), 'utf8');
  const expectedMaps = [
    'de_ancient', 'de_anubis', 'de_cache', 'de_cbble', 'de_dust2',
    'de_inferno', 'de_mirage', 'de_nuke', 'de_overpass', 'de_train', 'de_vertigo',
  ];
  for (const mapName of expectedMaps) {
    assert.ok(radarSrc.includes(`${mapName}:`), `Missing calibrated CS2 map ${mapName}`);
  }
  assert.match(radarSrc, /de_cbble:\s*\{\s*posX:\s*-3615,\s*posY:\s*2712,\s*scale:\s*4\.724792/);
  assert.match(radarSrc, /de_nuke:.*thresholdZ:\s*-495/);
  assert.match(radarSrc, /de_train:.*thresholdZ:\s*-50/);
  assert.match(radarSrc, /de_vertigo:.*thresholdZ:\s*11700/);
});

test('Wave 4C hides online-only FACEIT/5EPlay/Renown/Bans UI and wires CsThrowBack Queue for Capture cleanly', () => {
  const leftBar = fs.readFileSync(path.join(portedDir, 'left-bar.tsx'), 'utf8');
  assert.ok(!leftBar.includes('<DownloadsLink'), 'LeftBar should hide online DownloadsLink');
  assert.ok(!leftBar.includes('<BansLink'), 'LeftBar should hide online BansLink');
  assert.ok(leftBar.includes('<PlayersLink') && leftBar.includes('<TeamsLink'), 'LeftBar must keep Players and Teams');

  const settingsTabs = fs.readFileSync(path.join(portedDir, 'settings-tabs.tsx'), 'utf8');
  assert.ok(!settingsTabs.includes('SettingsCategory.Download'), 'SettingsTabs should hide Download category');
  assert.ok(!settingsTabs.includes('SettingsCategory.Ban'), 'SettingsTabs should hide Ban category');
  assert.ok(!settingsTabs.includes('SettingsCategory.Integrations'), 'SettingsTabs should hide Integrations category');

  const matchUtility = fs.readFileSync(path.join(portedDir, 'match-utility.tsx'), 'utf8');
  const tableCount = (matchUtility.match(/<table\b/g) ?? []).length;
  assert.equal(tableCount, 1, 'GrenadesStats must keep exactly one <table> to preserve tbody tr smoke assertions');
  assert.ok(matchUtility.includes('Queue for Capture') && matchUtility.includes('csdm_queue_utility_for_capture'));

  const finder = fs.readFileSync(path.join(portedDir, 'native-grenades-finder.tsx'), 'utf8');
  assert.ok(finder.includes('Queue for Capture') && finder.includes('csdm_queue_utility_for_capture'));
  assert.ok(finder.includes('csdm_get_utility_event_detail') && finder.includes('Create offline edit plan'));
});
