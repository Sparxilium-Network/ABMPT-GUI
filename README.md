<p align="center"><img src="assets/icons/abmpt-256.png" width="128" alt="ABMPT-GUI icon"></p>

<h1 align="center">ABMPT-GUI</h1>

> Last modified: 2026-12-17 | Base commit: `1355ce7`

<p align="center">English | <a href="README.zh-TW.md">繁體中文</a></p>

A desktop program (Windows, Linux, macOS) for [ABMPT-MCP](https://github.com/Sparxilium-Network/ABMPT-MCP) services: watch each Minecraft test instance's status, CPU / memory / TPS and log live, type console commands, manage plugins, config files, core jars and the AI tokens. It also lists the test bots of [ABMPT-TestDummy](https://github.com/Sparxilium-Network/ABMPT-TestDummy) services, shows their messages and removes them, and manages the Microsoft accounts they sign in with. One window manages any number of these services ("sources"), each connected on its own over SSH with an admin key (ML-KEM key exchange only); each service has to enable it in its setup.

## Building

```powershell
cargo build --release
```

The executable is `target/release/abmpt-gui.exe`. See [Desktop GUI](docs/GUI.md) for enabling it on the services, the first connection and every page.

## Docs

- [Desktop GUI](docs/GUI.md)
- [Development guide](docs/PROJECT-DEV.md)
- [Assets](assets/README.md)

## License

[AGPL-3.0-only](LICENSE). The bundled Noto Sans TC font is under the SIL Open Font License 1.1 ([assets/fonts/OFL.txt](assets/fonts/OFL.txt)).
