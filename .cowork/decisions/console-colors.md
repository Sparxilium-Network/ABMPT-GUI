# 主控台顏色

2026-12-18，使用者要求主控台保留伺服器的顏色（「console內的顏色能保留嗎」，同意服務端與 GUI 一起改）。

## 顏色原本在哪裡消失
- 服務端以 `-Dterminal.ansi=false` 啟動 JVM，伺服器輸出本來就沒有 ANSI。
- `logs_tail` 讀 `logs/latest.log`；Paper 寫檔時就會去掉顏色。
- 服務端讀輸出、指令回覆、log 時都會呼叫 `strip_colors`。

## 與服務端的約定
- `logs_tail`、`console_command` 加選用參數 `colors: bool`，預設 false，AI 拿到的內容不變。GUI 一律送 `colors: true`；舊服務會忽略未知參數，所以 GUI 不用判斷版本。
- `colors: true` 時，行內可能有 ANSI SGR（`ESC[...m`，含 `38;5;n`、`38;2;r;g;b`）與 `§` 代碼（含 `§x§r§r§g§g§b§b`）。其他 CSI 序列 GUI 自己丟掉。
- 有顏色的 log 只能來自 JVM 的 stdout（服務端要保留一份未去色的最近輸出）；行程沒在跑時照舊讀 latest.log，沒有顏色。
- 回覆第一行若以 `# ` 開頭（例如 `# logs/latest.log: ...`），GUI 視為來源說明並隱藏。

## GUI 做法
- `src/ansi.rs`：把一行切成 (樣式, 文字) 段；樣式只有顏色與底線。粗體、斜體、刪除線不做，因為要用 markdown 的 `**` 等語法，緊鄰轉義過的標點時可能不成立。
- `LogLine.text` 保留原始代碼：錨點比對、log 是否變動都用原始文字；等級判斷與 RCON 雜訊過濾用去掉代碼後的文字。複製時拿到的是畫面上的文字，不含代碼。
- `view::log_markdown(lines, dark)`：有代碼的行逐段包 `<font color>`／`<u>`；沒有自己顏色的段落用等級顏色。
- 易讀性：亮度（Rec. 709）在深色下低於 0.45 就往白色混，淺色下高於 0.55 就往黑色混。黑色、深藍在深色主題可讀；黃色、白色在淺色主題會變暗。
- 深淺色由 UI 的 `palette-changed` 回呼送 `Cmd::Dark` 給 worker，切換時重排一次 log。
- 截圖 `ABMPT_GUI_CAPTURE_CONSOLE=1` 用假內容看版面；LogView 只在 serial 變動時換文字，所以截圖步驟也要遞增 `log-serial`。
