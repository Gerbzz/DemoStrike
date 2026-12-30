import { defaultSettings } from '../upstream/cs-demo-manager/src/node/settings/default-settings';
import { mergeSettings } from './settings-merge.mjs';

type Native = { invoke: <T>(command: string, args?: Record<string, unknown>) => Promise<T> };
const native = (window as any).__TAURI_INTERNALS__ as Native | undefined;
const invoke = <T>(command: string, args: Record<string, unknown> = {}): Promise<T> =>
  native ? native.invoke<T>(command, args) : Promise.reject(new Error('The Tauri host is unavailable.'));
const unsupported = (name: string) => () => Promise.reject(new Error(`${name} is not available in offline DemoStrike.`));
const unlisten = () => () => {};

const DEFAULT_AVATAR_SVG = encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'
  + '<rect width="64" height="64" rx="10" fill="#242424"/>'
  + '<circle cx="32" cy="24" r="11" fill="#8a8a8a"/>'
  + '<path d="M14 54c2-11 10-17 18-17s16 6 18 17" fill="#8a8a8a"/>'
  + '</svg>',
);
const DEFAULT_AVATAR_DATA_URI = `data:image/svg+xml;utf8,${DEFAULT_AVATAR_SVG}`;

const UNKNOWN_IMAGE_SVG = encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 100">'
  + '<rect width="160" height="100" fill="#181818"/>'
  + '<rect x="1" y="1" width="158" height="98" fill="none" stroke="#2a2a2a"/>'
  + '<text x="80" y="54" text-anchor="middle" fill="#b3b3b3" font-family="sans-serif" font-size="12">No preview</text>'
  + '</svg>',
);
const UNKNOWN_IMAGE_DATA_URI = `data:image/svg+xml;utf8,${UNKNOWN_IMAGE_SVG}`;

function rankBadgeDataUri(rank: unknown): string {
  const num = Number(rank);
  const label = Number.isFinite(num) && num > 0 ? `R${num}` : '—';
  const svg = encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 26">'
    + '<rect width="64" height="26" rx="4" fill="#242424" stroke="#333333"/>'
    + `<text x="32" y="17" text-anchor="middle" fill="#e5e5e5" font-family="sans-serif" font-size="11" font-weight="600">${label}</text>`
    + '</svg>',
  );
  return `data:image/svg+xml;utf8,${svg}`;
}

// Track SPA navigation stack accurately so Back and Forward buttons both work natively.
let navIndex = 0;
let navMaxIndex = 0;
const navListeners = new Set<() => void>();
const notifyNav = () => {
  for (const listener of navListeners) listener();
};

if (typeof window !== 'undefined' && typeof window.history !== 'undefined') {
  const readIdx = () => {
    const idx = (window.history.state as { idx?: number } | null)?.idx;
    return typeof idx === 'number' && Number.isFinite(idx) ? idx : null;
  };
  const syncFromHistory = () => {
    const idx = readIdx();
    if (idx !== null) {
      navIndex = idx;
      if (idx > navMaxIndex) navMaxIndex = idx;
    }
    notifyNav();
  };
  const origPush = window.history.pushState.bind(window.history);
  window.history.pushState = function pushStatePatched(data: unknown, unused: string, url?: string | URL | null) {
    origPush(data, unused, url);
    const idx = readIdx();
    if (idx !== null) {
      navIndex = idx;
      navMaxIndex = idx;
    } else {
      navIndex += 1;
      navMaxIndex = navIndex;
    }
    notifyNav();
  };
  const origReplace = window.history.replaceState.bind(window.history);
  window.history.replaceState = function replaceStatePatched(data: unknown, unused: string, url?: string | URL | null) {
    origReplace(data, unused, url);
    syncFromHistory();
  };
  window.addEventListener('popstate', syncFromHistory);
  window.addEventListener('hashchange', syncFromHistory);
}

// Synchronize Tauri window maximized/restored state across resize and explicit actions.
const maximizedListeners = new Set<() => void>();
const unMaximizedListeners = new Set<() => void>();
let lastMaximizedState: boolean | null = null;

async function syncWindowMaximizedState(forceNotify = false): Promise<boolean> {
  if (!native) return false;
  try {
    const isMax = await invoke<boolean>('csdm_window_action', { action: 'is-maximized' });
    if (forceNotify || lastMaximizedState !== isMax) {
      lastMaximizedState = isMax;
      const targets = isMax ? maximizedListeners : unMaximizedListeners;
      for (const listener of targets) listener();
    }
    return isMax;
  } catch {
    return false;
  }
}

if (typeof window !== 'undefined') {
  let resizeTimer: number | null = null;
  window.addEventListener('resize', () => {
    if (resizeTimer !== null) window.clearTimeout(resizeTimer);
    resizeTimer = window.setTimeout(() => {
      resizeTimer = null;
      void syncWindowMaximizedState();
    }, 80);
  });
}

