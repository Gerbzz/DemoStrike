// Real Capture & Tools settings pane wired to live HLAE/CS2/FFmpeg preflight,
// FilmStrike SHA-256 verification, and opt-in legacy CS2 demo upgrade.
import React, { useEffect, useState } from 'react';
import { describe, invoke, libraryPathKey } from './match-data';
import {
  describeWindowsServiceState,
  hasTauriHost,
  locateFilmStrike,
  PreflightStatusPill,
  useCapturePreflight,
} from './dcn-studio';
import type { LocatedFilmStrike } from './dcn-studio';
import { IconExternal, IconFolder, IconRefresh } from './ds-icons';

type UpgradeResult = {
  manifestPath: string;
  manifest: {
    derivedDemoPath?: string;
    toolOutput?: { message?: string };
  };
};

export function VideoSettings() {
  const libraryPath = localStorage.getItem(libraryPathKey) || '';
  const { preflight, refreshPreflight } = useCapturePreflight(libraryPath);
  const [filmStrike, setFilmStrike] = useState<LocatedFilmStrike | null>(null);
  const [filmStrikeError, setFilmStrikeError] = useState('');
  const [locating, setLocating] = useState(false);

  // Opt-in legacy demo upgrade state (csdm_upgrade_legacy_demo)
  const [legacyDemoPath, setLegacyDemoPath] = useState('');
  const [upgradeToolPath, setUpgradeToolPath] = useState('');
  const [userConsented, setUserConsented] = useState(false);
  const [upgrading, setUpgrading] = useState(false);
  const [upgradeError, setUpgradeError] = useState('');
  const [upgradeResult, setUpgradeResult] = useState<UpgradeResult | null>(null);
  const [actionError, setActionError] = useState('');

  const probeFilmStrike = async () => {
    if (!hasTauriHost()) return;
    setLocating(true);
    setFilmStrikeError('');
    try {
      const located = await locateFilmStrike();
      setFilmStrike(located);
    } catch (failure) {
      setFilmStrike(null);
      setFilmStrikeError(describe(failure));
    } finally {
      setLocating(false);
    }
  };

  useEffect(() => {
    void probeFilmStrike();
  }, []);

  const reveal = async (target: string) => {
    setActionError('');
    try {
      await invoke<boolean>('csdm_reveal_path', { path: target });
    } catch (failure) {
      setActionError(describe(failure));
    }
  };

  const pickFile = async (title: string, filterName: string, extensions: string[], setter: (v: string) => void) => {
    setActionError('');
    try {
      const picked = await invoke<string | null>('csdm_choose_file', { title, filterName, extensions });
      if (picked) setter(picked);
    } catch (failure) {
      setActionError(describe(failure));
    }
  };

  const runUpgrade = async () => {
    if (!legacyDemoPath.trim() || !upgradeToolPath.trim() || !userConsented || upgrading) return;
    setUpgrading(true);
    setUpgradeError('');
    setUpgradeResult(null);
    try {
      const result = await invoke<UpgradeResult>('csdm_upgrade_legacy_demo', {
        payload: {
          inputDemo: legacyDemoPath.trim(),
          toolExe: upgradeToolPath.trim(),
          userConsented: true,
          overwriteExisting: false,
        },
      });
      setUpgradeResult(result);
    } catch (failure) {
      setUpgradeError(describe(failure));
    } finally {
      setUpgrading(false);
    }
  };

  return (
    <div className="flex flex-col gap-y-20">
      <div className="flex flex-wrap items-start justify-between gap-12">
        <div>
          <h2 className="text-title text-gray-900">Capture &amp; external tools</h2>
          <p className="mt-4 max-w-[660px] text-gray-700">
            Read-only environment verification for 3-take HLAE recording, Windows Controlled Folder Access, and FilmStrike desktop handoff.
          </p>
        </div>
        <div className="flex items-center gap-8">
          <PreflightStatusPill preflight={preflight} onRefresh={() => void refreshPreflight()} />
          <button
            type="button"
            onClick={() => {
              void refreshPreflight();
              void probeFilmStrike();
            }}
            className="ds-btn-secondary"
          >
            <IconRefresh size={14} />
            <span>Re-check tools</span>
          </button>
        </div>
      </div>

      {actionError && <p role="alert" className="ds-banner-err p-12 text-caption">{actionError}</p>}

      <section className="ds-surface flex flex-col gap-y-12 p-16" aria-label="Detected capture runtime">
        <h3 className="text-subtitle text-gray-900">HLAE, CS2 &amp; FFmpeg runtime</h3>
        {preflight.capture ? (
          <>
            <dl className="grid grid-cols-1 gap-12 sm:grid-cols-2">
              <div className="border-t border-gray-300 pt-8">
                <dt className="text-caption uppercase tracking-wide text-gray-600">HLAE</dt>
                <dd className="ds-mono mt-2 text-body text-gray-900">
                  {preflight.capture.hlaeVersion ?? 'Not detected'} (target {preflight.capture.targetHlaeVersion})
                </dd>
                <dd className="ds-mono mt-2 break-all text-caption text-gray-600">{preflight.capture.tools.hlaeExe}</dd>
              </div>
              <div className="border-t border-gray-300 pt-8">
                <dt className="text-caption uppercase tracking-wide text-gray-600">Counter-Strike 2</dt>
                <dd className="ds-mono mt-2 text-body text-gray-900">
                  {preflight.capture.cs2PatchVersion ?? 'Not detected'} (target {preflight.capture.targetCs2Patch})
                </dd>
                <dd className="ds-mono mt-2 break-all text-caption text-gray-600">{preflight.capture.tools.cs2Exe}</dd>
              </div>
              <div className="border-t border-gray-300 pt-8">
                <dt className="text-caption uppercase tracking-wide text-gray-600">FFmpeg</dt>
                <dd className="ds-mono mt-2 text-body text-gray-900">
                  {preflight.capture.ffmpegVersion ?? 'Not detected'}
                </dd>
                <dd className="ds-mono mt-2 break-all text-caption text-gray-600">{preflight.capture.tools.ffmpegExe}</dd>
              </div>
              <div className="border-t border-gray-300 pt-8">
                <dt className="text-caption uppercase tracking-wide text-gray-600">FACEIT Anti-Cheat &amp; CFA</dt>
                <dd className="ds-mono mt-2 text-body text-gray-900">
                  Driver: {describeWindowsServiceState(preflight.capture.faceitStatus.driverState)}
                </dd>
                <dd className="mt-2 text-caption text-gray-700">{preflight.cfa?.summary ?? 'CFA status unavailable'}</dd>
              </div>
            </dl>
            <div className="flex flex-wrap gap-8 pt-4">
              <button
                type="button"
                onClick={() => void reveal(preflight.capture!.tools.hlaeExe)}
                className="ds-btn-secondary text-caption"
              >
                <IconExternal size={13} />
                <span>Reveal HLAE</span>
              </button>
              <button
                type="button"
                onClick={() => void reveal(preflight.capture!.tools.ffmpegExe)}
                className="ds-btn-secondary text-caption"
              >
                <IconExternal size={13} />
                <span>Reveal FFmpeg</span>
              </button>
            </div>
          </>
        ) : (
          <p className="text-gray-700">{preflight.error || 'Checking installed capture tools...'}</p>
        )}
      </section>

      <section className="ds-surface flex flex-col gap-y-12 p-16" aria-label="FilmStrike desktop verification">
        <div className="flex flex-wrap items-center justify-between gap-8">
          <h3 className="text-subtitle text-gray-900">FilmStrike desktop verification</h3>
          <span className={filmStrike ? 'ds-pill ds-pill-ok' : 'ds-pill'}>
            {locating ? 'Verifying...' : filmStrike ? 'SHA-256 Verified' : 'Not located'}
          </span>
        </div>
        {filmStrike ? (
          <dl className="grid grid-cols-1 gap-10">
            <div className="border-t border-gray-300 pt-8">
              <dt className="text-caption uppercase tracking-wide text-gray-600">FilmStrike editor</dt>
              <dd className="ds-mono mt-2 break-all text-caption text-gray-900">{filmStrike.editor.path}</dd>
              <dd className="ds-mono mt-2 break-all text-caption text-gray-600">SHA-256: {filmStrike.editor.sha256}</dd>
            </div>
            <div className="border-t border-gray-300 pt-8">
              <dt className="text-caption uppercase tracking-wide text-gray-600">FilmStrike CLI</dt>
              <dd className="ds-mono mt-2 break-all text-caption text-gray-900">{filmStrike.cli.path}</dd>
              <dd className="ds-mono mt-2 break-all text-caption text-gray-600">SHA-256: {filmStrike.cli.sha256}</dd>
            </div>
            <div>
              <button
                type="button"
                onClick={() => void reveal(filmStrike.editor.path)}
                className="ds-btn-secondary text-caption"
              >
                <IconExternal size={13} />
                <span>Reveal FilmStrike in Explorer</span>
              </button>
            </div>
          </dl>
        ) : (
          <p className="text-caption text-gray-700">
            {filmStrikeError || 'Install FilmStrike beside DemoStrike in C:\\Dev\\apps\\FilmStrike to enable SHA-256-verified project launch.'}
          </p>
        )}
      </section>

      <section className="ds-surface flex flex-col gap-y-12 p-16" aria-label="Legacy CS2 demo upgrade">
        <div>
          <h3 className="text-subtitle text-gray-900">Opt-in legacy CS2 demo upgrade</h3>
          <p className="mt-4 text-caption text-gray-700">
            Upgrade older network-protocol CS2 demos into a derived copy using your local cs2-demo-upgrade binary. Original demo files are never modified.
          </p>
        </div>
        <div className="grid grid-cols-1 gap-10">
          <div className="flex flex-wrap items-center gap-8">
            <input
              aria-label="Legacy demo file path"
              value={legacyDemoPath}
              onChange={(e) => setLegacyDemoPath(e.target.value)}
              placeholder="C:\path\to\older-match.dem"
              className="ds-mono min-w-[240px] flex-1 rounded-4 border border-gray-400 bg-gray-75 px-10 py-6 text-caption"
            />
            <button
              type="button"
              onClick={() => void pickFile('Select legacy CS2 demo', 'Counter-Strike demo', ['dem'], setLegacyDemoPath)}
              className="ds-btn-secondary text-caption"
            >
              <IconFolder size={13} />
              <span>Choose .dem</span>
            </button>
          </div>
          <div className="flex flex-wrap items-center gap-8">
            <input
              aria-label="Upgrade tool executable path"
              value={upgradeToolPath}
              onChange={(e) => setUpgradeToolPath(e.target.value)}
              placeholder="C:\Dev\DemoStrikeTools\cs2-demo-upgrade.exe"
              className="ds-mono min-w-[240px] flex-1 rounded-4 border border-gray-400 bg-gray-75 px-10 py-6 text-caption"
            />
            <button
              type="button"
              onClick={() => void pickFile('Select cs2-demo-upgrade executable', 'Executable', ['exe'], setUpgradeToolPath)}
              className="ds-btn-secondary text-caption"
            >
              <IconFolder size={13} />
              <span>Choose tool</span>
            </button>
          </div>
          <label className="flex items-center gap-8 text-caption text-gray-800">
            <input type="checkbox" checked={userConsented} onChange={(e) => setUserConsented(e.target.checked)} />
            I understand this creates a derived upgraded demo copy alongside the original file.
          </label>
          <div>
            <button
              type="button"
              disabled={!legacyDemoPath.trim() || !upgradeToolPath.trim() || !userConsented || upgrading || !hasTauriHost()}
              onClick={() => void runUpgrade()}
              className="ds-btn-strike"
            >
              {upgrading ? 'Upgrading demo...' : 'Run legacy demo upgrade'}
            </button>
          </div>
          {upgradeError && <p role="alert" className="ds-banner-err p-10 text-caption">{upgradeError}</p>}
          {upgradeResult && (
            <p role="status" className="ds-banner-ok p-10 text-caption">
              Upgrade manifest written to <span className="ds-mono break-all">{upgradeResult.manifestPath}</span>.
            </p>
          )}
        </div>
      </section>
    </div>
  );
}
