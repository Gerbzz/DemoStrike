// Single frameless window TitleBar for DemoStrike.
// Handles native window drag, double-click maximize/restore on all OSes,
// real Back/Forward history tracking, global shortcuts, and accessible window controls.
import React, { useEffect, useState } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { DatabaseStatus } from 'csdm/ui/bootstrap/database-status';
import { useDatabaseStatus } from 'csdm/ui/bootstrap/use-database-status';
import {
  IconArrowLeft,
  IconArrowRight,
  IconClose,
  IconKeyboard,
  IconMaximize,
  IconMinimize,
  IconRestore,
} from './ds-icons';
import { triggerToggleSettings } from './preload-bridge';
import { ShortcutsDialog } from './shortcuts-dialog';
import mark from '../../assets/branding/DemoStrike.png?url';

function isEditableElement(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable;
}

export function TitleBar() {
  const navigate = useNavigate();
  const location = useLocation();
  const databaseStatus = useDatabaseStatus();
  const [canGoBack, setCanGoBack] = useState(false);
  const [canGoForward, setCanGoForward] = useState(false);
  const [isMaximized, setIsMaximized] = useState(false);
  const [showShortcuts, setShowShortcuts] = useState(false);

  useEffect(() => {
    let active = true;
    const syncHistory = async () => {
      try {
        const [back, forward] = await Promise.all([
          window.csdm.canGoBack(),
          window.csdm.canGoForward(),
        ]);
        if (active) {
          setCanGoBack(back);
          setCanGoForward(forward);
        }
      } catch {
        // Ignore in browser preview
      }
    };
    void syncHistory();
    const unlisten = (window.csdm as { onNavigationChange?: (cb: () => void) => () => void }).onNavigationChange?.(() => {
      void syncHistory();
    });
    return () => {
      active = false;
      unlisten?.();
    };
  }, [location]);

  useEffect(() => {
    let active = true;
    void window.csdm.isWindowMaximized().then((value) => {
      if (active) setIsMaximized(Boolean(value));
    }).catch(() => {});

    const unMax = window.csdm.onWindowMaximized(() => setIsMaximized(true));
    const unRestore = window.csdm.onWindowUnMaximized(() => setIsMaximized(false));
    return () => {
      active = false;
      unMax();
      unRestore();
    };
  }, []);

  // Global studio keyboard shortcuts (Alt+Left/Right, Ctrl+1..6, Ctrl+,, ?)
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const mod = window.csdm.isMac ? event.metaKey : event.ctrlKey;
      if (mod && event.key === ',') {
        event.preventDefault();
        triggerToggleSettings();
        return;
      }
      if (!isEditableElement(event.target)) {
        if (event.key === '?' && !event.ctrlKey && !event.metaKey && !event.altKey) {
          event.preventDefault();
          setShowShortcuts((prev) => !prev);
          return;
        }
        if (mod && !event.shiftKey && !event.altKey) {
          const routes: Record<string, string> = {
            '1': '/matches',
            '2': '/demos',
            '3': '/players',
            '4': '/teams',
            '5': '/analyses',
            '6': '/videos',
          };
          const targetRoute = routes[event.key];
          if (targetRoute) {
            event.preventDefault();
            void navigate(targetRoute);
            return;
          }
        }
        if (event.altKey && !event.ctrlKey && !event.metaKey) {
          if (event.key === 'ArrowLeft') {
            event.preventDefault();
            void navigate(-1);
          } else if (event.key === 'ArrowRight') {
            event.preventDefault();
            void navigate(1);
          }
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [navigate]);

  const toggleMaximize = async () => {
    try {
      const current = await window.csdm.isWindowMaximized();
      if (current) {
        await window.csdm.unMaximizeWindow();
        setIsMaximized(false);
      } else {
        await window.csdm.maximizeWindow();
        setIsMaximized(true);
      }
    } catch {
      // Ignore outside Tauri
    }
  };

  const handleHeaderMouseDown = (event: React.MouseEvent<HTMLElement>) => {
    if (event.button !== 0 || event.detail > 1) return;
    if ((event.target as HTMLElement).closest('button, a, input, select')) return;
    const starter = (window.csdm as { startDragging?: () => Promise<boolean> }).startDragging;
    if (starter) {
      void starter().catch(() => {});
    }
  };

  return (
    <>
      <header
        data-tauri-drag-region
        onMouseDown={handleHeaderMouseDown}
        onDoubleClick={() => void toggleMaximize()}
        className="relative z-10 flex h-(--title-bar-height) items-center justify-between overflow-hidden border-b border-b-gray-300 bg-gray-100 text-gray-900"
      >
        <div className="flex items-center gap-x-8 pl-12">
          <button
            type="button"
            onClick={() => void navigate('/matches')}
            className="flex cursor-pointer items-center gap-x-8 rounded-4 border-0 bg-transparent px-4 py-2 text-left text-gray-900 hover:bg-gray-200"
            aria-label="DemoStrike home"
          >
            <img
              data-testid="demostrike-mark"
              src={mark}
              alt=""
              width={20}
              height={20}
              className="rounded-4"
            />
            <span className="text-body-strong tracking-tight text-gray-900">DemoStrike</span>
          </button>

          {databaseStatus === DatabaseStatus.Connected && (
            <div className="ml-4 flex items-center gap-x-2" role="group" aria-label="History navigation">
              <button
                type="button"
                disabled={!canGoBack}
                onClick={() => void navigate(-1)}
                aria-label="Back in history"
                title="Back (Alt+Left)"
                className="ds-btn-ghost p-6"
              >
                <IconArrowLeft size={15} />
              </button>
              <button
                type="button"
                disabled={!canGoForward}
                onClick={() => void navigate(1)}
                aria-label="Forward in history"
                title="Forward (Alt+Right)"
                className="ds-btn-ghost p-6"
              >
                <IconArrowRight size={15} />
              </button>
            </div>
          )}
        </div>

        <div className="flex h-full items-center gap-x-4">
          <button
            type="button"
            onClick={() => setShowShortcuts(true)}
            aria-label="Keyboard shortcuts"
            title="Keyboard shortcuts (?)"
            className="ds-btn-ghost mr-4 p-6"
          >
            <IconKeyboard size={15} />
          </button>

          {!window.csdm.isMac && (
            <div className="flex h-full items-center" role="group" aria-label="Window controls">
              <button
                type="button"
                onClick={() => void window.csdm.minimizeWindow()}
                aria-label="Minimize window"
                title="Minimize"
                className="flex h-full w-[44px] cursor-pointer items-center justify-center border-0 bg-transparent text-gray-700 transition-colors hover:bg-gray-200 hover:text-gray-900"
              >
                <IconMinimize size={14} />
              </button>
              <button
                type="button"
                onClick={() => void toggleMaximize()}
                aria-label={isMaximized ? 'Restore window' : 'Maximize window'}
                title={isMaximized ? 'Restore' : 'Maximize'}
                className="flex h-full w-[44px] cursor-pointer items-center justify-center border-0 bg-transparent text-gray-700 transition-colors hover:bg-gray-200 hover:text-gray-900"
              >
                {isMaximized ? <IconRestore size={14} /> : <IconMaximize size={14} />}
              </button>
              <button
                type="button"
                onClick={() => void window.csdm.closeWindow()}
                aria-label="Close window"
                title="Close"
                className="flex h-full w-[44px] cursor-pointer items-center justify-center border-0 bg-transparent text-gray-700 transition-colors hover:bg-[#c42b1c] hover:text-white"
              >
                <IconClose size={14} />
              </button>
            </div>
          )}
        </div>
      </header>
      {showShortcuts && <ShortcutsDialog onClose={() => setShowShortcuts(false)} />}
    </>
  );
}
