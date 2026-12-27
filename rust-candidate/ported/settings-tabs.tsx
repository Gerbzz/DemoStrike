import React from 'react';
import { SettingsCategoryButton } from 'csdm/ui/settings/settings-category-button';
import { CloseSettingsButton } from '../upstream/cs-demo-manager/src/ui/settings/close-settings-button';
import { SettingsCategory } from '../upstream/cs-demo-manager/src/ui/settings/settings-category';

// Hides online-only Download (FACEIT/5EPlay/Renown), Ban (Steam API), and
// Integrations tabs while keeping all local offline settings categories intact.
export function SettingsTabs() {
  return (
    <div className="flex h-full flex-col overflow-y-auto border-r border-r-gray-300 bg-gray-100 p-16">
      <CloseSettingsButton />
      <SettingsCategoryButton category={SettingsCategory.UI}>UI</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Folders}>Folders</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Tags}>Tags</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Maps}>Maps</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Playback}>Playback</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Analyze}>Analyze</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Video}>Video</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Cameras}>Cameras</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.Database}>Database</SettingsCategoryButton>
      <SettingsCategoryButton category={SettingsCategory.About}>About</SettingsCategoryButton>
    </div>
  );
}
