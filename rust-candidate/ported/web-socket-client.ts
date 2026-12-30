// Original CS Demo Manager requests are preserved at their existing call sites.
// Dispatches ported offline queries directly to typed Tauri commands backed by
// the unified WAL demostrike.sqlite schema, keeping csdm_request as the structured fallback.
import { libraryPathKey } from './match-data';

type Listener = (payload: unknown) => void;

let isPageUnloading = false;
if (typeof window !== 'undefined') {
  const markUnloading = () => {
    isPageUnloading = true;
  };
  window.addEventListener('beforeunload', markUnloading);
  window.addEventListener('pagehide', markUnloading);
}

const lastSavedPlayerComment = new Map<string, string>();

function trackPendingRequest(delta: number) {
  if (typeof window === 'undefined') return;
  const win = window as unknown as { __dsPendingRequests?: number };
  win.__dsPendingRequests = Math.max(0, (win.__dsPendingRequests ?? 0) + delta);
}

function invoke<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  if (isPageUnloading) {
    return Promise.resolve(undefined as T);
  }
  const native = (window as any).__TAURI_INTERNALS__;
  if (!native?.invoke) return Promise.reject(new Error('This renderer requires the DemoStrike Tauri host.'));
  trackPendingRequest(1);
  return Promise.resolve(native.invoke(command, args)).finally(() => {
    trackPendingRequest(-1);
  });
}

function activeLibraryPath(): string | null {
  try {
    const selected = localStorage.getItem(libraryPathKey);
    return selected && selected.trim().length > 0 ? selected.trim() : null;
  } catch {
    return null;
  }
}

function extractChecksum(payload: unknown): string {
  if (typeof payload === 'string') return payload;
  if (payload && typeof payload === 'object' && 'checksum' in payload) {
    return String((payload as { checksum: unknown }).checksum ?? '');
  }
  return '';
}

export class WebSocketClient {
  private listeners = new Map<string, Set<Listener>>();

  public constructor(onConnectionSuccess: () => void, _onConnectionError: (event: CloseEvent) => void) {
    if (typeof window !== 'undefined') {
      window.addEventListener('demostrike:ws-message', (event: Event) => {
        const detail = (event as CustomEvent<{ name?: string; payload?: unknown }>).detail;
        if (detail?.name) {
          this.emit(detail.name, detail.payload);
        }
      });
    }
    queueMicrotask(onConnectionSuccess);
  }

  private emit(name: string, payload: unknown) {
    const registered = this.listeners.get(name);
    if (!registered) return;
    for (const listener of registered) {
      listener(payload);
    }
  }

  public on(name: string, listener: Listener) {
    const listeners = this.listeners.get(name) ?? new Set<Listener>();
    listeners.add(listener);
    this.listeners.set(name, listeners);
  }

  public off(name: string, listener: Listener) {
    this.listeners.get(name)?.delete(listener);
  }

  public removeAllEventListeners(name: string) {
    this.listeners.delete(name);
  }

  public send(message: { name: string; payload?: unknown }): Promise<any> {
    const libraryPath = activeLibraryPath();
    switch (message.name) {
      case 'init-application':
        return invoke('csdm_init_application', { libraryPath });
      case 'fetch-matches-table':
        return invoke('csdm_fetch_matches_table', { payload: message.payload ?? null, libraryPath });
      case 'fetch-match-by-checksum':
        return invoke('csdm_fetch_match_by_checksum', { checksum: extractChecksum(message.payload), libraryPath });
      case 'fetch-2d-viewer-data':
        return invoke('csdm_fetch_2d_viewer_data', { payload: message.payload, libraryPath });
      case 'fetch-match-heatmap-points':
        return invoke('csdm_fetch_match_heatmap_points', { payload: message.payload, libraryPath });
      case 'fetch-player-heatmap-points':
        return invoke('csdm_fetch_player_heatmap_points', { payload: message.payload, libraryPath });
      case 'fetch-team-heatmap-points':
        return invoke('csdm_fetch_team_heatmap_points', { payload: message.payload, libraryPath });
      case 'fetch-match-grenades-throw':
        return invoke('csdm_fetch_match_grenades_throw', { checksum: extractChecksum(message.payload), libraryPath });
      case 'fetch-players-table':
        return invoke('csdm_fetch_players_table', { payload: message.payload ?? null, libraryPath });
      case 'fetch-player-stats':
        return invoke('csdm_fetch_player_stats', { payload: message.payload, libraryPath });
      case 'fetch-teams-table':
        return invoke('csdm_fetch_teams_table', { payload: message.payload ?? null, libraryPath });
      case 'fetch-team':
        return invoke('csdm_fetch_team', { payload: message.payload, libraryPath });
      case 'search-players':
        return invoke('csdm_request', { name: 'search-players', payload: message.payload ?? {}, libraryPath });
      case 'write-base64-file':
        return invoke('csdm_request', { name: 'write-base64-file', payload: message.payload ?? {}, libraryPath });
      case 'fetch-player-sprays':
        return Promise.resolve([]);
      case 'update-player-comment': {
        const p = message.payload as { steamId?: string; comment?: string } | undefined;
        const steamId = p?.steamId ?? '';
        const comment = p?.comment ?? '';
        if (steamId && lastSavedPlayerComment.get(steamId) === comment) {
          return Promise.resolve({});
        }
        return invoke('csdm_request', { name: message.name, payload: message.payload, libraryPath }).then((res) => {
          if (steamId) lastSavedPlayerComment.set(steamId, comment);
          return res;
        });
      }
      case 'reset-tables-state': {
        try {
          for (const store of [window.localStorage, window.sessionStorage]) {
            const keys: string[] = [];
            for (let i = 0; i < store.length; i += 1) {
              const key = store.key(i);
              if (key && (key.startsWith('table:') || key.startsWith('table-') || key.includes('table-state'))) {
                keys.push(key);
              }
            }
            for (const key of keys) store.removeItem(key);
          }
        } catch {
          // ignore storage restrictions
        }
        this.emit('reset-tables-state', undefined);
        return Promise.resolve({});
      }
      default: {
        const request = invoke('csdm_request', { name: message.name, payload: message.payload, libraryPath });
        if (message.name === 'connect-database') {
          return request.catch((error) => ({ code: 1, message: String(error) }));
        }
        return request;
      }
    }
  }
}
