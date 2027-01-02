<p align="center">
  <a href="https://gerbzz.github.io/DemoStrike/"><strong>DemoStrike website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/DemoStrike/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/DemoStrike/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/DemoStrike/"><img src="assets/branding/DemoStrike.png" alt="DemoStrike approved PWDS Strike v2 logo" width="144" height="144" /></a>
</p>

<h1 align="center">DemoStrike</h1>

<p align="center">
  <a href="https://prowebdevsolutions.com"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/PWDS-logo-orange.svg">
    <img src="assets/branding/PWDS-logo.png" alt="PWDS company logo" width="120">
  </picture></a>
</p>

<p align="center">
  <strong>Find the moments worth clipping.</strong><br/>
  Windows-first Rust &amp; Tauri 2 Counter-Strike 2 demo workbench, utility analytics lab, supervised 3-take HLAE capture runner, and FilmStrike / Daily CS Nades publishing pipeline.
</p>

<p align="center">
  Rust + Tauri 2 &nbsp; · &nbsp; Windows x64 &nbsp; · &nbsp; Offline SQLite WAL &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/DemoStrike/actions/workflows/release-windows.yml">Windows builds</a> &nbsp; · &nbsp; <a href="ATTRIBUTION.md">Attribution &amp; Scope</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/DemoStrike/#ch-timeline"><img src="docs/assets/demostrike-workspace.png" width="100%" alt="DemoStrike native desktop app showing its analysis workspace and offline three-camera capture controls" /></a>
</p>

<p align="center">
  <em>Historical native empty workspace capture from merged PR #2 / PR #5 (no demo or media loaded). See <a href="docs/NATIVE_UI_PREVIEW.md">capture provenance and limits</a>.</em>
</p>

## Three core workflows

<p align="center">
  <img src="docs/assets/demostrike-overview.svg" alt="Parse CS2 demos into local SQLite, track grenade utility and combat rounds, and stage 3-take HLAE captures for FilmStrike." width="100%" />
</p>

## Quick start

