// Hosted Windows only: capture the preserved CS Demo Manager React renderer
// inside a real Tauri WebView2 window after its Rust startup path completes.
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn } = require('node:child_process');
const { chromium } = require('playwright-core');

const outputDir = path.join(process.env.RUNNER_TEMP || os.tmpdir(), 'demostrike-original');
const fixturePath = path.join(process.env.RUNNER_TEMP || os.tmpdir(), 'demostrike-smoke', 'synthetic-library.sqlite');
const importDemoPath = path.join(process.env.RUNNER_TEMP || os.tmpdir(), 'demostrike-smoke', 'synthetic-combat.dem');
const cancelDemoPath = path.join(process.env.RUNNER_TEMP || os.tmpdir(), 'demostrike-smoke', 'synthetic-cancel.dem');
const appPath = process.env.CARGO_TARGET_DIR
  ? path.join(process.env.CARGO_TARGET_DIR, 'release/demostrike-rust-candidate.exe')
  : path.resolve(__dirname, '../src-tauri/target/release/demostrike-rust-candidate.exe');
const cdpUrl = 'http://127.0.0.1:19375';
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const sha256 = (file) => crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');

async function emitAppPreview(page, label) {
  const jpeg = await page.screenshot({ type: 'jpeg', quality: 45, animations: 'disabled' });
  const encoded = jpeg.toString('base64');
  console.log(`APP_PREVIEW_BEGIN ${label} ${jpeg.length}`);
  for (let offset = 0; offset < encoded.length; offset += 4096) {
    console.log(`APP_PREVIEW_CHUNK ${label} ${offset / 4096} ${encoded.slice(offset, offset + 4096)}`);
  }
  console.log(`APP_PREVIEW_END ${label} ${crypto.createHash('sha256').update(jpeg).digest('hex')}`);
}

// Force a rare, already-tested Rust queue result at the renderer IPC edge.
// The library behind the receipt remains the real read-only SQLite fixture.
async function installQueueReply(page, initialJob, cancelResult = null, cancelDelayMs = 0) {
  await page.evaluate(({ initialJob, cancelResult, cancelDelayMs }) => {
    // Tauri defines invoke as a non-writable property. Its Windows IPC uses
    // fetch against the ipc custom protocol, which we can intercept here.
    const original = window.fetch;
    let current = initialJob;
    window.__ciQueueListCalls = 0;
    window.__ciCancelReplies = 0;
    const replacement = function (input, init) {
      const command = new URL(typeof input === 'string' ? input : input.url).pathname.slice(1);
      if (command === 'csdm_list_import_jobs') {
        window.__ciQueueListCalls += 1;
        return Promise.resolve(new Response(JSON.stringify([current]), {
          headers: { 'Content-Type': 'application/json', 'Tauri-Response': 'ok' },
        }));
      }
      if (command === 'csdm_cancel_import' && cancelResult &&
          JSON.parse(init?.body || '{}').jobId === current.id) {
        const reply = () => {
          current = cancelResult;
          window.__ciCancelReplies += 1;
          return new Response(JSON.stringify(current), {
            headers: { 'Content-Type': 'application/json', 'Tauri-Response': 'ok' },
          });
        };
        return cancelDelayMs > 0
          ? new Promise((resolve) => window.setTimeout(() => resolve(reply()), cancelDelayMs))
          : Promise.resolve(reply());
      }
      return original.call(window, input, init);
    };
    window.fetch = replacement;
    if (window.fetch !== replacement) throw new Error('Could not install hosted queue reply');
    window.__restoreQueueInvoke = () => { window.fetch = original; };
  }, { initialJob, cancelResult, cancelDelayMs });
}

async function restoreQueueReply(page) {
  await page.evaluate(() => {
    window.__restoreQueueInvoke?.();
    delete window.__restoreQueueInvoke;
    delete window.__ciQueueListCalls;
    delete window.__ciCancelReplies;
  });
}

