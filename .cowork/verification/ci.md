# GitHub Actions CI

- 工作流程：2026-11-12 起為 `.github/workflows/build-prerelease.yml`（見 `decisions/ci-prerelease.md`）；以下 2026-11-08～11 的紀錄是舊的 `build.yml`。
- 2026-11-08（run 42402544622，commit 6891dcc）：Windows、Ubuntu 通過；macOS `settings::tests::missing_fields_gain_defaults_and_round_trip` 失敗，`Symbolic link rejected: /var`。原因見 `decisions/symlink-path-policy.md`。
- 修正 cd8b770：測試改用 `temp_dir()`；`rejects_symlinks` 因此真正測到測試建立的連結（原本在 macOS 是被 `/var` 擋下的假通過）。
- 2026-11-11：cd8b770（run 42421944518）與 6c5a138（run 43026191230）三平台全部通過，macOS 修正確認有效。
- 2026-11-12 本機驗證新流程：`--locked` 的 build.ps1 檢查、測試、建置、smoke 通過（替換步驟因使用者正開著 dist 程式而依設計中止）；Windows zip 與 tar.gz 封存步驟在 scratchpad 實測，內容為 `SmartPluginAssistant/`（exe、LICENSE、README、docs），`sha256sum --check` 通過。
- 2026-11-11 新 workflow 第一次執行（run 43071677036，commit 7984f0f）：Windows（10 分 45 秒）與 Linux（8 分 31 秒，含 xvfb smoke）通過；macOS 執行滿 1 小時上限被取消，publish 因此未執行，沒有產生 Pre-release。原因尚未調查（2026-12-18 才查到這個結果）；推測是 macOS 上 smoke 建立視窗或錯誤對話框卡住，未證實。
- 沒有 actionlint 可用，YAML 只人工檢查。
- 2026-12-17：介面改用 Skia renderer，Linux 安裝步驟增加 clang、freetype、X11、GL／EGL、Wayland 等開發套件（4c84528）。只在本機 Windows 以 build.ps1 驗證；三平台的 Skia 建置與 xvfb 下的 smoke 尚未在 GitHub 上執行（未 push）。
- 2026-12-18：使用者決定不做 macOS，workflow 移除該平台；macOS 逾時不再調查。移除後的 workflow 尚未在 GitHub 上執行。
