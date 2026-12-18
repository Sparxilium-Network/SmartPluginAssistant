<div align="center">

<img src="assets/icon.png" alt="Smart Plugin Assistant" width="128" height="128">

# Smart Plugin Assistant

English | [繁體中文](README.zh-TW.md)

</div>

> Last modified: 2026-12-18 | Base commit: `0e1f4e1`

A desktop program for managing Minecraft server plugins, with **Modrinth** and **PaperMC Hangar** as built-in sources.

This is a complete rewrite of Smart Plugin Assistant in Rust and [Slint](https://slint.dev/). It contains no Java code and does not need Java installed. The original Java/JavaFX version is kept on the [`javafx` branch](https://github.com/Sparxilium-Network/SmartPluginAssistant/tree/javafx) and is no longer the main version.

The program only manages plugin files. It never starts, stops or connects to a Minecraft server. Stop the server before installing, updating, disabling or removing plugins.

To build from source or contribute, see the [development guide](docs/PROJECT-DEV.md).

## Download and run

Releases are a single executable with no separate runtime to install. Only in-development pre-releases are available for now: download the archive for your platform (Windows x86_64, Linux x86_64) from [Releases](https://github.com/Sparxilium-Network/SmartPluginAssistant/releases). Each file comes with a `.sha256` checksum.

- Windows: run `SmartPluginAssistant.exe`.
- Linux: run `SmartPluginAssistant`. It needs a graphical desktop (OpenGL or Vulkan) and system libraries such as fontconfig, xkbcommon and GTK 3.

Running from source needs stable Rust:

```powershell
.\run.cmd
```

```sh
bash ./run.sh
```

## Features

### Server instances

- Create, configure and unmanage server instances, optionally pointing at an existing server folder. Unmanaging only removes the index entry; every server file is kept.
- The lists of server cores and release Minecraft versions come from Modrinth; extra compatible loaders are picked with checkboxes. The lists are cached for six hours; when offline, the last result is used and clearly marked.

### Discover and install

- Opening "Discover plugins" shows a popular list right away, so you can browse without searching. Scrolling down loads the next page. If loading fails, what is already shown stays and you can retry in place.
- Switch between Modrinth and Hangar, search by keyword, or paste an official project URL to open it directly.
- Lists and details show plugin images, or the first letter when there is no image.
- Choosing a version shows its compatibility. Before installing you see the full dependency list; dependencies whose compatibility the source has not confirmed, or that can only be downloaded from a website, must be confirmed explicitly.

### Installed plugins

- "Local plugins" drop-down: refresh (rescan the plugins folder), import a JAR from your computer, and identify sources on Modrinth by SHA-512.
- Enable or disable, and remove with the ability to restore.
- Check for updates and update selected or all plugins. A failed lookup for one plugin is kept and listed without affecting the others.
- Table columns:
  - "Last updated" is when the file content last changed; for files not written by this program, the file modification time is used.
  - "Last checked" is the last successful update check.
  - Choose visible columns in "Settings › Preferences › Installed plugins table"; drag the right edge of a header to resize. The layout is saved, and the table scrolls horizontally when wider than the window.
- "Export" drop-down:
  - **Plugin ZIP**: only the plugin JARs and a `manifest.json`, no worlds or server settings.
  - **Deploy script**: a Linux shell script that pins the current versions and checks SHA-512 after downloading. Plugins that can only be downloaded from a website are listed for manual upload.

### Interface

- Hovering over a button for about 0.6 seconds shows what it does, and whether it goes online or changes files. Disabled buttons show it too.
- The title bar switches between "Installed plugins", "Discover plugins" and "Settings", and can be dragged to move the window. Server instances are listed on the left.
- After ticking plugins in the table, actions for the selection (update, enable/disable, remove) appear above it.
- Traditional Chinese or English interface. Theme follows the system or is set to light or dark, with a teal, blue or purple accent. The Noto Sans TC font is built in, so the interface does not depend on system fonts.
- The "Settings" screen has categories on the left and content on the right: preferences (appearance and language, installed plugins table, plugin images), data and storage, platform modules, and about. Changes apply immediately and are saved automatically.

## Safety

- Downloads go to a temporary file first. The size limit, the hash published by the source (Modrinth SHA-512/SHA-1, Hangar SHA-256) and the JAR structure are checked before the file goes into `plugins/`.
- When updating or removing, the old file is moved to `.spa-backups/<UUID>/` in the server folder instead of being deleted. A failed install restores the original file.
- Installing several plugins at once handles them one by one; dependencies that succeeded are kept. If the program or power is interrupted, original files can be recovered from `.spa-backups/` by hand.
- All connections use HTTPS, and redirects may not downgrade to HTTP. Pasted project URLs are only accepted from official domains.
- A data folder can only be opened by one program at a time.

## Data location

The default data folder is `.config/smart-plugin-assistant/` in your home folder (`C:\Users\<user>\.config\smart-plugin-assistant\` on Windows). The JavaFX version uses `.smartpluginassistant/`; the two are kept apart and do not affect each other:

```text
.config/smart-plugin-assistant/
├── spa.db               # instances, plugin sources, settings, environment list cache and save format version
├── spa.db.v<N>-*.bak    # backups made automatically before upgrading the save format
├── cache/images/        # plugin image cache, can be cleared in settings
├── servers/<UUID>/      # default server folder when no external folder is given
└── logs/                # application logs
```

- `.smartpluginassistant-rust/`, used by earlier versions, is moved to the new location on first start (not if the new location already has data). Server folders inside the data folder move with it.
- "Settings › Data and storage" shows the save format version (currently 2) and can open the data folder.
- A database created by a newer version of the program is never opened or changed; update the program instead.
- The save format is backed up automatically before it is upgraded.
- On first start, Smart Plugin Assistant Sol JSON data in the data folder is imported once. The original files are not changed or deleted.

To use another data folder (for testing, for example):

```powershell
.\SmartPluginAssistant.exe --data-dir=C:\temp\spa-data
```

## Development

The entry point for developer documentation is [docs/PROJECT-DEV.md](docs/PROJECT-DEV.md).

## License

GNU AGPL v3, as in the JavaFX version. See [LICENSE](LICENSE).
