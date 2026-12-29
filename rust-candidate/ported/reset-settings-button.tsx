import React, { useState } from 'react';
import { ButtonVariant } from 'csdm/ui/components/buttons/button';
import { useDialog } from 'csdm/ui/components/dialogs/use-dialog';
import { ConfirmDialog } from 'csdm/ui/dialogs/confirm-dialog';
import { ErrorMessage } from 'csdm/ui/components/error-message';

function ResetSettingsDialog() {
  const [error, setError] = useState<string | undefined>(undefined);
  const [isBusy, setIsBusy] = useState(false);

  const onConfirmClick = async () => {
    try {
      setIsBusy(true);
      await window.csdm.resetSettings();
      window.csdm.reloadWindow();
    } catch (failure) {
      if (typeof failure === 'string') {
        setError(failure);
      } else if (failure instanceof Error) {
        setError(failure.message);
      } else {
        setError(JSON.stringify(failure));
      }
    }
    setIsBusy(false);
  };

  return (
    <ConfirmDialog
      title="Reset settings"
      onConfirm={onConfirmClick}
      closeOnConfirm={false}
      isBusy={isBusy}
      confirmButtonVariant={ButtonVariant.Danger}
    >
      <p className="text-gray-800">
        This will reset all DemoStrike preferences to their defaults. Your local SQLite match library will not be affected.
      </p>
      {error !== undefined && (
        <div className="mt-8">
          <ErrorMessage message={error} />
        </div>
      )}
    </ConfirmDialog>
  );
}

export function ResetSettingsButton() {
  const { showDialog } = useDialog();

  return (
    <button
      type="button"
      className="ds-btn-danger"
      onClick={() => showDialog(<ResetSettingsDialog />)}
    >
      Reset settings
    </button>
  );
}
