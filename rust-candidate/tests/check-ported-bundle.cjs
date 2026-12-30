const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const EXPECTED_UPSTREAM_COMMIT = '5f394d4d628b967ea106fbb08f74108e34aa7c08';

const distDir = path.resolve(__dirname, '../ported/dist');
const assets = path.join(distDir, 'assets');
const jsFiles = fs.readdirSync(assets).filter((name) => name.endsWith('.js'));
const scripts = jsFiles.map((name) => fs.readFileSync(path.join(assets, name), 'utf8'));
assert.ok(scripts.length > 0, 'No compiled renderer JavaScript exists');
const bundle = scripts.join('\n');
const rendererBundle = jsFiles
  .filter((name) => !name.startsWith('messages-'))
  .map((name) => fs.readFileSync(path.join(assets, name), 'utf8'))
  .join('\n');
const styles = fs.readdirSync(assets)
  .filter((name) => name.endsWith('.css'))
  .map((name) => fs.readFileSync(path.join(assets, name), 'utf8'))
  .join('\n');
assert.ok(bundle.includes('csdm_request'), 'Tauri request adapter was not included');
assert.ok(!bundle.includes('REACT_STRICT_MODE_ENABLED'), 'Electron-only startup constant was left unresolved');
assert.ok(bundle.includes('Existing CS Demo Manager PostgreSQL data is untouched.'), 'Accurate local-library settings pane was not included');
assert.ok(bundle.includes('Could not open this view'), 'Ported recoverable error boundary was not included');
assert.ok(bundle.includes('list_matches') && bundle.includes('get_match_detail'), 'Read-only DemoStrike library bridge was not included');
assert.ok(bundle.includes('Recorded rounds') && bundle.includes('Recorded players'), 'Nested match routes were not included');
assert.ok(bundle.includes('Round history') && bundle.includes('Recorded death events'), 'Partial original rounds layout was not included');
assert.ok(bundle.includes('Raw DMG') && bundle.includes('Round timeline'), 'Match overview layout was not included');
assert.ok(bundle.includes('Recorded utility') && bundle.includes('Use Capture Queue'), 'Utility and capture redirect views were not included');
assert.ok(bundle.includes('csdm_choose_library'), 'Native library picker was not included');
assert.ok(bundle.includes('csdm_enqueue_demo') && bundle.includes('csdm_list_import_jobs') && bundle.includes('csdm_choose_demo'), 'Native demo import queue was not included');
assert.ok(bundle.includes('csdm_list_demo_files') && bundle.includes('csdm_choose_demo_folder'), 'Read-only demo-folder route was not included');
assert.ok(bundle.includes('get_viewer_round') && bundle.includes('get_viewer_frames')
  && bundle.includes('Choose local radar PNG'), 'Native absolute-tick 2D viewer was not included');
assert.ok(!rendererBundle.includes('WS:: connecting to server'), 'Electron WebSocket client remained in the ported bundle');
assert.ok(rendererBundle.includes('Map radar calibration unavailable'), 'Ported UnsupportedMap view was not included');
assert.ok(rendererBundle.includes('Your local SQLite match library will not be affected.'), 'Ported ResetSettingsButton dialog copy was not included');
assert.ok(rendererBundle.includes('Player combat summary') && rendererBundle.includes('Team combat summary'), 'Ported structured Player/Team Overview views were not included');
assert.ok(!rendererBundle.includes('rename-match') && !rendererBundle.includes('update-demo-location'), 'Upstream MatchContextMenu dead actions remained in renderer bundle');
assert.ok(!rendererBundle.includes('Deaths while inspecting') && !rendererBundle.includes('deathWhileInspectingWeaponCount'), 'Hardcoded-zero Weapon inspections panel remained in renderer bundle');
assert.ok(!rendererBundle.toLowerCase().includes('#6767ec'), 'Upstream indigo/purple #6767ec chart accent remained in compiled renderer bundle');
assert.ok(rendererBundle.includes('data-drawing-swatch'), 'Ported Strike Orange 2D Viewer drawing button was not included');
assert.ok(styles.includes('.gap-x-8'), 'Original UI spacing classes were not generated');

// Trap T-43: verify every ported module swap in vite.config.mjs matched and was
// loaded during the build, and every csdm/* target still exists upstream.
const swapManifestPath = path.join(distDir, 'swap-manifest.json');
assert.ok(fs.existsSync(swapManifestPath), 'Missing ported/dist/swap-manifest.json (Trap T-43 swap verification)');
const manifest = JSON.parse(fs.readFileSync(swapManifestPath, 'utf8'));
assert.equal(
  manifest.upstreamCommit,
  EXPECTED_UPSTREAM_COMMIT,
  `Unexpected upstreamCommit in swap-manifest.json: ${manifest.upstreamCommit}`,
);
assert.ok(Array.isArray(manifest.swaps) && manifest.swaps.length > 0, 'swap-manifest.json has no swaps');
assert.deepEqual(manifest.unused, [], `Unused or unloaded swaps found (Trap T-43): ${JSON.stringify(manifest.unused)}`);

const viteConfigSrc = fs.readFileSync(path.resolve(__dirname, '../ported/vite.config.mjs'), 'utf8');
const blockMatch = viteConfigSrc.match(/const swapAliases = \[([\s\S]*?)\];/);
assert.ok(blockMatch, 'Could not locate swapAliases array in ported/vite.config.mjs');
const configuredFinds = [...blockMatch[1].matchAll(/find:\s*'([^']+)'/g)].map((m) => m[1]);
assert.ok(configuredFinds.length > 0, 'No swap aliases parsed from ported/vite.config.mjs');
const manifestByFind = new Map(manifest.swaps.map((s) => [s.find, s]));
assert.equal(
  manifest.swaps.length,
  configuredFinds.length,
  `swap-manifest.json count (${manifest.swaps.length}) differs from vite.config.mjs (${configuredFinds.length})`,
);

const upstreamSrc = path.resolve(__dirname, '../upstream/cs-demo-manager/src');
for (const find of configuredFinds) {
  const entry = manifestByFind.get(find);
  assert.ok(entry, `Swap missing from manifest: ${find}`);
  assert.ok(entry.hits > 0, `Unused swap alias (Trap T-43): ${find}`);
  assert.ok(entry.replacementExists, `Swap replacement file missing: ${find} -> ${entry.replacement}`);
  assert.ok(entry.loaded, `Swap replacement was never loaded into the build graph: ${find} -> ${entry.replacement}`);
  if (find.startsWith('csdm/')) {
    const rel = find.slice('csdm/'.length);
    const existsUpstream = ['.ts', '.tsx', '.js', '.jsx', '.css'].some((ext) =>
      fs.existsSync(path.join(upstreamSrc, rel + ext)),
    );
    assert.ok(existsUpstream, `Swapped upstream module no longer exists at ${EXPECTED_UPSTREAM_COMMIT}: ${find}`);
  }
}

console.log(
  `PASS: ported original renderer contains the Tauri adapter, no Electron WebSocket startup, and ${manifest.swaps.length}/${configuredFinds.length} module swaps matched & loaded`,
);
