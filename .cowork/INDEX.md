# .cowork 索引

| 檔案 | 摘要 | 關鍵字 |
|------|------|--------|
| `decisions/repo-split.md` | 從 ABMPT-MCP 的 gui/ 拆出成獨立 repo（2026-12-17）：subtree split 保留歷史、素材與文件另外複製、服務端測試改為選用；多來源（多個 ABMPT＋TestDummy）方向與 TestDummy 管理通道的協調 | repo split, subtree, multi-source, testdummy, admin channel, ml-kem |
| `decisions/gui.md` | （連線部分已由 gui-ssh.md 取代）桌面 GUI 第一版（Slint，獨立 Cargo 專案）：instance_stats、Folia 區域 TPS、RCON 狀態快取 10 秒、GUI 輪詢不寫稽核、樹狀列表、本機 Cargo 輸出目錄（.cargo/ 不進 Git）、設定檔 ~/.config/abmpt-gui、Skia、字型與圖示素材；當時的 HTTPS + token 連線與 DPAPI 已移除 | gui, slint, desktop, stats, tps, audit, rcon cache, target-dir, cargo config, preferences, skia, font, icon, assets |
| `decisions/gui-ssh.md` | 桌面 GUI 改走 SSH（已合併 main）：服務內 russh、只用 ML-KEM、管理金鑰（setup.sh 管理）、TOFU、token 工具只在 SSH 通道、稽核身分 ssh:<註解>；移除 TUI；setup.sh 改 whiptail；無邊框主視窗、設定（後改為主視窗內以標題列分頁切換的設定頁）、中英雙語。之後追加：主控台捲動不再彈跳、常駐並排捲軸；插件上傳／移除／退回與設定檔編輯（abmpt-upload、file_read 說明行修正）；建立／刪除實例、重置世界（不備份、輸入名稱確認）、核心 jar 頁、下載（abmpt-download）、server.properties 表單 | ssh, russh, ml-kem, admin keys, tofu, token tools, whiptail, setup.sh, compose overlay, settings window, i18n, plugin upload, abmpt-upload, config editor, redacted note, world reset, instance create, instance delete, core jar, abmpt-download, server.properties, combobox, settings page, view tabs, log scroll, scroll bar |
| `decisions/gui-i18n.md` | GUI 翻譯改為 MISF 式 JSON（locales/zh-tw.json、en-us.json）與 `群組.名稱` key、具名參數；Slint global T（get／format）、保留跟隨系統、文字不改；與 MISF 的差異、轉換時的問題與驗證 | i18n, translation, json, locales, misf, slint global, T.get, T.format, named placeholders |
