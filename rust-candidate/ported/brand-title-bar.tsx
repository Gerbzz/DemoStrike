// PWDS 2026 Dark-Studio TitleBar for DemoStrike. Keeps native window controls,
// history navigation, and database state while stripping all legacy CSDM titles.
import React from 'react';
import { useNavigate } from 'react-router';
import { DatabaseStatus } from 'csdm/ui/bootstrap/database-status';
import { useDatabaseStatus } from 'csdm/ui/bootstrap/use-database-status';
import { HistoryNavigation } from 'csdm/ui/title-bar/history/history-navigation';
import { WindowControls } from 'csdm/ui/title-bar/window-controls/window-controls';
import mark from '../../assets/branding/DemoStrike.png?url';

export function TitleBar() {
  const navigate = useNavigate();
  const databaseStatus = useDatabaseStatus();
  const onDoubleClick = async () => {
    if (!window.csdm.isMac) return;
    const isWindowMaximized = await window.csdm.isWindowMaximized();
    if (isWindowMaximized) window.csdm.unMaximizeWindow();
    else window.csdm.maximizeWindow();
  };

  return (
    <header
      onDoubleClick={onDoubleClick}
      className="relative z-10 flex h-(--title-bar-height) items-center justify-between overflow-hidden border-b border-b-gray-300 bg-gray-100 text-gray-900 drag"
      style={{ boxShadow: 'inset 0 2px 0 0 #f97316' }}
    >
      <div className="flex items-center gap-x-10 pl-12 no-drag">
        <button
          type="button"
          onClick={() => void navigate('/matches')}
          className="flex cursor-pointer items-center gap-x-8 border-0 bg-transparent p-0 text-left hover:opacity-90"
        >
          <img
            data-testid="demostrike-mark"
            src={mark}
            alt="DemoStrike"
            width={22}
            height={22}
            className="rounded-4"
          />
          <span className="text-body-strong tracking-tight text-gray-900">DemoStrike</span>
        </button>
        <span className="ds-pill ds-pill-accent">PWDS STUDIO</span>
        {databaseStatus === DatabaseStatus.Connected && (
          <div className="ml-4 flex items-center">
            <HistoryNavigation />
          </div>
        )}
      </div>

      <div className="hidden items-center gap-x-8 text-caption text-gray-700 md:flex">
        <span className="ds-mono">CS2 Utility &amp; Match Studio</span>
        <span className="text-gray-500">·</span>
        <span className="ds-mono text-gray-600">Offline SQLite</span>
      </div>

      <div className="flex h-full items-center no-drag">
        {!window.csdm.isMac && <WindowControls />}
      </div>
    </header>
  );
}
