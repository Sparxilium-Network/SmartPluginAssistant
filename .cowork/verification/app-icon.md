# 應用程式圖示驗證

- 2026-11-11：`System.Drawing.Icon.ExtractAssociatedIcon` 取出 debug exe 圖示，畫面為草方塊加拼圖（32×32），確認 exe 資源已嵌入。
- 2026-11-11：實際啟動程式（隔離 `--data-dir`），WM_GETICON ICON_SMALL 取得 256×256 圖示，內容正確；ICON_BIG 為 0，工作列使用 exe 內嵌圖示。
- 2026-12-18：換新圖示後 `build.ps1` 全部通過（fmt、Clippy、測試、release、smoke）；從 `dist/SmartPluginAssistant/SmartPluginAssistant.exe` 取出 32×32 圖示，確認為新設計。視窗圖示同一來源由 build.rs 產生，這次未再以 WM_GETICON 檢查。
- 未驗證：Linux 視窗圖示實際顯示。
