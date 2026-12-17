# 前後端分離檢查

- 2026-11-11 檢查並補強（6c5a138），2026-12-17 介面重構後仍成立：
  - `spa-desktop` 只相依 `spa-app` 與 UI／平台套件（slint、rfd、open、dirs），不直接引用 `spa-core`、`spa-api` 或 provider。
  - `spa-app`、`spa-core` 沒有任何 slint 引用。
  - 介面只透過 `Controller` 方法送出操作，透過 `UiEvent`（純資料 View Model，含 `Rgba` 圖片）接收狀態。
  - `spa-app/tests/controller.rs` 以 headless 方式跑完主要流程，證明行為不依賴 Slint。
- 當時從 desktop 移到 `spa-app` 的應用規則：匯出預設檔名（`Controller::export_file_name`）、圖片快取上限範圍（`settings::IMAGE_CACHE_MB`，UI 不夾值）、日誌初始化（`logging::init`）。
- 留在 desktop 且判定屬於呈現層或平台整合：表格總寬、拖曳中的寬度預覽（`clamp_width` 由 spa-app 提供）、檔案對話框、開啟資料夾／網址、命令列參數、`--smoke`（只用 Controller 公開方法）、視窗操作。
- 2026-12-17 起主題色不在 Rust 計算，由 `theme.slint` 依 `appearance`／`accent-id` 推導。
