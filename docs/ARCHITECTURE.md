# Architecture

> Last modified: 2026-12-18 | Base commit: `0e1f4e1`

English | [繁體中文](zh-tw/ARCHITECTURE.md)

A complete Rust rewrite of Smart Plugin Assistant, replacing the original Java/JavaFX implementation (kept on the `javafx` branch). Features and safety design follow Smart Plugin Assistant Sol (a later rewrite of the JavaFX version) as the specification, with the JavaFX version's Hangar support added back. It manages virtual Minecraft server instances, searches and installs plugins from Modrinth and Hangar, imports existing JARs, and updates and exports them safely. It never starts or stops servers.

```mermaid
flowchart LR
    UI[spa-desktop<br/>Slint interface] -->|method calls| App[spa-app<br/>Controller]
    App -->|UiEvent view models| UI
    App --> Core[spa-core]
    App --> P[providers<br/>Modrinth / Hangar]
    Core --> DB[(spa.db)]
    Core --> Files[server plugins/]
    P -->|HTTPS| API[marketplace APIs]
```

## Design principles

- The UI framework is Slint, with the front end strictly separated from the back end so the UI framework can be replaced later.
- The only built-in platforms are Modrinth and Hangar; Sol's Spigot and the JavaFX version's Voxel are not included.
- Extension is by compile-time trait implementations, one crate per platform; runtime plugins are not supported.
- The data folder is `~/.config/smart-plugin-assistant/` (the older `~/.smartpluginassistant-rust/` is moved automatically) and is not shared with the JavaFX version's `~/.smartpluginassistant/`. All data is in one SQLite database, `spa.db`, with an explicit save format version; Sol's JSON is imported only once, on first creation.
- The default core for new instances is Paper.

## Layers

```text
spa-api  <-  providers/modrinth, providers/hangar
spa-api  <-  spa-core  <-  spa-app  <-  spa-desktop (Slint)
```

- `spa-api`: the `PluginProvider` trait (blocking, `Send + Sync`) and immutable data contracts. `HttpTransport` only allows HTTPS (tests may use loopback HTTP), does not follow redirects, ignores proxies set in environment variables, caps responses at 8 MiB, and limits concurrency to 4 requests with a semaphore.
- `spa-core`: everything that touches the disk or downloads; uses neither providers nor UI.
- `spa-app`: `Controller` holds state and sends `UiEvent`s from background threads through a `Sink` (`Arc<dyn Fn(UiEvent) + Send + Sync>`). Translations, settings (including allowed ranges such as `IMAGE_CACHE_MB`), discovery lists, image decoding, environment option rules, default export file names (`Controller::export_file_name`) and logging setup (`logging::init`) are all here, with no UI types.
- `spa-desktop`: on the event loop (`invoke_from_event_loop`) turns events into Slint models, and connects interface callbacks to Controller methods. File dialogs (`rfd`) and opening folders/URLs (`open`) are here too. Input ranges come from `spa-app` constants and are not hard-coded or clamped in the interface layer; validation is always done by the Controller.

## Data safety

