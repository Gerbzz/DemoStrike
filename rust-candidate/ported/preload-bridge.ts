import { defaultSettings } from '../upstream/cs-demo-manager/src/node/settings/default-settings';
import { mergeSettings } from './settings-merge.mjs';

type Native = { invoke: <T>(command: string, args?: Record<string, unknown>) => Promise<T> };
const native = (window as any).__TAURI_INTERNALS__ as Native | undefined;
const invoke = <T>(command: string, args: Record<string, unknown> = {}): Promise<T> =>
  native ? native.invoke<T>(command, args) : Promise.reject(new Error('The Tauri host is unavailable.'));
const unsupported = (name: string) => () => Promise.reject(new Error(`${name} has not been ported to the Rust backend.`));
const unlisten = () => () => {};

const DEFAULT_AVATAR_SVG = encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'
  + '<rect width="64" height="64" rx="10" fill="#181c24"/>'
  + '<circle cx="32" cy="24" r="11" fill="#4b5568"/>'
  + '<path d="M14 54c2-11 10-17 18-17s16 6 18 17" fill="#4b5568"/>'
  + '</svg>',
);
const DEFAULT_AVATAR_DATA_URI = `data:image/svg+xml;utf8,${DEFAULT_AVATAR_SVG}`;

const UNKNOWN_IMAGE_SVG = encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 100">'
  + '<rect width="160" height="100" fill="#151921"/>'
  + '<rect x="1" y="1" width="158" height="98" fill="none" stroke="#2c3545"/>'
  + '<text x="80" y="54" text-anchor="middle" fill="#8b95a7" font-family="sans-serif" font-size="12">Preview unavailable</text>'
  + '</svg>',
);
const UNKNOWN_IMAGE_DATA_URI = `data:image/svg+xml;utf8,${UNKNOWN_IMAGE_SVG}`;

function rankBadgeDataUri(rank: unknown): string {
  const num = Number(rank);
  const label = Number.isFinite(num) && num > 0 ? `R${num}` : '—';
  const svg = encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 26">`
    + `<rect width="64" height="26" rx="4" fill="#1b2230" stroke="#364156"/>`
    + `<text x="32" y="17" text-anchor="middle" fill="#cbd5e1" font-family="sans-serif" font-size="11" font-weight="600">${label}</text>`
    + `</svg>`,
  );
  return `data:image/svg+xml;utf8,${svg}`;
}

let currentSettings = defaultSettings;
const isMac = navigator.userAgent.includes('Macintosh');
const isWindows = navigator.userAgent.includes('Windows');
const platform = isWindows ? 'win32' : isMac ? 'darwin' : 'linux';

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
    version: '0.1.0',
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
  pathExists: async () => false,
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
      throw new Error('External CS Demo Manager database settings are not supported by this Tauri port.');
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
  getSystemStartupBehavior: async () => 'minimized',
  updateSystemStartupBehavior: async () => {},
  isWindowMaximized: () => invoke('csdm_window_action', { action: 'is-maximized' }),
  maximizeWindow: () => invoke('csdm_window_action', { action: 'maximize' }),
  unMaximizeWindow: () => invoke('csdm_window_action', { action: 'unmaximize' }),
  minimizeWindow: () => invoke('csdm_window_action', { action: 'minimize' }),
  closeWindow: () => invoke('csdm_window_action', { action: 'close' }),
  reloadWindow: () => window.location.reload(),
  restartApp: () => window.location.reload(),
  canGoBack: async () => history.length > 1,
  canGoForward: async () => false,
  goBack: () => history.back(),
  goForward: () => history.forward(),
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
  browseToFile: async () => {},
  browseToFolder: async () => {},
  getFfmpegExecutablePath: async () => '',
  getHlaeExecutablePath: async () => '',
  getVirtualDubExecutablePath: async () => '',
  getCounterStrikeLogFilePath: async () => '',
  getDemoAudioFilePath: async () => '',
  getDemoAudioData: async () => new Uint8Array(),
  showOpenDialog: async () => ({ canceled: true, filePaths: [] as string[] }),
  showSaveDialog: async () => ({ canceled: true, filePath: undefined }),
  elementToImage: async () => '',
  writeJsonFile: async () => {},
  onWindowClose: unlisten,
  onWindowMaximized: unlisten,
  onWindowUnMaximized: unlisten,
  onOpenDemoFile: unlisten,
  onOpenSettings: unlisten,
  onToggleSettingsVisibility: unlisten,
  onShowAbout: unlisten,
  onNavigateToBans: unlisten,
  onNavigateToPendingDownloads: unlisten,
  onUpdateDownloaded: unlisten,
  showTitleBarMenu: unsupported('Title-bar menu'),
  installUpdate: unsupported('Install update'),
  getWebFilePath: (_file: File) => { throw new Error('Demo file drop has not been ported.'); },
};

(window as any).csdm = new Proxy(api, {
  get(target, property: string) {
    if (property in target) return (target as any)[property];
    throw new Error(`CS Demo Manager preload method '${property}' has not been ported.`);
  },
});
