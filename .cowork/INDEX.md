# .cowork 索引

給 AI 查閱的工作紀錄。先讀本檔，再只開啟相關檔案。規則見 各 Agent 專屬目錄中的工作規範第 5 章。

| 檔案 | 摘要 | 關鍵字 |
|------|------|--------|
| `decisions/rust-rewrite-scope.md` | Rust 重寫的來源、Slint 與前後端分離、平台範圍、資料目錄、預設 Paper | rewrite, slint, provider, modrinth, hangar, data-dir, sol, javafx |
| `decisions/sqlite-storage.md` | SQLite spa.db、存檔格式版本、遷移與備份、Sol JSON 匯入、v2 欄位 | sqlite, schema, migration, backup, user_version |
| `decisions/library-table-and-menus.md` | 表格欄位與自訂、下拉選單、懸浮說明、不用 PopupWindow 的理由、設定即時儲存、open-link 限制 | table, columns, export, tooltip, overlay, slint, settings, about, providers |
| `decisions/ui-architecture.md` | 2026-12 介面重構：無邊框視窗與標題列分頁、每區一個 Slint global、Rust 模組拆分、Skia renderer、內嵌字型 | ui, slint, refactor, global, title-bar, skia, font, theme, controller |
| `decisions/data-directory.md` | 預設資料目錄 ~/.config/smart-plugin-assistant、舊目錄自動搬移、本機 target-dir | data-dir, config, migration, target-dir, cargo |
| `decisions/dependencies.md` | 相依套件升級紀錄、ureq 3 的行為差異（proxy、轉址、狀態碼、gzip）與處理方式 | dependencies, cargo, ureq, zip, rusqlite, upgrade, proxy |
| `decisions/docs-bilingual.md` | README 與 docs 英文／繁中雙語的檔案位置、語言切換、標頭與連結規則 | docs, readme, bilingual, i18n, zh-tw, english |
| `decisions/repository-and-branches.md` | 目標 GitHub 儲存庫、名稱、javafx／main／legacy 分支、User-Agent、不主動 push | github, branch, javafx, main, user-agent, push |
| `decisions/symlink-path-policy.md` | 拒絕路徑中任何符號連結，使用者決定維持；測試用 temp_dir() | symlink, paths, macos, security, tempdir |
| `decisions/ci-prerelease.md` | CI 自動發布 Pre-release：命名 dev-run.attempt-sha、平台、權限與安全設定 | ci, release, prerelease, github-actions, workflow, permissions |
| `decisions/app-icon.md` | 圖示設計與 SVG 原稿、來源 assets/icon.png、build.rs 產生 ico 與視窗圖示、Slint 圖示需編譯期嵌入的原因 | icon, ico, winresource, build.rs, slint |
| `verification/workspace-tests.md` | 最新 fmt／Clippy／測試結果與測試涵蓋範圍 | test, clippy, fmt, coverage |
| `verification/snapshot-walkthroughs.md` | 最新 --snapshot 流程與截圖檢查、build.ps1／--smoke 結果、打包替換的結論 | snapshot, smoke, build, ui, screenshot |
| `verification/ci.md` | GitHub Actions 歷次結果：macOS /var 符號連結修正、舊流程三平台通過、新發布流程 macOS 逾時未發布、之後移除 macOS | ci, github-actions, macos |
| `verification/app-icon.md` | exe 圖示與視窗圖示的實際驗證結果 | icon, verification, windows |
| `verification/unverified.md` | 尚未驗證項目與已知限制 | unverified, limitation, todo |
| `progress/history.md` | 已完成項目與對應 commit | progress, history, commit |
| `progress/backlog.md` | 後續候選工作 | backlog, todo, next |
| `reasoning/frontend-separation.md` | 前後端分離的檢查結論與哪些邏輯留在 desktop | architecture, frontend, backend, controller, spa-desktop |
