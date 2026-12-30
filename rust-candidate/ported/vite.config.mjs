import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import upstream from '../upstream/cs-demo-manager/vite.config.ts';

const portedRoot = path.dirname(fileURLToPath(import.meta.url));
const originalSource = path.resolve(portedRoot, '../upstream/cs-demo-manager/src');
const upstreamModules = path.resolve(portedRoot, '../upstream/cs-demo-manager/node_modules');

const UPSTREAM_COMMIT = '5f394d4d628b967ea106fbb08f74108e34aa7c08';

// Keep module-swap aliases separate from runtime deduplication and the /^csdm\//
// catch-all so Trap T-43 verification can prove every single swap is still hit.
const swapAliases = [
  { find: './index.css', replacement: path.resolve(portedRoot, 'index.css') },
  { find: 'csdm/ui/title-bar/title-bar', replacement: path.resolve(portedRoot, 'brand-title-bar.tsx') },
  { find: './drop-zone', replacement: path.resolve(portedRoot, 'drop-zone.tsx') },
  { find: './about/about', replacement: path.resolve(portedRoot, 'brand-about.tsx') },
  { find: 'csdm/ui/settings/about/reset-settings-button', replacement: path.resolve(portedRoot, 'reset-settings-button.tsx') },
  { find: './ui/ui-settings', replacement: path.resolve(portedRoot, 'ui-settings.tsx') },
  { find: './folders/folders-settings', replacement: path.resolve(portedRoot, 'folders-settings.tsx') },
  { find: './video/video-settings', replacement: path.resolve(portedRoot, 'capture-settings.tsx') },
  { find: './database/database-settings', replacement: path.resolve(portedRoot, 'database-settings.tsx') },
  { find: './error-boundary', replacement: path.resolve(portedRoot, 'error-boundary.tsx') },
  // Offline-only studio navigation, settings, and player controls
  { find: 'csdm/ui/left-bar/left-bar', replacement: path.resolve(portedRoot, 'left-bar.tsx') },
  { find: 'csdm/ui/settings/settings-tabs', replacement: path.resolve(portedRoot, 'settings-tabs.tsx') },
  { find: 'csdm/ui/analyses/analyses', replacement: path.resolve(portedRoot, 'import-queue-view.tsx') },
  { find: './player-tabs', replacement: path.resolve(portedRoot, 'player-tabs.tsx') },
  { find: './player-action-bar', replacement: path.resolve(portedRoot, 'player-action-bar.tsx') },
  { find: './player-context-menu', replacement: path.resolve(portedRoot, 'player-context-menu.tsx') },
  { find: 'csdm/ui/player/matches/player-matches-table', replacement: path.resolve(portedRoot, 'player-matches-table.tsx') },
  { find: 'csdm/ui/player/charts/player-charts', replacement: path.resolve(portedRoot, 'player-charts.tsx') },
  { find: 'csdm/ui/hooks/use-charts-colors', replacement: path.resolve(portedRoot, 'use-charts-colors.ts') },
  { find: './use-player-chart-options', replacement: path.resolve(portedRoot, 'use-player-chart-options.ts') },
  { find: './team/matches/team-matches-table', replacement: path.resolve(portedRoot, 'team-matches-table.tsx') },
  { find: './action-bar/players-filter-dropdown', replacement: path.resolve(portedRoot, 'players-filter-dropdown.tsx') },
  { find: './table/players-table-status-bar', replacement: path.resolve(portedRoot, 'players-table-status-bar.tsx') },
  { find: './use-players-columns', replacement: path.resolve(portedRoot, 'use-players-columns.ts') },
  { find: 'csdm/ui/components/matches/use-matches-columns', replacement: path.resolve(portedRoot, 'use-matches-columns.tsx') },
  { find: './team-filter-dropdown', replacement: path.resolve(portedRoot, 'team-filter-dropdown.tsx') },
  { find: 'csdm/ui/components/table/cells/source-cell', replacement: path.resolve(portedRoot, 'source-cell.tsx') },
  { find: 'csdm/ui/components/heatmap/export-heatmap-button', replacement: path.resolve(portedRoot, 'export-heatmap-button.tsx') },
  { find: 'csdm/ui/components/unsupported-map', replacement: path.resolve(portedRoot, 'unsupported-map.tsx') },
  { find: 'csdm/ui/player/overview/player-overview', replacement: path.resolve(portedRoot, 'player-overview.tsx') },
  { find: 'csdm/ui/team/overview/team-overview', replacement: path.resolve(portedRoot, 'team-overview.tsx') },
  { find: './downloads/download-view', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: './bans/ban-settings', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: './integrations/integrations-settings', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: 'csdm/ui/downloads/downloads', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: 'csdm/ui/downloads/valve/last-matches-loader', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: 'csdm/ui/downloads/pending/pending-downloads', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: 'csdm/ui/downloads/faceit/last-matches', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: 'csdm/ui/downloads/renown/last-matches', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: './downloads/five-eplay/5eplay-last-matches', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: 'csdm/ui/ban/stats/ban-stats', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: 'csdm/ui/search/search', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: './player/rank/player-rank', replacement: path.resolve(portedRoot, 'online-not-available.tsx') },
  { find: './videos/videos', replacement: path.resolve(portedRoot, 'capture-videos.tsx') },
  // Calibrated WebView2-safe radar & image loaders for Player/Team/Match Heatmaps
  { find: 'csdm/ui/maps/use-get-map-radar-src', replacement: path.resolve(portedRoot, 'native-radar-src.ts') },
  { find: '../maps/use-get-map-radar-src', replacement: path.resolve(portedRoot, 'native-radar-src.ts') },
  { find: 'csdm/ui/maps/use-get-map-thumbnail-src', replacement: path.resolve(portedRoot, 'native-map-thumbnail-src.ts') },
  { find: '../shared/load-image-from-file-path', replacement: path.resolve(portedRoot, 'native-load-image.ts') },
  // Matches & Match analysis views
  { find: 'csdm/ui/matches/matches', replacement: path.resolve(portedRoot, 'matches.tsx') },
  { find: 'csdm/ui/match/match-loader', replacement: path.resolve(portedRoot, 'match-loader.tsx') },
  { find: 'csdm/ui/match/overview/match-overview', replacement: path.resolve(portedRoot, 'csdm-partial-overview.tsx') },
  { find: 'csdm/ui/match/rounds/overview/rounds', replacement: path.resolve(portedRoot, 'csdm-partial-rounds.tsx') },
  { find: 'csdm/ui/match/rounds/round/round', replacement: path.resolve(portedRoot, 'csdm-partial-rounds.tsx') },
  { find: 'csdm/ui/match/players/match-players-loader', replacement: path.resolve(portedRoot, 'match-players.tsx') },
  { find: 'csdm/ui/match/players/match-players', replacement: path.resolve(portedRoot, 'match-players.tsx') },
  { find: 'csdm/ui/match/grenades/match-grenades', replacement: path.resolve(portedRoot, 'match-utility.tsx') },
  { find: 'csdm/ui/match/grenades/stats/grenades-stats', replacement: path.resolve(portedRoot, 'match-utility.tsx') },
  { find: 'csdm/ui/match/grenades/finder/grenades-finder-loader', replacement: path.resolve(portedRoot, 'native-grenades-finder.tsx') },
  { find: 'csdm/ui/match/heatmap/match-heatmap', replacement: path.resolve(portedRoot, 'match-heatmap.tsx') },
  { find: 'csdm/ui/match/duels/match-duels', replacement: path.resolve(originalSource, 'ui/match/duels/match-duels.tsx') },
  { find: 'csdm/ui/match/duels/opening-duels-map/opening-duels-map-loader', replacement: path.resolve(portedRoot, 'match-opening-duels.tsx') },
  { find: 'csdm/ui/match/duels/opening-duels-stats/opening-duels-stats', replacement: path.resolve(portedRoot, 'match-opening-duels.tsx') },
  { find: 'csdm/ui/match/duels/players-duels-matrix', replacement: path.resolve(portedRoot, 'observed-duels.tsx') },
  { find: 'csdm/ui/match/weapons/weapons', replacement: path.resolve(portedRoot, 'match-weapons.tsx') },
  // Mount the pinned CSDM canvas, controls, and drawing hooks.
  { find: 'csdm/ui/match/viewer-2d/viewer-2d-loader', replacement: path.resolve(portedRoot, 'native-original-viewer-2d.tsx') },
  { find: 'csdm/ui/match/use-current-match', replacement: path.resolve(portedRoot, 'native-original-viewer-match.ts') },
  { find: '../use-current-match', replacement: path.resolve(portedRoot, 'native-original-viewer-match.ts') },
  { find: '../../use-current-match', replacement: path.resolve(portedRoot, 'native-original-viewer-match.ts') },
  { find: './drawing/use-draw-map-radar', replacement: path.resolve(portedRoot, 'native-original-viewer-radar.tsx') },
  { find: './drawing/use-draw-players', replacement: path.resolve(portedRoot, 'native-original-draw-players.ts') },
  { find: 'csdm/ui/match/viewer-2d/teams-panel/team-panel', replacement: path.resolve(portedRoot, 'native-original-team-panel.tsx') },
  { find: 'csdm/ui/match/viewer-2d/playback-bar/playback-bar', replacement: path.resolve(portedRoot, 'viewer-2d-playback-bar.tsx') },
  { find: 'csdm/ui/match/viewer-2d/playback-bar/drawing-button', replacement: path.resolve(portedRoot, 'viewer-2d-drawing-button.tsx') },
  { find: 'csdm/ui/match/video/video-loader', replacement: path.resolve(portedRoot, 'unsupported-match-view.tsx') },
  { find: 'csdm/ui/match/chat-messages/chat-messages', replacement: path.resolve(portedRoot, 'match-chat.tsx') },
  { find: 'csdm/ui/match/economy/economy', replacement: path.resolve(portedRoot, 'match-economy.tsx') },
  { find: 'csdm/ui/demos/demos', replacement: path.resolve(portedRoot, 'demos.tsx') },
  // Redirect Electron WebSocket client so the renderer never dials localhost WS.
  { find: '../web-socket-client', replacement: path.resolve(portedRoot, 'web-socket-client.ts') },
];

