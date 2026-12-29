import React from 'react';
import { SettingsCategoryButton } from 'csdm/ui/settings/settings-category-button';
import { CloseSettingsButton } from '../upstream/cs-demo-manager/src/ui/settings/close-settings-button';
import { SettingsCategory } from '../upstream/cs-demo-manager/src/ui/settings/settings-category';

// Exposes only 100% wired, offline DemoStrike settings categories (zero broken/unported tabs).
export function SettingsTabs() {
  return (
    <div className="flex h-full min-w-[200px] flex-col gap-y-4 overflow-y-auto border-r border-r-gray-300 bg-gray-100 p-16">
      <CloseSettingsButton />
      <SettingsCategoryButton category={SettingsCategory.UI}>Appearance &amp; UI</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Folders}>Demo Folders</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Video}>Capture &amp; Tools</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Database}>Library &amp; Storage</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.About}>About</SettingsCategoryButton>
    </div>
  );
}
