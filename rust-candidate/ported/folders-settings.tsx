import React, { useState } from 'react';
import { useNavigate } from 'react-router';
import { useFolders } from '../upstream/cs-demo-manager/src/ui/settings/folders/use-folders';
import { useUpdateSettings } from '../upstream/cs-demo-manager/src/ui/settings/use-update-settings';
import { useSettingsOverlay } from 'csdm/ui/settings/use-settings-overlay';
import { describe, invoke } from './match-data';
import { IconArrowRight, IconClose, IconExternal, IconFolder, IconPlus } from './ds-icons';

const DEMO_FOLDER_STORAGE_KEY = 'csdm-port-demo-folder';

export function FoldersSettings() {
  const folders = useFolders();
  const updateSettings = useUpdateSettings();
  const { closeSettings } = useSettingsOverlay();
  const navigate = useNavigate();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  const addFolder = async () => {
    setBusy(true);
    setError('');
    try {
      const selected = await invoke<string | null>('csdm_choose_demo_folder');
      if (!selected) return;
      if (folders.some((f) => f.path.toLowerCase() === selected.toLowerCase())) {
        setError('That folder is already saved in your demo folders list.');
        return;
      }
      const next = [...folders, { path: selected, includeSubFolders: false }];
      await updateSettings({ folders: next, demos: { currentFolderPath: selected } }, { preserveSourceArray: true });
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setBusy(false);
    }
  };

  const removeFolder = async (folderPath: string) => {
    setBusy(true);
    setError('');
    try {
      const next = folders.filter((f) => f.path !== folderPath);
      await updateSettings({ folders: next }, { preserveSourceArray: true });
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setBusy(false);
    }
  };

  const openInDemos = (folderPath: string) => {
    localStorage.setItem(DEMO_FOLDER_STORAGE_KEY, folderPath);
    closeSettings();
    void navigate('/demos');
  };

  const revealFolder = async (folderPath: string) => {
    setError('');
    try {
      await invoke<boolean>('csdm_reveal_path', { path: folderPath });
    } catch (failure) {
      setError(describe(failure));
    }
  };

  return (
    <div className="flex flex-col gap-y-16">
      <div className="flex flex-wrap items-start justify-between gap-12">
        <div>
          <h2 className="text-title text-gray-900">Demo folders</h2>
          <p className="mt-4 max-w-[640px] text-gray-700">
            Bookmark local directories containing Counter-Strike 2 .dem replays for quick browsing and batch import.
          </p>
        </div>
        <button type="button" disabled={busy} onClick={() => void addFolder()} className="ds-btn-strike">
          <IconPlus size={14} />
          <span>Add folder</span>
        </button>
      </div>

      {error && (
        <p role="alert" className="ds-banner-err p-12 text-caption">
          {error}
        </p>
      )}

      {folders.length === 0 ? (
        <div className="ds-surface flex flex-col items-start gap-y-8 p-20">
          <p className="text-body-strong text-gray-900">No demo folders saved yet</p>
          <p className="text-gray-700">
            Add your CS2 replays directory or tournament demo folder to jump straight into it from the Demos tab.
          </p>
        </div>
      ) : (
        <ul className="divide-y divide-gray-300 rounded-8 border border-gray-300 bg-gray-100">
          {folders.map((folder) => (
            <li key={folder.path} className="flex flex-wrap items-center justify-between gap-12 p-12">
              <div className="flex min-w-0 flex-1 items-center gap-8">
                <IconFolder size={16} className="text-gray-600" />
                <span className="ds-mono break-all text-caption text-gray-900">{folder.path}</span>
              </div>
              <div className="flex items-center gap-6">
                <button
                  type="button"
                  onClick={() => openInDemos(folder.path)}
                  className="ds-btn-secondary py-4 text-caption"
                >
                  <span>Browse</span>
                  <IconArrowRight size={13} />
                </button>
                <button
                  type="button"
                  onClick={() => void revealFolder(folder.path)}
                  className="ds-btn-ghost py-4 text-caption"
                  title="Reveal folder in File Explorer"
                >
                  <IconExternal size={13} />
                  <span>Explorer</span>
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void removeFolder(folder.path)}
                  aria-label={`Remove folder ${folder.path}`}
                  className="ds-btn-ghost py-4 text-caption text-red-500"
                >
                  <IconClose size={13} />
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
