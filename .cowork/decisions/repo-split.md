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

## 多來源（feat/multi-source）
- 設定檔 `sources[]`：id、name、kind（abmpt｜testdummy）、host、port、key_path、visible。舊版單一位址讀入後轉成名為「ABMPT」的來源，舊欄位不再寫出。
- 主畫面：依來源分組的樹狀清單（來源列可收合，顯示連線燈號與主機資訊或失敗原因）；標題列顯示「來源 x/y 已連線」。
- 設定頁：「來源」頁左欄列出來源與顯示勾選，右邊分頁「連線／AI token／核心 jar」（後兩者只在 ABMPT-MCP 來源）。新增實例視窗可選來源。
- 密語：連線時跳出視窗詢問，依金鑰檔記在記憶體到關閉程式，不存檔。
- TestDummy 類型當時只能存設定、不能連線（之後在 feat/testdummy-source 實作連線，見 testdummy-source.md）。
- 驗證：單元測試 26 項通過、clippy（含 capture）無警告。本機跑兩個 ABMPT 服務（127.0.0.1:3399、:3398，暫時金鑰），capture 截圖確認：兩個來源同時連線、無法連線的來源顯示原因、TestDummy 顯示「尚未支援」、隱藏的來源不列出、收合、加密金鑰跳出密語視窗。
- 未驗證：手動輸入密語後連線、勾選／取消顯示、有實例（含代理樹）時的列表、跨來源建立實例。

## 改用 SHA-256 物件格式（2026-12-17）
- GitHub 上的 ABMPT-GUI repo 建立時是 SHA-256 格式（內有一個 Initial commit，只放 LICENSE），本機是 SHA-1，無法 fetch／push。使用者選擇把本機轉成 SHA-256。
- 做法：`git fast-export --all` 匯出，把唯一的根 commit 接到遠端的 Initial commit 後面，再 `git fast-import` 到 `--object-format=sha256` 的新 repo；所有 commit 的作者、時間、訊息與檔案內容逐一比對一致，只有早期 commit 多了遠端那份 LICENSE（與本機 LICENSE 文字相同，只差換行與空白）。push 會是快轉，不需要 force。
- 所有 commit hash 都變了；文件標頭的「Base commit」已換成新 hash。舊 hash 對照：a1d2124→ee791f4、e8561e2→afb1cad、adb0747→9b85a80、faf1b22→d5c494a、073d8d9→782f952。其他 repo（ABMPT-MCP、TestDummy）筆記裡提到本 repo 的舊 hash 時，以這份對照為準。
- 轉換前的 SHA-1 repo 完整備份在本機，留給使用者確認後刪除。
