# TestDummy 來源（feat/testdummy-source，2026-12-17）

ABMPT-GUI 可以連 ABMPT-TestDummy 的管理通道，列出 bot、讀 bot 日誌、移除 bot。規格以 TestDummy 的 commit 388142c（`docs/ADMIN-SSH.md`）為準；帳號池工具 TestDummy 還沒做，GUI 也不做。

## 決定
- 連線沿用同一套 SSH 用戶端（只用 ML-KEM、AEAD、TOFU 主機金鑰），只換子系統：`ssh::Service` 決定 `abmpt-mcp` 或 `testdummy-admin`。沒有放寬任何安全規則。
- TestDummy 額外確認 `serverInfo.name == "ABMPT-TestDummy"`；ABMPT 不檢查名稱（舊版名稱不同）。
- 送出子系統請求後等服務回覆：被拒絕時回報「服務拒絕了 … 通道」，類型或埠號選錯時立刻知道，不用等 15 秒逾時。ABMPT 服務會回覆成功，已實測照常連線。
- 預設埠：TestDummy 3401、ABMPT 3302；切換類型時，若埠號是另一種的預設值就跟著換。
- worker 不另建結構：bot 放進 `Src.list`（補上 `name` 欄位），`maxBots` 等放進 `Src.stats`，選取鍵同樣是 `<來源 id>/<名稱>`。`Src.abmpt` 決定讀 `instance_list`／`instance_stats` 或 `bot-list`。
- bot 日誌用 `bot-log` 的 `lastId` 增量讀取（`State.bot_cursor`），只加新行，最多保留 2000 行；`lastId` 變小視為同名新 bot，日誌重來。`[event]` 行用警告色。
- bot 的詳細畫面是獨立區塊（資訊、日誌、移除），不顯示實例的分頁、操作與主控台；移除用一般確認視窗（不用輸入名稱，因為 bot 隨時可由 AI 重建、沒有資料遺失的問題）。
- 設定頁 TestDummy 來源只有「連線」分頁；說明文字與「金鑰被拒」訊息改指 TestDummy 的 setup 第 4 步。

## 分頁（2026-12-17 追加）
- 使用者要求把「實例」分頁拆成「ABMPT」與「ABMPT TestDummy」兩個，各自只列自己類型的來源。`WindowCtl.view`：0 ABMPT、1 設定、2 TestDummy（保留 1 給設定，舊的程式碼不用改）。
- worker 產生兩份清單（`instances`、`bot-rows`），Slint 依分頁挑一份；TestDummy 分頁不顯示玩家／CPU／記憶體／TPS 欄與「新增實例…」，名稱欄加寬以顯示狀態與伺服器。
- 選取只有一個：另一種類型被選取時，這個分頁顯示「請選擇…」提示，但不清掉選取，ABMPT 實例的未儲存編輯切回來仍在；在 TestDummy 分頁點 bot 時照原本流程詢問是否放棄編輯。
- 驗證：capture 截 ABMPT 分頁（只有 ABMPT 來源）、TestDummy 分頁（bot 與類型選錯的來源）、選取 bot 後的 ABMPT 分頁（顯示提示）。

## 驗證
- `cargo test` 27 項通過（新增 bot 清單與日誌解析測試）、`cargo clippy --all-targets --features capture` 無警告。
- 本機實測（暫時金鑰與資料夾，都只綁本機位址）：TestDummy（它的 dist，未改它的檔案）＋ Paper 26.2 ＋ ViaVersion／ViaBackwards，bot 以 26.1 連線；另跑一個 ABMPT 服務。用 capture 確認：
  - bot 清單、狀態、bot 數／上限、詳細資料與日誌；
  - GUI 開著時 bot 新收到的訊息接在後面，編號連續、沒有重複；
  - 移除 bot 後清單更新、狀態列顯示已移除；
  - ABMPT 來源照常連線（等待子系統回覆的改動沒有影響）；
  - 類型選錯（ABMPT 類型連 TestDummy 埠、TestDummy 類型連 ABMPT 埠）都立即顯示「服務拒絕了 … 通道」。
- 沒有實測：加密金鑰的密語、`WrongService`（需要一個接受 `testdummy-admin` 但名稱不同的服務）。
