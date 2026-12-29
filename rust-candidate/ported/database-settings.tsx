import React, { useCallback, useEffect, useState } from 'react';
import { useNavigate } from 'react-router';
import { useSettingsOverlay } from 'csdm/ui/settings/use-settings-overlay';
import { describe, invoke, libraryPathKey } from './match-data';
import { IconCheck, IconExternal, IconFolder, IconRefresh } from './ds-icons';

type LibraryInfo = {
  path: string;
  exists: boolean;
  writable: boolean;
  sizeBytes: number;
  journalMode: string;
  matchCount: number;
  utilityEventCount: number;
  captureJobCount: number;
};

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

// Local SQLite library inspector with live metrics, Explorer reveal, and library switching.
// Note: SettingsOverlay already wraps this component in SettingsView — do NOT nest SettingsView.
export function DatabaseSettings() {
  const navigate = useNavigate();
  const { closeSettings } = useSettingsOverlay();
  const [info, setInfo] = useState<LibraryInfo | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [copied, setCopied] = useState(false);

  const loadInfo = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      const selected = localStorage.getItem(libraryPathKey) || null;
      const result = await invoke<LibraryInfo>('csdm_get_library_info', { libraryPath: selected });
      setInfo(result);
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadInfo();
  }, [loadInfo]);

  const copyPath = async () => {
    if (!info?.path) return;
    try {
      await navigator.clipboard.writeText(info.path);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      // Clipboard unavailable
    }
  };

  const revealDb = async () => {
    if (!info?.path) return;
    setError('');
    try {
      await invoke<boolean>('csdm_reveal_path', { path: info.path });
    } catch (failure) {
      setError(describe(failure));
    }
  };

  const chooseLibrary = async () => {
    setError('');
    try {
      const selected = await invoke<string | null>('csdm_choose_library');
      if (selected) {
        localStorage.setItem(libraryPathKey, selected);
        await loadInfo();
        closeSettings();
        void navigate('/matches');
      }
    } catch (failure) {
      setError(describe(failure));
    }
  };

  const useManagedLibrary = async () => {
    localStorage.removeItem(libraryPathKey);
    await loadInfo();
  };

  return (
    <div className="flex flex-col gap-y-20">
      <div className="flex flex-wrap items-start justify-between gap-12">
        <div>
          <h2 className="text-title text-gray-900">Library &amp; storage</h2>
          <p className="mt-4 max-w-[660px] text-gray-700">
            DemoStrike stores your library locally in SQLite WAL under your app data directory. Existing CS Demo Manager PostgreSQL data is untouched.
          </p>
        </div>
        <button type="button" onClick={() => void loadInfo()} className="ds-btn-secondary">
          <IconRefresh size={14} />
          <span>Refresh</span>
        </button>
      </div>

      {error && <p role="alert" className="ds-banner-err p-12 text-caption">{error}</p>}

      {loading ? (
        <p role="status" className="text-gray-700">Reading SQLite library metadata...</p>
      ) : info ? (
        <section className="ds-surface flex flex-col gap-y-16 p-20" aria-label="Active SQLite library">
          <div className="flex flex-wrap items-center justify-between gap-8">
            <h3 className="text-subtitle text-gray-900">Active library</h3>
            <span className={info.writable ? 'ds-pill ds-pill-ok' : 'ds-pill'}>
              {info.writable ? 'Managed (Read / Write)' : 'External (Read Only)'}
            </span>
          </div>

          <dl className="grid grid-cols-2 gap-12 sm:grid-cols-4">
            <div className="border-t border-gray-300 pt-8">
              <dt className="text-caption uppercase tracking-wide text-gray-600">Matches</dt>
              <dd className="mt-2 text-subtitle tabular-nums text-gray-900">{info.matchCount}</dd>
            </div>
            <div className="border-t border-gray-300 pt-8">
              <dt className="text-caption uppercase tracking-wide text-gray-600">Utility throws</dt>
              <dd className="mt-2 text-subtitle tabular-nums text-gray-900">{info.utilityEventCount}</dd>
            </div>
            <div className="border-t border-gray-300 pt-8">
              <dt className="text-caption uppercase tracking-wide text-gray-600">Capture jobs</dt>
              <dd className="mt-2 text-subtitle tabular-nums text-gray-900">{info.captureJobCount}</dd>
            </div>
            <div className="border-t border-gray-300 pt-8">
              <dt className="text-caption uppercase tracking-wide text-gray-600">Database size</dt>
              <dd className="mt-2 text-subtitle tabular-nums text-gray-900">
                {formatBytes(info.sizeBytes)}
              </dd>
            </div>
          </dl>

          <div className="border-t border-gray-300 pt-12">
            <div className="text-caption uppercase tracking-wide text-gray-600">SQLite file path ({info.journalMode.toUpperCase()})</div>
            <p className="ds-mono mt-4 break-all text-caption text-gray-900">{info.path}</p>
          </div>

          <div className="flex flex-wrap items-center gap-8 pt-4">
            <button type="button" onClick={() => void revealDb()} className="ds-btn-secondary">
              <IconExternal size={14} />
              <span>Reveal in Explorer</span>
            </button>
            <button type="button" onClick={() => void copyPath()} className="ds-btn-secondary">
              {copied && <IconCheck size={14} />}
              <span>{copied ? 'Path copied' : 'Copy path'}</span>
            </button>
            <button type="button" onClick={() => void chooseLibrary()} className="ds-btn-secondary">
              <IconFolder size={14} />
              <span>Open SQLite file...</span>
            </button>
            {!info.writable && (
              <button type="button" onClick={() => void useManagedLibrary()} className="ds-btn-strike">
                Switch to managed library
              </button>
            )}
          </div>
        </section>
      ) : null}
    </div>
  );
}