function normalizeId(filePath) {
  return filePath.split('?')[0].replace(/\\/g, '/');
}

function swapTrackerPlugin() {
  const hitCounts = new Map();
  const loadedIds = new Set();

  return {
    name: 'demostrike-ported-swap-tracker',
    enforce: 'pre',
    buildStart() {
      hitCounts.clear();
      loadedIds.clear();
      for (const alias of swapAliases) {
        hitCounts.set(String(alias.find), 0);
      }
    },
    async resolveId(source, importer) {
      for (const alias of swapAliases) {
        const matched = alias.find instanceof RegExp ? alias.find.test(source) : source === alias.find;
        if (matched) {
          const key = String(alias.find);
          hitCounts.set(key, (hitCounts.get(key) ?? 0) + 1);
          return normalizeId(alias.replacement);
        }
      }
      if (source.startsWith('csdm/')) {
        const target = normalizeId(path.join(originalSource, source.slice('csdm/'.length)));
        return this.resolve(target, importer, { skipSelf: true });
      }
      return null;
    },
    load(id) {
      loadedIds.add(normalizeId(id));
      return null;
    },
    writeBundle(outputOptions) {
      const outDir = outputOptions.dir ?? path.resolve(portedRoot, 'dist');
      const swaps = swapAliases.map((alias) => {
        const key = String(alias.find);
        const normReplacement = normalizeId(alias.replacement);
        return {
          find: key,
          replacement: path.relative(portedRoot, alias.replacement).replace(/\\/g, '/'),
          hits: hitCounts.get(key) ?? 0,
          replacementExists: fs.existsSync(alias.replacement),
          loaded: loadedIds.has(normReplacement),
        };
      });
      const unused = swaps.filter((swap) => swap.hits === 0 || !swap.replacementExists || !swap.loaded);
      fs.mkdirSync(outDir, { recursive: true });
      fs.writeFileSync(
        path.join(outDir, 'swap-manifest.json'),
        JSON.stringify({ upstreamCommit: UPSTREAM_COMMIT, swaps, unused }, null, 2) + '\n',
        'utf8',
      );
      if (unused.length > 0) {
        const details = unused
          .map((u) => `${u.find} (hits=${u.hits}, exists=${u.replacementExists}, loaded=${u.loaded})`)
          .join(', ');
        this.error(`Trap T-43: unused or unloaded ported module swaps detected: ${details}`);
      }
    },
  };
}

export default {
  ...upstream,
  root: portedRoot,
  define: {
    ...upstream.define,
    REACT_STRICT_MODE_ENABLED: 'false',
  },
  plugins: [
    swapTrackerPlugin(),
    ...(upstream.plugins ?? []).filter((plugin) => plugin && plugin.name !== 'write-changelog-file'),
  ],
  resolve: {
    ...upstream.resolve,
    alias: [
      { find: /^react$/, replacement: normalizeId(path.resolve(upstreamModules, 'react/index.js')) },
      { find: /^react-router$/, replacement: normalizeId(path.resolve(upstreamModules, 'react-router')) },
      { find: 'react/compiler-runtime', replacement: normalizeId(path.resolve(upstreamModules, 'react/compiler-runtime.js')) },
      { find: 'react/jsx-runtime', replacement: normalizeId(path.resolve(upstreamModules, 'react/jsx-runtime.js')) },
    ],
  },
  build: {
    ...upstream.build,
    outDir: path.resolve(portedRoot, 'dist'),
    emptyOutDir: true,
  },
};
