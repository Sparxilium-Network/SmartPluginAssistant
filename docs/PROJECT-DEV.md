# Smart Plugin Assistant development guide

> Last modified: 2026-12-18 | Base commit: `0e1f4e1`

English | [繁體中文](zh-tw/PROJECT-DEV.md)

A complete Rust rewrite of Smart Plugin Assistant. The original Java/JavaFX implementation is kept on the `javafx` branch, and Rust version 0.1.0 on the `legacy/0.1.0` branch. For everyday use, see the [README](../README.md). This document is the entry point for developer documentation, for developers and maintainers: project structure, conventions, building, the database format and testing.

## Developer documents

- [Architecture](ARCHITECTURE.md): confirmed decisions, layers, data safety, the Modrinth/Hangar adapters, discovery lists, the image cache and the interface implementation.
- [Provider guide](PROVIDER-GUIDE.md): steps, contract and tests for adding a plugin source platform.

Documentation is kept in two languages: English in `README.md` and `docs/*.md`, Traditional Chinese in `README.zh-TW.md` and `docs/zh-tw/*.md`. Change both together. When adding or splitting a document under `docs/`, update this list in both languages. Each document carries its last modified date and the `HEAD` short hash at that time below its title; update them when changing the content.

AI agents keep their own instructions and memory in their own folders (`.claude/` and so on), which are not under version control; this project does not use `AGENTS.md`. Work records such as decisions, verification results and progress are in `.cowork/` (entry point `.cowork/INDEX.md`), mainly for AI agents.

## Structure

| Crate | Responsibility |
| --- | --- |
| `crates/spa-api` | Provider trait, shared data contracts, restricted HTTPS transport |
| `crates/providers/modrinth` | Modrinth API adapter |
| `crates/providers/hangar` | Hangar API adapter |
| `crates/spa-core` | Everything that touches the disk or downloads: safe paths, SQLite database and migrations, instances, plugin inventory, download verification, install transactions, dependency planning, updates, export, environment lists and the image cache |
| `crates/spa-app` | UI-framework-independent application layer: `Controller` (presenter), view models, events, translations and settings |
| `crates/spa-desktop` | Slint interface; only presents view models and forwards actions. File dialogs and opening folders/URLs also live here |

The `spa-app` `Controller` is split by feature under `src/controller/`: `mod.rs` (state and shared helpers), `instances.rs`, `library.rs`, `market.rs`, `plan.rs`, `preferences.rs` and `format.rs` (display text).

The `spa-desktop` interface is split by area, each with one Slint global and one matching Rust module:

| Area | Slint (`ui/`) | Global | Rust (`src/ui/`) |
| --- | --- | --- | --- |
| Shell: current screen, busy state, status bar, dialogs | `shell.slint`, `app.slint` | `Shell`, `Dialogs` | `mod.rs`, `dialogs.rs` |
| Title bar and window actions | `title_bar.slint` | `WindowChrome` | `src/window.rs` |
| Instance list and current instance | `sidebar.slint` | `InstancesState` | `instances.rs` |
| Installed plugins | `library_page.slint` | `LibraryState` | `library.rs` |
| Discover plugins | `market_page.slint` | `MarketState` | `market.rs` |
| Settings | `settings_page.slint` | `SettingsState` | `settings.rs` |
| Instance form | `dialogs/instance.slint` | `InstanceDialogState` | `dialogs.rs` |

Shared parts are in `theme.slint` (`Theme` colours and fonts, `Tr` translations), `widgets.slint` (buttons, checkboxes, `Modal`, menus, tooltips) and `scroll_bar.slint`. When adding a feature, put its properties and callbacks on that area's global, not on `MainWindow`.

The interface font is the embedded `assets/fonts/NotoSansTC-VariableFont_wght.ttf` (SIL Open Font License 1.1; the full licence is `OFL.txt` in the same folder and is packaged as `licenses/NotoSansTC-OFL.txt`).

The single source of the application icon is `assets/icon.png` (square, transparent background, at least 256×256 recommended). The current icon is exported as a 1024×1024 PNG from the vector original `assets/icon.svg`; to change the design, edit the SVG first and export the PNG again. `crates/spa-desktop/build.rs` derives at build time:

- A 256×256 window icon, compiled in by `title_bar.slint` and the about page with `@image-url("@generated/window-icon.png")`.
- The Windows executable icon `app.ico` (7 sizes, 16–256), embedded in the exe with `winresource` for Explorer, the taskbar and shortcuts.

To change the icon, replace `assets/icon.png` and rebuild.

## Conventions

### Layers

