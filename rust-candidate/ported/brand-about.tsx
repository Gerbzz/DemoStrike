// DemoStrike About & open-source attribution pane.
// Note: SettingsOverlay already wraps this component in SettingsView — do NOT nest SettingsView.
import React, { useState } from 'react';
import { ResetSettingsButton } from '../upstream/cs-demo-manager/src/ui/settings/about/reset-settings-button';
import { IconCheck } from './ds-icons';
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
    <div className="flex flex-col gap-y-20">
      <div className="ds-surface flex flex-wrap items-center justify-between gap-16 p-20">
        <div className="flex items-center gap-x-16">
          <img src={mark} alt="DemoStrike" width={48} height={48} className="rounded-8" />
          <div>
            <div className="flex items-center gap-x-8">
              <h2 className="text-title text-gray-900">DemoStrike</h2>
              <span className="ds-pill ds-pill-accent">v{info.version}</span>
            </div>
            <p className="mt-4 max-w-[600px] text-gray-700">
              Counter-Strike 2 local demo analyzer, CsThrowBack utility lab, supervised 3-take HLAE capture queue, and FilmStrike editorial handoff.
            </p>
          </div>
        </div>
      </div>

      <section className="ds-surface flex flex-col gap-y-12 p-20">
        <h3 className="text-subtitle text-gray-900">Runtime &amp; storage</h3>
        <dl className="grid grid-cols-1 gap-12 sm:grid-cols-2">
          <div className="border-t border-gray-300 pt-8">
            <dt className="text-caption uppercase tracking-wide text-gray-600">Application</dt>
            <dd className="ds-mono mt-2 text-gray-900">{info.name} {info.version}</dd>
          </div>
          <div className="border-t border-gray-300 pt-8">
            <dt className="text-caption uppercase tracking-wide text-gray-600">Host runtime</dt>
            <dd className="ds-mono mt-2 text-gray-900">{info.electronVersion} · {info.platform}/{info.arch}</dd>
          </div>
          <div className="border-t border-gray-300 pt-8">
            <dt className="text-caption uppercase tracking-wide text-gray-600">Library engine</dt>
            <dd className="ds-mono mt-2 text-gray-900">Local SQLite WAL (100% offline)</dd>
          </div>
          <div className="border-t border-gray-300 pt-8">
            <dt className="text-caption uppercase tracking-wide text-gray-600">Editorial handoff</dt>
            <dd className="ds-mono mt-2 text-gray-900">FilmStrike (.fcproj) &amp; DCN Catalog</dd>
          </div>
        </dl>
        <div className="mt-4 flex flex-wrap items-center gap-8">
          <button type="button" className="ds-btn-secondary" onClick={() => void copyInfo()}>
            {copied && <IconCheck size={14} />}
            <span>{copied ? 'Copied diagnostics' : 'Copy diagnostics'}</span>
          </button>
          <ResetSettingsButton />
        </div>
      </section>

      <section className="ds-surface flex flex-col gap-y-8 p-20">
        <h3 className="text-subtitle text-gray-900">Open-source attribution</h3>
        <p className="text-gray-700">
          DemoStrike adapts selected UI architecture from open-source Counter-Strike tooling under their respective licenses:
        </p>
        <ul className="mt-4 flex list-disc flex-col gap-y-4 pl-20 text-gray-700">
          <li><strong className="text-gray-900">AkiVer</strong> — CS Demo Manager UI foundation and 2D replay canvas architecture (MIT).</li>
          <li><strong className="text-gray-900">LaihoE</strong> — Source 2 demo parsing research (<code>demoparser2</code>).</li>
          <li><strong className="text-gray-900">dtugend &amp; advancedfx</strong> — HLAE moviemaking and camera tooling.</li>
        </ul>
      </section>
    </div>
  );
}
