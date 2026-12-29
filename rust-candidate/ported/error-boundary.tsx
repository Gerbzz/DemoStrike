import React from 'react';
import { Link, useRouteError } from 'react-router';

export function ErrorBoundary() {
  const error = useRouteError();
  const details = error instanceof Error ? error.stack ?? error.message : String(error);

  return (
    <div className="flex size-full items-center justify-center bg-gray-50 p-24" role="alert">
      <div className="ds-surface flex w-full max-w-[640px] flex-col gap-y-16 p-24">
        <div className="flex flex-col gap-y-4">
          <h1 className="text-title text-gray-900">Could not open this view</h1>
          <p className="text-gray-700">
            The workspace hit an unexpected error. Return to Matches or reload the workspace to recover.
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-8">
          <Link to="/matches" className="ds-btn-strike no-underline">
            Back to Matches
          </Link>
          <button type="button" onClick={() => window.location.reload()} className="ds-btn-secondary">
            Reload workspace
          </button>
        </div>
        <pre className="ds-mono max-h-[280px] overflow-auto rounded-4 p-12 text-caption">{details}</pre>
      </div>
    </div>
  );
}
