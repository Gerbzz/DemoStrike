import React, { useState } from 'react';
import { describe, invoke } from './match-data';
import { IconFolder, IconUpload } from './ds-icons';

export type ImportReceipt = { path: string; matchId: number; mapName: string; playerCount: number; roundCount: number };
export type ImportJob = {
  id: number;
  demoPath: string;
  state: 'queued' | 'running' | 'completed' | 'failed' | 'cancelled';
  recovered: boolean;
  receipt: ImportReceipt | null;
  error: string | null;
  createdAt: string;
};

type DemoFileEntry = { name: string; path: string; sizeBytes: number; modifiedAt: number | null };

export function cancelImport(jobId: number): Promise<ImportJob> {
  return invoke<ImportJob>('csdm_cancel_import', { jobId });
}

export function DemoImport({ onQueued, onStart }: {
  onQueued: (job: ImportJob) => void; onStart?: () => void;
}) {
  const [demoPath, setDemoPath] = useState('');
  const [working, setWorking] = useState(false);
  const [folderStatus, setFolderStatus] = useState('');
  const [error, setError] = useState('');

  async function importDemo() {
    onStart?.();
    setWorking(true);
    setError('');
    setFolderStatus('');
    try {
      const job = await invoke<ImportJob>('csdm_enqueue_demo', { demoPath: demoPath.trim() });
      onQueued(job);
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setWorking(false);
    }
  }

  async function chooseDemo() {
    setError('');
    setFolderStatus('');
    try {
      const selected = await invoke<string | null>('csdm_choose_demo');
      if (selected) setDemoPath(selected);
    } catch (failure) {
      setError(describe(failure));
    }
  }

  async function importFolder() {
    setError('');
    setFolderStatus('');
    setWorking(true);
    try {
      const folder = await invoke<string | null>('csdm_choose_demo_folder');
      if (!folder) return;
      const files = await invoke<DemoFileEntry[]>('csdm_list_demo_files', { folder });
      if (!files || files.length === 0) {
        setFolderStatus(`No .dem files found in ${folder}.`);
        return;
      }
      onStart?.();
      let queuedCount = 0;
      for (const file of files) {
        const job = await invoke<ImportJob>('csdm_enqueue_demo', { demoPath: file.path });
        onQueued(job);
        queuedCount += 1;
      }
      setFolderStatus(`Queued ${queuedCount} .dem ${queuedCount === 1 ? 'file' : 'files'} from ${folder}.`);
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setWorking(false);
    }
  }

  return (
    <div className="ds-surface flex w-full flex-col gap-y-10 p-16 text-left">
      <label htmlFor="demo-import-path" className="text-body-strong text-gray-900">Import a CS2 demo</label>
      <p className="text-caption text-gray-700">
        Parse a local .dem file or entire demo folder into DemoStrike&apos;s SQLite library. Original demo files are never modified.
      </p>
      <input
        id="demo-import-path"
        className="ds-mono w-full rounded-4 border border-gray-400 bg-gray-75 px-10 py-8 text-body"
        value={demoPath}
        onChange={(event) => setDemoPath(event.target.value)}
        onKeyDown={(event) => { if (event.key === 'Enter' && demoPath.trim() && !working) void importDemo(); }}
        disabled={working}
        placeholder="C:\path\to\match.dem"
      />
      <div className="flex flex-wrap items-center gap-8">
        <button
          type="button"
          disabled={working}
          onClick={() => void chooseDemo()}
          className={demoPath.trim() ? 'ds-btn-secondary' : 'ds-btn-strike'}
        >
          <IconUpload size={14} />
          <span>Browse demos</span>
        </button>
        <button
          type="button"
          disabled={working || !demoPath.trim()}
          onClick={() => void importDemo()}
          className={demoPath.trim() ? 'ds-btn-strike' : 'ds-btn-secondary'}
        >
          <span>Import demo</span>
        </button>
        <button type="button" disabled={working} onClick={() => void importFolder()} className="ds-btn-secondary">
          <IconFolder size={14} />
          <span>Import folder</span>
        </button>
      </div>
      {working && <p role="status" className="text-caption text-gray-700">Adding demo to the import queue.</p>}
      {folderStatus && <p role="status" className="ds-banner-ok p-8 text-caption">{folderStatus}</p>}
      {error && <p role="alert" className="ds-banner-err p-8 text-caption">Import failed: {error}</p>}
    </div>
  );
}
