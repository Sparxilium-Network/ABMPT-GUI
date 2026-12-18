# Desktop GUI (abmpt-gui)

> Last modified: 2026-12-18 | Base commit: `ae9763d`

English | [繁體中文](zh-tw/GUI.md)

ABMPT-GUI is a desktop program (Rust + [Slint](https://slint.dev)) for watching each instance's status live, typing console commands, uploading and removing plugins, editing config files, and managing the AI tokens. It can also watch and remove the test bots of [ABMPT-TestDummy](https://github.com/Sparxilium-Network/ABMPT-TestDummy). It connects to one or more [ABMPT-MCP](https://github.com/Sparxilium-Network/ABMPT-MCP) or ABMPT-TestDummy services ("sources") over SSH with an admin key and runs on any computer that can reach them, with no login on the hosts. Each source has its own connection; nothing is relayed through another service. The interface is available in Traditional Chinese and English.

## Enabling it (server side)

Off by default. On the host, run `sudo ./setup.sh`, choose Setup and answer yes in step 5, "Desktop GUI (SSH)":

1. Enter the SSH port (default 3302, published on `ABMPT_BIND_IP`).
2. Tick the admin keys: the list shows the keys in `authorized_keys` of root and every user who can log in on the host, and other public keys can be pasted in. Only **Ed25519** and **ECDSA P-384 / P-521** are accepted.
3. At the end the script prints the server fingerprint `server fingerprint SHA256:…`. Note it down: you compare it on the GUI's first connection.

Admin keys can only be changed in setup.sh. Details (key list, algorithms, host key) are in ABMPT-MCP's [DEPLOY.md](https://github.com/Sparxilium-Network/ABMPT-MCP/blob/main/docs/DEPLOY.md#desktop-gui).

**ABMPT-TestDummy**: run its setup again and turn on the desktop GUI in step 4. Its admin channel uses its own SSH port (default **3401**), the subsystem `testdummy-admin` and the same rules (ML-KEM key exchange only, Ed25519 / ECDSA P-384 / P-521 keys, host key checked on first use); setup prints the host key fingerprint. Details are in TestDummy's [ADMIN-SSH.md](https://github.com/Sparxilium-Network/ABMPT-TestDummy/blob/main/docs/ADMIN-SSH.md).

## Building

Requires Rust (stable). On Windows, no cmake or NASM is needed.

```powershell
cargo build --release
```

The executable is `target/release/abmpt-gui.exe` (no `.exe` on Linux / macOS): a single file that can be copied to other computers. With a custom Cargo output directory (see [PROJECT-DEV.md](PROJECT-DEV.md#development)) it is under that directory's `release/`.

## Main window

The main window has no system frame. The top left of the title bar has three tabs: **ABMPT** lists only the ABMPT-MCP sources and their instances, **ABMPT TestDummy** lists only the ABMPT-TestDummy sources and their bots, and **Settings** opens the settings page. Each list tab keeps its own selection: selecting a bot does not show it on the ABMPT tab, and an instance selected there (with any unsaved edits) is shown again when you switch back, until you select a bot; the middle can be dragged to move the window and double-clicked to maximize; the right has minimize, maximize / restore and close; all edges and corners can be dragged to resize. The right side of the title bar shows how many of the shown sources are connected.

- **Instance list** (ABMPT tab): grouped by source. Each shown ABMPT-MCP source is a row with a fold arrow, its connection light and, once connected, the host's CPU count, load and available memory (or why it is not connected); click it to fold or unfold. Below it are that source's instances: status light, online players, CPU, memory, TPS. Velocity proxies are bold with a purple `PROXY` tag; their backends are indented below them and joined by tree lines, with a separator between groups.
- **New instance…** (below the list): choose the source (connected ABMPT-MCP sources; the selected instance's source by default), enter a name, choose a core jar (download or upload one first on the settings page's "Core jars"), memory (e.g. `2G`, `1536M`), optionally a Velocity proxy to put it behind, Java (default "Auto" picks by the core's Minecraft version, e.g. 11 for 1.16.5; or choose 8 / 11 / 17 / 21 / 25 — if not installed yet, the service first downloads it from Adoptium and checks its signature, about 50 MB), whether to install the default plugins from Modrinth, and whether to start it with the service (same as `instance_create`). It is created stopped; behind a proxy, the proxy needs a restart before it lists the new backend.
- **Reset world…** (right of the title; only for a stopped Paper / Folia server): delete the whole world (every dimension, `level.dat`, player data), or only some of the Nether, the End and the Overworld; a new seed can be given at the same time (empty for random). **No backup, cannot be undone**; the instance name must be typed in the confirmation dialog (same as `world_reset`). A new world is generated on the next start.
- **Delete…** (right of the title): permanently delete the instance with its world, plugins, configs, logs and backups. A running instance is shut down first; a proxy that still has backends is refused. The instance name must be typed to confirm as well (same as `instance_delete`).
- **Console**: the live log (warnings yellow, errors red). With a service that supports it (the `colors` option of `logs_tail` and `console_command`), the server's own console colors are kept too: ANSI colors from the console output (on Paper mostly warnings, errors and lines plugins color themselves) and `§` codes in command replies (Paper usually returns RCON replies as plain text); colors hard to read on the current palette are lightened or darkened. Only output since the server last started has colors; older lines come from `logs/latest.log`, which Paper writes without them. With "Follow log" ticked it scrolls to the newest line; scrolling up to read older lines pauses following, and scrolling back to the bottom resumes it. Console commands can be typed below (Enter sends); the command (blue) and its output appear in the log, after the line that was newest when it was sent, and "Clear command output" removes them again. To copy, drag over the text as in a text field (any part of a line, across lines; double-click selects a word, Ctrl+A everything) and press Ctrl+C, the Copy button or Copy in the right-click menu. While text is selected the log stops updating ("Selection held: log paused") so the selection stays on the same text; click elsewhere in the log to clear it and catch up. Paper writes two lines `Thread RCON Client … started / shutting down` for every RCON connection, including the ones the service makes to read player counts and TPS; they are hidden by default (untick "Hide RCON connection messages" to show them). Commands run through `console_command` with the same limits as for AIs (no `stop` / `restart`). By default they go over RCON (on Velocity this needs Velocircon), and a reply a plugin sends later, such as the LuckPerms editor link, is lost. Tick "Via console input" to write commands to the server's console input instead: the command is shown with `»`, its output (later replies included) arrives in the log itself, and it works on a proxy without Velocircon. That output is in the server log, so AIs can read it with `logs_tail` too. The choice is saved.
- **Status**: trend charts for CPU, memory (the red line is `-Xmx`; the java process's resident memory usually goes above it), TPS and online players (last 6 minutes, one point every 3 seconds; Paper shows the 1-minute average, Folia the median of its regions' TPS, Velocity has no TPS), plus the core jar, ports, memory setting, Java, uptime, PID, thread count, last exit reason and more.
- **Plugins**: installed plugins' names, versions and file names, with these actions. **None of them restarts the instance**; they take effect after the next restart. Press "Restart" yourself to apply them right away.
  - **Upload plugin…**: choose a local `.jar`; it is uploaded over SSH and deployed to this instance (same as `plugin_deploy`). If a plugin with the same name exists, the old jar goes to the backups. Paper plugins only go on Paper / Folia and Velocity plugins only on proxies; the wrong kind shows an error.
  - **Config files**: switches to the "Config files" tab, listing the files in `plugins/<plugin name>/`.
  - **Roll back…**: switch back to the previous backup (only when there is one); the current version becomes the backup. Asks for confirmation first.
  - **Remove…**: remove from `plugins/`; the jar is kept as a backup and the config folder is left alone. Asks for confirmation first.
- **Config files**: the left side lists the editable text config files in the instance folder (`yml`, `json`, `properties`, `toml` and so on, as for `file_write`); a folder can be typed at the top to narrow it down (e.g. `plugins/LuckPerms`, empty for the whole instance). World, log and cache folders are not expanded; at most 500 entries. The list is a folder tree: folders start closed, with the number of files they hold; click one to open or close it (closing a folder also closes the folders inside it). Which folders are open is saved per instance, and listing again opens the folders of the file being edited. Edit on the right and press "Save" to write it back (same as `file_write`); the old version is backed up to `backups/<instance>/files/`. YAML (`.yml`, `.yaml`), TOML and `.properties` / `.lang` files are shown with syntax colors (keys, strings, comments, numbers and booleans, TOML tables); a file up to 64 KB opens with its colors, and while typing they come back a moment after typing stops. Files over 256 KB and files with tab characters are shown without colors.
  - Current services show the real values over the GUI's SSH connection (AI clients still get them masked). Older services show password and token values as `__ABMPT_REDACTED__`; leaving those lines unchanged keeps the original values. To change a password, write the new value.
  - Keys managed by the service (ports, RCON and so on in `server.properties`) cannot be changed; saving shows why.
  - Unsaved changes put a "●" after the file name; switching files, reloading or switching instances asks whether to discard them.
  - Settings changed while the server runs usually need a restart (or the plugin's own reload command) to take effect.
  - **Download file…** saves the open file on your computer; **Download folder…** packs the folder given in the folder field (empty for the whole instance) into a zip and saves it. The service packs it with `file_download` and sends it back over SSH; no token is needed.
- **server.properties**: a form for the common settings (same as `properties_get` / `properties_set`): check boxes for switches, drop-downs for choices, text fields for numbers and text (number fields show the allowed range below). Unset fields show "(default)", meaning the server's default. Settings marked "new world" only apply when a new world is generated (e.g. `difficulty`, `hardcore`; see "Reset world"). Saving does not restart; the old file is backed up to `backups/<instance>/files/`; if any value is invalid nothing is written and the reasons are shown. Each field's description is shown in the interface language (the service sends English; the GUI uses its own translation when it has one); keys removed in newer versions (e.g. `pvp`, `allow-nether`, `spawn-monsters` and `enable-command-block`, game rules since 1.21.9) say so in their description. Velocity proxies have no such file; edit `velocity.toml` in the "Config files" tab.
- **Start / Restart / Stop**: restart and stop ask for confirmation first. Start waits until the server has finished booting and reports the result in the status bar below.

CPU, memory, TPS and host information come from the service's `instance_stats` tool.

### ABMPT-TestDummy bots

The **ABMPT TestDummy** tab lists the TestDummy sources with their bots below them (no player, CPU, memory or TPS columns, and no "New instance…"): name, state (online, connecting, offline) and the server it joined; the source's row shows the bot count and the limit. The list is read every 3 seconds (`bot-list`). Selecting a bot shows:

- the server, account, version, last error, last disconnect reason, creation time, last use by an AI and the time it is removed if still idle (times in UTC);
- **Messages received**: the bot's message log (chat, system messages, action bar, titles, its own events in yellow), oldest first. Only new messages are read each time (`bot-log` from the last `lastId`); up to 2000 lines are kept. Following, scrolling and copying work as in the console.
- **Remove bot**: asks for confirmation, then disconnects the bot and deletes it with its log (`bot-remove`); AI clients using it then get "No bot named …".

The admin channel does not count as using a bot, so watching one does not keep it from being removed when idle. Creating bots and the instance tabs, actions and console are not available for bots; bots are created by AI clients.

## Settings page

Switch to it with the "Settings" tab at the top left of the title bar, and back with "ABMPT" or "ABMPT TestDummy". The settings page is inside the main window, not a separate window; the main view keeps its state (selected instance, unsaved edits) while you switch.

### Sources

The left column lists every source: its connection light, name and address. The tick box chooses whether the source is **shown**: shown sources appear on the main view and connect at startup; an unticked source is disconnected and left out. "Add source" adds an empty one. Click a source to manage it on the right, in up to three tabs: **Connection**, then **AI tokens** and **Core jars** for ABMPT-MCP sources or **Account pool** for TestDummy sources.

Any number of sources can be set up, for example three ABMPT-MCP services and five ABMPT-TestDummy services.

#### Connection

| Field | Description |
|---|---|
| Name | Shown in the list and on the main view. |
| Type | ABMPT-MCP or ABMPT-TestDummy. |
| Address | The service host's IP or host name, e.g. `192.168.1.10`. |
| SSH port | The port set in setup.sh: default 3302 for ABMPT-MCP, 3401 for ABMPT-TestDummy. Changing the type switches between the two defaults. |
| Private key | The drop-down lists the OpenSSH private keys in `~/.ssh` (Windows: `%USERPROFILE%\.ssh`) with type, comment and fingerprint; "Browse…" picks another file, or type a path. Unsupported keys are marked. |
| Host key | The trusted server fingerprint for this address and port. "Forget" deletes it, so the next connection asks again. |

"Save" stores the fields; "Connect" saves and connects. "Remove source" needs a second press; nothing on the server changes.

When the private key has a passphrase, a prompt asks for it while connecting. The passphrase is **kept in memory only until the GUI closes and never saved**; other sources using the same key file do not ask again. A wrong passphrase asks again.

After pressing "Connect":

- **First connection to this address and port**: the server's fingerprint is shown. Compare it with the `server fingerprint` setup.sh printed, and **only press "Trust and connect" if they are identical**. The fingerprint is saved in the config file and compared automatically from then on.
- **Fingerprint changed**: a red warning shows the old and new fingerprints, and no connection is made. This only happens if `data/ssh/` was deleted on the server (a reinstall, for example); otherwise someone may be intercepting the connection. Only press "Trust new key" once you know why.
- **Other errors**: key refused (not added in setup.sh), wrong passphrase, not an OpenSSH private key, unsupported key type, connection refused (GUI not enabled, or the port not open on this address), host not found, no answer, a service of the other type (the source's type or port is wrong) — each is explained on this page. Lost connections show their reason here and on the source's row in the list.

Once connected it shows "Connected to host:port as ssh:<key comment>"; that identity is the name used in the audit log.

At startup every shown source with a trusted fingerprint connects on its own (asking for passphrases as needed). With no source ready, the settings page opens. A failed connection or a fingerprint to confirm opens that source's page.

#### AI tokens

For the source chosen on the left, once connected, you can list, create and revoke the tokens for AIs (same as the `abmpt token` command on the host).

- To create one, enter a name (1–32 of `a-z`, `0-9`, `_`, `-`); the token and an MCP entry ready to paste into `.mcp.json` are shown, each with a "Copy" button. **The token is shown only this once**: after "Done" or a disconnect it cannot be seen again; the server only stores a hash.
- Revoking needs a second press to confirm, and the AI using that token stops working immediately.
- These tools are only offered on the GUI's SSH connection, not to AIs connecting over HTTPS, so an AI cannot create tokens itself.

#### Account pool (TestDummy)

For a TestDummy source started with an account pool (`--accounts-dir` or `TESTDUMMY_ACCOUNTS_DIR`), this tab lists the Microsoft accounts bots can join servers with: Minecraft name, status (ready, sign in again), UUID and the bots using it, then the sign-ins still waiting or failed. A service without a pool says so here. Accounts have no alias: AI clients pick one by in-game name or UUID. One bot uses an account at a time.

- **Add account (sign in)**: the service asks Microsoft for a device code (`account-add`); the page shows the code, a "Copy code" button and "Open in browser". The link already holds the code; sign in there with the Microsoft account the bot should use, before the time shown (about 15 minutes). Whichever account signs in is added; one already in the pool gets a fresh sign-in. The page reads `account-list` every 3 seconds while a sign-in waits and shows the result. The password is typed only on Microsoft's page: neither the GUI nor TestDummy sees it. At most 3 sign-ins can wait at once.
- **Sign in again**: for an account whose saved sign-in stopped working; it starts the same sign-in, and the old sign-in is kept until the new one succeeds.
- **Remove…**: needs a second press to confirm (`account-remove` with the UUID). It deletes the account and its saved sign-in; **bots using the account are removed too**, and the confirmation names them. **Cancel sign-in…** (also confirmed) stops a waiting sign-in; **Clear** drops a failed one.
- "Open in browser" only opens https links on Microsoft's hosts (microsoft.com, live.com, microsoftonline.com); the GUI starts the default browser directly, without a shell.
- A bot's details show the UUID of the account it uses.

#### Core jars

Lists the core jars stored in the chosen source's service (name, original file name, size). An instance needs a core jar.

- **Download from PaperMC**: choose Paper / Folia / Velocity and a version (newest first; below it a hint shows the Java the version needs and whether PaperMC still supports it), then press "Download" and the service downloads it directly and checks the SHA-256 (same as `core_jar_download`). An empty name gives one like `paper-1-16-5-794`. By default only releases are listed and only STABLE builds taken; tick "Include unstable builds" to list previews and accept ALPHA builds (PaperMC advises against them).
- **Upload jar…**: choose a local Paper / Folia / Velocity jar; it is uploaded over SSH and imported under the name entered (same as `core_jar_import`). An empty name is made from the file name (e.g. `Folia-26.3-26.jar` → `folia-26-3-26`).
- **Delete…**: needs a second press to confirm. Jars still used by an instance cannot be deleted.

### Preferences

- **Appearance**: follow system, light, dark.
- **Font**: Noto Sans TC, Noto Sans TC (bold), system font.
- **Language**: follow system (Traditional Chinese when the system language is Chinese, otherwise English), 繁體中文, English.

Changes apply and are saved immediately.

### About

Version, config file location and licenses.

## Config file

All settings are stored in `~/.config/abmpt-gui/config.json` (Windows: `%USERPROFILE%\.config\abmpt-gui\config.json`); the `ABMPT_GUI_CONFIG` environment variable can point to another file. It contains the sources (name, type, address, port, private key path, shown or not), trusted fingerprints, appearance, font, language, the main window's size, the "Follow log", "Hide RCON connection messages" and "Via console input" choices, and the open folders of each instance's config file list. **It holds no secrets**: only the private key's path, never the passphrase. A config file from an older version (one address) becomes a single source named "ABMPT".

- Every change is written immediately, to a temporary file first and then renamed, so a crash never leaves a half-written file.
- A corrupt config file is kept as `config.json.corrupt` and the GUI starts with defaults, explaining this in the status bar.
- Even older versions stored it in `%APPDATA%\abmpt-gui\config.json`; it is moved to the new place on the first start.
- Fields of the old HTTPS + token version (`url`, `token`, `token_protected` and so on) are ignored when read and disappear on the next save. After the switch to SSH, set the address and private key again.

## Look and build

- Rendered with Skia (Slint `renderer-skia`, sharper text than femtovg), with the Fluent style on every platform.
- The interface font is the Noto Sans TC variable font (`assets/fonts/`, SIL OFL 1.1), compiled into the executable; logs and the console use the system's Consolas.
- Icons: the Windows executable embeds `assets/icons/abmpt.ico`, and the window and title bar use `abmpt-256.png`; nothing is read from disk at run time.
- Translations: all interface text (in `.slint` files and messages made by the program) is in `locales/zh-tw.json` and `en-us.json`, mapped by keys like `conn.connected` and compiled in (the same approach as MISF). Switching languages applies at once.
- The release build is about 45 MB (the font about 12 MB, most of the rest Skia). On the first build `skia-bindings` downloads a prebuilt Skia from GitHub.

## Permissions and audit

- An admin key gives full control of the service, plus creating and revoking tokens. Protect the private key with a passphrase or keep it safe; if a key leaks, untick it in step 5 of setup.sh.
- Every 3 seconds the GUI reads `instance_list` and `instance_stats` from each connected source, and the selected instance's `logs_tail` and `plugin_list`. Player counts and TPS come from RCON, and the service keeps those results for 10 seconds, so several open GUIs do not add more RCON connection lines to the server log. This read-only polling is not written to the audit log; start / stop, console commands, uploads and plugin actions, listing / reading / writing config files, downloads, creating / deleting instances, world resets, `server.properties`, core jars and token actions are logged as usual, under the identity `ssh:<key comment>`.
- Uploads go through a separate `abmpt-upload` channel on the same SSH connection, with the same checks as HTTP `PUT /upload` (`.jar` file name, zip format, size limit), and need no token. Downloads go through the `abmpt-download` channel and fetch the same prepared file `file_download` created (valid for 24 hours).