- Dependency direction: `spa-api` ← providers; `spa-api` ← `spa-core` ← `spa-app` ← `spa-desktop`.
- Providers depend only on `spa-api`. `spa-core` must not use providers or any UI crate.
- All behaviour lives in `spa-app`, which must not use Slint. `spa-desktop` only turns `UiEvent`s into the screen and forwards actions; replacing the UI framework should not touch other crates.
- Application code must not branch on provider IDs. Providers are registered at compile time in `builtin_providers` in `spa-app/src/context.rs`; runtime plugins are not supported. See the [provider guide](PROVIDER-GUIDE.md) for how to add one.

### Safety

- Never delete a server folder recursively; removing an instance only unmanages it.
- All paths go through `spa_core::paths`; managed writes reject symbolic links.
- Downloads are staged and verified (size, hash published by the source, JAR structure) before replacing the original. Staged files use a `.spa-` prefix and `.tmp` extension so scans never treat them as plugins.
- Log important actions and failures with `log`; never log credentials.
- Do not commit generated files (`target/`, `dist/`), credentials or user data.

### Data access

- Application data is read and written only through `spa_core::db::Database`, inside a transaction; errors must be returned to the caller.
- Schema changes always add the next version number to `db::MIGRATIONS`; released migrations must not be changed.

### Interface text

- All user-visible text comes from `spa_app::i18n::tr`/`trf`; in Slint use `Tr.get("key")`.
- Translations are in `crates/spa-app/lang/zh-tw.lang` and `en.lang`, which must be updated together. Tests check that both have the same keys and placeholders such as `{name}`, and that every key used by Slint and the code exists.
- Button tooltips go in `tip.*` and are written in Slint as `AppButton { tip: Tr.get("tip.xxx"); }`.
- Language files are compiled into the executable; rebuild after changing them.

### Working style

- Finish and verify one small feature, commit it, then move on. After changing and verifying code, always run `build.ps1` (or `build.sh`) to package the latest build into `dist/SmartPluginAssistant/`; not needed for documentation-only changes. Commit titles are in English, followed by a blank line and a Traditional Chinese description.
- Keep tests reproducible: use local HTTP fixtures and no external services. Checks against the real APIs only run when `--snapshot` is run explicitly.

## Running and packaging

Development needs stable Rust (verified with 1.99). The window is drawn with Skia: the first build downloads a prebuilt Skia library and needs clang (on Windows, install LLVM or the Clang component of Visual Studio). For the system packages Linux needs, see the install step of the [CI workflow](../.github/workflows/build-prerelease.yml).

Build output goes to `target/` by default. To put it on another disk, create a local-only `.cargo/config.toml` at the repository root (already in `.gitignore`):

```toml
[build]
target-dir = "D:/build/SmartPluginAssistant"
```

`build.ps1`/`build.sh` find the actual output folder with `cargo metadata`, so nothing else needs to change.

Start in release mode:

```powershell
.\run.cmd
```

```sh
bash ./run.sh
```

Fully verify and build a portable executable:

```powershell
.\build.ps1
```

```sh
bash ./build.sh
```

The build script runs the format check, Clippy, all tests and the release build, then copies the executable, `LICENSE`, both READMEs, `docs/` and the font licence (`licenses/`) to a staging folder `dist/.staging-<timestamp>/` and runs the packaged `--smoke` check with an isolated data folder (writing `smoke-result.json`). Only after the check passes is the previous `dist/SmartPluginAssistant/` renamed out of the way, the new build moved in, and the old one deleted. If the program is running from `dist/SmartPluginAssistant/`, the script stops and asks you to close it first (the new build stays in staging and the old one is untouched). Each run first removes `.staging-*`/`.old-*` left by earlier failures. `dist/` keeps only the latest build; to compare two versions, copy the old one to a folder with another name yourself, which the script never touches. If a check fails, the existing build is left alone and the failed package stays in staging. Each platform must be built on its own operating system.

## Automated builds

[GitHub Actions](../.github/workflows/build-prerelease.yml) (Build and pre-release) runs on pushes to `main`, `v*` tags, pull requests to `main`, and manual runs:

1. **build**: Windows x86_64 and Linux x86_64 each run `build.ps1`/`build.sh` (format check, Clippy, tests, `--locked` release build and the packaged smoke check; Linux uses `xvfb-run` for a virtual display), archive the result as `SmartPluginAssistant-<platform>.zip`/`.tar.gz` with a `.sha256`, and upload it as an artifact (kept 14 days).
2. **publish**: only for pushes to `main` or `v*` tags (pull requests never publish). Downloads both platform packages, checks their checksums, and creates a GitHub **pre-release**. The tag is named `dev-<run number>.<attempt>-<first 7 characters of the commit>`, for example `dev-12.1-4456339`; a pushed `v*` tag is used as is. The title is `SmartPluginAssistant <tag> (Pre-release)`, and it is not marked as latest. A published release is never overwritten by a rerun.

Permissions: the workflow has only `contents: read` by default; only the publish job gets `contents: write`, using GitHub's automatic `GITHUB_TOKEN` and no other secret. Checkout does not keep credentials, and third-party actions are pinned to commit SHAs.

