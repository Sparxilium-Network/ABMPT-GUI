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
- 回覆第一行若以 `# ` 開頭（`# logs/latest.log: …` 或 `# console: …`），GUI 視為來源說明並隱藏。
- 服務端實作見 ABMPT 的 `.cowork/decisions/console-colors.md`（console 環狀緩衝 1000 行；console 來源的行格式是 `[HH:MM:SS LEVEL]: msg`）。

## GUI 做法
- `src/ansi.rs`：把一行切成 (樣式, 文字) 段；樣式只有顏色與底線。每行從預設樣式開始：Paper 把等級顏色的重置 `ESC[m` 放在下一行開頭，`ESC[m` 視為重置。
- 粗體（`1`）不畫成粗體，而是像終端機一樣把 30–37 基本色換成亮色：Paper 的 WARN 是 `ESC[33;1m`（亮黃）、ERROR 是 `ESC[31;1m`（亮紅）。粗體、斜體、刪除線不做，因為要用 markdown 的 `**` 等語法，緊鄰轉義過的標點時可能不成立。
- `LogLine.text` 保留原始代碼：錨點比對、log 是否變動都用原始文字；等級判斷與 RCON 雜訊過濾用去掉代碼後的文字。複製時拿到的是畫面上的文字，不含代碼。
- `view::log_markdown(lines, dark)`：有代碼的行逐段包 `<font color>`／`<u>`；沒有自己顏色的段落用等級顏色。
- 易讀性：亮度（Rec. 709）在深色下低於 0.45 就往白色混，淺色下高於 0.55 就往黑色混。黑色、深藍在深色主題可讀；黃色、白色在淺色主題會變暗。
- 深淺色由 UI 的 `palette-changed` 回呼送 `Cmd::Dark` 給 worker，切換時重排一次 log。
- 截圖 `ABMPT_GUI_CAPTURE_CONSOLE=1` 用假內容看版面；LogView 只在 serial 變動時換文字，所以截圖步驟也要遞增 `log-serial`。

## 實測
- Paper／Folia 26.x 的主控台是 Pearl（net.kyori.ansi），不是 TerminalConsoleAppender：`-Dterminal.ansi=true` 只能關掉顏色，沒有終端機時顏色等級是 none。服務端因此再加上 `-Dnet.kyori.ansi.colorLevel=indexed256`（ABMPT cd28cd3）；十六進位顏色會以 `38;5;n` 出現。
- 2026-12-18 在本機 Windows 以隱藏視窗啟動服務（沒有主控台）跑 Paper 26.4.1：加上 colorLevel 之前 WARN 行也沒有 ANSI；加上之後 WARN 行以 `ESC[33;1m` 送達，GUI 顯示為亮黃。指令回覆走 RCON 時，Paper 回的是已攤平的純文字，`plugins`、`list` 都沒有 `§`。
