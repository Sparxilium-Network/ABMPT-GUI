<p align="center"><img src="assets/icons/abmpt-256.png" width="128" alt="ABMPT-GUI 圖示"></p>

<h1 align="center">ABMPT-GUI</h1>

> 最後修改：2026-12-17 ｜ 基於 commit：`1355ce7`

<p align="center"><a href="README.md">English</a> | 繁體中文</p>

[ABMPT-MCP](https://github.com/Sparxilium-Network/ABMPT-MCP) 服務的桌面程式（Windows、Linux、macOS）：即時查看每個 Minecraft 測試實例的狀態、CPU／記憶體／TPS 與日誌，輸入主控台指令，管理插件、設定檔、核心 jar 與 AI 的 token。也能列出 [ABMPT-TestDummy](https://github.com/Sparxilium-Network/ABMPT-TestDummy) 服務的測試 bot、查看它們收到的訊息並移除，以及管理它們登入用的 Microsoft 帳號。一個視窗可以同時管理任意數量的這些服務（稱為「來源」），每個來源各自以管理金鑰透過 SSH 連線（只用 ML-KEM 金鑰交換），各服務要先在自己的 setup 啟用。

## 建置

```powershell
cargo build --release
```

執行檔在 `target/release/abmpt-gui.exe`。服務端怎麼啟用、第一次連線和各頁面的說明見[桌面 GUI](docs/zh-tw/GUI.md)。

## 文件

- [桌面 GUI](docs/zh-tw/GUI.md)
- [開發說明](docs/zh-tw/PROJECT-DEV.md)
- [素材](assets/README.zh-TW.md)

## 授權

[AGPL-3.0-only](LICENSE)。內附的 Noto Sans TC 字型採 SIL Open Font License 1.1（[assets/fonts/OFL.txt](assets/fonts/OFL.txt)）。
