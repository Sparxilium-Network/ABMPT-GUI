# TestDummy 帳號池畫面（2026-12-17）

TestDummy 加了 Microsoft 帳號池（它的 `docs/ADMIN-SSH.md`「Account pool」），管理工具只在 `testdummy-admin` 通道上：`account-list`、`account-add`、`account-remove`（第一版還有 `account-login` 與別名，後來拿掉，見最後一節）。GUI 端的畫面放在這裡；已合併 main。

## 放的位置
- 設定 › 來源 › TestDummy 來源 › 「帳號池」分頁（page 5），和 ABMPT 來源的 AI token 頁對稱；使用者先前決定「每個來源專屬的管理併到連線清單裡」。
- 切換來源時，若目前的分頁不屬於這種來源（ABMPT 的 token／核心 jar 或 TestDummy 的帳號池），回到連線分頁。
- 服務沒有設定帳號池時，錯誤訊息開頭是 `The account pool is not set up`（前面會帶 `Error: `），GUI 換成一句說明怎麼啟用。

## 登入流程
- `account-add` 回傳裝置代碼後，畫面顯示代碼、複製、在瀏覽器開啟與失效時間（UTC）。
- 有等待中的登入時，worker 每次 refresh（約 3 秒）讀一次 `account-list`，直到沒有 pending 為止；不在設定頁時也繼續，登入完成就停。
- 密碼只在 Microsoft 頁面輸入，GUI 不經手。真的登入要使用者自己操作。

## 開啟連結
- 連結來自服務，所以只開 `https://` 且主機是 microsoft.com、live.com、microsoftonline.com 或其子網域的網址；主機含 `@`、`:`（埠）、空白或控制字元一律拒絕（`view::link_ok`，有測試）。
- Windows 用 `rundll32 url.dll,FileProtocolHandler <url>` 直接啟動，不經 `cmd /c start`，避免 shell 解析 `&` 等字元；macOS `open`、Linux `xdg-open`。
- 沒有加新的相依套件。

## 移除
- 要再按一次確認；有 bot 使用時，確認訊息列出那些 bot（服務會一起移除它們）。等待中的帳號按鈕改叫「取消登入…」，同一個工具。

## 驗證
- `cargo test` 28 項通過（新增連結與帳號列解析測試），`cargo clippy --all-targets`（含 `--features capture`）無警告。
- 第一版本機實測（TestDummy 的 dist，只綁 127.0.0.1，假帳號直接寫進 `accounts.json`，沒有向 Microsoft 要代碼）：
  - 沒設定帳號池：顯示啟用說明，不顯示「帳號池是空的」；
  - 有帳號池：列出 alice、bob（可用、Minecraft 名稱）、移除確認、移除 bob 後服務的 `accounts.json` 只剩 alice；
  - 等待登入的代碼框用 capture 塞的假資料看版面。
- 沒有實測（第一版時）：真的 Microsoft 登入、重新登入、使用中的 bot 欄位與連帶移除（建立綁帳號的 bot 會向 Microsoft 要代碼）。要使用者自己登入一次確認。

## 拿掉別名（2026-12-17 追加）
- TestDummy 依使用者決定拿掉別名（它的 commit 1cee5a9）：帳號以遊戲名稱／UUID 識別；`account-login` 移除，`account-add {}` 不帶參數，登入哪個帳號就加入或更新哪個；`account-list` 改為 `{ accounts, signIns }`，`signIns` 是等待中或失敗的登入（id 為 `signin-…`）；`account-remove { account }` 收名稱、UUID 或登入 id；`bot-list` 的 `account` 改為 UUID。
- GUI 跟著改：拿掉別名輸入，按鈕改「新增帳號（登入）」；表格欄位為名稱、狀態、UUID、使用中的 bot；登入紀錄列在帳號後面，等待中的可「取消登入…」（要確認），失敗的「清除」（不確認，只是紀錄）；「重新登入」就是再呼叫一次 `account-add`。
- 移除一律送 UUID 或登入 id（不送名稱，避免大小寫或改名造成誤刪），成功訊息用翻譯文字帶顯示名稱，不直接顯示服務的英文回覆。
- 驗證：本機新版 TestDummy（新格式假帳號），列表、移除確認、移除 Bob_MC 後服務的 `accounts.json` 只剩 Alice_MC；等待／失敗登入用 capture 假資料看版面。真的 Microsoft 登入仍待使用者操作。
