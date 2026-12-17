# 介面與內部架構重構

## 2026-12-17
- 使用者要求大規模重構 UI/UX 與內部架構，視覺與結構參考同組織的兩個 Slint 桌面專案（MISF-Management-Terminal、ABMPT-GUI），其餘由 Agent 決定。
- 採用的設計：
  - 無邊框視窗加自繪標題列：圖示、三個畫面分頁（已安裝插件／探索插件／設定）、拖曳區、視窗按鈕；四邊四角可拖曳縮放；Windows 11 圓角。
  - 深藍側欄放實例清單；設定從對話框改為視窗內的畫面，沿用原本的分頁與即時儲存。
  - 主題增加「跟隨系統」（新預設值）；顏色全部在 `theme.slint` 由 `appearance` 與 `accent-id` 推導，Rust 不再逐一設定顏色。
  - 已安裝插件：勾選後摘要列換成選取項目的操作列，平時工具列只留篩選、檢查更新、全部更新、本機插件、匯出。
  - 內嵌 Noto Sans TC（OFL 1.1），各平台字型一致；授權檔隨套件放在 `licenses/`。
- 結構：
  - Slint 依區域分檔，每區一個 global（`Shell`、`Dialogs`、`WindowChrome`、`InstancesState`、`LibraryState`、`MarketState`、`SettingsState`、`InstanceDialogState`），`MainWindow` 不再有業務屬性。
  - `spa-desktop/src` 拆成 `main.rs`（啟動）、`window.rs`（視窗操作）、`ui/`（每區一個模組，`apply` 分派 `UiEvent`、`wire` 接回呼）。
  - `spa-app` 的 `controller.rs`（約 1500 行）拆成 `controller/` 下 7 個檔案，公開 API 不變。
  - View Model 變更：`SettingsVm.dark` → `theme`；`UiEvent::Appearance { theme, accent }`；`LibraryVm` 增加 `directory`、`update_count`。
- 繪製改用 Skia renderer（參考專案相同），離線擷取仍用軟體 renderer。理由：無邊框視窗、圓角與內嵌可變字型在 Skia 下品質較好。代價：執行檔變大、建置需要 clang 並下載預編譯 Skia、Linux 需要更多系統套件。
- Slint 升到 1.19；`prettyplease` 固定在 0.3.0，否則 bindgen 0.73 與 syn 3 編譯失敗。
- wgpu 的記錄訊息在日誌中過濾（啟動時的效能警告與本程式無關）。
- Slint 注意事項：自訂元件不能宣告名為 `color`、`row` 的屬性（與內建屬性衝突）；global 的回呼不能叫 `import`、`export`。
