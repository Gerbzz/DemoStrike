import React, { startTransition, type ReactNode } from 'react';
import { SettingsCategory } from '../upstream/cs-demo-manager/src/ui/settings/settings-category';
import { useSettingsOverlay } from '../upstream/cs-demo-manager/src/ui/settings/use-settings-overlay';
import { IconClose } from './ds-icons';

function StudioSettingsTabButton({
  category,
  children,
}: {
  category: SettingsCategory;
  children: ReactNode;
}) {
  const { category: currentCategory, showCategory } = useSettingsOverlay();
  const isActive = currentCategory === category;

  return (
    <button
      type="button"
      aria-current={isActive ? 'page' : undefined}
      onClick={() => {
        startTransition(() => {
          showCategory(category);
        });
      }}
      className={isActive ? 'ds-settings-tab ds-settings-tab-active' : 'ds-settings-tab'}
    >
      {children}
    </button>
  );
}

// Exposes only 100% wired, offline DemoStrike settings categories with AA-passing contrast in both Dark & Light themes.
export function SettingsTabs() {
  const { closeSettings } = useSettingsOverlay();

  return (
    <aside
      aria-label="Settings categories"
      className="flex h-full min-w-[220px] flex-col gap-y-4 overflow-y-auto border-r border-r-gray-300 bg-gray-100 p-16"
    >
      <div className="mb-12 flex items-center justify-between border-b border-gray-300 pb-12">
        <span className="text-body-strong text-gray-900">Settings</span>
        <button
          type="button"
          onClick={closeSettings}
          aria-label="Close settings"
          title="Close settings (Esc)"
          className="ds-btn-ghost px-8 py-4 text-caption"
        >
          <IconClose size={14} />
          <span>Close</span>
        </button>
      </div>
      <StudioSettingsTabButton category={SettingsCategory.UI}>Appearance &amp; UI</StudioSettingsTabButton>
      <StudioSettingsTabButton category={SettingsCategory.Folders}>Demo Folders</StudioSettingsTabButton>
      <StudioSettingsTabButton category={SettingsCategory.Video}>Capture &amp; Tools</StudioSettingsTabButton>
      <StudioSettingsTabButton category={SettingsCategory.Database}>Library &amp; Storage</StudioSettingsTabButton>
      <StudioSettingsTabButton category={SettingsCategory.About}>About</StudioSettingsTabButton>
    </aside>
  );
}
