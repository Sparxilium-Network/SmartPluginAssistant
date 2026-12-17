# CI 自動發布 Pre-release

- 2026-11-12：使用者要求 CI 自動發布，命名與流程參考 `Sparxilium-Network/MISF-Management-Terminal` 的 `build-prerelease.yml`。
- 取代原本的 `build.yml`（每次任何分支 push 都跑、只上傳執行檔）為 `.github/workflows/build-prerelease.yml`。觸發改為 main push、`v*` tag、對 main 的 PR、手動；`javafx` 分支不再跑 Rust CI。
- 命名比照參考：tag `dev-${run_number}.${run_attempt}-${sha7}`；tag 推送時用 tag 名稱；標題 `SmartPluginAssistant <tag> (Pre-release)`；`--prerelease --latest=false`；先建 draft、上傳、再公開；已公開的不覆蓋。
- 平台：windows-x86_64（zip）、linux-x86_64（tar.gz）。2026-12-18 使用者決定不做 macOS（新流程的 macOS 工作逾時，見 `verification/ci.md`），CI、發布說明與 README 都移除。程式碼中與 macOS 有關的處理（測試的 `temp_dir()`）保留，不影響其他平台。
- 打包直接呼叫 build.ps1／build.sh，與本機同一流程（含 smoke）；腳本加 `--locked`。Linux smoke 會建立視窗，用 `xvfb-run --auto-servernum`。2026-12-17 改用 Skia 後 Linux 安裝的套件增加，清單以 workflow 為準。
- 安全：預設 `contents: read`，只有 publish job `contents: write`，只用 `GITHUB_TOKEN`；PR 不發布（fork PR 無寫入權）；`persist-credentials: false`；不用第三方 rust-toolchain／rust-cache action，改 rustup；checkout／upload-artifact／download-artifact 以 commit SHA 固定（與參考專案相同的 SHA）。
- 未採用參考中的 cargo-deny（需另寫 deny.toml），可列為後續。
- 發布說明以繁中寫明 Pre-release、只有 Windows 實際操作過、Linux 只經 CI。
