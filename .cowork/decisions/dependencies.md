# 相依套件版本

## 2026-12-18：全部升到最新
- 使用者要求檢查相依套件是否最新。`cargo update` 套用所有相容更新（111 個套件），並升級有新大版本的直接相依：

| 套件 | 原本 | 現在 | 需要改的程式 |
|------|------|------|--------------|
| ureq | 2.12 | 3.6 | HTTP 傳輸、下載、圖片快取（見下） |
| zip | 2.6 | 9.9 | 只有一個測試（`file_names()` 改回傳 `Result`） |
| rusqlite | 0.41 | 0.44 | 無 |
| sha2／sha1 | 0.10 | 0.11 | 無 |
| rfd | 0.15 | 0.18 | 無 |
| dirs | 6 | 7 | 無 |

- 其餘直接相依（serde、serde_json、thiserror、log、url、hex、uuid、chrono、tempfile、image、simplelog、slint、open、winresource）已是最新的大版本。
- `prettyplease` 仍固定在 0.3.0（原因見 `decisions/ui-architecture.md`），`cargo update` 不會動它。
- CI 用的 action（checkout v7.0.1、upload-artifact v7.0.2、download-artifact v8.0.2）以 commit SHA 固定，查過仍是各自的最新版。

## ureq 3 的行為差異與處理
- 所有 agent 改由 `spa_api::http::agent(connect, total)` 建立，設定集中一處。
- ureq 3 預設會從環境變數讀取 proxy；ureq 2 不會。為維持原行為，明確設 `proxy(None)`。要支援 proxy 需另行決定（會改變連線經過的對象）。
- `max_redirects(0)`：不自動轉址且照常回傳 3xx 回應，下載仍由自己的迴圈逐次驗證（最多 5 次、不可從 HTTPS 降級）。
- `http_status_as_error(false)`：4xx／5xx 以回應回傳，由呼叫端檢查狀態碼，錯誤訊息與原本相同。
- gzip 透明解壓時 ureq 3 會移除 `Content-Encoding` 與 `Content-Length` 標頭（讀過 3.6.0 原始碼確認），與下載的「宣告長度只在未編碼時比對」邏輯相容。
- `into_reader()` 沒有內建大小上限，仍由呼叫端以 `take` 限制（API 8 MiB、圖片 4 MiB、下載 256 MiB）。
