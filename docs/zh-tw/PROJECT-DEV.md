# 開發說明

> 最後修改：2026-12-18 ｜ 基於 commit：`d30e5c0`

[English](../PROJECT-DEV.md) ｜ 繁體中文

另見：[桌面 GUI](GUI.md)。服務端（MCP 工具、SSH subsystem、管理金鑰）的說明在 [ABMPT-MCP](https://github.com/Sparxilium-Network/ABMPT-MCP/blob/main/docs/zh-tw/PROJECT-DEV.md)。

文件分兩種語言：英文在 `README.md` 與 `docs/*.md`，繁體中文在 `README.zh-TW.md` 與 `docs/zh-tw/*.md`，兩邊要一起改。

## 歷史

這個 repo 是用 `git subtree split` 從 ABMPT-MCP 的 `gui/` 資料夾拆出來的，保留了 GUI 檔案的歷史。素材（圖示、字型）、文件與筆記另外用一個 commit 複製過來。

## 模組

- `src/ssh.rs`：russh 用戶端，演算法與服務相同；`Handler::check_server_key` 記下指紋並與已信任的比對，`connect` 依結果回傳 `UnknownHost`／`HostKeyChanged`。之後依來源的 `Service` 開子系統（`abmpt-mcp`，ABMPT-TestDummy 則是 `testdummy-admin`），等服務回覆（被拒絕時回傳 `SubsystemRefused`，類型選錯的來源會立刻失敗，不會等到逾時），再以 rmcp client（`transport-async-rw`）呼叫工具；TestDummy 另外確認 `serverInfo.name` 是 `ABMPT-TestDummy`（否則回傳 `WrongService`）。`Handle::upload` 在同一條連線另開 `abmpt-upload` channel 傳送 jar；`Handle::download` 開 `abmpt-download` channel，先寫到 `<目的檔>.part`，收齊標頭宣告的位元組數才改名，否則回報中斷。`scan_keys`／`inspect_key` 不解密就讀出私鑰的公開資訊；加密的私鑰沒有註解，改讀同名 `.pub`。
- `src/main.rs`：Slint 事件迴圈在主執行緒；另一個執行緒跑 tokio，`worker` 為每個來源保留一個 `Src`（各自的連線、`attempt` 編號、實例清單、統計與圖表歷史）。每 3 秒讀每個已連線來源的 `instance_list`、`instance_stats`，以及選取實例的 `logs_tail`、`plugin_list`，結果整理成一般資料後以 `slint::invoke_from_event_loop` 寫進主視窗（Model 只能在 UI 執行緒建立）。`tree_rows` 每個分頁各產生一份清單（ABMPT-MCP 來源放進 `instances`，TestDummy 來源放進 `bot-rows`）；`WindowCtl.view` 0 是 ABMPT、1 是設定、2 是 TestDummy。實例以 `<來源 id>/<名稱>` 為鍵（名稱不會含 `/`）；過期的 attempt、非目前管理來源或非目前選取的結果都丟棄。`Cmd::Sources` 把設定的來源交給 worker；隱藏或刪除來源會結束它的連線。TestDummy 來源（`Src.abmpt == false`）改讀 `bot-list`：bot 放進 `list` 並把 `name` 設成 bot 名稱，因此沿用同樣的鍵與選取方式；`maxBots`／`idleTimeoutMinutes` 放在 `stats`。選取 bot 時，`read_bot_log` 從 `State.bot_cursor`（上次的 `lastId`）呼叫 `bot-log`，只加上新的行（最多 2000 行）；`lastId` 變小表示同名的新 bot，日誌從頭開始。對 bot 執行 `Cmd::Delete` 會呼叫 `bot-remove`。
- `src/settings_ui.rs`：設定頁（來源清單與其連線／AI token／核心 jar 分頁、偏好設定、關於）的回呼與密語詢問視窗。輸入過的密語依金鑰檔存在記憶體到程式結束、不存檔；等待詢問的來源排隊，同一把金鑰回答一次後其他來源一起連線；設定頁的狀態是 Slint global `SettingsState`，以 `ui.global::<SettingsState>()` 存取，在 UI 執行緒；設定檔與已信任的指紋也只在 UI 執行緒修改。
- `src/window.rs`：無邊框主視窗的拖曳、縮放、最大化與 Windows 11 圓角（`slint::winit_030`，做法同 WHAT Plus）。
- `src/view.rs`：JSON 轉成列表列、資訊欄、圖表路徑（120 × 100 的 SVG path，最新的點在右邊），以及 TestDummy 的部分（`split_bot_list`、`parse_bot_log`、`bot_rows`、`bot_facts`）；有單元測試。
- `src/i18n.rs` 與 `locales/zh-tw.json`、`locales/en-us.json`（做法同 MISF）：key 為 `群組.名稱`（例如 `conn.connected`、`confirm.stop`），參數用具名的 `{name}`。`.slint` 用 `theme.slint` 的 global `T`：`T.get("key")`，有參數時 `T.format("key", ["name", 值, …])`（名稱與值交錯）；`T` 的 `lookup`／`lookup-format` 由 `settings_ui::install_text` 接到 Rust，`T.language` 改變時所有文字重新求值，所以切換語言立即生效。Rust 用 `tr("key")`、`trf("key", &[("name", &值)])`。找不到的 key 先退回 zh-TW，再顯示 key 本身。語言設定仍是 `system`／`zh-TW`／`en`，`system` 依系統語言決定。新增文字時兩個 JSON 都要加；測試檢查兩邊 key 相同、不為空、參數名稱相同，原始碼中出現的 `"群組.名稱"` 都有翻譯，且每個 key 都有用到。不再使用 Slint 的 `@tr` 與 bundled translations。
- `ui/`：`app.slint`（主視窗）、`title_bar.slint`（含「實例／設定」分頁）、`settings.slint`（主視窗內的設定頁 `SettingsPage`）、`scroll_bar.slint`（常駐並排捲軸 `SideScrollBar`，ListView／ScrollView 都關掉內建捲軸改用它）、`theme.slint`。`LogView` 只在 `pinned`（勾選跟隨日誌且停在最底）時，於內容改變後捲到最底。它是一個可選取的 `StyledText`：`view::log_markdown` 每行一個段落，用 `<font color>` 上色，ASCII 標點以反斜線跳脫、行首空白改成不斷行空格，讓文字照原樣顯示。`mouse-drag-pan-enabled: false` 讓滑鼠拖曳不會捲動；因為選取位置無法讀取或移動，有選取時新內容會先保留不顯示。主控台指令是 `view::CmdBlock`，由 `view::merge_log` 放進 log，位置在送出當時最後一行之後；圖表的 `Path` 要設 `fit: fill`。
- 設定檔：`~/.config/abmpt-gui/config.json`（`ABMPT_GUI_CONFIG` 可覆寫），不含任何秘密：私鑰只存路徑，密語不存。
- 插件與設定檔：上傳後呼叫 `plugin_deploy`（`restart=false`），移除與退回也不重啟。設定檔分頁用 `file_list`（depth 5，只留可編輯的副檔名）、`file_read`、`file_write`；載入時去掉 `file_read` 加在最上面的 `# [abmpt]` 說明行（`view::strip_read_note`），編輯器內容只在載入新檔時由 Rust 寫入，避免輪詢蓋掉使用者正在打的字。
- 實例管理：建立（`instance_create`）、重置世界（`world_reset`，`confirm=true`，不備份）、刪除（`instance_delete`）都用 `DialogFrame` 對話框，要輸入實例名稱才能按確定；核心 jar 頁用 `core_jar_list`／`core_jar_import`／`core_jar_delete`，「從 PaperMC 下載」用 `core_jar_versions`（第一次進入頁面才讀）與 `core_jar_download`；新增實例的 Java 下拉送出 `java`（自動時不送）。`server.properties` 分頁：`view::prop_rows` 依 `properties_get` 的 `settable[].type`（`boolean`、`one of: …`、`integer LO..HI`、其他）產生勾選框、下拉、輸入框；只送出改過的欄位（`properties_set`，`restart=false`），成功後重新讀取。下拉選單的值不在選項中時（未設定為空字串）會補進選項第一項，否則 Fluent ComboBox 會警告並清掉選取。ComboBox 只綁 `current-index`，名稱用 `model[index]` 取，同時綁 `current-value` 在開啟時也會出現同樣的警告。
- 截圖：`cargo build --features capture` 後以 `ABMPT_GUI_CAPTURE=<資料夾>` 執行，會存下 ABMPT 與 ABMPT TestDummy 分頁及設定頁各頁的 PNG 後結束。另可加 `ABMPT_GUI_CAPTURE_SELECT=<實例>`（選取並截各分頁；會在主控台送 `list`，或 `_COMMAND` 指定的指令）、`_ACTION=restart|stop|start`、`_BOT=<bot>`（選取 TestDummy 的 bot，截它、移除確認視窗，以及這時的 ABMPT 分頁；加 `_BOT_REMOVE=1` 會真的移除）、`_TOKEN=<名稱>`（建立再撤銷）、`_ACCOUNTS=<TestDummy 來源 id>`（截它的帳號池、移除確認，以及只用來看版面的假「等待登入」與「登入失敗」；加 `_ACCOUNT_REMOVE=<Minecraft 名稱>` 會真的移除該帳號）、`_PLUGIN=<jar 路徑>`（上傳兩次、退回、移除）、`_EDIT=<檔案路徑>`（開啟、修改、儲存）、`_TREE=<資料夾>,<資料夾>`（列出整個實例、依序展開設定檔樹的這些資料夾，再收合第一個）、`_CONSOLE=1`（只用來看版面的假主控台內容，含 ANSI 與 `§` 顏色，淺色與深色各一張）、`_COLORS=<檔案路徑>,<檔案路徑>`（依序開啟設定檔，截有語法顏色、有游標、有選取、修改後、無顏色與深色主題的畫面）、`_ADMIN=<新實例名稱>`（建立、`server.properties` 存不合法值與合法值、重置世界、下載檔案與 `plugins` 資料夾、刪除；搭配 `_ADMIN_CORE=<核心 jar 名稱>`，可加 `_CORE=<jar 路徑>` 先在設定頁上傳該核心、`_DOWNLOAD=<資料夾>` 指定下載位置，兩者都會略過檔案對話框）。對執行中的服務做端對端測試：`ABMPT_E2E_HOST`、`ABMPT_E2E_PORT`、`ABMPT_E2E_KEY` 後執行 `cargo test -- --ignored live_service`。


## 開發

```sh
cargo test
cargo clippy --all-targets --features capture
```

`property_descriptions_match_the_service` 會檢查服務能設定的每個 `server.properties` 參數都有說明、而且沒有多餘的。它需要 ABMPT-MCP 的原始碼，預設略過：

```sh
ABMPT_SERVICE_DIR=<ABMPT-MCP 路徑> cargo test -- --ignored property_descriptions
```

建置輸出在 `target/`。要放到其他磁碟，加一個 `.cargo/config.toml`：

```toml
[build]
target-dir = "D:/cargo-target/abmpt-gui"
```

`.cargo/` 已列在 `.gitignore`：這是個人設定，不進 Git。
