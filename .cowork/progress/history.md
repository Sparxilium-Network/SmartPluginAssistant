# 開發進度

## 2026-10-31：初版
1. 建立 workspace，確認決策（見 `decisions/rust-rewrite-scope.md`）。
2. `spa-api`：provider trait、資料契約、驗證規則、受限 HTTPS 傳輸。
3. `spa-core`：安全路徑、原子寫檔、程序鎖、實例索引、雜湊綁定清單、暫存驗證下載、可回滾的安裝／匯入／停用／移除／辨識、依賴規劃、更新報告、ZIP／腳本匯出、環境清單快取、隔離的圖片快取。
4. Provider：Modrinth（由 Sol 移植）、Hangar（新寫）。
5. `spa-app`：Controller、View Model、事件、繁中／英文翻譯、設定、探索清單、圖片解碼、headless 測試。
6. `spa-desktop`：Slint 介面、`--snapshot`、`--smoke`。依截圖修正：預設 Paper、卡片說明一行、欄位對齊、淺色按鈕對比、Hangar snapshot 頻道視為測試版。
7. 工具：rustfmt（120 欄）、Clippy 無警告、`build.ps1`／`build.sh`、啟動腳本、三平台 CI。

## 2026-11-06
8. SQLite `spa.db` 與存檔格式版本（48dcd21）。
9. 表格「上次更新」「上次檢查」、可自訂欄位（257469f）。
10. 匯出下拉選單與懸浮說明（a834ec5）。

## 2026-11-07 ～ 2026-11-11
11. 文件改繁中並移到 `docs/`，不使用 `AGENTS.md`（1fe507b）。
12. 文件結構規範 v1：入口 `docs/PROJECT-DEV.md`、文件標頭（9c569ba）。
13. 定位為 Smart Plugin Assistant 的完全 Rust 重寫版，User-Agent 去掉 Rust（6891dcc）。
14. macOS CI 測試暫存目錄修正、CI `--no-fail-fast`（cd8b770）。
15. 2026-11-11：依規範 v2 建立 `.cowork/`，`docs/VALIDATION.md`、`docs/PROGRESS.md` 與 MEMORY 中的決策搬入（dce44c0）。
16. 2026-11-11：前後端分離補強：匯出預設檔名、快取上限範圍、日誌初始化移到 spa-app（6c5a138）。
17. 2026-11-11：打包腳本改為最新產物固定在 `dist/SmartPluginAssistant/`，先在暫存目錄通過 smoke 才替換，舊產物改名保留（f5d3c1b）。
18. 2026-11-11：設定視窗改為左側導覽式版面，欄位設定、平台插件模組、關於本程式併入；設定即時儲存（738779c）。
19. 2026-11-11：工作規則：修改程式並驗證後一律執行 build.ps1 打包到 dist（4c217a4）。
20. 2026-11-11：移除表格「欄位」按鈕與右鍵入口；重新整理／匯入 JAR／辨識本機插件合併為「本機插件」下拉選單（d99a89b）。
21. 2026-11-11：dist 只保留最新構建，打包腳本改為取代舊版（ee1093d）。
22. 2026-11-11：使用者提供 `assets/icon.png`，設為應用程式圖示（exe 圖示與視窗圖示）（74f7f8e）。
23. 2026-11-11：移除側欄「S」方塊，設定按鈕縮小移到左上角；關於頁改用應用程式圖示（8707c8e）。
24. 2026-11-12：修正打包替換：dist 程式執行中時改為中止並提示，不再產生巢狀暫存資料夾（4456339）。
25. 2026-11-12：CI 改為 Build and pre-release，main 每次 push 自動發布 Pre-release，命名比照 MISF-Management-Terminal（7984f0f）。
26. 2026-12-17：介面與內部架構重構：無邊框視窗與標題列分頁、設定改為畫面、每區一個 Slint global、Rust 綁定與 Controller 拆檔、Skia renderer、內嵌 Noto Sans TC；預設資料目錄改為 `~/.config/smart-plugin-assistant/` 並自動搬移舊目錄；打包腳本支援自訂 target 目錄（e627571、4c84528）。
27. 2026-12-18：CI 與文件移除 macOS，只做 Windows 與 Linux（dcddea6）。
28. 2026-12-18：相依套件全部升到最新（ureq 3、zip 9、rusqlite 0.44、sha2／sha1 0.11、rfd 0.18、dirs 7 與所有相容更新）（5337ec4）。
29. 2026-12-18：應用程式圖示換成伺服器加拼圖，新增向量原稿 `assets/icon.svg`（9eb2dba）。
30. 2026-12-18：版本升到 0.2.0，User-Agent 改由套件版本產生；遠端舊 `main` 保留為 `legacy/0.1.0`（0e1f4e1）。
31. 2026-12-18：README 與 docs 改為英文／繁體中文雙語（英文為預設，中文在 `README.zh-TW.md`、`docs/zh-tw/`），比照 ABMPT-MCP。
