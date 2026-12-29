import React, { useEffect, useMemo, useState } from 'react';
import { Link } from 'react-router';
import { CenteredContent } from 'csdm/ui/components/content';
import type { ImportJob } from './demo-import';
import { IconFolder, IconRefresh, IconUpload } from './ds-icons';
import { libraryPathKey } from './match-data';
import { manualLibraryChangeKey } from './matches-table';

type DemoFile = { name: string; path: string; sizeBytes: number; modifiedAt: number | null };
type Native = { invoke: <T>(command: string, args?: Record<string, unknown>) => Promise<T> };
const folderKey = 'csdm-port-demo-folder';

function invoke<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  const native = (window as any).__TAURI_INTERNALS__ as Native | undefined;
  return native ? native.invoke<T>(command, args) : Promise.reject(new Error('The Tauri host is unavailable.'));
}

function describe(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

function formatSize(bytes: number) {
  return bytes < 1024 * 1024 ? `${(bytes / 1024).toFixed(1)} KB` : `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

// Local CS2 .dem folder browser with one-click queue import into DemoStrike SQLite.
export function Demos() {
  const [folder, setFolder] = useState(() => localStorage.getItem(folderKey) ?? '');
  const [folderInput, setFolderInput] = useState(folder);
  const [files, setFiles] = useState<DemoFile[]>([]);
  const [status, setStatus] = useState<'idle' | 'loading' | 'ready' | 'error'>(folder ? 'loading' : 'idle');
  const [error, setError] = useState('');
  const [pickerError, setPickerError] = useState('');
  const [search, setSearch] = useState('');
  const [refresh, setRefresh] = useState(0);
  const [queuedPaths, setQueuedPaths] = useState<Record<string, string>>({});
  const [batchBusy, setBatchBusy] = useState(false);
  const [importNotice, setImportNotice] = useState('');
  const [importError, setImportError] = useState('');

  useEffect(() => {
    if (!folder) return;
    let active = true;
    setStatus('loading');
    setError('');
    void invoke<DemoFile[]>('csdm_list_demo_files', { folder }).then((result) => {
      if (!active) return;
      setFiles(result);
      setStatus('ready');
    }).catch((failure) => {
      if (!active) return;
      setFiles([]);
      setError(describe(failure));
      setStatus('error');
    });
    return () => { active = false; };
  }, [folder, refresh]);

  const visible = useMemo(() => files.filter((file) =>
    file.name.toLocaleLowerCase().includes(search.toLocaleLowerCase())), [files, search]);

  function openFolder(path: string) {
    const next = path.trim();
    if (!next) return;
    localStorage.setItem(folderKey, next);
    setFolderInput(next);
    setFolder(next);
    setRefresh((value) => value + 1);
  }

  async function queueSingle(file: DemoFile) {
    setImportError('');
    setImportNotice('');
    setQueuedPaths((prev) => ({ ...prev, [file.path]: 'queueing' }));
    try {
      const job = await invoke<ImportJob>('csdm_enqueue_demo', { demoPath: file.path });
      localStorage.removeItem(manualLibraryChangeKey);
      if (job.receipt?.path) {
        localStorage.setItem(libraryPathKey, job.receipt.path);
      }
      setQueuedPaths((prev) => ({ ...prev, [file.path]: job.state }));
      setImportNotice(`Queued ${file.name} (Import Job #${job.id}).`);
    } catch (failure) {
      setQueuedPaths((prev) => ({ ...prev, [file.path]: 'failed' }));
      setImportError(describe(failure));
    }
  }

  async function queueAllVisible() {
    if (visible.length === 0 || batchBusy) return;
    setBatchBusy(true);
    setImportError('');
    setImportNotice('');
    let count = 0;
    try {
      for (const file of visible) {
        const job = await invoke<ImportJob>('csdm_enqueue_demo', { demoPath: file.path });
        localStorage.removeItem(manualLibraryChangeKey);
        if (job.receipt?.path) {
          localStorage.setItem(libraryPathKey, job.receipt.path);
        }
        setQueuedPaths((prev) => ({ ...prev, [file.path]: job.state }));
        count += 1;
      }
      setImportNotice(`Queued ${count} ${count === 1 ? 'demo' : 'demos'} into the import queue.`);
    } catch (failure) {
      setImportError(describe(failure));
    } finally {
      setBatchBusy(false);
    }
  }

  return (
    <div className="flex flex-1 flex-col overflow-y-auto bg-gray-50">
      <div className="flex flex-wrap items-center justify-between gap-12 border-b border-gray-300 bg-gray-100 px-16 py-12">
        <div>
          <h1 className="text-title text-gray-900">Demo files</h1>
          <p className="mt-4 text-gray-700">Inspect local Counter-Strike .dem folders and queue matches into your library.</p>
        </div>
        <div className="flex flex-wrap items-center gap-8">
          {status === 'ready' && visible.length > 0 && (
            <button
              type="button"
              disabled={batchBusy}
              onClick={() => void queueAllVisible()}
              className="ds-btn-strike"
            >
              <IconUpload size={14} />
              <span>{batchBusy ? 'Queueing...' : `Import all visible (${visible.length})`}</span>
            </button>
          )}
          {folder && (
            <button type="button" onClick={() => setRefresh((value) => value + 1)} className="ds-btn-secondary">
              <IconRefresh size={14} />
              <span>Refresh</span>
            </button>
          )}
        </div>
      </div>

      <div className="flex flex-wrap items-end gap-8 border-b border-gray-300 bg-gray-75 px-16 py-12">
        <label className="flex min-w-[300px] flex-1 flex-col gap-y-4" htmlFor="demo-folder-path">
          <span className="text-caption font-semibold uppercase tracking-wide text-gray-700">Demo folder</span>
          <input
            id="demo-folder-path"
            className="ds-mono rounded-4 border border-gray-400 bg-gray-50 px-10 py-8"
            value={folderInput}
            onChange={(event) => setFolderInput(event.target.value)}
            onKeyDown={(event) => { if (event.key === 'Enter') openFolder(folderInput); }}
            placeholder="C:\path\to\demos"
          />
        </label>
        <button type="button" disabled={!folderInput.trim()} onClick={() => openFolder(folderInput)} className="ds-btn-secondary">
          Open folder
        </button>
        <button
          type="button"
          onClick={() => {
            setPickerError('');
            void invoke<string | null>('csdm_choose_demo_folder').then((selected) => {
              if (selected) openFolder(selected);
            }).catch((failure) => setPickerError(describe(failure)));
          }}
          className="ds-btn-secondary"
        >
          <IconFolder size={14} />
          <span>Browse folder</span>
        </button>
      </div>

      {pickerError && <p role="alert" className="ds-banner-err mx-16 mt-12 p-10 text-caption">{pickerError}</p>}
      {importError && <p role="alert" className="ds-banner-err mx-16 mt-12 p-10 text-caption">{importError}</p>}
      {importNotice && (
        <div role="status" className="ds-banner-ok mx-16 mt-12 flex flex-wrap items-center justify-between gap-8 p-10 text-caption">
          <span>{importNotice}</span>
          <div className="flex items-center gap-12">
            <Link to="/analyses" className="ds-link">View Import Queue</Link>
            <Link
              to="/matches"
              onClick={() => localStorage.removeItem(manualLibraryChangeKey)}
              className="ds-link"
            >
              Open Matches
            </Link>
          </div>
        </div>
      )}

      {status === 'idle' && (
        <CenteredContent>
          <div className="ds-surface flex max-w-[460px] flex-col items-center gap-y-8 p-24 text-center">
            <p className="text-subtitle text-gray-900">Choose a folder to view its demo files.</p>
            <p className="text-gray-700">Point DemoStrike at your CS2 replays or tournament folder to scan and batch-import .dem files.</p>
          </div>
        </CenteredContent>
      )}
      {status === 'loading' && <CenteredContent><p role="status">Reading demo folder.</p></CenteredContent>}
      {status === 'error' && (
        <CenteredContent>
          <div className="ds-surface flex max-w-[520px] flex-col items-center gap-y-8 p-24 text-center" role="alert">
            <h2 className="text-subtitle text-gray-900">Could not read demo folder</h2>
            <p className="text-gray-700">{error}</p>
            <button type="button" onClick={() => setRefresh((value) => value + 1)} className="ds-btn-strike">Try again</button>
          </div>
        </CenteredContent>
      )}
      {status === 'ready' && (
        <div className="flex flex-1 flex-col gap-y-12 p-16">
          <div className="flex flex-wrap items-center justify-between gap-8">
            <p className="ds-mono text-caption text-gray-700">
              {files.length} {files.length === 1 ? 'demo file' : 'demo files'} · Read only
            </p>
            <label className="flex items-center gap-x-8">
              <span className="text-caption text-gray-700">Find demo</span>
              <input
                aria-label="Find demo"
                placeholder="Filter filename..."
                className="rounded-4 border border-gray-400 bg-gray-75 px-10 py-6"
                value={search}
                onChange={(event) => setSearch(event.target.value)}
              />
            </label>
          </div>
          {files.length === 0 ? (
            <CenteredContent><p className="text-subtitle">No .dem files found in this folder.</p></CenteredContent>
          ) : (
            <div className="overflow-auto rounded-8 border border-gray-300 bg-gray-100">
              <table className="w-full text-left">
                <thead>
                  <tr>
                    <th className="p-8">Demo</th>
                    <th className="p-8">Size</th>
                    <th className="p-8">Modified</th>
                    <th className="p-8 text-right">Action</th>
                  </tr>
                </thead>
                <tbody>
                  {visible.map((file) => {
                    const state = queuedPaths[file.path];
                    return (
                      <tr key={file.path} className="border-t border-gray-300">
                        <td className="ds-mono p-8 text-gray-900">{file.name}</td>
                        <td className="p-8 whitespace-nowrap tabular-nums text-gray-700">{formatSize(file.sizeBytes)}</td>
                        <td className="p-8 whitespace-nowrap tabular-nums text-gray-700">
                          {file.modifiedAt === null ? '—' : new Date(file.modifiedAt * 1000).toLocaleString()}
                        </td>
                        <td className="p-8 text-right">
                          <button
                            type="button"
                            disabled={state === 'queueing'}
                            onClick={() => void queueSingle(file)}
                            className={state === 'queued' || state === 'running' || state === 'completed' ? 'ds-btn-ghost text-green-500' : 'ds-btn-secondary'}
                          >
                            {state === 'queueing'
                              ? 'Queueing...'
                              : state === 'queued' || state === 'running'
                                ? 'Queued'
                                : state === 'completed'
                                  ? 'Imported'
                                  : 'Import'}
                          </button>
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
              {visible.length === 0 && <p className="p-12 text-gray-700">No demos found. Try another search.</p>}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