## Data storage

The default data folder is `.config/smart-plugin-assistant/` in the user's home folder; `--data-dir=<folder>` changes it. `application.lock` in that folder is a file lock that stops two programs writing at once.

Earlier versions defaulted to `~/.smartpluginassistant-rust/`. When starting with the default location, `spa_app::context::adopt_default_data_dir` renames the whole folder to the new location if the new one does not exist and the old one does. If the rename fails (for example a file is in use), the old location is used and the move is tried again next time. After the database is opened, `rebase_managed_servers` rewrites instance server paths under the old data folder to the new location (only when the new folder exists and the old one is gone). Neither runs when `--data-dir` is given.

All data is stored in one SQLite database, `spa.db` (bundled SQLite, WAL, `synchronous=FULL`, `foreign_keys=ON`, STRICT tables):

| Table | Content |
| --- | --- |
| `meta` | Save format version and creation/open records |
| `instances` | Server instances |
| `plugins` | Plugin source records, identified by SHA-512; deleted when the instance is unmanaged (server files untouched) |
| `settings` | Preferences, one row per field (key → JSON value) |
| `environment_cache` | Cache of server cores and Minecraft versions (single row) |

### Save format version

`meta.schema_version` is the save format version, mirrored in `PRAGMA user_version`; `created_by`, `last_opened_by`, `created_at` and `migrated_at` are recorded too. The "Data and storage" settings page shows the current version.

| Version | Change |
| --- | --- |
| 1 | Initial schema |
| 2 | `plugins.updated_at` (when the file content last changed) and `plugins.checked_at` (last successful update check), in Unix milliseconds, 0 meaning unknown |

When the database is opened:

1. `quick_check` runs; a corrupt database is never overwritten.
2. A database not created by this program, or without a version record, is always refused.
3. A version newer than the program supports: refused, nothing written.
4. An older version: first backed up with `VACUUM INTO` as `spa.db.v<old version>-<milliseconds>.bak`, then migrations are applied in order in one transaction and the version is updated; any failing step rolls back.

Check the version:

```powershell
sqlite3 "$env:USERPROFILE\.config\smart-plugin-assistant\spa.db" "PRAGMA user_version"
```

### Importing from Sol

Only when the database is first created (version 0 → current), if the data folder has Sol-format `instances.json`, `inventory/<id>.json`, `settings.json` and `environments.json`, they are imported in the same transaction. Any invalid file aborts opening; the JSON files are never changed or deleted. `spa_core::json` is kept for this import and for atomic file writes in export and the image cache.

### Settings

`AppSettings` keeps Sol's fields; missing fields use defaults. `libraryColumns` stores the installed plugins table layout `[{id, visible, width}]`, validated by `spa-app::columns::normalize`: unknown or duplicate IDs are removed, missing columns added, widths limited to 48–800 px, and at least one column stays visible.

## Logging

Logging is set up by `spa_app::logging::init` and written to `logs/app.log` in the data folder at INFO level; over 5 MiB it is renamed to `app.1.log` at startup. Messages from the HTTP and drawing libraries (ureq, rustls, wgpu) are not recorded. Credentials are never logged.

## Testing

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

All tests use isolated folders and local HTTP, with no external services:

- `spa-core/tests/common`: local HTTP server, JAR generator and fake provider for core flow tests.
- `spa-app/tests/controller.rs`: drives `Controller` headlessly with the same event flow as the interface.
- Each provider crate tests JSON parsing, paging and URL recognition with an in-memory `HttpTransport` fixture.
- Rollback tests inject metadata write failures with an SQLite trigger (`RAISE(ABORT)`).
- Always use each test module's `temp_dir()` for temporary folders (`test_support` in `spa-core`, `tests/common`), never `tempfile::tempdir()` directly. On macOS the temporary folder is under `/var`, which is a symbolic link and is rejected by the path checks.
- Before a controller test enables discovery, wait for the `MarketReset` caused by switching instances; otherwise the two discovery lists race and the number of requests varies.

## Screen captures

`--snapshot=<folder>` draws the real window offline with Slint's software renderer and uses the live APIs to go through creating an instance, browsing both sources, installing, checking for updates, the action bar after ticking, both drop-down menus, table columns and every settings page, finally switching to dark theme and English, and writes PNGs. Closing a menu by clicking outside it is checked with real pointer events (`WindowEvent::PointerMoved`/`PointerPressed`/`PointerReleased`); other steps call each global's callbacks directly.

```powershell
cargo build -p spa-desktop
.\target\debug\SmartPluginAssistant.exe --data-dir=target\ui-check\data --snapshot=target\ui-check\shots
```

With a custom `target-dir`, the executable is under `debug/` in that folder. Use a new data folder each time. This flow downloads public plugin JARs but never runs them.
