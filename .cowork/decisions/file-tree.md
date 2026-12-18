# 設定檔分頁的資料夾樹（2026-12-18）

使用者在 ABMPT session 提出：設定檔清單以完整路徑平鋪一長串，要改成 `lang ▸`、`plugins ▸ LuckPerms ▸` 這樣的資料夾樹。

## 使用者的決定
- 預設全部收合，只看最上層；重新列出時，正在編輯的檔案所在的資料夾會自動展開。
- 展開狀態存進設定檔（`file_tree_open`，鍵是 `<來源 id>/<實例名稱>`，值是展開的資料夾路徑，路徑相對於實例資料夾）。

## 做法
- 服務的 `file_list` 不變；worker 照舊把可編輯的檔案交給 UI（`file-entries`），樹在 UI 執行緒用 `view::file_tree` 依展開集合組出來（`rebuild-files`），點資料夾呼叫 `toggle-folder` 後存檔並重組，不再呼叫服務。
- 資料夾在前、檔案在後，各自不分大小寫排序；資料夾的大小欄顯示底下有幾個檔案。收合資料夾時，連同裡面子資料夾的展開狀態一起清掉。
- 在上方輸入資料夾列出時，樹從那個資料夾開始，但存的路徑仍相對於實例，所以換資料夾列出也記得。用的是列出當時的資料夾，之後改輸入框不影響。
- 箭頭用 Path 畫（和左邊來源清單同一個形狀）：▸▾ 字元在 Noto Sans TC 沒有字形，會顯示成方框。

## 服務端遮蔽變更（ABMPT feat/wider-masking 91c8efc，已合併進 ABMPT main）
- SSH 通道的 file_read 等不再遮蔽，`# [abmpt]` 說明行也不會出現。GUI 的 `strip_read_note` 只在第一行同時有 `# [abmpt] ` 與 `__ABMPT_REDACTED__` 時才拿掉，對新服務不會誤刪，保留給舊服務。
- 編輯器下方的提示改成「儲存時會備份舊版。較舊的服務才會顯示 __ABMPT_REDACTED__……」。

## 驗證
- `cargo test` 29 項通過（新增 `file_tree_folds_folders`），clippy（含 `--features capture`）無警告。
- 本機 ABMPT（只綁 127.0.0.1，暫存資料夾，手寫的假實例，沒有啟動 Minecraft）：最上層收合、依序展開 plugins／LuckPerms／lang、收合 plugins 後只剩 lang 存在設定檔；重開 GUI 後 lang 仍展開。
