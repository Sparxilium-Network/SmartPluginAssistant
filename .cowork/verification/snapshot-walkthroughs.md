# 離線畫面擷取（--snapshot）與打包檢查

較早的逐次紀錄已移除（可從 Git 歷史查回）；這裡只留最新結果與仍適用的結論。

## 最新：2026-12-17 介面重構
- debug `--snapshot`（隔離資料目錄、公開 API）全流程通過，24 張截圖：空白畫面、實例表單、已安裝插件、Modrinth／Hangar 探索（各 20 個、續頁 20 → 40 → 60）、網址對話框、安裝規劃、Hangar 實際安裝 ViaBackwards 與依賴 ViaVersion、檢查更新（2 個已連結、可更新 0）、勾選後的操作列、確認對話框、本機插件／匯出選單（外部點擊可關閉）、欄位隱藏與拖寬後水平捲動、設定 6 頁、深色紫色英文的設定／探索／已安裝插件／實例設定。
- 已看過的截圖：01、04、06、06c、06e、07-settings-columns、07-settings-about、08-discover-dark-english、10。版面、內嵌字型與深淺色皆正常，沒有裁切或重疊。其餘截圖只確認有產生。
- 原生視窗（Skia）：debug 版以隔離資料目錄啟動後持續執行 8 秒無錯誤，再由腳本結束；未做手動操作。
- `./build.ps1` 通過（fmt、Clippy、61 個測試、release 建置、打包後 smoke `{"providers":["modrinth","hangar"],"success":true}`）。`dist/SmartPluginAssistant/`：exe 46.4 MB（改用 Skia 前為 26.8 MB）、LICENSE、README.md、docs/、licenses/NotoSansTC-OFL.txt。建置輸出目錄為本機自訂位置，腳本以 `cargo metadata` 找到 exe。
- `build.sh` 的修改只在 Windows 上讀過，未實際執行。
- 懸浮說明在這次流程中沒有擷取（舊流程有，改版後未加回）。

## 2026-12-18 相依套件升級後
- debug `--snapshot` 以線上 API 重跑：24 張截圖、流程輸出與升級前相同（環境清單、兩個來源各 20 個、續頁、Hangar 實際下載安裝兩個 JAR、檢查更新 0 失敗），日誌沒有 WARN／ERROR。這次沒有重看截圖（介面未改）。
- `./build.ps1` 通過，smoke 成功；`dist/SmartPluginAssistant/` 的 exe 為 49.0 MB。

## 仍適用的結論
- 離線擷取不經過 winit：拖曳視窗、檔案對話框、開啟網址等只能在原生視窗確認。多數步驟直接呼叫 global 的回呼，只有點選單外關閉使用真實指標事件。
- 打包（2026-11-11／11-12）：最新產物固定在 `dist/SmartPluginAssistant/`，dist 只留最新。Windows 上 exe 執行中時資料夾可改名但刪不掉，所以腳本在替換前檢查是否有從 dist 執行的行程，有就中止；替換為「改名移開 → 移入新版 → 刪舊版」，每步 `-ErrorAction Stop`。
