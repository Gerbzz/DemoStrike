import type { ReactNode } from 'react';
import React, { useState } from 'react';
import { useNavigate } from 'react-router';
import { invoke } from './match-data';
import type { ImportJob } from './demo-import';

type Props = {
  children: ReactNode;
};

// Safe drag-and-drop handler for local .dem files without relying on Electron's webUtils.
export function DropZone({ children }: Props) {
  const navigate = useNavigate();
  const [dragging, setDragging] = useState(false);

  const onDragOver = (event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    if (!dragging) setDragging(true);
  };

  const onDragLeave = (event: React.DragEvent<HTMLDivElement>) => {
    if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;
    setDragging(false);
  };

  const onDrop = async (event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    setDragging(false);
    const files = Array.from(event.dataTransfer.files);
    let queuedAny = false;
    for (const file of files) {
      const path = window.csdm.getWebFilePath(file);
      if (path && path.toLowerCase().endsWith('.dem')) {
        try {
          await invoke<ImportJob>('csdm_enqueue_demo', { demoPath: path });
          queuedAny = true;
        } catch {
          // Handled via Import Queue view
        }
      }
    }
    if (queuedAny) {
      void navigate('/analyses');
    } else if (files.some((f) => f.name.toLowerCase().endsWith('.dem'))) {
      // WebView2 file drops without full path fall back cleanly to Matches import picker
      void navigate('/matches');
    }
  };

  return (
    <div
      className="relative flex h-full w-full flex-col"
      onDragOver={onDragOver}
      onDragLeave={onDragLeave}
      onDrop={(e) => void onDrop(e)}
    >
      {children}
      {dragging && (
        <div
          className="pointer-events-none fixed inset-0 z-40 flex items-center justify-center p-24"
          style={{ backgroundColor: 'var(--overlay-color)' }}
        >
          <div className="ds-surface border-2 border-dashed border-orange-500 px-32 py-24 text-center">
            <p className="text-subtitle text-gray-900">Drop Counter-Strike 2 .dem files to import</p>
            <p className="mt-4 text-body text-gray-700">Demos are parsed read-only into your local SQLite library.</p>
          </div>
        </div>
      )}
    </div>
  );
}
