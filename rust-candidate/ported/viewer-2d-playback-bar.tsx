import React, { useLayoutEffect, useRef, useState } from 'react';
import { Timeline } from 'csdm/ui/match/viewer-2d/playback-bar/timeline';
import { PlayPauseButton } from 'csdm/ui/match/viewer-2d/playback-bar/play-pause-button';
import { SpeedButton } from 'csdm/ui/match/viewer-2d/playback-bar/speed-button';
import { FullscreenButton } from 'csdm/ui/match/viewer-2d/playback-bar/fullscreen-button';
import { NextRoundButton } from 'csdm/ui/match/viewer-2d/playback-bar/next-round-button';
import { PreviousRoundButton } from 'csdm/ui/match/viewer-2d/playback-bar/previous-round-button';
import { LowerRadarButton } from 'csdm/ui/match/viewer-2d/playback-bar/lower-radar-button';
import { DrawingButton } from 'csdm/ui/match/viewer-2d/playback-bar/drawing-button';
import { SettingSwitch } from 'csdm/ui/match/viewer-2d/playback-bar/setting-switch';
import { useViewerContext } from 'csdm/ui/match/viewer-2d/use-viewer-context';
import type { DrawableCanvas } from 'csdm/ui/match/viewer-2d/drawing/use-drawable-canvas';
import { Popover, PopoverContent, PopoverTrigger } from 'csdm/ui/components/popover/popover';
import { ResetButton } from 'csdm/ui/components/buttons/reset-button';
import { CogsIcon } from 'csdm/ui/icons/cogs-icon';
import { IconKeyboard } from './ds-icons';
import { ShortcutsDialog } from './shortcuts-dialog';

// Exposes ONLY verified, working DemoStrike 2D Viewer display overlays
// (omits non-functional C4 blast zones / Opacity / Shots / Chickens controls).
function ViewerSettingsPopover() {
  const { settings, updateSettings, resetSettings } = useViewerContext();

  return (
    <div className="ds-surface flex w-[280px] flex-col gap-y-8 p-12 shadow-md">
      <p className="text-body-strong text-gray-900">Display overlays</p>
      <SettingSwitch
        id="viewer-show-player-names"
        isChecked={settings.showPlayerNames}
        onChange={(showPlayerNames) => void updateSettings({ showPlayerNames })}
      >
        Player names
      </SettingSwitch>
      <SettingSwitch
        id="viewer-show-kills-feed"
        isChecked={settings.showKillsFeed}
        onChange={(showKillsFeed) => void updateSettings({ showKillsFeed })}
      >
        Kills feed
      </SettingSwitch>
      <SettingSwitch
        id="viewer-show-deaths"
        isChecked={settings.showDeaths}
        onChange={(showDeaths) => void updateSettings({ showDeaths })}
      >
        Death positions
      </SettingSwitch>
      <div className="border-t border-t-gray-300 pt-8">
        <ResetButton onClick={() => void resetSettings()} />
      </div>
    </div>
  );
}

const BAR_BTN_CLASS =
  'flex h-full min-w-40 cursor-pointer items-center justify-center border-r border-r-gray-300 bg-gray-50 p-8 text-gray-900 transition-all duration-85 last:border-r-0 hover:bg-gray-100';

// Applies explicit aria-label and title to upstream icon-only playback controls whose
// inner PlaybackBarButton does not forward accessibility attributes.
function LabeledSlot({ label, title, children }: { label: string; title: string; children: React.ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const btn = ref.current?.querySelector('button');
    if (btn) {
      btn.setAttribute('aria-label', label);
      btn.setAttribute('title', title);
    }
  }, [label, title]);
  return (
    <div ref={ref} className="contents">
      {children}
    </div>
  );
}

function ViewerSettingsButton() {
  return (
    <Popover openOnHover={true} closeDelay={300}>
      <PopoverTrigger asChild={true}>
        <button
          type="button"
          aria-label="2D Viewer display settings"
          title="2D Viewer display settings"
          className={BAR_BTN_CLASS}
        >
          <CogsIcon className="w-20" />
        </button>
      </PopoverTrigger>
      <PopoverContent>
        <ViewerSettingsPopover />
      </PopoverContent>
    </Popover>
  );
}

type Props = {
  drawing: DrawableCanvas;
};

export function PlaybackBar({ drawing }: Props) {
  const { isPlaying, isDrawingMode } = useViewerContext();
  const [showShortcuts, setShowShortcuts] = useState(false);

  return (
    <>
      <div
        data-viewer-playback-bar="true"
        className="relative flex h-40 cursor-pointer items-center border-t border-gray-300 bg-gray-100"
      >
        <LabeledSlot
          label={isPlaying ? 'Pause replay' : 'Play replay'}
          title={isPlaying ? 'Pause replay (Space)' : 'Play replay (Space)'}
        >
          <PlayPauseButton />
        </LabeledSlot>
        <LabeledSlot label="Previous round" title="Previous round (P)">
          <PreviousRoundButton />
        </LabeledSlot>
        <LabeledSlot label="Next round" title="Next round (N)">
          <NextRoundButton />
        </LabeledSlot>
        <LabeledSlot label="Playback speed" title="Adjust playback speed (Left/Right arrows)">
          <SpeedButton />
        </LabeledSlot>
        <Timeline />
        <LabeledSlot
          label={isDrawingMode ? 'Exit drawing mode' : 'Toggle drawing tools'}
          title="Drawing tools (D)"
        >
          <DrawingButton drawing={drawing} />
        </LabeledSlot>
        <LabeledSlot label="Lower radar controls" title="Lower radar controls">
          <LowerRadarButton />
        </LabeledSlot>
        <ViewerSettingsButton />
        <LabeledSlot label="Toggle fullscreen" title="Toggle fullscreen (F)">
          <FullscreenButton />
        </LabeledSlot>
        <button
          type="button"
          aria-label="2D Viewer keyboard shortcuts"
          title="Keyboard shortcuts (?)"
          onClick={() => setShowShortcuts(true)}
          className={BAR_BTN_CLASS}
        >
          <IconKeyboard size={18} />
        </button>
      </div>
      {showShortcuts && <ShortcutsDialog onClose={() => setShowShortcuts(false)} />}
    </>
  );
}
