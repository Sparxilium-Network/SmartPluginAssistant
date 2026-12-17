# 離線畫面擷取（--snapshot）與打包檢查

## 2026-12-17：介面重構
- debug `--snapshot`（隔離資料目錄、公開 API）全流程通過，24 張截圖：空白畫面、實例表單、已安裝插件、Modrinth／Hangar 探索（各 20 個、續頁 20 → 40 → 60）、網址對話框、安裝規劃、Hangar 實際安裝 ViaBackwards 與依賴 ViaVersion、檢查更新（2 個已連結、可更新 0）、勾選後的操作列、確認對話框、本機插件／匯出選單（外部點擊可關閉）、欄位隱藏與拖寬後水平捲動、設定 6 頁、深色紫色英文的設定／探索／已安裝插件／實例設定。
- 已看過的截圖：01、04、06、06c、06e、07-settings-columns、07-settings-about、08-discover-dark-english、10。版面、內嵌字型與深淺色皆正常，沒有裁切或重疊。其餘截圖只確認有產生。
- 原生視窗（Skia）：debug 版以隔離資料目錄啟動後持續執行 8 秒無錯誤，再由腳本結束；未做手動操作。
- `./build.ps1` 通過（fmt、Clippy、61 個測試、release 建置、打包後 smoke `{"providers":["modrinth","hangar"],"success":true}`）。`dist/SmartPluginAssistant/`：exe 46.4 MB（改用 Skia 前為 26.8 MB）、LICENSE、README.md、docs/、licenses/NotoSansTC-OFL.txt。建置輸出目錄為本機自訂位置，腳本以 `cargo metadata` 找到 exe。
- `build.sh` 的修改只在 Windows 上讀過，未實際執行。

## 2026-11-11：dist 只保留最新構建
- 使用者要求 dist 只放最新構建（比對兩版時例外）。build.ps1／build.sh 改為 smoke 通過後刪除舊的 `dist/SmartPluginAssistant/` 再換上新版，不再改名保留；不碰 dist 其他資料夾。
- 已刪除舊產物：`20261106-231135`、`20261111-211758`、`SmartPluginAssistant-20261031-164210`、`-20261111-211841`、`-20261111-220839`。

## 2026-11-11：本機插件選單
- `--snapshot` 以真實指標事件：停在「本機插件」（1190,154）1.2 秒顯示說明（06f-hover-hint），點擊開啟選單（06h-local-menu），點外部關閉；匯出選單同樣開啟／關閉。已看過截圖：三個項目與說明完整，表格上方已無「欄位」按鈕。
- 未驗證：原生視窗中點選單項目實際執行匯入（檔案對話框）。

## 2026-11-11：打包規則
- 使用者要求每次編譯完成都要放到 dist。依此規則以 738779c 執行 `./build.ps1`：smoke 成功，`dist/SmartPluginAssistant/` 含 exe（26.8 MB）、LICENSE、README.md、docs/；前一版改名為 `dist/SmartPluginAssistant-20261111-211841`。

## 2026-11-11：設定視窗改版
- `--snapshot` 全流程通過，新增截圖 07-settings（外觀與語言）、07-settings-images／storage／providers／about、07-settings-light-english、07-settings-collapsed；06c-columns 改為設定的表格欄位頁。
- 已看過：深色繁中各頁、淺色英文（即時儲存後主題、主色、語言立即套用且視窗保持開啟）、收合「偏好設定」群組。
- 未驗證：原生視窗中實際點選 NavItem 與「開啟官網」／「開啟原始碼頁面」按鈕（離線擷取直接設定 `settings-page`）。

