import React, { useState } from 'react';
import { useShowToast } from 'csdm/ui/components/toasts/use-show-toast';
import { describe, invoke } from './match-data';
import { IconDownload, IconExternal } from './ds-icons';

type SavedHeatmapPng = {
  path: string;
  directory: string;
  filename: string;
  bytesWritten: number;
};

function cropCanvasSafely(canvas: HTMLCanvasElement): HTMLCanvasElement {
  const context = canvas.getContext('2d');
  if (!context || canvas.width === 0 || canvas.height === 0) return canvas;
  const imageData = context.getImageData(0, 0, canvas.width, canvas.height);
  const pixels = imageData.data;

  let minX = canvas.width;
  let minY = canvas.height;
  let maxX = -1;
  let maxY = -1;

  for (let y = 0; y < canvas.height; y++) {
    for (let x = 0; x < canvas.width; x++) {
      const alpha = pixels[(y * canvas.width + x) * 4 + 3];
      if (alpha > 0) {
        if (x < minX) minX = x;
        if (y < minY) minY = y;
        if (x > maxX) maxX = x;
        if (y > maxY) maxY = y;
      }
    }
  }

  if (maxX < minX || maxY < minY) {
    return canvas;
  }

  const croppedWidth = maxX - minX + 1;
  const croppedHeight = maxY - minY + 1;
  const croppedCanvas = document.createElement('canvas');
  croppedCanvas.width = croppedWidth;
  croppedCanvas.height = croppedHeight;
  const croppedContext = croppedCanvas.getContext('2d');
  if (!croppedContext) return canvas;
  croppedContext.drawImage(canvas, minX, minY, croppedWidth, croppedHeight, 0, 0, croppedWidth, croppedHeight);
  return croppedCanvas;
}

function buildHeatmapBase64(): string {
  const radarCanvas = document.getElementById('radar-canvas') as HTMLCanvasElement | null;
  const heatmapCanvas = document.getElementById('heatmap-canvas') as HTMLCanvasElement | null;
  const width = radarCanvas?.width || heatmapCanvas?.width || 1024;
  const height = radarCanvas?.height || heatmapCanvas?.height || 1024;

  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext('2d');
  if (!context) {
    throw new Error('Could not create 2D canvas context for heatmap export.');
  }
  context.fillStyle = '#0c0f16';
  context.fillRect(0, 0, width, height);
  if (radarCanvas && radarCanvas.width > 0 && radarCanvas.height > 0) {
    context.drawImage(radarCanvas, 0, 0);
  }
  if (heatmapCanvas && heatmapCanvas.width > 0 && heatmapCanvas.height > 0) {
    context.drawImage(heatmapCanvas, 0, 0);
  }

  const finalCanvas = cropCanvasSafely(canvas);
  return finalCanvas.toDataURL('image/png').replace(/^data:image\/png;base64,/, '');
}

export function ExportHeatmapButton() {
  const showToast = useShowToast();
  const [busy, setBusy] = useState(false);
  const [savedPath, setSavedPath] = useState('');
  const [error, setError] = useState('');

  const exportDirect = async () => {
    setBusy(true);
    setError('');
    try {
      const base64Png = buildHeatmapBase64();
      const saved = await invoke<SavedHeatmapPng>('csdm_export_heatmap_png', {
        base64Png,
        filePath: null,
        filename: `heatmap-${Date.now()}.png`,
      });
      setSavedPath(saved.path);
      showToast({
        id: 'heatmap-exported',
        content: 'Heatmap PNG exported — click to reveal in Explorer',
        type: 'success',
        onClick: () => {
          void window.csdm.browseToFile(saved.path);
        },
      });
    } catch (failure) {
      const message = describe(failure);
      setError(message);
      showToast({
        id: 'heatmap-export-error',
        content: `Export failed: ${message}`,
        type: 'error',
      });
    } finally {
      setBusy(false);
    }
  };

  const exportWithDialog = async () => {
    setBusy(true);
    setError('');
    try {
      const result = await window.csdm.showSaveDialog({
        defaultPath: `heatmap-${Date.now()}.png`,
        title: 'Export heatmap as PNG',
        filters: [{ name: 'PNG Image', extensions: ['png'] }],
      });
      if (result.canceled || !result.filePath) {
        return;
      }
      const base64Png = buildHeatmapBase64();
      const saved = await invoke<SavedHeatmapPng>('csdm_export_heatmap_png', {
        base64Png,
        filePath: result.filePath,
        filename: null,
      });
      setSavedPath(saved.path);
      showToast({
        id: 'heatmap-exported',
        content: 'Heatmap PNG exported — click to reveal in Explorer',
        type: 'success',
        onClick: () => {
          void window.csdm.browseToFile(saved.path);
        },
      });
    } catch (failure) {
      const message = describe(failure);
      setError(message);
      showToast({
        id: 'heatmap-export-error',
        content: `Export failed: ${message}`,
        type: 'error',
      });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex flex-col gap-y-8">
      <div className="flex flex-wrap items-center gap-8">
        <button
          type="button"
          disabled={busy}
          onClick={() => void exportDirect()}
          className="ds-btn-strike"
        >
          <IconDownload size={14} />
          <span>{busy ? 'Exporting...' : 'Export'}</span>
        </button>
        <button
          type="button"
          disabled={busy}
          onClick={() => void exportWithDialog()}
          className="ds-btn-secondary"
          title="Choose a custom destination folder and filename"
        >
          Save as...
        </button>
      </div>
      {savedPath && (
        <div
          role="status"
          data-exported-heatmap-path={savedPath}
          className="ds-banner-ok flex flex-wrap items-center justify-between gap-6 p-8 text-caption"
        >
          <span className="ds-mono break-all">{savedPath}</span>
          <button
            type="button"
            onClick={() => void window.csdm.browseToFile(savedPath)}
            className="ds-btn-ghost px-6 py-2 text-caption"
          >
            <IconExternal size={12} />
            <span>Reveal</span>
          </button>
        </div>
      )}
      {error && (
        <p role="alert" className="ds-banner-err p-8 text-caption">
          {error}
        </p>
      )}
    </div>
  );
}