1. Download **`DemoStrike-windows-x64.zip`** from the [latest Windows release](https://github.com/Gerbzz/DemoStrike/releases/latest) (`v0.3.0`), extract it, and launch `DemoStrike.exe`.
2. Verify your download in PowerShell against the release's `SHA256SUMS.txt` or `build-manifest.json`:
   ```powershell
   Get-FileHash .\DemoStrike-windows-x64.zip -Algorithm SHA256
   ```
3. Point DemoStrike at a local Counter-Strike 2 `.dem` folder or existing `demostrike.sqlite` library to browse matches, rounds, players, and utility throws completely offline.
4. Use **Grenade Finder** to inspect smoke, flash, molotov, and HE trajectories, stage supervised 3-take HLAE captures (`pov`, `third`, `projectile`), or create frame-aligned offline edit handoffs (`.fcproj` / `.cstrike`) for FilmStrike.
5. Prefer headless automation? Run `demostrike-cli.exe --help` for `probe-demo`, `import-demo`, `plan-capture`, `preflight-capture`, `stage-event-pilot`, `seal-capture`, and `export-dcn-handoff`.

## Inside the workbench

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/demostrike-match-overview.png"><img src="docs/assets/demostrike-match-overview.png" width="100%" alt="DemoStrike match overview showing de_mirage recorded combat stats, parser capability, and SHA-256 checksum" /></a>
      <br/><strong>Match overview &amp; provenance</strong><br/>
      Native <code>source2-demo 0.5.11</code> parsing records parser capability, SHA-256 demo identity, round bounds, and observed combat totals without inventing unverified metrics.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/demostrike-utility-events.png"><img src="docs/assets/demostrike-utility-events.png" width="100%" alt="DemoStrike utility events table listing smoke, flash, and molotov throws with attribution status" /></a>
      <br/><strong>Utility analytics &amp; Grenade Finder</strong><br/>
      Review smokes, flashes, molotovs, and HE throws with facing-flash attribution, bounce trajectories, 2D altitude-split radar replay, and direct capture queueing.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/demostrike-match-library.png"><img src="docs/assets/demostrike-match-library.png" width="100%" alt="DemoStrike local SQLite match library table" /></a>
      <br/><strong>Unified offline SQLite library</strong><br/>
      WAL-backed <code>demostrike.sqlite</code> (migrations v12–v14) with delta+LEB128 packed positions, dated <code>VACUUM INTO</code> backups, and zero online scraping.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/demostrike-rounds-view.png"><img src="docs/assets/demostrike-rounds-view.png" width="100%" alt="DemoStrike recorded rounds table showing winners, tick boundaries, and enemy eliminations" /></a>
      <br/><strong>Round &amp; player breakdown</strong><br/>
      Inspect tick-accurate round boundaries, observed CT/T rosters, player combat tables, opening duels, and weapon/economy views in one desktop shell.
    </td>
  </tr>
</table>

*The four workbench captures above come from hosted Windows WebView2 CI runs of the ported Tauri/CSDM frontend against synthetic match fixtures (`evidence/csdm-combat-import/native-run40/`); v0.3.0 layers the PWDS Dark-Studio title bar and Daily CS Nades studio on top of this foundation.*

## Development

<details>
<summary><strong>Workspace guide</strong> · Desktop shell, Rust engines, HLAE scheduler &amp; CLI</summary>

| Component | What it does |
| --- | --- |
| [`rust-candidate/src-tauri/`](rust-candidate/src-tauri) &amp; [`rust-candidate/ported/`](rust-candidate/ported) | Single Tauri 2 desktop application (`com.demostrike.app`) hosting the PWDS Dark-Studio ported CS Demo Manager frontend (`5f394d4d`), Trap T-43 swap gate, typed Rust SQLite IPC, Grenade Finder, 2D viewer, Capture Queue, and Daily CS Nades studio. |
| [`src/native_grenade_parser.rs`](src/native_grenade_parser.rs), [`src/analysis/`](src/analysis), [`src/db/`](src/db) | `source2-demo 0.5.11` (`native-full-v3`) parser with delta+LEB128 packed position BLOBs, freeze-end economy, shots, facing-flash attribution, optional Tier-2 `cs-demo-analyzer` bridge (`src/parser/cs_demo_analyzer.rs`), and unified WAL `demostrike.sqlite`. |
| [`src/event_pilot.rs`](src/event_pilot.rs), [`src/capture_queue.rs`](src/capture_queue.rs), [`src/steam_guard.rs`](src/steam_guard.rs), [`src/config_guard.rs`](src/config_guard.rs) | Supervised 3-take HLAE `v2.194.0` capture (`pov`, `third`, `projectile`), fail-closed `SteamGuard`, transactional `ConfigJournal` + `KeepAwakeGuard`, read-only FACEIT &amp; Controlled Folder Access checks, D1/D2/D3 demo upgrade, and Job-Object isolation. |
| [`crates/hlae_scheduler/`](crates/hlae_scheduler) | Isolated, dependency-free Rust port of advancedfx `CommandSystem` tick/time interval scheduling (`v2.194.0` parity). |
| [`src/replay2d/`](src/replay2d), [`src/film_assembler.rs`](src/film_assembler.rs), [`src/dcn_export.rs`](src/dcn_export.rs), [`src/callouts.rs`](src/callouts.rs) | Pure-Rust 512×512 60fps `radar_pip.mp4` renderer, headless 16:9 guide &amp; 9:16 Shorts `.fcproj` FilmStrike assembly (−14 LUFS), `Source2Viewer-CLI 21.2` `env_cs_place` callout resolution, and Path B frozen-baseline `catalog.json` export. |
| [`src/bin/demostrike-cli.rs`](src/bin/demostrike-cli.rs) | Headless CLI (`demostrike-cli.exe`) for probing, importing, capture planning/preflight, sealing reviewed packages, and exporting DCN handoffs. |

See [PROJECT.md](PROJECT.md), [CAPTURE_PROTOCOL_V1.md](CAPTURE_PROTOCOL_V1.md), and [OFFLINE_EDIT_HANDOFF.md](OFFLINE_EDIT_HANDOFF.md) for full architecture contracts.

</details>

<details>
<summary><strong>Build and verify on Windows</strong></summary>

Run these commands in PowerShell from the repository root using a reviewed Rust/Cargo toolchain, Node 24 / pinned `pnpm@12.6.0`, and Python 3 (with Pillow for `--check` image checks):

```powershell
# Approved branding & icon identity checks
python tools/export_approved_branding.py --check
python tools/verify_geometric_identity.py `
  --svg assets/branding/DemoStrike-logo.svg `
  --png assets/branding/platform/DemoStrike.png `
  --ico rust-candidate/src-tauri/icons/demostrike-approved.ico `
  --original assets/branding/DemoStrike.png `
  --original-sha256 9f0506788d86dec1f4cafa6359db7caa7153060f7022d137bb1ab17dcb3a1a02

# Rust core & HLAE scheduler tests
cargo test --locked --lib -- --test-threads=1
cargo test --locked --test cli --test handoff -- --test-threads=1
cargo test --locked --manifest-path crates/hlae_scheduler/Cargo.toml

# Tauri backend check
cargo check --offline --manifest-path rust-candidate/src-tauri/Cargo.toml

# Ported CSDM frontend build & Trap T-43 swap gate
# (upstream/cs-demo-manager is archived at tag archive/ts-baseline-63c1ac7 rather than tracked on main)
git fetch --no-tags --depth=1 origin refs/tags/archive/ts-baseline-63c1ac7:refs/tags/archive/ts-baseline-63c1ac7
git restore --source=archive/ts-baseline-63c1ac7 --worktree -- rust-candidate/upstream/cs-demo-manager
Push-Location rust-candidate/upstream/cs-demo-manager
pnpm install --frozen-lockfile --ignore-scripts
.\node_modules\.bin\vp.cmd build --config ..\..\ported\vite.config.mjs
Pop-Location
node rust-candidate/tests/check-ported-bundle.cjs
```

For legacy native egui host checks (`native-ui` feature), populate the Cargo cache with `cargo fetch --locked`, then run `cargo test --locked --offline --lib` and `cargo test --locked --offline --features native-ui --lib` with an isolated target and one Cargo job.

</details>

## Capture, editor, and migration notes

- **Supervised capture & review boundary:** The capture pipeline stages a supervised offline pilot, launches owned CS2/HLAE processes in a bounded Windows Job Object, inspects three camera roles (`pov`, `third`, `projectile`), and seals hash-checked capture sidecars. Technical QC and media decoding do not mark image, motion, POV, or audio as human-approved. Raw HLAE WAVs, logs, and proof PNGs are retained separately for independent evidence audit. The app does not create footage without external CS2/HLAE tools.
- **Rust / Tauri migration provenance:** The desktop shell hosts the ported [`akiver/cs-demo-manager`](https://github.com/akiver/cs-demo-manager/tree/5f394d4d628b967ea106fbb08f74108e34aa7c08) frontend (`5f394d4d`) alongside the Rust capture/editor foundation and offline SQLite backend. See [`rust-candidate/docs/UPSTREAM_BASELINE.md`](rust-candidate/docs/UPSTREAM_BASELINE.md) for upstream baseline details and scope boundaries.
- **FilmCraft & ClipStrike provenance:** The embedded editor adaptation is based on public [Gerbzz/Clipstrike FilmCraft source](https://github.com/Gerbzz/Clipstrike/commit/4be130f016fe7a0a3b7ae5d59a037c299594aecb), with unchanged core crates pinned to that public revision and earlier ClipStrike capture crates pinned to public commit `fdf2f6ac8828374b803577ae1f6b310b73860075`.
- **Windows release packaging:** Official Windows builds run via [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml), publishing `DemoStrike-windows-x64.zip`, `build-manifest.json`, and `SHA256SUMS.txt` (with Azure Artifact Signing and Authenticode verification when configured).

## Source and licensing boundary

This repository contains source and synthetic tests. It excludes demos, captured media, user databases, runtime logs, local paths, compiled binaries, credentials, and the private CsThrowBack repository. [SOURCE_SCOPE.md](SOURCE_SCOPE.md) lists the exact boundary. [ATTRIBUTION.md](ATTRIBUTION.md) identifies reused CsThrowBack, FilmCraft, CS Demo Manager (MIT, [`rust-candidate/LICENSE.upstream`](rust-candidate/LICENSE.upstream)), HLAE/advancedfx ([`crates/hlae_scheduler/LICENSE-ADVANCEDFX`](crates/hlae_scheduler/LICENSE-ADVANCEDFX)), and older ClipStrike code and their distinct license status.

There is **no root license grant for first-party DemoStrike source**. Public visibility alone does not set reuse terms. The original FilmCraft MIT/Apache texts and notices are preserved for inherited FilmCraft code; the older public ClipStrike MIT text is preserved for its pinned legacy crates; upstream CS Demo Manager retains its MIT license notice. Those files do not automatically license every DemoStrike adaptation. First-party ownership and redistribution terms remain controlled by the owner.

## PWDS brand artwork & approved runtime branding

The company mark in this masthead is the existing [official PWDS logo](https://github.com/Gerbzz/PWDS-Website/blob/main/public/prowebdevsolutions-logo.png), with the [official orange display asset](https://prowebdevsolutions.com/images/prowebdevsolutions-logo-orange.svg) for dark backgrounds. The approved [SVG master](assets/branding/DemoStrike-logo.svg) and full-page exports (`assets/branding/DemoStrike.png`, `assets/branding/platform/DemoStrike.png`, `assets/branding/platform/DemoStrike.ico`) are bound to the approved SHA-256 via [`assets/branding/platform/manifest.json`](assets/branding/platform/manifest.json) and `python tools/export_approved_branding.py --check`.