- Instances are identified by UUID and indexed in one place; unmanaging never deletes files.
- The process lock `application.lock` (`File::try_lock`) stops several programs writing at once.
- `spa_core::db::Database` wraps one SQLite connection in a mutex, and every change runs in an immediate transaction. For tables, the save format version and the migration flow, see the [development guide](PROJECT-DEV.md#data-storage).
- Downloads:
  - Temporary files are placed in the plugins folder (`.spa-download-*.tmp`), on the same volume as the target.
  - Redirects are handled by the program itself, at most 5, never downgrading from HTTPS.
  - Each file is capped at 256 MiB, and the actual length is checked against the declared length to catch truncation.
  - The size and hash given by the provider are compared, then the JAR structure is read in full (1 GiB limit when uncompressed).
- Files are published with `persist_noclobber`, never overwriting an existing file; replaced files move to `.spa-backups/<UUID>/` on the same volume. If writing metadata fails, moved files are put back.
- Plugin identity is bound to SHA-512; a renamed file keeps its identity only when its hash matches exactly one record.
- Update checks compare release IDs and publish times, never version strings.
- Plugin changes are serialized by the `PluginFiles` mutex and the Controller's busy flag.
- `plugins.updated_at`: set to the current time on install, update and import; unknown files use the modification time. `plugins.checked_at`: set by SHA-512 after a successful update check; a failed check keeps the old value.

## Platform adapters

### Modrinth

Follows Sol's implementation:

- Searches with loader and game version facets; version lists are filtered, and a specific release can be fetched.
- Dependencies are required, optional or incompatible.
- Identifies multi-file releases by SHA-512.
- URLs are only accepted as `modrinth.com/plugin/<slug>[/version/<id>]`.
- Environment lists come from `tag/loader` and `tag/game_version`.

### Hangar

The API is `https://hangar.papermc.io/api/v1/`:

- The platform follows the instance's effective loaders: paper/purpur/folia → PAPER, waterfall/bungeecord → WATERFALL, velocity → VELOCITY. Other loaders have no Hangar results, which is not an error.
- Search uses `projects?platform&version&offset&limit`; an empty search adds `sort=-downloads`.
- Version lists use `projects/{id}/versions?platform&platformVersion`; a specific version uses `projects/{id}/versions/{id|name}` and `versions/{id}`. The release ID is the numeric version ID; official URLs may contain the version name instead.
- `platformDependencies[platform]` lists supported Minecraft versions. A release is `Verified` only when the instance's effective loaders include that platform; otherwise it is `Declared` and needs the user's confirmation before installing.
- Channels: those marked UNSTABLE or named like snapshot/dev/beta/rc are Beta, those containing alpha are Alpha, the rest are releases.
- `fileInfo.sha256Hash` is verified; files offered only as an external URL have no direct download.
- `pluginDependencies` with a `projectId` are resolved through Hangar; dependencies with only a website link become `ManualDependency` items that need explicit confirmation and are never silently skipped.
- Hangar has no lookup by hash, so local JAR identification uses Modrinth only.

## Discovery lists

- `ProjectFeed` keeps a snapshot of the query and target environment and removes duplicates by platform + project. It only advances on pages received successfully, and stops on an empty page, a page of only duplicates, or the last page.
- Each list has at most one request at a time. Switching source, query or instance, or leaving the tab, discards stale results with a session token.
- On failure the items already shown are kept, and retrying is explicit.
- The Slint list asks for the next page when less than 300 px of content remains (`changed content-y`); a "Load more" button is a fallback.
- Provider page numbers start at 0.

## Images and settings

- `ImageCache` (core):
  - Stores only verified raster images (PNG/JPEG/GIF/BMP/WebP headers checked, 4 MiB each), named `<sha256>.img`.
  - Identical requests are merged and handled by 4 workers, with a queue of at most 80 jobs.
  - Seven-day sliding expiry; if downloading again fails, the old image is used.
  - Over the size limit, the least recently used files are deleted.
  - Clearing or disabling isolates in-flight writes with a generation counter.
- `spa-app::artwork` decodes the first frame with size and allocation limits, scales it to 128 px RGBA, and keeps 128 images in a memory cache.
- For settings fields and validation, see the [development guide](PROJECT-DEV.md#settings).

## Interface implementation

- Drawing: the window uses the winit backend with the Skia renderer; the offline `--snapshot` capture uses the software renderer (`MinimalSoftwareWindow`). Both share the same `.slint` files.
- Window: `MainWindow` is frameless (`no-frame`) with a self-drawn title bar holding the application icon, tabs for the three screens (`Shell.view`: 0 installed plugins, 1 discover plugins, 2 settings), an empty drag area and the window buttons. Moving, resizing, maximizing and closing go through the `WindowChrome` global to `src/window.rs`, which uses winit; `WindowEdges` on the four sides and corners handle drag resizing. The title bar close button and system close requests (Alt+F4, taskbar) go through the same check: while a job is running, the window stays open and shows a message.
- State: one Slint global per area (see the table in the [development guide](PROJECT-DEV.md#structure)). `apply` in `src/ui/mod.rs` hands each `UiEvent` to the matching module, which writes the global; `wire` connects each global's callbacks to the Controller.
- Theme: `Theme.appearance` (0 follow system, 1 light, 2 dark) and `Theme.accent-id` are set by `UiEvent::Appearance`; every colour is derived from these two values inside `theme.slint`, and Rust sets no individual colours.
- Translations: Slint's `Tr.get(key)` gets text through the pure callback `lookup(key, revision)`; incrementing `Tr.revision` recomputes all text.
- Dialogs are in-window `Modal`s chosen by `Dialogs.kind` and close with Escape. Message boxes are a separate top layer, so an error message never makes a half-filled form disappear.
- Settings screen:
  - A screen inside the window, not a dialog. Navigation on the left; the right side shows the page chosen by `SettingsState.page`: `appearance`, `columns`, `images`, `storage`, `providers`, `about`. Switching to settings calls `Controller::open_settings` to fill in the current values.
  - There is no Save/Cancel: every control calls `SettingsState.save` when changed, and `Controller::save_settings` validates and saves; when the language changes, the Controller resends the text the settings pages need.
  - The platform list comes from `Controller::providers()` and program information from `Controller::about()` (package version, licence and repository). `open-link` only opens the `https://` URLs listed in those two places.
- Installed plugins table:
  - Columns have fixed widths, and the table scrolls horizontally when wider than the visible area.
  - When plugins are ticked, the summary row above the table becomes an action bar for the selection (update selected, enable/disable, remove, clear selection).
  - Dragging a header's right edge only updates the Slint model (`column-drag`); on release, `Controller::set_column_width` is called, which validates, saves and resends `UiEvent::Columns`.
  - Columns are chosen only on the `columns` settings page, which calls `set_column_visible`/`reset_columns`; the table has no column button or context menu.
- Tooltips:
  - `AppButton.tip` starts a 600 ms `Timer` on hover, for disabled buttons too. When it fires, it writes the `Tip` global (text and the button's position in the window).
  - `MainWindow` draws a single `TipBox` last, so tooltips are never clipped or covered. Near the bottom of the window they appear above the button.
  - Tooltip text is `tip.*` in the translation files.
- Menus are drawn on the top layer like dialogs (`LibraryMenus`, chosen by `LibraryState.menu`: 1 "Local plugins", 2 "Export"), positioned by the button's `absolute-position`, with a window-covering `MenuPanel` to close on clicks outside. PopupWindow is not used, so the offline capture can verify them.
- Icons and drop-down arrows are drawn with `Path` (`Icon`, `AppButton.dropdown`) and do not depend on font glyphs.
- `--snapshot=<folder>` installs an offline `MinimalSoftwareWindow` platform with its own event queue and drives the real interface with the live APIs; `--smoke` writes `smoke-result.json`.
