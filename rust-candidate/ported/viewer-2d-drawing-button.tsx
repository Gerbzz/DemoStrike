import React, { type ReactNode } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from 'csdm/ui/components/popover/popover';
import { useViewerContext } from 'csdm/ui/match/viewer-2d/use-viewer-context';
import { PlaybackBarButton } from 'csdm/ui/match/viewer-2d/playback-bar/playback-bar-button';
import { PencilIcon } from 'csdm/ui/icons/pencil-icon';
import { RangeInput } from 'csdm/ui/components/inputs/range-input';
import { EraserIcon } from 'csdm/ui/icons/eraser-icon';
import { Button } from 'csdm/ui/components/buttons/button';
import type { DrawableCanvas } from 'csdm/ui/match/viewer-2d/drawing/use-drawable-canvas';
import { Tooltip } from 'csdm/ui/components/tooltip';
import { KeyboardKey, KeyboardKeys } from 'csdm/ui/components/keyboard-keys';
import { modifierKey } from 'csdm/ui/keyboard/keyboard-shortcut';

const DRAWING_SWATCHES = [
  { hex: '#f97316', label: 'Strike Orange' },
  { hex: '#ffffff', label: 'White' },
  { hex: '#ef4444', label: 'Red' },
  { hex: '#10b981', label: 'Green' },
  { hex: '#60a5fa', label: 'CT Blue' },
  { hex: '#fde047', label: 'Yellow' },
  { hex: '#a3a3a3', label: 'Neutral Gray' },
] as const;

type ToolButtonProps = {
  isSelected: boolean;
  label: string;
  tooltip: ReactNode;
};

function ToolButton({
  children,
  onClick,
  isSelected,
  label,
  tooltip,
}: { children: ReactNode; onClick: () => void } & ToolButtonProps) {
  return (
    <Tooltip content={tooltip} placement="top">
      <button
        type="button"
        aria-label={label}
        aria-pressed={isSelected}
        onClick={onClick}
        className={`flex cursor-pointer items-center justify-center rounded-4 p-4 text-gray-900 transition-colors duration-200 ${
          isSelected ? 'bg-gray-400' : 'bg-gray-75'
        }`}
      >
        {children}
      </button>
    </Tooltip>
  );
}

function ColorButton({
  color,
  label,
  selected,
  onClick,
}: {
  color: string;
  label: string;
  selected: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-label={`Drawing color: ${label}`}
      aria-pressed={selected}
      data-drawing-swatch={color}
      className={`size-32 cursor-pointer border-2 border-white outline-3 ${
        selected ? 'scale-110 rounded-8 outline-blue-700 transition-all duration-200' : 'rounded-4 outline-transparent'
      }`}
      style={{ backgroundColor: color }}
      onClick={onClick}
    />
  );
}

type Props = {
  drawing: DrawableCanvas;
};

function DrawingPopover({ drawing }: Props) {
  const {
    drawingTool,
    setDrawingTool,
    drawingSize,
    setDrawingSize,
    drawingColor,
    setDrawingColor,
    toggleMode,
    isDrawingMode,
  } = useViewerContext();

  return (
    <div className="ds-surface flex w-[24rem] flex-col gap-y-16 p-16 shadow-md">
      <div className="flex gap-x-16">
        <div className="flex flex-col gap-y-16">
          <div className="flex flex-col gap-y-8">
            <p className="text-body-strong text-gray-900">Tool</p>
            <div className="flex items-center gap-x-8">
              <ToolButton
                onClick={() => setDrawingTool('pen')}
                isSelected={drawingTool === 'pen'}
                label="Pen tool"
                tooltip="Pen"
              >
                <PencilIcon className="size-32" />
              </ToolButton>
              <ToolButton
                onClick={() => setDrawingTool('eraser')}
                isSelected={drawingTool === 'eraser'}
                label="Eraser tool"
                tooltip="Eraser"
              >
                <EraserIcon className="size-32" />
              </ToolButton>
            </div>
          </div>

          <div className="flex w-[11rem] flex-col gap-y-8">
            <div className="flex items-end gap-x-8">
              <RangeInput label="Size" min={1} max={10} onChange={setDrawingSize} value={drawingSize} />
              <p className="text-body-strong tabular-nums text-gray-900">{drawingSize}</p>
            </div>
          </div>
        </div>

        <div className="flex flex-col gap-y-8">
          <p className="text-body-strong text-gray-900">Color</p>
          <div className="flex flex-wrap gap-12">
            {DRAWING_SWATCHES.map((swatch) => (
              <ColorButton
                key={swatch.hex}
                color={swatch.hex}
                label={swatch.label}
                selected={swatch.hex.toLowerCase() === drawingColor.toLowerCase()}
                onClick={() => {
                  setDrawingColor(swatch.hex);
                }}
              />
            ))}
          </div>
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-8">
        <Tooltip
          content={
            <KeyboardKeys>
              <KeyboardKey>{modifierKey}</KeyboardKey>
              <KeyboardKey>Z</KeyboardKey>
            </KeyboardKeys>
          }
          placement="top"
        >
          <Button onClick={drawing.undo}>Undo</Button>
        </Tooltip>
        <Tooltip
          content={
            <KeyboardKeys>
              <KeyboardKey>{modifierKey}</KeyboardKey>
              <KeyboardKey>Shift</KeyboardKey>
              <KeyboardKey>Z</KeyboardKey>
            </KeyboardKeys>
          }
          placement="top"
        >
          <Button onClick={drawing.redo}>Redo</Button>
        </Tooltip>
        <Tooltip
          content={
            <KeyboardKeys>
              <KeyboardKey>{modifierKey}</KeyboardKey>
              <KeyboardKey>X</KeyboardKey>
            </KeyboardKeys>
          }
          placement="top"
        >
          <Button onClick={drawing.clear}>Clear</Button>
        </Tooltip>
      </div>

      <div>
        <Tooltip content={<KeyboardKey>D</KeyboardKey>} placement="top">
          <Button onClick={toggleMode}>{isDrawingMode ? 'Stop drawing' : 'Start drawing'}</Button>
        </Tooltip>
      </div>
    </div>
  );
}

export function DrawingButton({ drawing }: Props) {
  const { mode, toggleMode } = useViewerContext();

  return (
    <Popover openOnHover={true} closeDelay={300}>
      <PopoverTrigger asChild={true}>
        <PlaybackBarButton onClick={toggleMode}>
          <PencilIcon className={`size-20 ${mode === 'drawing' ? 'text-orange-500' : ''}`} />
        </PlaybackBarButton>
      </PopoverTrigger>

      <PopoverContent>
        <DrawingPopover drawing={drawing} />
      </PopoverContent>
    </Popover>
  );
}
