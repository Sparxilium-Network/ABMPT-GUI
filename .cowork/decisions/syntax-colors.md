# 設定檔編輯器的語法顏色（2026-12-18）

使用者要求 YAML 與 TOML 有語法高亮（參考圖：key 藍色、`#` 註解灰色、字串另一個顏色，內容混有中文）。範圍包含 `.yml`／`.yaml`、`.toml`、`.properties`（也包含舊版的 `.lang`）。

## 做法

- Slint 的 TextInput 不能替部分文字上色，所以新增 `ui/code_editor.slint`（CodeEditor）取代原本的 TextEdit：
  - TextInput 負責編輯，游標、選取、IME、復原都沿用它的行為。
  - TextInput 底下放一個 StyledText，用同樣的字型（Consolas 12px）畫出同一份文字的彩色版。兩者走同一套 parley 排版，中文 fallback 字型也一樣，所以每個字都疊在同一個位置。
  - 顯示顏色時，TextInput 的文字色設為 `#00000001`。不能用完全透明：Slint 遇到透明文字色會整個跳過 TextInput 的繪製，連選取反白都不畫。
  - 游標是 TextInput 用文字色畫的，所以跟著變成看不見；改由 CodeEditor 依 `cursor-position-changed` 自己畫，530ms 閃爍。
- 只有當 `colored-source` 等於目前的文字、而且沒有 IME 組字中時才顯示顏色。打字時先顯示 TextInput 自己的無色文字；停手 150ms（超過 64 KB 的檔案為 400ms）後，`src/highlight.rs` 在背景執行緒把文字轉成 markdown 並解析成 StyledText，再交回 UI 執行緒。結果回來時如果文字已經又改了，就丟掉。
- 開啟檔案時，64 KB 以內直接在 UI 執行緒上色（幾 ms），不用先看到無色再等計時器；更大的檔案照樣交給計時器。
- 深淺色依 Fluent 的背景色（`#1C1C1C` 為深色）判斷，因為「跟隨系統」時 `Palette.color-scheme` 是 `unknown`。
- 列出、開啟、儲存檔案與下載不會觸發整輪刷新（所有來源的實例清單、統計與選取實例的 log），否則開檔的回覆要等刷新跑完才顯示，連線較慢時延遲很明顯。
- `src/highlight.rs` 逐行切 span，行與行之間只帶少量狀態：YAML 區塊字串 `|`／`>`、TOML `"""`／`'''` 多行字串、properties 的反斜線續行。每個 span 都經過 `view::escape_markdown_into` 轉義：ASCII 標點加反斜線，行首空白改成不斷行空白，空行補一個不斷行空白，所以 markdown 不會吃掉縮排，也不會把內容當成語法。
- 深色、淺色各一套顏色；切換主題時重新著色（`dark-colors` 屬性）。
- 右鍵選單改用自己的翻譯 key：`editor.undo`／`redo`／`cut`／`paste`，複製與全選沿用 `console.*`。Fluent 版的 TextEdit 用的是 `@tr`，只有英文。

## 限制與量測

- 服務端讀檔上限是 512 KB（不是 1 MB）。在 release 版量到：
  - 520 KB 的 YAML 每按一鍵，TextInput 重排要約 200 ms。原本的 TextEdit 也一樣，不是這次造成的。
  - 換上顏色時，StyledText 排版要約 230 ms。
  - 所以超過 256 KB（`highlight::MAX_COLORED`）的檔案不上色。256 KB 時背景轉換約 25 ms，換色約 0.1 秒，而且只在停手後發生一次。
- 含 Tab 的檔案不上色：TextInput 與 markdown 對 Tab 的寬度不一定相同。
- 對齊驗證：彩色與無色兩張截圖的字形像素重疊率是 0.96–0.99；差 1px 時大約只有一半。剩下的差異是顏色深淺對門檻的影響。
- 截圖：`ABMPT_GUI_CAPTURE_COLORS=<檔案>,<檔案>`。編輯器的 `select-request` 屬性只給截圖用，用來設定游標與選取。
