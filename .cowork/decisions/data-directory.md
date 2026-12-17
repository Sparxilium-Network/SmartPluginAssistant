# 預設資料目錄

## 2026-12-17
- 使用者要求預設資料目錄改到使用者目錄下的 `.config/`：定為 `~/.config/smart-plugin-assistant/`，各平台相同（與參考專案一致，不使用各平台的 AppData／Application Support）。
- 舊位置 `~/.smartpluginassistant-rust/` 自動搬移（Agent 決定，避免既有資料看似消失）：
  - 只在使用預設位置、新位置不存在、舊位置是資料夾時，以一次 `rename` 搬移；失敗就繼續用舊位置，不複製、不刪除。
  - 實例紀錄存的是絕對路徑，開啟資料庫後把位於舊資料目錄下的伺服器路徑改寫到新位置；只在新資料夾存在且舊資料夾不存在時改寫，可重複執行。
  - 指定 `--data-dir` 時完全不動。
- 建置輸出目錄：使用者要求放到另一個磁碟且只在本機生效，以未納入版控的 `.cargo/config.toml` 設定 `target-dir`；打包腳本改用 `cargo metadata` 取得實際位置。
