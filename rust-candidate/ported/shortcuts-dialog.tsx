import React, { useEffect } from 'react';
import { IconClose, IconKeyboard } from './ds-icons';

const SHORTCUT_GROUPS: { group: string; items: { keys: string[]; label: string }[] }[] = [
  {
    group: 'Workspace navigation',
    items: [
      { keys: ['Ctrl', '1'], label: 'Matches library' },
      { keys: ['Ctrl', '2'], label: 'Local demo folders' },
      { keys: ['Ctrl', '3'], label: 'Players directory' },
      { keys: ['Ctrl', '4'], label: 'Teams directory' },
      { keys: ['Ctrl', '5'], label: 'Import queue' },
      { keys: ['Ctrl', '6'], label: 'Capture queue' },
      { keys: ['Alt', 'Left / Right'], label: 'Back / Forward in history' },
    ],
  },
  {
    group: 'Studio actions',
    items: [
      { keys: ['Ctrl', ','], label: 'Open Settings' },
      { keys: ['?'], label: 'Toggle keyboard shortcuts' },
      { keys: ['Esc'], label: 'Close dialog or settings overlay' },
    ],
  },
  {
    group: '2D Replay Viewer',
    items: [
      { keys: ['Space'], label: 'Play / Pause replay' },
      { keys: ['Left / Right'], label: 'Decrease / Increase playback speed' },
      { keys: ['N / P'], label: 'Next / Previous round' },
    ],
  },
];

export function ShortcutsDialog({ onClose }: { onClose: () => void }) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [onClose]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-16"
      style={{ backgroundColor: 'var(--overlay-color)' }}
      role="dialog"
      aria-modal="true"
      aria-labelledby="ds-shortcuts-title"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="ds-surface flex w-full max-w-[560px] flex-col gap-16 p-20"
        style={{ boxShadow: 'var(--ds-shadow-md)' }}
      >
        <div className="flex items-center justify-between gap-12 border-b border-gray-300 pb-12">
          <div className="flex items-center gap-8">
            <IconKeyboard size={18} />
            <h2 id="ds-shortcuts-title" className="text-subtitle text-gray-900">Keyboard shortcuts</h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close keyboard shortcuts"
            className="ds-btn-ghost p-6"
          >
            <IconClose size={16} />
          </button>
        </div>

        <div className="flex flex-col gap-16">
          {SHORTCUT_GROUPS.map((section) => (
            <div key={section.group}>
              <h3 className="mb-8 text-caption font-semibold uppercase tracking-wide text-gray-600">
                {section.group}
              </h3>
              <ul className="divide-y divide-gray-300">
                {section.items.map((item) => (
                  <li key={item.label} className="flex items-center justify-between gap-12 py-6 text-body">
                    <span className="text-gray-800">{item.label}</span>
                    <span className="flex items-center gap-4">
                      {item.keys.map((key) => (
                        <kbd
                          key={key}
                          className="ds-mono rounded-4 border border-gray-400 bg-gray-75 px-6 py-2 text-caption text-gray-900"
                        >
                          {key}
                        </kbd>
                      ))}
                    </span>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
