# 桌面 GUI（abmpt-gui）

> 最後修改：2026-12-18 ｜ 基於 commit：`ae9763d`

[English](../GUI.md) ｜ 繁體中文

ABMPT-GUI 是桌面程式（Rust + [Slint](https://slint.dev)），用來即時查看各實例的狀態、直接輸入主控台指令、上傳／移除插件、編輯設定檔，並管理 AI 的 token。也能查看與移除 [ABMPT-TestDummy](https://github.com/Sparxilium-Network/ABMPT-TestDummy) 的測試 bot。它透過 SSH 以管理金鑰連到一個或多個 [ABMPT-MCP](https://github.com/Sparxilium-Network/ABMPT-MCP) 或 ABMPT-TestDummy 服務（稱為「來源」），可以在任何一台能連到這些服務的電腦上執行，不需要登入主機。每個來源各自連線，不經過其他服務轉送。介面有繁體中文與英文。

## 啟用（伺服器端）

預設不啟用。在主機上執行 `sudo ./setup.sh`，選 Setup，在第 5 步「Desktop GUI (SSH)」選是：

1. 輸入 SSH 埠（預設 3302，發佈在 `ABMPT_BIND_IP` 上）。
2. 從清單勾選管理金鑰：列出主機上 root 與可登入使用者 `authorized_keys` 中的金鑰，也可以貼上其他公鑰。只接受 **Ed25519** 與 **ECDSA P-384／P-521**。
3. 腳本結束時印出伺服器指紋 `server fingerprint SHA256:…`，記下來，GUI 第一次連線時要比對。

管理金鑰只能在 setup.sh 修改。細節（金鑰清單、加密演算法、主機金鑰）見 ABMPT-MCP 的 [DEPLOY.md](https://github.com/Sparxilium-Network/ABMPT-MCP/blob/main/docs/zh-tw/DEPLOY.md#桌面-gui)。

**ABMPT-TestDummy**：重新執行它的 setup，在第 4 步開啟桌面 GUI。它的管理通道有自己的 SSH 埠（預設 **3401**），子系統是 `testdummy-admin`，規則相同（金鑰交換只用 ML-KEM、金鑰只接受 Ed25519／ECDSA P-384／P-521、第一次連線比對主機金鑰），setup 會印出主機金鑰指紋。細節見 TestDummy 的 [ADMIN-SSH.md](https://github.com/Sparxilium-Network/ABMPT-TestDummy/blob/main/docs/zh-tw/ADMIN-SSH.md)。

## 建置

需要 Rust（stable）。在 Windows 上不需要另外安裝 cmake 或 NASM。

```powershell
cargo build --release
```

產生的執行檔在 `target/release/abmpt-gui.exe`（Linux／macOS 沒有 `.exe`），單一檔案，可以直接複製到其他電腦。若有自訂 Cargo 輸出目錄（見 [PROJECT-DEV.md](PROJECT-DEV.md#開發)），執行檔會在該目錄的 `release/` 下。

## 主視窗

主視窗沒有系統外框：標題列左上角有三個分頁：**ABMPT** 只列出 ABMPT-MCP 來源與它們的實例，**ABMPT TestDummy** 只列出 ABMPT-TestDummy 來源與它們的 bot，**設定**打開設定頁。兩個清單分頁的選取各自分開：選取 bot 不會顯示在 ABMPT 分頁；在 ABMPT 分頁選取的實例（含未儲存的編輯）切回來時還在，直到你選取某個 bot 為止；中間可以拖曳移動、連按兩下放大，右邊是最小化、放大／還原、關閉；四邊與四角可以拖曳調整大小。標題列右側顯示顯示中的來源有幾個已連線。

- **實例列表**（ABMPT 分頁）：依來源分組。每個顯示中的 ABMPT-MCP 來源是一列，有收合箭頭、連線燈號，連線後顯示該主機的 CPU 數、負載與可用記憶體（未連線時顯示原因）；點一下可以收合或展開。下方是這個來源的實例：狀態燈號、線上玩家、CPU、記憶體、TPS。Velocity 代理以粗體和紫色 `PROXY` 標籤標示，後端縮排在代理下方並以樹狀線相連，各組之間有分隔線。
- **新增實例…**（列表下方）：選來源（已連線的 ABMPT-MCP 來源，預設是目前選取實例的來源）、輸入名稱、選核心 jar（先在設定頁的「核心 jar」下載或上傳）、記憶體（如 `2G`、`1536M`）、可選擇放在某個 Velocity 代理後面、Java（預設「自動」依核心的 Minecraft 版本選擇，例如 1.16.5 用 11；也可指定 8／11／17／21／25，尚未安裝時服務會先從 Adoptium 下載並驗證簽章，約 50 MB）、是否從 Modrinth 安裝預設插件、是否隨服務自動啟動（同 `instance_create`）。建立後是停止狀態；放在代理後面時，代理要重新啟動才會列入新的後端。
- **重置世界…**（標題右側，只有 Paper／Folia 在停止時可按）：刪除整個世界（所有維度、`level.dat`、玩家資料），或只刪下界、終界、主世界其中幾個；可同時指定新的 seed（空白為隨機）。**不會備份，無法復原**，要在確認視窗輸入實例名稱才能執行（同 `world_reset`）。下次啟動時產生新世界。
- **刪除…**（標題右側）：永久刪除實例與它的世界、插件、設定、log、備份；執行中的實例會先關機，代理還有後端時會被拒絕。同樣要輸入實例名稱確認（同 `instance_delete`）。
- **主控台**：即時 log（警告黃色、錯誤紅色）。服務支援時（`logs_tail` 與 `console_command` 的 `colors` 選項），也會保留伺服器本身的主控台顏色：主控台輸出的 ANSI 顏色（Paper 上主要是警告、錯誤與插件自己上色的行）與指令回覆中的 `§` 代碼（Paper 經 RCON 的回覆通常是純文字）；在目前深淺色下不易閱讀的顏色會自動調亮或調暗。只有伺服器這次啟動後的輸出有顏色，更早的內容來自 `logs/latest.log`，Paper 寫入時就沒有顏色。勾選「跟隨日誌」時自動捲到最新一行；往上捲動查看舊 log 時會暫停跟隨，捲回最底下再繼續。下方可輸入主控台指令（Enter 送出），指令（藍色）和輸出會直接顯示在 log 裡，位置在送出當時最新的那一行之後；按「清除指令結果」可以移除。要複製時，像在文字框裡一樣拖曳選取（可以只選一行的一部分，也可以跨行；雙擊選一個字，Ctrl+A 全選），再按 Ctrl+C、「複製」按鈕或右鍵選單的「複製」。有選取時 log 會暫停更新（顯示「選取中，log 暫停更新」），讓選取停在原本的文字上；在 log 其他地方點一下取消選取，就會補上新內容。Paper 每次 RCON 連線都會寫兩行 `Thread RCON Client … started／shutting down`，服務讀取玩家數與 TPS 時也會產生，預設隱藏（取消勾選「隱藏 RCON 連線訊息」即可顯示）。指令透過 `console_command` 執行，限制與 AI 相同（不能用 `stop`／`restart`）。預設走 RCON（Velocity 需要 Velocircon），插件稍後才送出的回覆（例如 LuckPerms 編輯器網址）會遺失。勾選「經由主控台輸入」時，指令改寫進伺服器的主控台輸入：指令以 `»` 顯示，輸出（包含稍後的回覆）直接出現在 log 裡，沒有 Velocircon 的代理也能用。這些輸出寫在伺服器 log，AI 用 `logs_tail` 也讀得到。這個選擇會記住。
- **狀態**：CPU、記憶體（紅線為 `-Xmx`，java 行程的常駐記憶體通常會超過它）、TPS、線上玩家的趨勢圖（最近 6 分鐘，每 3 秒一點；Paper 為 1 分鐘平均，Folia 為各區域 TPS 的中位數，Velocity 沒有 TPS），以及核心 jar、埠、記憶體設定、Java、執行時間、PID、執行緒數、最後一次結束原因等資訊。
- **插件**：已安裝插件的名稱、版本與檔名，以及以下操作。**都不會重新啟動實例**，下次重新啟動後才生效；要立即生效請自己按「重新啟動」。
  - **上傳插件…**：選擇本機的 `.jar`，經 SSH 上傳後部署到這個實例（同 `plugin_deploy`）。已有同名插件時，舊的 jar 移到備份。Paper 插件只能放 Paper／Folia，Velocity 插件只能放代理，放錯會顯示錯誤。
  - **設定檔**：切到「設定檔」分頁，列出 `plugins/<插件名稱>/` 中的檔案。
  - **退回…**：換回上一個備份版本（有備份時才能按），目前的版本變成備份。先跳出確認。
  - **移除…**：從 `plugins/` 移除，jar 保留為備份，設定資料夾不動。先跳出確認。
- **設定檔**：左邊列出實例資料夾中可編輯的文字設定檔（`yml`、`json`、`properties`、`toml` 等，與 `file_write` 相同），可以在上方輸入資料夾縮小範圍（例如 `plugins/LuckPerms`，空白為整個實例）；世界、log、快取資料夾不會展開，最多 500 項。清單是資料夾樹：資料夾一開始收合，旁邊顯示裡面有幾個檔案，點一下展開或收合（收合時裡面的子資料夾也一起收合）。每個實例展開了哪些資料夾會存進設定檔，重新列出時會展開正在編輯的檔案所在的資料夾。右邊編輯，按「儲存」寫回（同 `file_write`），舊版自動備份到 `backups/<實例>/files/`。YAML（`.yml`、`.yaml`）、TOML 與 `.properties`／`.lang` 檔會有語法顏色（key、字串、註解、數字與布林值、TOML 表頭）；64 KB 以內的檔案開啟時就有顏色，打字時先以無色顯示，停手後稍等一下再上色。超過 256 KB 或含 Tab 字元的檔案不上色。
  - 目前版本的服務在 GUI 的 SSH 連線上顯示真實值（AI 拿到的仍會遮蔽）。較舊的服務會把密碼與 token 類的值顯示為 `__ABMPT_REDACTED__`，這些行保持原樣就會保留原本的值；要改密碼就直接寫入新值。
  - 受服務管理的參數（`server.properties` 的埠、RCON 等）無法修改，儲存時會顯示原因。
  - 有未儲存的變更時，檔名後面有「●」；切換檔案、重新讀取或切換實例前會詢問是否捨棄。
  - 執行中修改的設定，通常要重新啟動（或插件自己的 reload 指令）才生效。
  - **下載檔案…**：把目前開啟的檔案存到本機；**下載資料夾…**：把資料夾欄位指定的資料夾（空白為整個實例）打包成 zip 存到本機。由服務以 `file_download` 打包，再經 SSH 傳回，不需要 token。
- **server.properties**：以表單編輯常用設定（同 `properties_get`／`properties_set`）：開關用勾選框、列舉用下拉選單、數字與文字用輸入框（數字欄位下方顯示允許範圍）。未設定的欄位顯示「（預設）」，代表使用伺服器預設值。標示「新世界」的設定只在產生新世界時生效（例如 `difficulty`、`hardcore`，見「重置世界」）。儲存時不會重新啟動，舊檔備份到 `backups/<實例>/files/`；數值不合法時整批不寫入並顯示原因。各欄位的說明由 GUI 依介面語言顯示（服務傳來的是英文，GUI 有翻譯時優先用翻譯）；已在新版移除的參數（例如 1.21.9 起改為遊戲規則的 `pvp`、`allow-nether`、`spawn-monsters`、`enable-command-block`）會在說明中註明。Velocity 代理沒有這個檔案，請在「設定檔」分頁編輯 `velocity.toml`。
- **啟動／重新啟動／停止**：重新啟動與停止會先跳出確認。啟動會等到伺服器開完機才回報結果（顯示在下方狀態列）。

CPU、記憶體、TPS 與主機資訊來自服務的 `instance_stats` 工具。

### ABMPT-TestDummy 的 bot

**ABMPT TestDummy** 分頁列出 TestDummy 來源，bot 列在來源底下（沒有玩家、CPU、記憶體、TPS 欄，也沒有「新增實例…」）：名稱、狀態（在線、連線中、離線）與它連進的伺服器；來源那一列顯示 bot 數量與上限。清單每 3 秒讀一次（`bot-list`）。選取 bot 後顯示：

- 伺服器、帳號、版本、上次錯誤、上次斷線原因、建立時間、上次被 AI 使用的時間，以及閒置到何時會被移除（時間為 UTC）；
- **收到的訊息**：bot 的訊息紀錄（聊天、系統訊息、動作列、標題，bot 自己的事件以黃色顯示），舊的在上。每次只讀新的訊息（`bot-log` 從上次的 `lastId` 接著讀），最多保留 2000 行。跟隨、捲動與複製方式和主控台相同。
- **移除 bot**：確認後讓 bot 斷線並連同訊息紀錄刪除（`bot-remove`）；正在使用它的 AI 之後會收到「No bot named …」。

管理通道不算使用 bot，所以在 GUI 查看不會讓它免於閒置移除。bot 由 AI 建立，GUI 不能建立 bot，也沒有實例的分頁、操作與主控台。

## 設定頁

按標題列左上角的「設定」分頁切換，按「ABMPT」或「ABMPT TestDummy」切回。設定頁在主視窗內，不是另外的視窗；切換時主畫面的狀態（選取的實例、未儲存的編輯）會保留。

### 來源

左欄列出所有來源：連線燈號、名稱與位址。勾選框決定來源是否**顯示**：顯示中的來源會出現在主畫面並在啟動時自動連線；取消勾選的來源會中斷連線、不列出。「新增來源」加入一個空白來源。點選來源後在右邊管理，最多三個分頁：**連線**，ABMPT-MCP 來源另有 **AI token** 與**核心 jar**，TestDummy 來源另有**帳號池**。

來源數量不限，例如可以同時設定 3 個 ABMPT-MCP 和 5 個 ABMPT-TestDummy。

#### 連線

| 欄位 | 說明 |
|---|---|
| 名稱 | 顯示在來源清單與主畫面。 |
| 類型 | ABMPT-MCP 或 ABMPT-TestDummy。 |
| 位址 | 服務主機的 IP 或主機名稱，例如 `192.168.1.10`。 |
| SSH 連接埠 | setup 設定的埠：ABMPT-MCP 預設 3302，ABMPT-TestDummy 預設 3401。切換類型時會在兩個預設值之間切換。 |
| 私鑰 | 下拉清單列出 `~/.ssh`（Windows：`%USERPROFILE%\.ssh`）中的 OpenSSH 私鑰，顯示類型、註解與指紋；也可以按「瀏覽…」選其他檔案，或直接輸入路徑。不支援的金鑰會標示出來。 |
| 主機金鑰 | 這個位址與埠已信任的伺服器指紋。「忘記」會刪除它，下次連線重新詢問。 |

「儲存」存下欄位；「連線」會先儲存再連線。「刪除來源」要再按一次確認，伺服器上的東西不受影響。

私鑰有密語時，連線時會跳出視窗詢問。密語**只存在記憶體，關閉 GUI 就清除，不會存檔**；用同一個金鑰檔的其他來源不會再問。密語錯誤會重新詢問。

按「連線」後：

- **第一次連到這個位址與埠**：顯示伺服器的指紋。與 setup.sh 印出的 `server fingerprint` 比對，**完全相同才按「信任並連線」**。指紋存在設定檔，之後自動比對。
- **指紋改變**：以紅字警告並顯示舊與新的指紋，不會自動連線。只有在伺服器上刪除過 `data/ssh/`（例如重新安裝）時才會這樣；否則可能有人在攔截連線。確定原因後才按「信任新金鑰」。
- **其他錯誤**：金鑰被拒（沒有在 setup.sh 加入）、密語錯誤、不是 OpenSSH 私鑰、金鑰類型不支援、連線被拒（GUI 沒啟用或埠沒開在這個位址）、找不到主機、沒有回應、連到另一種服務（來源的類型或埠號不對），都會在這一頁說明。連線中斷時也會在這裡與列表中該來源的那一列顯示原因。

連線成功後顯示「已連線到 主機:埠，身分 ssh:<金鑰註解>」，身分就是稽核紀錄中的名稱。

啟動時，每個顯示中、指紋已信任的來源都會自動連線（需要時詢問密語）。沒有可連線的來源時會打開設定頁。連線失敗或需要確認指紋時會切到該來源的頁面。

#### AI token

左邊選取的來源連線後，可以列出、建立、撤銷 AI 用的 token（與主機上的 `abmpt token` 指令相同）。

- 建立時輸入名稱（1–32 個 `a-z`、`0-9`、`_`、`-`），畫面會顯示 token 與可以直接貼進 `.mcp.json` 的 MCP 設定，各有「複製」按鈕。**token 只顯示這一次**，按「完成」或中斷連線後就無法再看到；伺服器只存雜湊。
- 撤銷前要再按一次確認，使用該 token 的 AI 會立即失效。
- 這些工具只在 GUI 的 SSH 連線上提供，AI 透過 HTTPS 連線時沒有，所以 AI 不能自己建立 token。

#### 帳號池（TestDummy）

TestDummy 啟動時有設定帳號池（`--accounts-dir` 或 `TESTDUMMY_ACCOUNTS_DIR`）時，這個分頁列出 bot 可以用來進伺服器的 Microsoft 帳號：Minecraft 名稱、狀態（可用、需重新登入）、UUID 與使用中的 bot，下面再列出等待中或失敗的登入。沒有啟用帳號池的服務會在這裡說明。帳號沒有別名，AI 用遊戲名稱或 UUID 指定。一個帳號同時只給一個 bot 使用。

- **新增帳號（登入）**：服務向 Microsoft 要一組裝置代碼（`account-add`），頁面顯示代碼、「複製代碼」與「在瀏覽器開啟」。連結已帶入代碼，在那裡用要給 bot 的 Microsoft 帳號登入，要在顯示的時間前完成（約 15 分鐘）。登入哪個帳號就加入哪個；已在帳號池的帳號會換上新的登入。等待期間頁面每 3 秒讀一次 `account-list` 並顯示結果。密碼只在 Microsoft 的頁面輸入，GUI 和 TestDummy 都看不到。最多同時 3 個登入在等待。
- **重新登入**：給登入已失效的帳號，走同一個登入流程；新的登入成功前保留舊的。
- **移除…**：要再按一次確認（`account-remove`，帶 UUID）。會刪除帳號與它的登入資料；**使用這個帳號的 bot 也會一起移除**，確認訊息會列出它們。**取消登入…**（同樣要確認）停止等待中的登入；**清除**刪掉失敗的登入紀錄。
- 「在瀏覽器開啟」只開 Microsoft 網域（microsoft.com、live.com、microsoftonline.com）的 https 連結，GUI 直接啟動預設瀏覽器，不經過 shell。
- bot 的詳細資料會顯示它使用的帳號 UUID。

#### 核心 jar

列出所選來源的服務中的核心 jar（名稱、原始檔名、大小）。建立實例前要先有核心 jar。

- **從 PaperMC 下載**：選 Paper／Folia／Velocity 與版本（新的在前，下方提示該版本需要的 Java，以及 PaperMC 是否已停止支援），按「下載」由服務直接下載並核對 SHA-256（同 `core_jar_download`）；名稱空白時為 `paper-1-16-5-794` 這種格式。預設只列正式版、只取 STABLE build；勾選「包含不穩定版」才會列出預覽版並接受 ALPHA build（PaperMC 不建議）。
- **上傳 jar…**：選擇本機的 Paper／Folia／Velocity jar，經 SSH 上傳後以輸入的名稱匯入（同 `core_jar_import`）；名稱空白時從檔名產生（例如 `Folia-26.3-26.jar` → `folia-26-3-26`）。
- **刪除…**：要再按一次確認。仍有實例使用的 jar 無法刪除。

### 偏好設定

- **外觀**：跟隨系統、淺色、深色。
- **字型**：Noto Sans TC、Noto Sans TC（粗體）、系統字型。
- **語言**：跟隨系統（系統語言為中文時用繁體中文，其他用英文）、繁體中文、English。

變更立即套用並儲存。

### 關於

版本、設定檔位置與授權。

## 設定檔

所有設定存在 `~/.config/abmpt-gui/config.json`（Windows：`%USERPROFILE%\.config\abmpt-gui\config.json`）；環境變數 `ABMPT_GUI_CONFIG` 可以指定其他檔案。內容包括來源（名稱、類型、位址、埠、私鑰路徑、是否顯示）、已信任的指紋、外觀、字型、語言、主視窗的大小、「跟隨日誌」、「隱藏 RCON 連線訊息」與「經由主控台輸入」，以及各實例設定檔清單展開的資料夾。**不含任何秘密**：私鑰只存路徑，密語不存。舊版的設定檔（單一位址）會變成一個名為「ABMPT」的來源。

- 每次變更立即寫入。寫入時先寫暫存檔再改名，當機也不會留下寫一半的檔案。
- 設定檔損毀時改名為 `config.json.corrupt` 保留，改用預設值啟動，狀態列會說明。
- 更舊的版本存在 `%APPDATA%\abmpt-gui\config.json`，第一次啟動時會搬到新位置。
- 舊版（HTTPS + token）的 `url`、`token`、`token_protected` 等欄位讀取時忽略，下次儲存時就會從檔案中消失。改用 SSH 後要重新設定位址與私鑰。

## 外觀與建置

- 以 Skia 渲染（Slint `renderer-skia`，文字比 femtovg 清楚），所有平台都使用 Fluent 樣式。
- 介面字型為 Noto Sans TC 可變字重（`assets/fonts/`，SIL OFL 1.1），編譯時內嵌進執行檔；log 與主控台用系統的 Consolas。
- 圖示：Windows 執行檔內嵌 `assets/icons/abmpt.ico`，視窗與標題列圖示使用 `abmpt-256.png`，執行時不需要另外讀取檔案。
- 翻譯：所有介面文字（`.slint` 與程式產生的訊息）都在 `locales/zh-tw.json` 與 `en-us.json`，以 `conn.connected` 這類 key 對應文字，編譯時內嵌（做法同 MISF）。切換語言立即生效。
- release 版約 45 MB（字型約 12 MB，其餘多為 Skia）。第一次建置時 `skia-bindings` 會從 GitHub 下載預先編譯的 Skia。

## 權限與稽核

- 持有管理金鑰就對服務有完全的權限，另外可以建立與撤銷 token。私鑰請設密語或妥善保管；金鑰外洩時在 setup.sh 第 5 步取消勾選。
- GUI 每 3 秒讀取每個已連線來源的 `instance_list`、`instance_stats`，以及選取實例的 `logs_tail` 與 `plugin_list`。玩家數與 TPS 透過 RCON 取得，服務會把結果保留 10 秒，多個 GUI 同時開著也不會讓伺服器 log 多出更多 RCON 連線紀錄。這些唯讀輪詢不寫入稽核紀錄；開關機、主控台指令、上傳與插件操作、列出／讀取／寫入設定檔、下載、建立／刪除實例、重置世界、`server.properties`、核心 jar、token 操作照常記錄，身分是 `ssh:<金鑰註解>`。
- 上傳走同一條 SSH 連線上另開的 `abmpt-upload` 通道，與 HTTP `PUT /upload` 的檢查相同（`.jar` 檔名、zip 格式、大小上限），不需要 token。下載走 `abmpt-download` 通道，取的是 `file_download` 產生的同一份暫存檔（24 小時內有效）。
