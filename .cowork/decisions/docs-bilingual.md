# 文件雙語

- 2026-12-18：使用者要求 GitHub 上的 README 與 docs 改成雙語，版面比照同組織的 ABMPT-MCP。
- 結構：英文為預設，放 `README.md` 與 `docs/*.md`；繁體中文放 `README.zh-TW.md` 與 `docs/zh-tw/*.md`（以 `git mv` 搬移，保留歷史）。
- README 開頭置中：`assets/icon.png`（128 px）、標題、語言切換（英文版 `English | [繁體中文](README.zh-TW.md)`，中文版 `[English](README.md) ｜ 繁體中文`），之後才是標頭。
- docs 每份文件：標題、標頭、語言切換列。英文標頭格式為 `> Last modified: YYYY-MM-DD | Base commit: <短雜湊>`（雜湊以反引號包住），中文維持原格式。
- 中文 docs 的相對連結多一層：README 指向 `../../README.zh-TW.md`，`.github` 指向 `../../.github/`。英文錨點用英文標題（`#data-storage`、`#settings`、`#structure`）。
- 修改文件時兩種語言一起改；兩份 PROJECT-DEV 都寫明這條規則。
- 打包（build.ps1／build.sh）一併複製 `README.zh-TW.md`；`docs/` 整個複製，已包含 `docs/zh-tw/`。
- 未改：CI 發布說明仍只有中文。
