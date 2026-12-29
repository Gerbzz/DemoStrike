import React from 'react';
import { ThemeSelect } from 'csdm/ui/settings/ui/theme-select';
import { LanguageSelect } from 'csdm/ui/settings/ui/language-select';
import { DateFormatInput } from '../upstream/cs-demo-manager/src/ui/settings/ui/date-format-input';
import { DateTimezoneInput } from '../upstream/cs-demo-manager/src/ui/settings/ui/date-timezone-input';
import { ResetTablesState } from '../upstream/cs-demo-manager/src/ui/settings/ui/reset-tables-state';
import { useUiSettings } from '../upstream/cs-demo-manager/src/ui/settings/ui/use-ui-settings';
import { useUpdateSettings } from '../upstream/cs-demo-manager/src/ui/settings/use-update-settings';
import { Page } from 'csdm/node/settings/page';
import { SettingsEntry } from 'csdm/ui/settings/settings-entry';
import { Select, type SelectOption } from 'csdm/ui/components/inputs/select';

const VALID_INITIAL_PAGES: SelectOption<Page>[] = [
  { value: Page.Matches, label: 'Matches' },
  { value: Page.Demos, label: 'Demo folders' },
  { value: Page.Players, label: 'Players' },
  { value: Page.Teams, label: 'Teams' },
];

export function UiSettings() {
  const { initialPage } = useUiSettings();
  const updateSettings = useUpdateSettings();
  const safeInitialPage = VALID_INITIAL_PAGES.some((o) => o.value === initialPage) ? initialPage : Page.Matches;

  return (
    <div className="flex flex-col gap-y-12">
      <div className="mb-4">
        <h2 className="text-title text-gray-900">Appearance &amp; UI</h2>
        <p className="mt-4 text-gray-700">
          Customize theme, locale, date formatting, and startup page. Changes save locally and take effect immediately.
        </p>
      </div>
      <ThemeSelect />
      <LanguageSelect />
      <DateFormatInput />
      <DateTimezoneInput />
      <SettingsEntry
        title="Startup page"
        description="Workspace section shown automatically when DemoStrike opens."
        interactiveComponent={
          <Select
            options={VALID_INITIAL_PAGES}
            value={safeInitialPage}
            onChange={async (page) => {
              await updateSettings({ ui: { initialPage: page } });
            }}
          />
        }
      />
      <ResetTablesState />
    </div>
  );
}
