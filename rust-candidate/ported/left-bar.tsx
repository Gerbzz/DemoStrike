import React from 'react';
import { NavLink } from 'react-router';
import { RoutePath } from 'csdm/ui/routes-paths';
import { useSettingsOverlay } from 'csdm/ui/settings/use-settings-overlay';
import { usePinnedPlayerSteamId } from 'csdm/ui/settings/use-pinned-player-steamid';
import { isBlankString } from 'csdm/common/string/is-empty-string';
import { useContextMenu } from 'csdm/ui/components/context-menu/use-context-menu';
import { ContextMenu } from 'csdm/ui/components/context-menu/context-menu';
import { PinPlayerItem } from 'csdm/ui/components/context-menu/items/pin-player-item';
import {
  IconFilm,
  IconFolder,
  IconMatches,
  IconPinned,
  IconPlayers,
  IconQueue,
  IconSettings,
  IconTeams,
} from './ds-icons';

function RailLink({
  to,
  label,
  title,
  icon,
  onContextMenu,
}: {
  to: string;
  label: string;
  title: string;
  icon: React.ReactNode;
  onContextMenu?: (event: React.MouseEvent<HTMLAnchorElement, MouseEvent>) => void;
}) {
  return (
    <NavLink
      to={to}
      aria-label={title}
      title={title}
      onContextMenu={onContextMenu}
      className="ds-nav-item"
    >
      {icon}
      <span className="ds-nav-label">{label}</span>
    </NavLink>
  );
}

function PinnedPlayerLink() {
  const pinnedPlayerSteamId = usePinnedPlayerSteamId();
  const { showContextMenu } = useContextMenu();

  const onContextMenu = (event: React.MouseEvent<HTMLAnchorElement, MouseEvent>) => {
    if (isBlankString(pinnedPlayerSteamId)) return;
    showContextMenu(
      event.nativeEvent,
      <ContextMenu>
        <PinPlayerItem steamId={pinnedPlayerSteamId} />
      </ContextMenu>,
    );
  };

  return (
    <RailLink
      to={RoutePath.PinnerPlayer}
      label="Pinned"
      title="Pinned player"
      icon={<IconPinned size={18} />}
      onContextMenu={onContextMenu}
    />
  );
}

function MatchesLink() {
  return <RailLink to={RoutePath.Matches} label="Matches" title="Matches (Ctrl+1)" icon={<IconMatches size={18} />} />;
}

function DemosLink() {
  return <RailLink to={RoutePath.Demos} label="Demos" title="Local demo folders (Ctrl+2)" icon={<IconFolder size={18} />} />;
}

function PlayersLink() {
  return <RailLink to={RoutePath.Players} label="Players" title="Players (Ctrl+3)" icon={<IconPlayers size={18} />} />;
}

function TeamsLink() {
  return <RailLink to={RoutePath.Teams} label="Teams" title="Teams (Ctrl+4)" icon={<IconTeams size={18} />} />;
}

function ImportsLink() {
  return <RailLink to={RoutePath.Analyses} label="Imports" title="Demo import queue (Ctrl+5)" icon={<IconQueue size={18} />} />;
}

function CaptureQueueLink() {
  return <RailLink to={RoutePath.Videos} label="Capture" title="Capture queue & FilmStrike (Ctrl+6)" icon={<IconFilm size={18} />} />;
}

function SettingsButton() {
  const { openSettings } = useSettingsOverlay();
  return (
    <button
      type="button"
      onClick={() => openSettings()}
      aria-label="Settings"
      title="Settings (Ctrl+,)"
      className="ds-nav-item"
    >
      <IconSettings size={18} />
      <span className="ds-nav-label">Settings</span>
    </button>
  );
}

// Offline-only studio navigation rail: every single link routes to a live local workflow.
export function LeftBar() {
  return (
    <nav
      aria-label="Primary navigation"
      className="ds-left-bar flex no-scrollbar h-full w-[72px] shrink-0 flex-col items-center gap-y-4 overflow-y-auto px-6 py-10"
    >
      <PinnedPlayerLink />
      <div className="my-4 h-px w-full bg-gray-300" aria-hidden="true" />
      <MatchesLink />
      <DemosLink />
      <PlayersLink />
      <TeamsLink />
      <ImportsLink />
      <CaptureQueueLink />
      <div className="mt-auto flex flex-col items-center pt-8">
        <SettingsButton />
      </div>
    </nav>
  );
}
