# DemoStrike

DemoStrike is a Windows-first Rust + Tauri 2 Counter-Strike 2 demo workbench, utility analytics suite, supervised HLAE multi-angle capture runner, and FilmStrike / Daily CS Nades publishing pipeline.

## Architecture

- **Desktop Shell (`rust-candidate/src-tauri/` + `rust-candidate/ported/`):** Single Tauri 2 application (`com.demostrike.app`) hosting the ported `akiver/cs-demo-manager` frontend (`5f394d4d`) with Trap T-43 verified swap aliases, typed Rust SQLite handlers, and CsThrowBack grenade analysis / "Queue for Capture" tooling.
- **Native CS2 Parser & Unified SQLite (`src/native_grenade_parser.rs`, `src/analysis/`, `src/db/`):**
  - `source2-demo 0.5.11` (`native-full-v3`) with delta+LEB128 packed position BLOBs (`packed_player_positions`, `packed_grenade_positions`), freeze-end economy & `grenade_buys`, `shots` with `fire_mode`, scoreboard-accurate facing-flash attribution, direct-impact exclusion, and `player_match_stats` rollup.
  - Optional Tier-2 MIT `cs-demo-analyzer` (`1.16.2`) external-process adapter (`src/parser/cs_demo_analyzer.rs`).
  - Unified WAL `demostrike.sqlite` (migrations v12–v14) with published ID floors (`matches >= 1001`, `events >= 1_000_001`) and dated `VACUUM INTO` backups.
- **Supervised HLAE Capture & Batch Queue (`src/event_pilot.rs`, `src/capture_queue.rs`, `src/steam_guard.rs`, `src/config_guard.rs`, `crates/hlae_scheduler/`):**
  - Fail-closed `SteamGuard`, transactional CS2 `ConfigJournal` + `KeepAwakeGuard`, read-only FACEIT & Windows Controlled Folder Access diagnostics, D1/D2/D3 demo protocol classification, and external Job-Object `cs2-demo-upgrade` / `gdigrab` fallback wrappers (strictly external processes; zero GPL linking).
  - 3-take HLAE `v2.194.0` capture (`pov`, `third`, `projectile`) + native Rust FFmpeg/FFprobe BT.709 & audio QC + 512x512 60fps `radar_pip.mp4` (`src/replay2d/`).
- **FilmStrike Handoff & Daily CS Nades Export (`src/film_assembler.rs`, `src/filmstrike_locator.rs`, `src/callouts.rs`, `src/dcn_export.rs`):**
  - Headless 16:9 YouTube Guide and 9:16 stacked Shorts `.fcproj` assembly via `filmcraft-cli` (−14 LUFS loudness normalization, positional launch into FilmStrike).
  - `Source2Viewer-CLI 21.2` `env_cs_place` landing callout resolution, full 10-player callout audits, Path B frozen-baseline `catalog.json` merges, and preflight publish gates (`demostrike-cli export-dcn-handoff`).

## Local Development & Verification

```powershell
# Rust core tests
cargo test --locked --lib -- --test-threads=1
cargo test --locked --test cli --test handoff -- --test-threads=1
cargo test --locked --manifest-path crates/hlae_scheduler/Cargo.toml

# Tauri backend check
cargo check --offline --manifest-path rust-candidate/src-tauri/Cargo.toml

# Ported CSDM frontend build & Trap T-43 swap gate
# (upstream/cs-demo-manager is archived at tag archive/ts-baseline-63c1ac7 rather than tracked on main)
git fetch --no-tags --depth=1 origin refs/tags/archive/ts-baseline-63c1ac7:refs/tags/archive/ts-baseline-63c1ac7
git restore --source=archive/ts-baseline-63c1ac7 --worktree -- rust-candidate/upstream/cs-demo-manager
cd rust-candidate/upstream/cs-demo-manager
pnpm install --frozen-lockfile --ignore-scripts
.\node_modules\.bin\vp.cmd build --config ..\..\ported\vite.config.mjs
node ..\..\tests\check-ported-bundle.cjs
```

## Windows Release Workflow

Tagging `v*` or running `.github/workflows/release-windows.yml` via `workflow_dispatch` builds `DemoStrike.exe` and `demostrike-cli.exe` on `windows-latest`, runs the Rust and ported frontend verification gates, and publishes `DemoStrike-windows-x64.zip`, `build-manifest.json` (SHA-256 checksums), and `SHA256SUMS.txt` compatible with `PWDS-Strike-Launcher`.