## 2026-11-11：打包位置
- 問題：`dist/SmartPluginAssistant/` 自 2026-10-31 存在，之後的打包都放到 `dist/<時間戳>/`，使用者看到的一直是舊版，誤以為沒打包。
- 修正後 `./build.ps1` 通過：smoke `{"providers":["modrinth","hangar"],"success":true}`，舊產物改名為 `dist/SmartPluginAssistant-20261031-164210`，新產物在 `dist/SmartPluginAssistant/`。`build.sh` 只做 `bash -n` 語法檢查，未在 Linux／macOS 實際執行。

## 2026-10-31：初版
- `./build.ps1` 通過：51 個測試、release 建置、打包後 `--smoke`（`{"providers":["modrinth","hangar"],"success":true}`）。輸出單一 23 MB `SmartPluginAssistant.exe`。
- `--snapshot` 以 debug 與打包 release 各跑一次（隔離資料目錄、公開 API）：
  - Modrinth 環境清單：10 個插件載入器、103 個正式版 Minecraft 版本。
  - 建立實例：預設 Paper，已儲存並選取。
  - Modrinth 預設瀏覽 20 個專案，圖片載入，第一個專案 4 個版本。
  - Hangar 預設瀏覽 20 個，續頁 20 → 40。
  - Hangar 安裝 ViaBackwards：規劃含必要依賴 ViaVersion，兩者通過 SHA-256 與 JAR 檢查後安裝。
  - 檢查更新：2 個已連結，0 更新，0 失敗。
  - 設定：淺色、紫色、英文即時套用。
- 已看過截圖：繁中深色、英文淺色、各對話框、兩來源探索頁、安裝規劃、已安裝清單。原生視窗（winit + FemtoVG）開啟 6 秒無錯誤。
- Hangar API 行為於同日以線上 API 核對。

## 2026-11-06：SQLite
- 54 個測試通過；`--snapshot` 再次通過（同上流程）。
- 資料目錄只有 `spa.db`（含 WAL）：`schema_version` 1、`user_version` 1、實例、兩筆插件、設定、環境快取。設定視窗顯示版本。

## 2026-11-06：表格欄位
- 57 個測試通過。`--snapshot`：安裝與檢查後兩個時間欄位有值；看過欄位選擇對話框、隱藏一欄、拖曳加寬、800 px 欄出現水平捲軸。`spa.db` 為 v2，`updated_at`／`checked_at` 非 0，`libraryColumns` 已保存。
- 限制：離線擷取直接呼叫拖曳回呼，未在原生視窗用真實滑鼠拖曳。

## 2026-11-06：匯出選單與懸浮說明
- 57 個測試通過，翻譯一致性測試涵蓋 `tip.*`。
- `--snapshot` 改送真實指標事件：停在「重新整理」1.2 秒後說明出現在按鈕下方；點「匯出」開選單，點外部關閉。看過繁中深色與英文淺色截圖。
- 2026-11-11 側欄調整：`--snapshot` 全流程通過；看過 06b（左上角小型「設定」按鈕、無 S 方塊）與 07-settings-about（顯示應用程式圖示）。
- 2026-11-12 打包替換問題：使用者在 8707c8e 打包時正執行 dist 內的 exe；`Remove-Item -Recurse` 刪掉其他檔案但 exe 被鎖，`$ErrorActionPreference = "Continue"` 未中止，`Move-Item` 把暫存資料夾移進舊資料夾內（`dist/SmartPluginAssistant/.staging-*`），使用者開到的仍是舊版。
  - 實測：Windows 上 exe 執行中時其資料夾仍可改名，但改名後舊資料夾無法刪除，所以單靠改名不夠。
  - 修正：替換前檢查是否有從 dist 執行的 SmartPluginAssistant 行程，有就 throw；替換改為「改名移開 → 移入新版 → 刪舊版」，每個步驟 `-ErrorAction Stop`；開頭清除 `.staging-*`／`.old-*`。
  - 驗證：程式執行中打包 → 中止並提示、舊版不動；關閉後打包 → 成功，dist 只剩 SmartPluginAssistant，exe 時間為新建置，且不含已刪除的 `brand.mark`。
