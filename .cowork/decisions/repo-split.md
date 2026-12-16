# GUI 拆成獨立 repo

2026-12-17

## 決定
- 使用者決定 GUI 與各服務「看起來是同一個、背後各連各的」：GUI 對每個來源各開一條獨立連線，ABMPT 不轉接其他服務。
- GUI 從 ABMPT-MCP 的 `gui/` 拆出成本 repo。
- 設定分頁要能同時管理多個來源（例如 3 個 ABMPT-MCP 加 5 個 TestDummy），並可設定要顯示哪些來源。

## 拆分方式
- `git subtree split --prefix=gui`，保留 GUI 檔案的 19 個 commit；commit 雜湊與 ABMPT-MCP 不同。
- 另一個 commit 複製：`assets/icons`（abmpt.ico、abmpt-256.png）、`assets/fonts`（Noto Sans TC 可變字重與 OFL.txt）、LICENSE（AGPL-3.0-only）、GUI 相關的 .cowork 筆記（gui.md、gui-ssh.md、gui-i18n.md，內容仍是在 ABMPT-MCP 時的紀錄，路徑 `gui/...` 指的是現在的 repo 根目錄）、docs（GUI.md、PROJECT-DEV.md 的 GUI 部分，雙語）。
- 素材路徑由 `../../assets` 改為 `../assets`（ui/）、`assets/`（build.rs）。
- `i18n::property_descriptions_match_the_service` 原本 `include_str!` 服務的 `src/instance/properties.rs`，拆分後改為讀 `ABMPT_SERVICE_DIR` 並標 `#[ignore]`；本機對 ABMPT-MCP 原始碼執行通過。
- 一般 `cargo test`：25 通過、2 略過。

## 與 TestDummy 的協調（2026-12-17）
- TestDummy 管理通道暫定：SSH，只接受 subsystem `testdummy-admin`，上面跑 MCP JSON-RPC；安全規則與 ABMPT 相同（只開 mlkem768x25519-sha256、用戶端金鑰只收 Ed25519／ECDSA P-384、P-521、拒絕 shell／exec／轉發）。
- ML-KEM 實作方式（ssh2 未發佈的 master，或 sidecar 跑 OpenSSH 10.x）與是否開新埠，由使用者決定，TestDummy 那邊處理。
- 版本判斷：initialize 的 serverInfo（name: ABMPT-TestDummy）與 tools/list。
- 管理工具初稿：account-list、account-add（裝置代碼流程）、account-status、account-remove、bot-list、bot-remove、bot-log。裝置代碼只經管理通道，AI 用的 HTTP MCP 沒有帳號工具。
- 本 repo 先做多個 ABMPT 來源，TestDummy 類型只保留介面位置，等對方定案的 schema。
