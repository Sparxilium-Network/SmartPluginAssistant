# 後續候選

- 使用者需要時加回 Sol 的 SpiGet provider。
- Windows 執行檔版本資訊（圖示已完成）。
- 介面重構後續：原生視窗逐項手動操作檢查；確認三平台 CI 以 Skia 建置通過。
- CI 加入 cargo-deny（授權與安全公告檢查，需撰寫 deny.toml），比照 MISF-Management-Terminal。
- 調查新 CI 流程 macOS 工作逾時（run 43071677036），修好後才會有自動 Pre-release。
