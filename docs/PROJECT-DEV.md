# Development guide

> Last modified: 2026-12-18 | Base commit: `268b561`

English | [繁體中文](zh-tw/PROJECT-DEV.md)

See also: [Desktop GUI](GUI.md). The service side (MCP tools, SSH subsystem, admin keys) is documented in [ABMPT-MCP](https://github.com/Sparxilium-Network/ABMPT-MCP/blob/main/docs/PROJECT-DEV.md).

Documentation is kept in two languages: English in `README.md` and `docs/*.md`, Traditional Chinese in `README.zh-TW.md` and `docs/zh-tw/*.md`. Change both together.

## History

This repository was split out of ABMPT-MCP's `gui/` folder with `git subtree split`, so the history of the GUI files is kept. Assets (icon, font), docs and notes were copied in a separate commit.

## Modules

- `src/ssh.rs`: the russh client, with the same algorithms as the service. `Handler::check_server_key` records the fingerprint and compares it with the trusted one, and `connect` returns `UnknownHost` / `HostKeyChanged` accordingly. It then opens the subsystem of the source's `Service` (`abmpt-mcp`, or `testdummy-admin` for ABMPT-TestDummy), waits for the reply (a refusal is `SubsystemRefused`, so a source with the wrong type fails at once instead of timing out) and calls tools with an rmcp client (`transport-async-rw`). For TestDummy it also checks that `serverInfo.name` is `ABMPT-TestDummy` (`WrongService` otherwise). `Handle::upload` opens an `abmpt-upload` channel on the same connection to send a jar; `Handle::download` opens an `abmpt-download` channel, writes to `<target>.part` and renames only after receiving the byte count the header declared, otherwise it reports an interruption. `scan_keys` / `inspect_key` read a private key's public details without decrypting it; encrypted keys have no comment, so the `.pub` file of the same name is read instead.
- `src/main.rs`: the Slint event loop runs on the main thread; another thread runs tokio, where `worker` keeps one `Src` per source (its own connection, `attempt` number, instance list, stats and chart history). Every 3 seconds it reads `instance_list` and `instance_stats` from each connected source and the selected instance's `logs_tail` and `plugin_list`, turns the results into plain data and writes them into the main window with `slint::invoke_from_event_loop` (Models can only be created on the UI thread). `tree_rows` builds one list per tab (ABMPT-MCP sources into `instances`, TestDummy sources into `bot-rows`); `WindowCtl.view` is 0 for ABMPT, 1 for the settings and 2 for TestDummy. Instances are addressed by the key `<source id>/<name>` (names never contain `/`); results for a superseded attempt, another admin source or another selection are dropped. `Cmd::Sources` gives the worker the configured sources; hiding or removing one ends its session. The log model is only replaced when the log changed. A TestDummy source (`Src.abmpt == false`) reads `bot-list` instead: the bots go into `list` with `name` set to the bot's name, so they use the same keys and selection, and `maxBots` / `idleTimeoutMinutes` go into `stats`. For a selected bot, `read_bot_log` calls `bot-log` from `State.bot_cursor` (the last `lastId`) and appends only new lines (up to 2000); a smaller `lastId` means a new bot with the same name, so the log starts over. `Cmd::Delete` on a bot calls `bot-remove`.
- `src/settings_ui.rs`: callbacks of the settings page (the source list with its Connection / AI tokens / Core jars tabs, preferences, about) and the passphrase prompt. Typed passphrases are kept in memory by key file until exit and never saved; sources waiting for a prompt are queued, and sources with the same key connect after one answer. Its state is the Slint global `SettingsState`, reached with `ui.global::<SettingsState>()` on the UI thread; the config file and trusted fingerprints are also only changed on the UI thread.
- `src/window.rs`: dragging, resizing and maximizing of the frameless main window, and Windows 11 rounded corners (`slint::winit_030`, the same approach as WHAT Plus).
- `src/view.rs`: JSON to list rows, info panels and chart paths (SVG paths in 120 × 100, newest point on the right), and the TestDummy parts (`split_bot_list`, `parse_bot_log`, `bot_rows`, `bot_facts`); unit tested.
- `src/i18n.rs` with `locales/zh-tw.json` and `locales/en-us.json` (the same approach as MISF): keys are `group.name` (e.g. `conn.connected`, `confirm.stop`), with named `{name}` parameters. `.slint` files use the global `T` from `theme.slint`: `T.get("key")`, or `T.format("key", ["name", value, …])` (names and values alternating) with parameters. `T`'s `lookup` / `lookup-format` are wired to Rust by `settings_ui::install_text`, and all text is re-evaluated when `T.language` changes, so switching languages applies at once. Rust uses `tr("key")` and `trf("key", &[("name", &value)])`. A missing key falls back to zh-TW, then to the key itself. The language setting is still `system` / `zh-TW` / `en`, with `system` following the OS language. Add new text to both JSON files; tests check that both have the same keys, none empty, with the same parameter names, that every `"group.name"` in the source has a translation, and that every key is used. Slint's `@tr` and bundled translations are no longer used.
- `ui/`: `app.slint` (main window), `title_bar.slint` (with the Instances / Settings tabs), `settings.slint` (the in-window settings page `SettingsPage`), `scroll_bar.slint` (the always-visible side scroll bar `SideScrollBar`; every ListView / ScrollView turns off its built-in bar and uses this instead), `theme.slint`. `LogView` only scrolls to the end after the content changes while `pinned` (follow log ticked and scrolled to the bottom). It shows one selectable `StyledText`: `view::log_markdown` makes one paragraph per line, colored with `<font color>`, with ASCII punctuation backslash-escaped and leading spaces turned into no-break spaces so the text shows exactly as written. `mouse-drag-pan-enabled: false` keeps the mouse from panning; new text is held while something is selected, because the selection offsets cannot be read or moved. Console commands are `view::CmdBlock`s placed into the log by `view::merge_log` after the line that was last when they were sent; chart `Path`s need `fit: fill`.
- Config file: `~/.config/abmpt-gui/config.json` (overridable with `ABMPT_GUI_CONFIG`). It holds no secrets: only the private key's path, never the passphrase.
- Plugins and config files: after an upload `plugin_deploy` is called (`restart=false`); remove and rollback do not restart either. The config files tab uses `file_list` (depth 5, editable extensions only), `file_read` and `file_write`. Loading strips the `# [abmpt]` note `file_read` puts at the top (`view::strip_read_note`), and the editor content is only written by Rust when a new file loads, so polling never overwrites what the user is typing.
- Instance management: create (`instance_create`), reset world (`world_reset`, `confirm=true`, no backup) and delete (`instance_delete`) use `DialogFrame` dialogs that need the instance name typed before OK works. The core jar page uses `core_jar_list` / `core_jar_import` / `core_jar_delete`, and "Download from PaperMC" uses `core_jar_versions` (read the first time the page opens) and `core_jar_download`; the Java choice in the create dialog sends `java` (nothing for auto). The `server.properties` tab: `view::prop_rows` turns `settable[].type` from `properties_get` (`boolean`, `one of: …`, `integer LO..HI`, anything else) into check boxes, drop-downs and text fields; only changed fields are sent (`properties_set`, `restart=false`), and the form is read again after a success. When a drop-down's value is not among its options (unset is an empty string), it is added as the first option, otherwise the Fluent ComboBox warns and clears the selection. ComboBoxes only bind `current-index` and take the name from `model[index]`; binding `current-value` as well causes the same warning when opened.
- Screenshots: build with `cargo build --features capture` and run with `ABMPT_GUI_CAPTURE=<folder>`; it saves PNGs of the ABMPT and ABMPT TestDummy tabs and every settings page, then exits. Optional: `ABMPT_GUI_CAPTURE_SELECT=<instance>` (select it and capture each tab), `_ACTION=restart|stop|start`, `_BOT=<bot>` (select a TestDummy bot, capture it, the remove confirmation and the ABMPT tab meanwhile; with `_BOT_REMOVE=1` also remove it), `_TOKEN=<name>` (create, then revoke), `_ACCOUNTS=<TestDummy source id>` (its account pool, the remove confirmation and made-up waiting and failed sign-ins for the layout; with `_ACCOUNT_REMOVE=<Minecraft name>` also remove that account), `_PLUGIN=<jar path>` (upload twice, roll back, remove), `_EDIT=<file path>` (open, change, save), `_TREE=<folder>,<folder>` (list the whole instance, open those folders of the config file tree, then close the first again), `_ADMIN=<new instance name>` (create, save invalid and valid `server.properties` values, reset the world, download a file and the `plugins` folder, delete; together with `_ADMIN_CORE=<core jar name>`, plus optional `_CORE=<jar path>` to upload that core on the settings page first and `_DOWNLOAD=<folder>` for downloads, both skipping file dialogs). For end-to-end tests against a running service: set `ABMPT_E2E_HOST`, `ABMPT_E2E_PORT` and `ABMPT_E2E_KEY`, then run `cargo test -- --ignored live_service`.


## Development

```sh
cargo test
cargo clippy --all-targets --features capture
```

`property_descriptions_match_the_service` checks that every `server.properties` key the service can set has a description, and no other. It needs an ABMPT-MCP checkout and is ignored by default:

```sh
ABMPT_SERVICE_DIR=<path to ABMPT-MCP> cargo test -- --ignored property_descriptions
```

Build output goes to `target/`. To put it on another disk, add a `.cargo/config.toml`:

```toml
[build]
target-dir = "D:/cargo-target/abmpt-gui"
```

`.cargo/` is in `.gitignore`: it is a personal setting and stays out of Git.