// Settings overlay shortcut emitters
const toggleSettingsListeners = new Set<() => void>();
const openSettingsListeners = new Set<() => void>();
const showAboutListeners = new Set<() => void>();

export function triggerToggleSettings() {
  for (const listener of toggleSettingsListeners) listener();
}

export function triggerOpenSettings() {
  for (const listener of openSettingsListeners) listener();
}

export function triggerShowAbout() {
  for (const listener of showAboutListeners) listener();
}

let currentSettings = defaultSettings;
const isMac = navigator.userAgent.includes('Macintosh');
const isWindows = navigator.userAgent.includes('Windows');
const platform = isWindows ? 'win32' : isMac ? 'darwin' : 'linux';

type OpenDialogOptionsLike = {
  title?: string;
  properties?: string[];
  filters?: Array<{ name?: string; extensions?: string[] }>;
};

const api = {
  logger: console,
  ADDITIONAL_ARGUMENTS: [],
  WEB_SOCKET_SERVER_PORT: 0,
  IMAGES_FOLDER_PATH: '',
  embeddedDatabaseFolderPath: '',
  embeddedDatabaseLogFilePath: '',
  unknownImageFilePath: UNKNOWN_IMAGE_DATA_URI,
  platform,
  isMac,
  isWindows,
  isLinux: !isMac && !isWindows,
  getAppInformation: () => ({
    name: 'DemoStrike',
    version: '0.3.0',
    platform,
    arch: 'x64',
    osVersion: '',
    electronVersion: 'Tauri 2',
    chromeVersion: '',
    nodeVersion: '',
  }),
  getDefaultPlayerAvatar: () => DEFAULT_AVATAR_DATA_URI,
  getRankImageSrc: (rank: unknown) => rankBadgeDataUri(rank),
  getPremierRankImageSrc: (rank: unknown) => rankBadgeDataUri(rank),
  getMapRadarBase64: async () => '',
  getMapLowerRadarBase64: async () => '',
  getMapThumbnailBase64: async () => '',
  getCameraPreviewBase64: async () => '',
  readImageFile: async () => '',
  getImageInformation: async () => ({ width: 1024, height: 1024, base64: '' }),
  getPathBasename: (filePath: string) => filePath.split(/[\\/]/).filter(Boolean).pop() ?? filePath,
  getPathDirectoryName: (filePath: string) => {
    const idx = Math.max(filePath.lastIndexOf('/'), filePath.lastIndexOf('\\'));
    return idx > 0 ? filePath.slice(0, idx) : filePath;
  },
  pathExists: async (filePath: string) => {
    if (!native || !filePath) return false;
    return invoke<boolean>('csdm_path_exists', { path: filePath }).catch(() => false);
  },
  getStartupArguments: async () => [],
  clearStartupArguments: async () => {},
  getTheme: async () => currentSettings.ui.theme,
  localeChanged: async () => {},
  parseSettingsFile: async () => {
    currentSettings = await invoke<typeof defaultSettings>('csdm_load_settings', { defaults: defaultSettings });
    return currentSettings;
  },
  updateSettings: async (partial: Record<string, unknown>, options?: { preserveSourceArray?: boolean }) => {
    if ('database' in partial) {
      throw new Error('External CS Demo Manager database settings are not supported in DemoStrike.');
    }
    const settings = mergeSettings(currentSettings, partial, options?.preserveSourceArray === true);
    await invoke('csdm_save_settings', { settings });
    currentSettings = settings;
    return settings;
  },
  resetSettings: async () => {
    await invoke('csdm_save_settings', { settings: defaultSettings });
    currentSettings = defaultSettings;
    return currentSettings;
  },
  readTableState: async (name: string) => JSON.parse(localStorage.getItem(`table:${name}`) ?? '[]'),
  writeTableState: async (name: string, state: unknown) => localStorage.setItem(`table:${name}`, JSON.stringify(state)),
  hasUpdateReadyToInstall: async () => false,
  toggleAutoDownloadUpdates: async () => {},
  shouldShowChangelog: async () => false,
  getSystemStartupBehavior: async () => 'off',
  updateSystemStartupBehavior: async () => {},
  isWindowMaximized: () => syncWindowMaximizedState(),
  maximizeWindow: async () => {
    const res = await invoke<boolean>('csdm_window_action', { action: 'maximize' });
    await syncWindowMaximizedState(true);
    return res;
  },
  unMaximizeWindow: async () => {
    const res = await invoke<boolean>('csdm_window_action', { action: 'unmaximize' });
    await syncWindowMaximizedState(true);
    return res;
  },
  minimizeWindow: () => invoke<boolean>('csdm_window_action', { action: 'minimize' }),
  closeWindow: () => invoke<boolean>('csdm_window_action', { action: 'close' }),
  startDragging: () => invoke<boolean>('csdm_window_action', { action: 'start-dragging' }),
  reloadWindow: () => window.location.reload(),
  restartApp: () => window.location.reload(),
  canGoBack: async () => navIndex > 0,
  canGoForward: async () => navIndex < navMaxIndex,
  goBack: () => history.back(),
  goForward: () => history.forward(),
  onNavigationChange: (listener: () => void) => {
    navListeners.add(listener);
    return () => {
      navListeners.delete(listener);
    };
  },
  clearClipboard: () => {
    void navigator.clipboard?.writeText?.('').catch(() => {});
  },
  getClipboardText: async () => {
    try {
      return (await navigator.clipboard?.readText?.()) ?? '';
    } catch {
      return '';
    }
  },
  browseToFile: async (filePath: string) => {
    if (!native || !filePath) return;
    await invoke<boolean>('csdm_reveal_path', { path: filePath });
  },
  browseToFolder: async (folderPath: string) => {
    if (!native || !folderPath) return;
    await invoke<boolean>('csdm_reveal_path', { path: folderPath });
  },
  getFfmpegExecutablePath: async () => '',
  getHlaeExecutablePath: async () => '',
  getVirtualDubExecutablePath: async () => '',
  getCounterStrikeLogFilePath: async () => '',
  getDemoAudioFilePath: async () => '',
  getDemoAudioData: async () => new Uint8Array(),
  showOpenDialog: async (options?: OpenDialogOptionsLike) => {
    if (!native) return { canceled: true, filePaths: [] as string[] };
    const wantsDirectory = options?.properties?.includes('openDirectory');
    if (wantsDirectory) {
      const selected = await invoke<string | null>('csdm_choose_demo_folder');
      return selected ? { canceled: false, filePaths: [selected] } : { canceled: true, filePaths: [] as string[] };
    }
    const firstFilter = options?.filters?.[0];
    const selected = await invoke<string | null>('csdm_choose_file', {
      title: options?.title ?? null,
      filterName: firstFilter?.name ?? null,
      extensions: firstFilter?.extensions ?? null,
    });
    return selected ? { canceled: false, filePaths: [selected] } : { canceled: true, filePaths: [] as string[] };
  },
  showSaveDialog: async (options?: {
    defaultPath?: string;
    title?: string;
    filters?: Array<{ name: string; extensions: string[] }>;
  }) => {
    if (!native) return { canceled: true, filePath: undefined as string | undefined };
    const firstFilter = options?.filters?.[0];
    const defaultName = options?.defaultPath?.split(/[\\/]/).filter(Boolean).pop() ?? null;
    const selected = await invoke<string | null>('csdm_choose_save_file', {
      defaultName,
      title: options?.title ?? null,
      filterName: firstFilter?.name ?? null,
      extensions: firstFilter?.extensions ?? null,
    });
    return selected ? { canceled: false, filePath: selected } : { canceled: true, filePath: undefined };
  },
  elementToImage: async () => '',
  writeJsonFile: async (filePath: string, data: unknown) => {
    if (!native) return;
    const filename = filePath.split(/[\\/]/).filter(Boolean).pop() ?? 'export.json';
    const dirIdx = Math.max(filePath.lastIndexOf('/'), filePath.lastIndexOf('\\'));
    const outputDir = dirIdx > 0 ? filePath.slice(0, dirIdx) : null;
    await invoke('csdm_export_dcn_catalog_json', {
      filename,
      contents: `${JSON.stringify(data, null, 2)}\n`,
      outputDir,
    });
  },
  onWindowClose: unlisten,
  onWindowMaximized: (listener: () => void) => {
    maximizedListeners.add(listener);
    return () => {
      maximizedListeners.delete(listener);
    };
  },
  onWindowUnMaximized: (listener: () => void) => {
    unMaximizedListeners.add(listener);
    return () => {
      unMaximizedListeners.delete(listener);
    };
  },
  onOpenDemoFile: unlisten,
  onOpenSettings: (listener: () => void) => {
    openSettingsListeners.add(listener);
    return () => {
      openSettingsListeners.delete(listener);
    };
  },
  onToggleSettingsVisibility: (listener: () => void) => {
    toggleSettingsListeners.add(listener);
    return () => {
      toggleSettingsListeners.delete(listener);
    };
  },
  onShowAbout: (listener: () => void) => {
    showAboutListeners.add(listener);
    return () => {
      showAboutListeners.delete(listener);
    };
  },
  onNavigateToBans: unlisten,
  onNavigateToPendingDownloads: unlisten,
  onUpdateDownloaded: unlisten,
  showTitleBarMenu: unsupported('Title-bar menu'),
  installUpdate: unsupported('Install update'),
  getWebFilePath: (file: File) => {
    const candidate = (file as File & { path?: string }).path;
    return typeof candidate === 'string' ? candidate : '';
  },
};

(window as any).csdm = new Proxy(api, {
  get(target, property: string) {
    if (property in target) return (target as any)[property];
    throw new Error(`DemoStrike preload method '${property}' is not available.`);
  },
});
