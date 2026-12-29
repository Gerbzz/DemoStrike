import React, { useState } from 'react';
import { ThemeSelect } from 'csdm/ui/settings/ui/theme-select';
import { LanguageSelect } from 'csdm/ui/settings/ui/language-select';
import { DateFormatInput } from '../upstream/cs-demo-manager/src/ui/settings/ui/date-format-input';
import { DateTimezoneInput } from '../upstream/cs-demo-manager/src/ui/settings/ui/date-timezone-input';
import { useUiSettings } from '../upstream/cs-demo-manager/src/ui/settings/ui/use-ui-settings';
import { useUpdateSettings } from '../upstream/cs-demo-manager/src/ui/settings/use-update-settings';
import { useWebSocketClient } from 'csdm/ui/hooks/use-web-socket-client';
import { Page } from 'csdm/node/settings/page';
import { SettingsEntry } from 'csdm/ui/settings/settings-entry';
import { Select, type SelectOption } from 'csdm/ui/components/inputs/select';
import { IconCheck, IconRefresh } from './ds-icons';

const VALID_INITIAL_PAGES: SelectOption<Page>[] = [
  { value: Page.Matches, label: 'Matches' },
  { value: Page.Demos, label: 'Demo folders' },
  { value: Page.Players, label: 'Players' },
  { value: Page.Teams, label: 'Teams' },
];

function ResetTablesControl() {
  const client = useWebSocketClient();
  const [status, setStatus] = useState<'idle' | 'busy' | 'done'>('idle');

  const handleReset = async () => {
    setStatus('busy');
    try {
      await client.send({ name: 'reset-tables-state' as never });
      setStatus('done');
    } catch {
      setStatus('idle');
    }
  };

  return (
    <SettingsEntry
      title="Table layouts"
      description="Reset saved column widths, ordering, and sort preferences across all workspace tables."
      interactiveComponent={
        <div className="flex flex-wrap items-center gap-10">
          <button
            type="button"
            disabled={status === 'busy'}
            onClick={() => void handleReset()}
            className="ds-btn-secondary"
          >
            <IconRefresh size={14} />
            <span>{status === 'busy' ? 'Resetting...' : 'Reset tables'}</span>
          </button>
          {status === 'done' && (
            <span role="status" className="ds-pill ds-pill-ok">
              <IconCheck size={12} />
              <span>Tables reset to defaults</span>
            </span>
          )}
        </div>
      }
    />
  );
}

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
      <ResetTablesControl />
    </div>
  );
}
