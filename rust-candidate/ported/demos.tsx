import React, { useEffect, useMemo, useState } from 'react';
import { Link } from 'react-router';
import { Button } from 'csdm/ui/components/buttons/button';
import { CenteredContent } from 'csdm/ui/components/content';
import type { ImportJob } from './demo-import';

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

// Local CS2 .dem folder inspector with one-click queue import into DemoStrike SQLite.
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
      setQueuedPaths((prev) => ({ ...prev, [file.path]: job.state }));
      setImportNotice(`Queued ${file.name} (Import Job #${job.id}). Open Matches to monitor progress.`);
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
        setQueuedPaths((prev) => ({ ...prev, [file.path]: job.state }));
        count += 1;
      }
      setImportNotice(`Queued ${count} ${count === 1 ? 'demo' : 'demos'} into the DemoStrike import queue.`);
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
          <div className="flex items-center gap-x-8">
            <h1 className="text-title text-gray-900">Demo files</h1>
            <span className="ds-pill">Local Folder</span>
          </div>
          <p className="mt-4 text-gray-700">Inspect local Counter-Strike .dem folders and queue matches directly into your DemoStrike library.</p>
        </div>
        <div className="flex flex-wrap items-center gap-8">
          {status === 'ready' && visible.length > 0 && (
            <button
              type="button"
              disabled={batchBusy}
              onClick={() => void queueAllVisible()}
              className="ds-btn-strike"
            >
              {batchBusy ? 'Queueing...' : `Import all visible (${visible.length})`}
            </button>
          )}
          {folder && <Button onClick={() => setRefresh((value) => value + 1)}>Refresh</Button>}
        </div>
      </div>

      <div className="flex flex-wrap items-end gap-8 border-b border-gray-300 bg-gray-75 px-16 py-12">
        <label className="flex min-w-[320px] flex-1 flex-col gap-y-4" htmlFor="demo-folder-path">
          <span className="text-caption uppercase tracking-wide text-gray-700">Demo folder</span>
          <input
            id="demo-folder-path"
            className="ds-mono rounded-4 border border-gray-400 bg-gray-50 px-10 py-8 select-text"
            value={folderInput}
            onChange={(event) => setFolderInput(event.target.value)}
            onKeyDown={(event) => { if (event.key === 'Enter') openFolder(folderInput); }}
            placeholder="C:\path\to\demos"
          />
        </label>
        <Button isDisabled={!folderInput.trim()} onClick={() => openFolder(folderInput)}>Open folder</Button>
        <Button onClick={() => {
          setPickerError('');
          void invoke<string | null>('csdm_choose_demo_folder').then((selected) => {
            if (selected) openFolder(selected);
          }).catch((failure) => setPickerError(describe(failure)));
        }}>Browse folder</Button>
      </div>

      {pickerError && <p role="alert" className="px-16 pt-8 text-red-500 select-text">{pickerError}</p>}
      {importError && <p role="alert" className="px-16 pt-8 text-red-500 select-text">{importError}</p>}
      {importNotice && (
        <div role="status" className="mx-16 mt-12 flex flex-wrap items-center justify-between gap-8 rounded-8 border border-green-500/40 bg-green-500/10 px-12 py-8 text-gray-900">
          <span>{importNotice}</span>
          <Link to="/matches" className="text-orange-400 underline">Open Matches</Link>
        </div>
      )}

      {status === 'idle' && (
        <CenteredContent>
          <div className="ds-surface flex max-w-[460px] flex-col items-center gap-y-8 p-24 text-center">
            <p className="text-subtitle text-gray-900">Choose a folder to view its demo files.</p>
            <p className="text-gray-700">Point DemoStrike at your CS2 replays or tournament demo folder to scan and batch-import .dem files.</p>
          </div>
        </CenteredContent>
      )}
      {status === 'loading' && <CenteredContent><p role="status">Reading demo folder.</p></CenteredContent>}
      {status === 'error' && (
        <CenteredContent>
          <div className="ds-surface flex max-w-[520px] flex-col items-center gap-y-8 p-24 text-center" role="alert">
            <h2 className="text-subtitle text-gray-900">Could not read demo folder</h2>
            <p className="select-text text-gray-700">{error}</p>
            <Button onClick={() => setRefresh((value) => value + 1)}>Try again</Button>
          </div>
        </CenteredContent>
      )}
      {status === 'ready' && (
        <div className="flex flex-1 flex-col gap-y-12 p-16">
          <div className="flex flex-wrap items-center justify-between gap-8">
            <p className="ds-mono text-gray-700">{files.length} {files.length === 1 ? 'demo file' : 'demo files'} · Read only · Current folder</p>
            <label className="flex items-center gap-x-8">
              <span className="text-gray-700">Find demo</span>
              <input
                aria-label="Find demo"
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
                        <td className="ds-mono p-8 text-gray-900 select-text">{file.name}</td>
                        <td className="p-8 whitespace-nowrap tabular-nums text-gray-700">{formatSize(file.sizeBytes)}</td>
                        <td className="p-8 whitespace-nowrap tabular-nums text-gray-700">
                          {file.modifiedAt === null ? 'Unavailable' : new Date(file.modifiedAt * 1000).toLocaleString()}
                        </td>
                        <td className="p-8 text-right">
                          <button
                            type="button"
                            disabled={state === 'queueing'}
                            onClick={() => void queueSingle(file)}
                            className={state === 'queued' || state === 'running' || state === 'completed' ? 'ds-btn-ghost text-green-400' : 'ds-btn-secondary'}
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