async function main() {
  assert.equal(process.platform, 'win32');
  assert.ok(fs.existsSync(appPath), `Native app missing: ${appPath}`);
  assert.ok(fs.existsSync(fixturePath), `Synthetic library missing: ${fixturePath}`);
  assert.ok(fs.existsSync(importDemoPath), `Synthetic import source missing: ${importDemoPath}`);
  const fixtureSha256 = sha256(fixturePath);
  const importDemoSha256 = sha256(importDemoPath);
  fs.mkdirSync(path.dirname(cancelDemoPath), { recursive: true });
  fs.writeFileSync(cancelDemoPath, Buffer.from('PBDEMS2\0synthetic cancellation fixture'));
  const cancelDemoSha256 = sha256(cancelDemoPath);
  fs.mkdirSync(outputDir, { recursive: true });
  const app = spawn(appPath, [], { cwd: path.dirname(appPath), windowsHide: false, stdio: 'pipe' });
  let exit = null;
  app.once('exit', (code, signal) => { exit = `${code ?? 'none'} / ${signal ?? 'none'}`; });
  app.stdout.on('data', (data) => process.stdout.write(data));
  app.stderr.on('data', (data) => process.stderr.write(data));
  let browser;
  let page;
  const pageErrors = [];
  const consoleErrors = [];
  try {
    let ready = false;
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (exit !== null) throw new Error(`App exited before WebView2 opened: ${exit}`);
      try {
        const response = await fetch(`${cdpUrl}/json/version`, { signal: AbortSignal.timeout(1500) });
        if (response.ok) { ready = true; break; }
      } catch { /* Native startup still in progress. */ }
      await sleep(1000);
    }
    assert.ok(ready, 'Native WebView2 debugging endpoint did not open');
    browser = await chromium.connectOverCDP(cdpUrl, { timeout: 15000 });
    for (let attempt = 0; attempt < 30 && !page; attempt += 1) {
      for (const context of browser.contexts()) {
        for (const target of context.pages()) {
          try {
            if (await target.evaluate(() => Boolean(window.__TAURI_INTERNALS__))) page = target;
          } catch { /* Page is navigating. */ }
        }
      }
      if (!page) await sleep(1000);
    }
    assert.ok(page, 'No Tauri IPC-enabled page appeared');
    page.on('pageerror', (error) => pageErrors.push(error.message));
    page.on('console', (message) => {
      if (message.type() === 'error') consoleErrors.push(message.text());
    });
    await page.getByText('Your local library is empty').waitFor({ timeout: 25000 });
    await page.getByText('Import a CS2 demo for round and player combat analysis').waitFor({ timeout: 25000 });
    const brandMark = page.getByTestId('demostrike-mark');
    await brandMark.waitFor({ state: 'visible', timeout: 10000 });
    await brandMark.evaluate((image) => image.decode());
    assert.ok(await brandMark.evaluate((image) => image.complete && image.naturalWidth > 0),
      'Selected native renderer did not load its geometric DemoStrike mark');
    assert.equal(await page.title(), 'DemoStrike', 'Selected native renderer title is stale');
    assert.equal(await page.locator('a[href="#/matches"]').count(), 1, 'Original Matches sidebar route missing');
    assert.equal(await page.locator('a[href="#/demos"]').count(), 1, 'Original Demos sidebar route missing');
    assert.equal(await page.locator('a[href="#/players"]').count(), 1, 'Original Players sidebar route missing');
    assert.equal(await page.locator('a[href="#/teams"]').count(), 1, 'Original Teams sidebar route missing');
    assert.deepEqual(pageErrors, [], `Renderer errors: ${pageErrors.join('; ')}`);
    const screenshot = path.join(outputDir, 'original-matches-empty.png');
    await page.screenshot({ path: screenshot, animations: 'disabled' });
    assert.ok(fs.statSync(screenshot).size > 10000, 'Native screenshot is unexpectedly small');
    // The backend can reconcile a committed match before this route mounts.
    // With no stored library selection, that completed receipt must open it.
    const startupReceipt = { path: fixturePath, matchId: 101, mapName: 'de_mirage',
      playerCount: 2, roundCount: 3 };
    await installQueueReply(page, { id: 900001, demoPath: 'recovered-before-render.dem',
      state: 'completed', recovered: true, receipt: startupReceipt, error: null,
      createdAt: '2026-10-18T00:00:00Z' });
    await page.evaluate(() => { localStorage.removeItem('csdm-port-selected-library'); });
    await page.locator('a[href="#/demos"]').click();
    await page.getByRole('heading', { name: 'Demo files' }).waitFor({ timeout: 20000 });
    await page.locator('a[href="#/matches"]').click();
    await page.getByText('2 recorded matches').waitFor({ timeout: 20000 });
    assert.equal(await page.evaluate(() => localStorage.getItem('csdm-port-selected-library')), fixturePath);
    const recoveredAtStartupShot = path.join(outputDir, 'reconciled-before-render.png');
    await page.screenshot({ path: recoveredAtStartupShot, animations: 'disabled' });
    const scansBeforeChange = await page.evaluate(() => window.__ciQueueListCalls);
    await page.getByRole('button', { name: 'Change library' }).click();
    await page.getByText('Your local library is empty').waitFor({ timeout: 20000 });
    await page.waitForFunction((before) => window.__ciQueueListCalls > before,
      scansBeforeChange, { timeout: 20000 });
    assert.equal(await page.getByText('2 recorded matches').count(), 0,
      'Explicit Change library was undone by an old recovered receipt');
    await restoreQueueReply(page);
    await page.getByRole('textbox', { name: 'Import a CS2 demo' }).fill(cancelDemoPath);
    await page.getByRole('button', { name: 'Import demo' }).click();
    await page.getByText('Analyzing demo in the import queue.', { exact: false }).waitFor({ timeout: 20000 });
    await page.getByRole('button', { name: 'Cancel import' }).click();
    await page.getByText('Import cancelled. No match was saved.').waitFor({ timeout: 20000 });
    const cancelledJob = await page.evaluate(async () => {
      const jobs = await window.__TAURI_INTERNALS__.invoke('csdm_list_import_jobs');
      return jobs.find((job) => job.demoPath.endsWith('synthetic-cancel.dem'));
    });
    assert.equal(cancelledJob?.state, 'cancelled');
    assert.equal(cancelledJob?.receipt, null);
    assert.equal(sha256(cancelDemoPath), cancelDemoSha256, 'Cancellation changed the source demo');
    await page.getByText('Your local library is empty').waitFor({ timeout: 20000 });
    const cancelledScreenshot = path.join(outputDir, 'cancelled-synthetic-import.png');
    await page.screenshot({ path: cancelledScreenshot, animations: 'disabled' });
    await emitAppPreview(page, 'cancelled-synthetic-import');
    await page.getByRole('textbox', { name: 'Import a CS2 demo' }).fill(importDemoPath);
    await page.getByRole('button', { name: 'Import demo' }).click();
    await page.getByText('1 recorded match').waitFor({ timeout: 30000 });
    const importedRow = page.getByRole('row').filter({ hasText: 'synthetic-combat.dem' });
    await importedRow.waitFor({ timeout: 30000 });
    assert.equal(await importedRow.count(), 1, 'Imported synthetic demo missing from Matches');
    const importedScreenshot = path.join(outputDir, 'imported-combat-matches.png');
    await page.screenshot({ path: importedScreenshot, animations: 'disabled' });
    const completedImport = await page.evaluate(async (demoPath) => {
      const jobs = await window.__TAURI_INTERNALS__.invoke('csdm_list_import_jobs');
      return jobs.find((job) => job.demoPath === demoPath && job.state === 'completed');
    }, importDemoPath);
    assert.ok(completedImport?.receipt, 'Native import has no saved receipt for UI reconciliation test');
    await page.getByRole('button', { name: 'Change library' }).click();
    await page.getByText('Your local library is empty').waitFor({ timeout: 20000 });
    const pendingRecovery = { ...completedImport, id: 900002, state: 'running', recovered: true, receipt: null };
    const completedRecovery = { ...pendingRecovery, state: 'completed', receipt: completedImport.receipt };
    await installQueueReply(page, pendingRecovery, completedRecovery);
    await page.locator('a[href="#/demos"]').click();
    await page.getByRole('heading', { name: 'Demo files' }).waitFor({ timeout: 20000 });
    await page.locator('a[href="#/matches"]').click();
    await page.getByRole('button', { name: 'Cancel import' }).click();
    await page.getByText('1 recorded match').waitFor({ timeout: 20000 });
    assert.equal(await page.evaluate(() => localStorage.getItem('csdm-port-selected-library')),
      completedImport.receipt.path);
    const recoveredFromCancelShot = path.join(outputDir, 'reconciled-cancel-receipt.png');
    await page.screenshot({ path: recoveredFromCancelShot, animations: 'disabled' });
    await emitAppPreview(page, 'reconciled-cancel-receipt');
    await restoreQueueReply(page);
    const importedRowAgain = page.getByRole('row').filter({ hasText: 'synthetic-combat.dem' });
    await importedRowAgain.waitFor({ timeout: 20000 });
    await importedRowAgain.dblclick();
    await page.getByRole('heading', { name: 'Recorded players' }).waitFor({ timeout: 20000 });
    await page.getByText('Synthetic CI facts bypassed the CS2 decoder', { exact: false }).waitFor({ timeout: 20000 });
    const importedOverviewScreenshot = path.join(outputDir, 'imported-combat-overview.png');
    await page.screenshot({ path: importedOverviewScreenshot, animations: 'disabled' });
    await page.getByRole('link', { name: 'Rounds', exact: true }).click();
    await page.getByRole('heading', { name: 'Recorded rounds' }).waitFor({ timeout: 20000 });
    await page.waitForFunction(() => document.querySelectorAll('section[aria-label="Round entries"] details').length === 2, null, { timeout: 20000 });
    await page.locator('section[aria-label="Round entries"] details').first().locator('summary').click();
    assert.ok((await page.locator('section[aria-label="Round entries"]').innerText()).includes('2 / 1'), 'Observed CT/T round roster missing');
    const importedRoundsScreenshot = path.join(outputDir, 'imported-combat-rounds.png');
    await page.screenshot({ path: importedRoundsScreenshot, animations: 'disabled' });
    await page.getByRole('link', { name: 'Players' }).click();
    await page.getByRole('cell', { name: 'Synthetic Ada' }).waitFor({ timeout: 20000 });
    await page.waitForFunction(() => document.querySelectorAll('tbody tr').length === 3, null, { timeout: 20000 });
    const importedPlayersScreenshot = path.join(outputDir, 'imported-combat-players.png');
    await page.screenshot({ path: importedPlayersScreenshot, animations: 'disabled' });
    await page.getByRole('link', { name: 'Synthetic Ada' }).click();
    await page.getByRole('heading', { name: 'Round by round' }).waitFor({ timeout: 20000 });
    assert.ok((await page.getByRole('table').last().innerText()).includes('CT'));
    assert.ok((await page.getByRole('table').last().innerText()).includes('T'));
    const importedPlayerDetailScreenshot = path.join(outputDir, 'imported-player-detail.png');
    await page.screenshot({ path: importedPlayerDetailScreenshot, animations: 'disabled' });
    await page.locator('a[href="#/matches"]').first().click();
    await page.getByRole('button', { name: 'Change library' }).click();
    await page.getByText('Your local library is empty').waitFor({ timeout: 20000 });
    assert.equal(sha256(importDemoPath), importDemoSha256, 'Native import changed source demo bytes');
    await page.getByRole('textbox', { name: 'Open an existing DemoStrike SQLite library' }).fill(fixturePath);
    await page.getByRole('button', { name: 'Open local library' }).click();
    await page.getByText('2 recorded matches').waitFor({ timeout: 20000 });
    const firstMatch = page.getByRole('row').filter({ hasText: 'synthetic-alpha.dem' });
    assert.equal(await firstMatch.count(), 1, 'First synthetic match missing from original table engine');
    const secondMatch = page.getByRole('row').filter({ hasText: 'synthetic-beta.dem' });
    assert.equal(await secondMatch.count(), 1);
    assert.ok((await secondMatch.innerText()).includes('-'), 'Unknown duration must not appear as zero');
    const matchesScreenshot = path.join(outputDir, 'ported-populated-matches.png');
    await page.screenshot({ path: matchesScreenshot, animations: 'disabled' });
    await firstMatch.dblclick();
    await page.getByRole('heading', { name: 'de_mirage' }).waitFor({ timeout: 20000 });
    assert.ok((await page.getByText('Stable Team A/B identity, ratings, KAST', { exact: false }).count()) > 0);
    const overviewScreenshot = path.join(outputDir, 'ported-match-overview.png');
    await page.screenshot({ path: overviewScreenshot, animations: 'disabled' });
    await page.getByRole('link', { name: 'Rounds', exact: true }).click();
    await page.getByRole('heading', { name: 'Recorded rounds' }).waitFor({ timeout: 20000 });
    await page.waitForFunction(() => document.querySelectorAll('section[aria-label="Round entries"] details').length === 3, null, { timeout: 20000 });
    assert.equal(await page.locator('section[aria-label="Round entries"] details').count(), 3);
    await page.locator('section[aria-label="Round entries"] details').first().locator('summary').click();
    assert.ok((await page.locator('section[aria-label="Round entries"]').innerText()).includes('Unavailable'));
    const roundsScreenshot = path.join(outputDir, 'ported-match-rounds.png');
    await page.screenshot({ path: roundsScreenshot, animations: 'disabled' });
    await page.getByRole('link', { name: 'Players' }).click();
    await page.getByRole('heading', { name: 'Recorded players' }).waitFor({ timeout: 20000 });
    await page.waitForFunction(() => document.querySelectorAll('tbody tr').length === 2, null, { timeout: 20000 });
    assert.equal(await page.locator('tbody tr').count(), 2);
    const playersScreenshot = path.join(outputDir, 'ported-match-players.png');
    await page.screenshot({ path: playersScreenshot, animations: 'disabled' });
    await page.getByRole('link', { name: 'Utility' }).click();
    await page.getByRole('heading', { name: 'Recorded utility' }).waitFor({ timeout: 20000 });
    await page.waitForFunction(() => document.querySelectorAll('tbody tr').length === 3, null, { timeout: 20000 });
    assert.equal(await page.locator('tbody tr').count(), 3);
    assert.ok((await page.locator('tbody').innerText()).includes('Unavailable'));
    const utilityScreenshot = path.join(outputDir, 'ported-match-utility.png');
    await page.screenshot({ path: utilityScreenshot, animations: 'disabled' });
    await page.evaluate(() => { location.hash = '#/matches/local-101/heatmap'; });
    await page.getByRole('heading', { name: 'Match heatmap' }).waitFor({ timeout: 20000 });
    await page.evaluate(() => { location.hash = '#/matches/local-101/video'; });
    await page.getByRole('heading', { name: 'This match analysis is still being ported' }).waitFor({ timeout: 20000 });
    const unsupportedScreenshot = path.join(outputDir, 'ported-match-unsupported.png');
    await page.screenshot({ path: unsupportedScreenshot, animations: 'disabled' });
    assert.equal(sha256(fixturePath), fixtureSha256, 'Read-only viewer changed the synthetic fixture');
    const demoFolder = path.join(process.env.RUNNER_TEMP || os.tmpdir(), 'demostrike-synthetic-demos');
    fs.mkdirSync(demoFolder, { recursive: true });
    const alphaDemo = path.join(demoFolder, 'synthetic-alpha.dem');
    const betaDemo = path.join(demoFolder, 'synthetic-beta.DEM');
    fs.writeFileSync(alphaDemo, 'synthetic test file one');
    fs.writeFileSync(betaDemo, 'synthetic test file two');
    fs.writeFileSync(path.join(demoFolder, 'not-a-demo.txt'), 'ignored');
    const alphaHash = sha256(alphaDemo);
    const betaHash = sha256(betaDemo);
    await page.locator('a[href="#/demos"]').click();
    await page.getByRole('heading', { name: 'Demo files' }).waitFor({ timeout: 20000 });
    await page.getByRole('textbox', { name: 'Demo folder' }).fill(demoFolder);
    await page.getByRole('button', { name: 'Open folder' }).click();
    await page.getByText('2 demo files').waitFor({ timeout: 20000 });
    assert.equal(await page.getByRole('cell', { name: 'synthetic-alpha.dem' }).count(), 1);
    assert.equal(await page.getByRole('cell', { name: 'synthetic-beta.DEM' }).count(), 1);
    assert.equal(await page.getByRole('cell', { name: 'not-a-demo.txt' }).count(), 0);
    await page.getByRole('textbox', { name: 'Find demo' }).fill('beta');
    assert.equal(await page.getByRole('cell', { name: 'synthetic-alpha.dem' }).count(), 0);
    await page.getByRole('textbox', { name: 'Find demo' }).fill('');
    const demoScreenshot = path.join(outputDir, 'ported-demo-folder.png');
    await page.screenshot({ path: demoScreenshot, animations: 'disabled' });
    assert.equal(sha256(alphaDemo), alphaHash, 'Read-only browser changed a synthetic demo file');
    assert.equal(sha256(betaDemo), betaHash, 'Read-only browser changed a synthetic demo file');
    // A late Cancel result must not replace a library the user opened later.
    await page.locator('a[href="#/matches"]').click();
    await page.getByRole('button', { name: 'Change library' }).click();
    await page.getByText('Your local library is empty').waitFor({ timeout: 20000 });
    const delayedRunning = { ...completedImport, id: 900003, state: 'running',
      recovered: true, receipt: null };
    const delayedCompleted = { ...delayedRunning, state: 'completed', receipt: completedImport.receipt };
    await installQueueReply(page, delayedRunning, delayedCompleted, 3500);
    await page.locator('a[href="#/demos"]').click();
    await page.getByRole('heading', { name: 'Demo files' }).waitFor({ timeout: 20000 });
    await page.locator('a[href="#/matches"]').click();
    await page.getByRole('button', { name: 'Cancel import' }).click();
    await page.getByRole('textbox', { name: 'Open an existing DemoStrike SQLite library' }).fill(fixturePath);
    await page.getByRole('button', { name: 'Open local library' }).click();
    await page.getByText('2 recorded matches').waitFor({ timeout: 20000 });
    await page.waitForFunction(() => window.__ciCancelReplies === 1, null, { timeout: 10000 });
    await sleep(250);
    assert.equal(await page.evaluate(() => localStorage.getItem('csdm-port-selected-library')),
      fixturePath, 'Late Cancel reply replaced the later manual library choice');
    assert.equal(await page.getByText('2 recorded matches').count(), 1,
      'Late Cancel reply reopened the old library');
    const supersededCancelShot = path.join(outputDir, 'late-cancel-kept-manual-library.png');
    await page.screenshot({ path: supersededCancelShot, animations: 'disabled' });
    await emitAppPreview(page, 'late-cancel-kept-manual-library');
    await restoreQueueReply(page);
    const proof = {
      source: 'actual hosted Tauri WebView2 window with original CS Demo Manager renderer',
      data: 'synthetic facts imported through the production UI/transaction behind a smoke-only parser feature, plus a separate sanitized read-only library',
      scope: 'original CSDM shell and table engine with native import route and data-limited combat, rounds, players, and demo-folder routes; real demo decoding is not proven by this synthetic smoke',
      commit: process.env.GITHUB_SHA || null,
      executableSha256: sha256(appPath),
      screenshotSha256: sha256(screenshot),
      recoveredAtStartupScreenshotSha256: sha256(recoveredAtStartupShot),
      recoveredFromCancelScreenshotSha256: sha256(recoveredFromCancelShot),
      supersededCancelScreenshotSha256: sha256(supersededCancelShot),
      recoveredReceiptUiTest: 'synthetic queue IPC result with a real saved SQLite library',
      cancelledImportScreenshotSha256: sha256(cancelledScreenshot),
      cancelledImportDemoSha256: cancelDemoSha256,
      cancelledImportJobId: cancelledJob.id,
      importedMatchesScreenshotSha256: sha256(importedScreenshot),
      importedOverviewScreenshotSha256: sha256(importedOverviewScreenshot),
      importedRoundsScreenshotSha256: sha256(importedRoundsScreenshot),
      importedPlayersScreenshotSha256: sha256(importedPlayersScreenshot),
      importedPlayerDetailScreenshotSha256: sha256(importedPlayerDetailScreenshot),
      syntheticImportDemoSha256: importDemoSha256,
      matchesScreenshotSha256: sha256(matchesScreenshot),
      overviewScreenshotSha256: sha256(overviewScreenshot),
      roundsScreenshotSha256: sha256(roundsScreenshot),
      playersScreenshotSha256: sha256(playersScreenshot),
      utilityScreenshotSha256: sha256(utilityScreenshot),
      unsupportedScreenshotSha256: sha256(unsupportedScreenshot),
      demoFolderScreenshotSha256: sha256(demoScreenshot),
      syntheticDemoHashes: [alphaHash, betaHash],
      fixtureSha256,
      runtimeUrl: page.url(),
      originalSidebarRoutes: ['matches', 'demos', 'players', 'teams'],
    };
    fs.writeFileSync(path.join(outputDir, 'proof.json'), `${JSON.stringify(proof, null, 2)}\n`);
    assert.deepEqual(pageErrors, [], `Renderer errors: ${pageErrors.join('; ')}`);
    console.log('PASS: original renderer routes and populated read-only match workflow in native Tauri WebView2');
  } catch (error) {
    if (page) {
      const screenshot = path.join(outputDir, 'original-startup-failure.png');
      await page.screenshot({ path: screenshot, animations: 'disabled' }).catch(() => {});
      const visible = await page.evaluate(() => ({
        url: location.href,
        title: document.title,
        text: document.body.innerText.slice(0, 3000),
      })).catch((inspectionError) => ({ inspectionError: String(inspectionError) }));
      fs.writeFileSync(path.join(outputDir, 'failure.json'), `${JSON.stringify({
        source: 'hosted fresh-profile Tauri WebView2 window',
        error: String(error),
        pageErrors,
        consoleErrors,
        visible,
      }, null, 2)}\n`);
      console.error('Native app visible state:', JSON.stringify({ visible, pageErrors, consoleErrors }));
    }
    throw error;
  } finally {
    if (browser) await browser.close().catch(() => {});
    if (exit === null) app.kill();
  }
}

main().catch((error) => { console.error(error); process.exitCode = 1; });

