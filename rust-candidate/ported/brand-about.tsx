// DemoStrike (PWDS) About & open-source attribution pane.
// Replaces legacy upstream About chrome so no "CS Demo Manager 3.20.1" / PostgreSQL /
// Electron branding leaks into DemoStrike while preserving honest open-source credits.
import React, { useState } from 'react';
import { SettingsView } from 'csdm/ui/settings/settings-view';
import { ResetSettingsButton } from '../upstream/cs-demo-manager/src/ui/settings/about/reset-settings-button';
import mark from '../../assets/branding/DemoStrike.png?url';

export function About() {
  const info = window.csdm.getAppInformation();
  const [copied, setCopied] = useState(false);

  const diagnostics = [
    `Application: ${info.name} ${info.version}`,
    `Runtime: ${info.electronVersion} (${info.platform} ${info.arch})`,
    'Storage: Local SQLite WAL (demostrike.sqlite)',
    'Capture Pipeline: CsThrowBack 3-Take HLAE + FilmStrike Handoff',
  ];

  const copyInfo = async () => {
    try {
      await navigator.clipboard.writeText(diagnostics.join('\n'));
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      // Clipboard unavailable in restricted context
    }
  };

  return (
    <SettingsView>
      <div className="flex flex-col gap-y-20">
        <div className="ds-surface flex flex-wrap items-center justify-between gap-16 p-20">
          <div className="flex items-center gap-x-16">
            <img src={mark} alt="DemoStrike" width={52} height={52} className="rounded-8" />
            <div>
              <div className="flex items-center gap-x-8">
                <h2 className="text-title text-gray-900">DemoStrike</h2>
                <span className="ds-pill ds-pill-accent">v{info.version}</span>
              </div>
              <p className="mt-4 text-gray-700">
                PWDS Dark-Studio Counter-Strike 2 demo analyzer, CsThrowBack utility lab, and Daily CS Nades capture workstation.
              </p>
            </div>
          </div>
        </div>

        <section className="ds-surface flex flex-col gap-y-12 p-20">
          <h3 className="text-subtitle text-gray-900">Runtime &amp; Storage</h3>
          <dl className="grid grid-cols-1 gap-8 sm:grid-cols-2">
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">Application</dt>
              <dd className="ds-mono mt-2 text-gray-900 select-text">{info.name} {info.version}</dd>
            </div>
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">Host Runtime</dt>
              <dd className="ds-mono mt-2 text-gray-900 select-text">{info.electronVersion} · {info.platform}/{info.arch}</dd>
            </div>
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">Library Engine</dt>
              <dd className="ds-mono mt-2 text-gray-900">Unified local SQLite WAL (100% offline)</dd>
            </div>
            <div>
              <dt className="text-caption uppercase tracking-wide text-gray-600">Editorial Handoff</dt>
              <dd className="ds-mono mt-2 text-gray-900">FilmStrike (.fcproj) &amp; DCN Catalog</dd>
            </div>
          </dl>
          <div className="mt-4 flex flex-wrap items-center gap-8">
            <button type="button" className="ds-btn-secondary" onClick={() => void copyInfo()}>
              {copied ? 'Copied diagnostics' : 'Copy diagnostics'}
            </button>
            <ResetSettingsButton />
          </div>
        </section>

        <section className="ds-surface flex flex-col gap-y-8 p-20">
          <h3 className="text-subtitle text-gray-900">Open-Source Attribution</h3>
          <p className="text-gray-700">
            DemoStrike adapts selected UI architecture from open-source Counter-Strike tooling under their respective MIT licenses:
          </p>
          <ul className="mt-4 flex list-disc flex-col gap-y-4 pl-20 text-gray-700">
            <li><strong className="text-gray-900">AkiVer</strong> — CS Demo Manager UI foundation and 2D replay canvas architecture (MIT).</li>
            <li><strong className="text-gray-900">LaihoE</strong> — Source 2 demo parsing research (`demoparser2`).</li>
            <li><strong className="text-gray-900">dtugend &amp; advancedfx</strong> — HLAE moviemaking and camera tooling.</li>
          </ul>
        </section>
      </div>
    </SettingsView>
  );
}
