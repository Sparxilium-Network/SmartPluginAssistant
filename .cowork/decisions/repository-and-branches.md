# 儲存庫與分支

- 2026-11-08：目標儲存庫 `https://github.com/Sparxilium-Network/SmartPluginAssistant.git`。
- 名稱維持 SmartPluginAssistant（不加 -Rust）；文件說明本專案是 Smart Plugin Assistant 的完全 Rust 重寫版。
- 遠端原 `main`（JavaFX 版）以 GitHub 分支改名移到 `javafx`，Rust 版推送為新的 `main`。Git 操作由使用者自行執行。
- 兩個分支沒有共同歷史，無法互相開 PR，屬預期。
- HTTP User-Agent 為 `SmartPluginAssistant/<版本> (Sparxilium)`（2026-12-18 起由 `CARGO_PKG_VERSION` 產生，原為固定 `0.1`）；`Cargo.toml` 的 `repository` 指向目標儲存庫。
- Agent 不主動 push（工作規範第 6 章）。
- 2026-12-18：使用者要求把遠端原本的 `main`（7984f0f，版本 0.1.0）保留為 `legacy/0.1.0` 分支，目前的 `main` 改為版本 0.2.0 並 push。CI 只在 `main` 與 `v*` tag 觸發，`legacy/0.1.0` 不會發布。未建立 `v0.2.0` tag（使用者未要求）。
