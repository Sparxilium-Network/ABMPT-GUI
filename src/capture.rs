//! `--features capture`: with ABMPT_GUI_CAPTURE=<dir>, save PNGs of the window's views, then quit.
//! For review only. ABMPT_GUI_CAPTURE_FOLD=<source id> folds a source in the list;
//! ABMPT_GUI_CAPTURE_SOURCES=<id>,<id> shows those sources in the settings.
//! ABMPT_GUI_CAPTURE_SELECT=<instance> also selects that instance, sends
//! `list` to its console and saves each detail tab and the restart confirmation.
//! ABMPT_GUI_CAPTURE_BOT=<bot> selects a TestDummy bot, saves its view and the remove
//! confirmation, and removes it when ABMPT_GUI_CAPTURE_BOT_REMOVE=1.
//! ABMPT_GUI_CAPTURE_ACCOUNTS=<TestDummy source id> saves that source's account pool, the remove
//! confirmation and a made-up pending sign-in (layout only: no code is asked from Microsoft);
//! ABMPT_GUI_CAPTURE_ACCOUNT_REMOVE=<Minecraft name> then removes that account through the page.
//! ABMPT_GUI_CAPTURE_TREE=<folder>,<folder> (with _SELECT) opens those folders of the config
//! file tree one by one, then closes the first again.
//! ABMPT_GUI_CAPTURE_CONSOLE=1 (with _SELECT) shows made-up console lines with ANSI and `§`
//! colors in the light and dark palette.
//! ABMPT_GUI_CAPTURE_COLORS=<path>,<path> (with _SELECT) opens those config files and saves each
//! with syntax colors, without them and in the dark palette.

use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};

use slint::{ComponentHandle, Model};

use crate::{AppWindow, LogLine, SettingsState, Theme, WindowCtl};

type Action = Box<dyn Fn(&AppWindow, &SettingsState)>;

enum Step {
    Wait,
    Run(Action),
    SaveMain(&'static str),
    SaveSettings(&'static str),
    /// The ABMPT-TestDummy tab.
    SaveBots(&'static str),
}

fn run(f: impl Fn(&AppWindow, &SettingsState) + 'static) -> Step {
    Step::Run(Box::new(f))
}

/// ABMPT_GUI_CAPTURE_ADMIN=<new instance>, with ABMPT_GUI_CAPTURE_ADMIN_CORE=<core jar name>
/// (uploaded first when ABMPT_GUI_CAPTURE_CORE=<jar file> is set): create the instance, edit
/// server.properties, reset its world, download files (into ABMPT_GUI_CAPTURE_DOWNLOAD), then
/// delete it, each through the dialogs' callbacks.
fn admin_steps(name: String, core: String) -> Vec<Step> {
    let mut v = Vec::new();
    if std::env::var_os("ABMPT_GUI_CAPTURE_CORE").is_some() {
        v.push(run(|ui, sw| {
            crate::settings_ui::show(ui, Some(4));
            sw.invoke_refresh_core_jars();
        }));
        v.push(Step::Wait);
        let c = core.clone();
        v.push(run(move |_, sw| sw.invoke_upload_core_jar(c.clone().into())));
        v.extend((0..4).map(|_| Step::Wait));
        v.push(Step::SaveSettings("settings-core-jars.png"));
        v.push(run(|_, sw| sw.set_core_delete_pending(sw.get_new_core_name())));
        v.push(Step::SaveSettings("settings-core-delete-confirm.png"));
        v.push(run(|_, sw| sw.set_core_delete_pending("".into())));
    }
    let n = name.clone();
    v.push(run(move |ui, _| {
        ui.set_create_name(n.clone().into());
        ui.set_create_core(0);
        ui.set_create_memory("1G".into());
        ui.set_dialog("create".into());
        ui.invoke_open_create();
    }));
    v.push(Step::Wait);
    v.push(Step::SaveMain("admin-create-dialog.png"));
    v.push(run(move |ui, _| {
        let source = ui.get_create_source_ids().row_data(ui.get_create_source().max(0) as usize).unwrap_or_default();
        ui.invoke_create_instance(
            source,
            ui.get_create_name(),
            core.clone().into(),
            ui.get_create_memory(),
            "".into(),
            false,
            true,
            "".into(),
        )
    }));
    v.push(Step::SaveMain("admin-create-busy.png"));
    v.extend((0..10).map(|_| Step::Wait));
    v.push(Step::SaveMain("admin-created.png"));
    // server.properties form
    v.push(run(|ui, _| ui.set_detail_tab(4)));
    v.extend((0..2).map(|_| Step::Wait));
    v.push(Step::SaveMain("admin-props.png"));
    v.push(run(|ui, _| {
        ui.invoke_prop_edited("motd".into(), 3, "edited by the GUI".into());
        ui.invoke_prop_edited("difficulty".into(), 1, "hard".into());
        ui.invoke_prop_edited("view-distance".into(), 2, "99".into());
    }));
    v.push(run(|ui, _| ui.invoke_save_props()));
    v.push(Step::Wait);
    v.push(Step::SaveMain("admin-props-invalid.png"));
    v.push(run(|ui, _| {
        ui.invoke_prop_edited("motd".into(), 3, "edited by the GUI".into());
        ui.invoke_prop_edited("difficulty".into(), 1, "hard".into());
        ui.invoke_prop_edited("view-distance".into(), 2, "12".into());
        ui.invoke_save_props();
    }));
    v.push(Step::Wait);
    v.push(Step::SaveMain("admin-props-saved.png"));
    // reset world (the new instance is stopped)
    let n = name.clone();
    v.push(run(move |ui, _| {
        ui.set_detail_tab(0);
        ui.set_reset_whole(true);
        ui.set_reset_new_seed(true);
        ui.set_reset_seed("12345".into());
        ui.set_typed_name(n.clone().into());
        ui.set_dialog("world-reset".into());
    }));
    v.push(Step::SaveMain("admin-reset-dialog.png"));
    v.push(run(|ui, _| {
        ui.set_reset_whole(false);
        ui.set_reset_nether(true);
    }));
    v.push(Step::SaveMain("admin-reset-partial.png"));
    v.push(run(|ui, _| {
        ui.set_reset_whole(true);
        ui.invoke_reset_world("".into(), true, "12345".into());
        ui.set_dialog("".into());
    }));
    v.extend((0..2).map(|_| Step::Wait));
    v.push(Step::SaveMain("admin-reset-done.png"));
    // downloads: one file, one folder
    v.push(run(|ui, _| {
        ui.set_detail_tab(3);
        ui.set_edit_path("server.properties".into());
        ui.invoke_download("file".into());
        ui.set_files_dir("plugins".into());
        ui.invoke_download("folder".into());
    }));
    v.extend((0..3).map(|_| Step::Wait));
    v.push(Step::SaveMain("admin-downloaded.png"));
    // delete
    let n = name;
    v.push(run(move |ui, _| {
        ui.set_typed_name(n.clone().into());
        ui.set_dialog("delete".into());
    }));
    v.push(Step::SaveMain("admin-delete-dialog.png"));
    v.push(run(|ui, _| {
        ui.invoke_delete_instance();
        ui.set_dialog("".into());
    }));
    v.extend((0..3).map(|_| Step::Wait));
    v.push(Step::SaveMain("admin-deleted.png"));
    v
}

fn bot_steps(name: String) -> Vec<Step> {
    let mut v = vec![run(move |ui, _| {
        let Some(row) = ui.get_bot_rows().iter().find(|r| !r.header && !r.empty && r.name == name.as_str()) else { return };
        ui.set_selected(row.key.clone());
        ui.set_selected_name(row.name.clone());
        ui.invoke_select(row.key);
    })];
    v.extend((0..3).map(|_| Step::Wait));
    v.push(Step::SaveBots("main-bot.png"));
    v.push(run(|ui, _| ui.set_dialog("bot-remove".into())));
    v.push(Step::SaveBots("main-bot-remove-confirm.png"));
    v.push(run(|ui, _| ui.set_dialog("".into())));
    // the ABMPT tab keeps its own placeholder while a bot is selected
    v.push(Step::SaveMain("main-bot-other-tab.png"));
    if std::env::var("ABMPT_GUI_CAPTURE_BOT_REMOVE").is_ok_and(|v| v == "1") {
        v.push(run(|ui, _| ui.invoke_delete_instance()));
        v.extend((0..3).map(|_| Step::Wait));
        v.push(Step::SaveBots("main-bot-removed.png"));
    }
    v
}

/// The account pool page of a TestDummy source (see the module comment).
fn account_steps(id: String) -> Vec<Step> {
    let mut v = Vec::new();
    v.push(run(move |_, sw| {
        sw.invoke_pick_source(id.clone().into());
        sw.set_page(5);
        sw.invoke_refresh_accounts();
    }));
    v.push(Step::Wait);
    v.push(Step::SaveSettings("settings-accounts.png"));
    v.push(run(|_, sw| {
        // The last account, which the seeded pools give bots.
        let n = sw.get_accounts().row_count();
        if let Some(a) = n.checked_sub(1).and_then(|i| sw.get_accounts().row_data(i)) {
            sw.set_account_remove_pending(a.key);
        }
    }));
    v.push(Step::SaveSettings("settings-account-remove-confirm.png"));
    v.push(run(|_, sw| sw.set_account_remove_pending("".into())));
    if let Ok(name) = std::env::var("ABMPT_GUI_CAPTURE_ACCOUNT_REMOVE") {
        v.push(run(move |_, sw| {
            if let Some(a) = sw.get_accounts().iter().find(|a| a.name == name.as_str()) {
                sw.invoke_remove_account(a.key, a.name);
            }
        }));
        v.push(Step::Wait);
        v.push(Step::SaveSettings("settings-account-removed.png"));
    }
    // A made-up pending row, to see the code box without asking Microsoft for a code.
    v.push(run(|_, sw| {
        let mut rows: Vec<crate::AccountRow> = sw.get_accounts().iter().collect();
        let sample = serde_json::json!({"signIns": [
            {"id": "signin-sample", "status": "pending",
             "login": {"userCode": "ABCD-1234", "link": "https://www.microsoft.com/link?otc=ABCD-1234",
                       "expiresAt": "2026-12-17T10:15:00.000Z"}},
            {"id": "signin-failed", "status": "failed", "error": "The sign-in code expired."}]});
        rows.extend(crate::view::account_rows(&sample));
        sw.set_accounts(crate::model(rows));
    }));
    v.push(Step::SaveSettings("settings-account-code.png"));
    v
}

fn steps(select: Option<String>) -> Vec<Step> {
    let mut v = vec![Step::Wait, Step::Wait];
    if let (Ok(name), Ok(core)) = (std::env::var("ABMPT_GUI_CAPTURE_ADMIN"), std::env::var("ABMPT_GUI_CAPTURE_ADMIN_CORE")) {
        v.extend(admin_steps(name, core));
    }
    if let Ok(name) = std::env::var("ABMPT_GUI_CAPTURE_BOT") {
        v.extend(bot_steps(name));
    }
    if let Some(name) = select {
        v.push(run(move |ui, _| {
            // The first instance with that name, in whichever source lists it.
            let Some(row) = ui.get_instances().iter().find(|r| !r.header && !r.empty && r.name == name.as_str()) else { return };
            ui.set_selected(row.key.clone());
            ui.set_selected_name(row.name.clone());
            ui.invoke_select(row.key);
        }));
        // ABMPT_GUI_CAPTURE_COMMAND=<command>: sent instead of `list`.
        let command = std::env::var("ABMPT_GUI_CAPTURE_COMMAND").unwrap_or_else(|_| "list".into());
        v.push(run(move |ui, _| ui.invoke_send_command(command.clone().into())));
        // let the charts collect a few points (one every 3 s)
        v.extend((0..8).map(|_| Step::Wait));
        v.push(Step::SaveMain("main-console.png"));
        v.push(run(|ui, _| ui.set_detail_tab(1)));
        v.push(Step::SaveMain("main-status.png"));
        v.push(run(|ui, _| ui.set_detail_tab(2)));
        v.push(Step::SaveMain("main-plugins.png"));
        v.push(run(|ui, _| {
            ui.set_detail_tab(0);
            ui.set_confirm_action("restart".into());
        }));
        v.push(Step::SaveMain("main-confirm.png"));
        v.push(run(|ui, _| ui.set_confirm_action("".into())));
        // ABMPT_GUI_CAPTURE_PLUGIN=<jar>: upload it twice (the second makes a backup), roll
        // back, then remove it, through the same callbacks as the buttons.
        if let Ok(jar) = std::env::var("ABMPT_GUI_CAPTURE_PLUGIN") {
            v.extend(plugin_steps(&jar));
        }
        // ABMPT_GUI_CAPTURE_EDIT=<path>: list, open, change and save a config file.
        if let Ok(path) = std::env::var("ABMPT_GUI_CAPTURE_EDIT") {
            v.extend(edit_steps(path));
        }
        // ABMPT_GUI_CAPTURE_TREE=<folder>,<folder>: list the whole instance, open those folders
        // of the config file tree one by one, then close the first again.
        if let Ok(folders) = std::env::var("ABMPT_GUI_CAPTURE_TREE") {
            v.extend(tree_steps(folders.split(',').map(String::from).collect()));
        }
        // ABMPT_GUI_CAPTURE_COLORS=<path>,<path>: open each config file and save it with syntax
        // colors, without them (to compare where the glyphs are) and in the dark palette.
        if let Ok(paths) = std::env::var("ABMPT_GUI_CAPTURE_COLORS") {
            v.extend(colors_steps(paths.split(',').map(String::from).collect()));
        }
        // ABMPT_GUI_CAPTURE_CONSOLE=1: made-up console lines with ANSI and § colors, for the layout.
        if std::env::var("ABMPT_GUI_CAPTURE_CONSOLE").is_ok() {
            v.extend(console_steps());
        }
        // ABMPT_GUI_CAPTURE_ACTION=restart|stop|start: run it as the confirm button would.
        if let Ok(action) = std::env::var("ABMPT_GUI_CAPTURE_ACTION") {
            v.push(run(move |ui, _| ui.invoke_action(action.clone().into())));
            v.push(Step::SaveMain("main-action-running.png"));
            v.extend((0..20).map(|_| Step::Wait));
            v.push(Step::SaveMain("main-action-done.png"));
        }
    } else {
        v.push(Step::SaveMain("main.png"));
        v.push(Step::SaveBots("main-testdummy.png"));
    }
    // ABMPT_GUI_CAPTURE_FOLD=<source id>: fold that source in the list, then unfold it.
    if let Ok(id) = std::env::var("ABMPT_GUI_CAPTURE_FOLD") {
        let id2 = id.clone();
        v.push(run(move |ui, _| ui.invoke_toggle_source(id.clone().into())));
        v.push(Step::Wait);
        v.push(Step::SaveMain("main-folded.png"));
        v.push(run(move |ui, _| ui.invoke_toggle_source(id2.clone().into())));
    }
    v.push(run(|ui, _| crate::settings_ui::show(ui, Some(0))));
    v.push(Step::SaveSettings("settings-connection.png"));
    // ABMPT_GUI_CAPTURE_SOURCES=<id>,<id>: show each source's connection tab.
    if let Ok(ids) = std::env::var("ABMPT_GUI_CAPTURE_SOURCES") {
        for id in ids.split(',').map(str::to_string).filter(|i| !i.is_empty()) {
            let file: &'static str = Box::leak(format!("settings-source-{id}.png").into_boxed_str());
            v.push(run(move |_, sw| sw.invoke_pick_source(id.clone().into())));
            v.push(Step::SaveSettings(file));
        }
    }
    v.push(run(|_, sw| sw.set_page(1)));
    v.push(Step::SaveSettings("settings-tokens.png"));
    // ABMPT_GUI_CAPTURE_TOKEN=<name>: create a token through the window, then revoke it.
    if let Ok(name) = std::env::var("ABMPT_GUI_CAPTURE_TOKEN") {
        let n2 = name.clone();
        v.push(run(move |_, sw| {
            sw.set_new_token_name(name.clone().into());
            sw.invoke_create_token(name.clone().into());
        }));
        v.push(Step::Wait);
        v.push(Step::SaveSettings("settings-token-created.png"));
        v.push(run(|_, sw| sw.set_revoke_pending(sw.get_created_name())));
        v.push(Step::SaveSettings("settings-token-revoke-confirm.png"));
        v.push(run(move |_, sw| {
            sw.invoke_revoke_token(n2.clone().into());
            sw.set_revoke_pending("".into());
        }));
        v.push(Step::Wait);
        v.push(Step::SaveSettings("settings-token-revoked.png"));
    }
    if let Ok(id) = std::env::var("ABMPT_GUI_CAPTURE_ACCOUNTS") {
        v.extend(account_steps(id));
    }
    v.push(run(|_, sw| sw.set_page(2)));
    v.push(Step::SaveSettings("settings-preferences.png"));
    v.push(run(|_, sw| sw.set_page(3)));
    v.push(Step::SaveSettings("settings-about.png"));
    v
}

/// Name of the plugin row whose file is `file` (the name comes from the jar's plugin.yml).
fn plugin_named(ui: &AppWindow, file: &str) -> slint::SharedString {
    use slint::Model;
    ui.get_plugins().iter().find(|p| p.file == file).map(|p| p.name).unwrap_or_default()
}

fn plugin_steps(jar: &str) -> Vec<Step> {
    let file = std::path::Path::new(jar).file_name().unwrap_or_default().to_string_lossy().into_owned();
    let (f1, f2) = (file.clone(), file);
    let mut v = vec![run(|ui, _| {
        ui.set_detail_tab(2);
        ui.invoke_upload_plugin();
    })];
    v.extend((0..4).map(|_| Step::Wait));
    v.push(Step::SaveMain("main-plugin-uploaded.png"));
    v.push(run(|ui, _| ui.invoke_upload_plugin()));
    v.extend((0..4).map(|_| Step::Wait));
    v.push(Step::SaveMain("main-plugin-redeployed.png"));
    v.push(run(move |ui, _| {
        ui.set_confirm_target(plugin_named(ui, &f1));
        ui.set_confirm_action("plugin-rollback".into());
    }));
    v.push(Step::SaveMain("main-plugin-rollback-confirm.png"));
    v.push(run(|ui, _| {
        ui.invoke_plugin_op("rollback".into(), ui.get_confirm_target());
        ui.set_confirm_action("".into());
    }));
    v.extend((0..3).map(|_| Step::Wait));
    v.push(Step::SaveMain("main-plugin-rolled-back.png"));
    v.push(run(move |ui, _| {
        ui.set_confirm_target(plugin_named(ui, &f2));
        ui.set_confirm_action("plugin-remove".into());
    }));
    v.push(Step::SaveMain("main-plugin-remove-confirm.png"));
    v.push(run(|ui, _| {
        ui.invoke_plugin_op("remove".into(), ui.get_confirm_target());
        ui.set_confirm_action("".into());
    }));
    v.extend((0..3).map(|_| Step::Wait));
    v.push(Step::SaveMain("main-plugin-removed.png"));
    v
}

fn tree_steps(folders: Vec<String>) -> Vec<Step> {
    let mut v = vec![
        run(|ui, _| {
            ui.set_detail_tab(3);
            ui.set_files_dir("".into());
            ui.invoke_load_files();
        }),
        Step::Wait,
        Step::SaveMain("main-files-tree.png"),
    ];
    let first = folders.first().cloned().unwrap_or_default();
    v.push(run(move |ui, _| {
        for f in &folders {
            ui.invoke_toggle_folder(f.into());
        }
    }));
    v.push(Step::SaveMain("main-files-tree-open.png"));
    v.push(run(move |ui, _| ui.invoke_toggle_folder(first.clone().into())));
    v.push(Step::SaveMain("main-files-tree-closed.png"));
    v
}

fn select(ui: &AppWindow, anchor: i32, focus: i32) {
    let serial = ui.get_edit_select().2 + 1;
    ui.set_edit_select((anchor, focus, serial));
}

fn colors_steps(paths: Vec<String>) -> Vec<Step> {
    let mut v = vec![run(|ui, _| ui.set_detail_tab(3)), Step::Wait];
    for (n, path) in paths.into_iter().enumerate() {
        let name = |what: &str| -> &'static str { Box::leak(format!("main-colors-{n}{what}.png").into_boxed_str()) };
        v.push(run(move |ui, _| {
            ui.global::<Theme>().set_appearance(1);
            ui.invoke_open_file(path.clone().into());
        }));
        v.extend([Step::Wait, Step::Wait]);
        v.push(Step::SaveMain(name("")));
        v.push(run(|ui, _| select(ui, 60, 60)));
        v.push(Step::SaveMain(name("-caret")));
        v.push(run(|ui, _| select(ui, 30, 89)));
        v.push(Step::SaveMain(name("-selected")));
        v.push(run(|ui, _| {
            let t = format!("{}x", ui.get_edit_text());
            ui.set_edit_text(t.into());
        }));
        v.push(Step::SaveMain(name("-typed")));
        v.push(run(|ui, _| ui.set_edit_colored_source("".into())));
        v.push(Step::SaveMain(name("-plain")));
        v.push(run(|ui, _| ui.global::<Theme>().set_appearance(2)));
        v.push(Step::Wait);
        v.push(Step::SaveMain(name("-dark")));
    }
    v.push(run(|ui, _| ui.global::<Theme>().set_appearance(0)));
    v
}

/// Console lines as Paper prints them with ANSI on, and a `§` RCON reply.
const SAMPLE_CONSOLE: &[(&str, i32)] = &[
    ("[12:00:00 INFO]: Starting minecraft server version 1.21.4", 0),
    ("[12:00:01 INFO]: \x1b[38;2;85;255;255m[LuckPerms] \x1b[38;2;170;170;170mLoading configuration...\x1b[0m", 0),
    ("[12:00:01 INFO]: \x1b[38;2;0;170;0m       __    \x1b[38;2;0;170;170m  LuckPerms\x1b[0m", 0),
    ("[12:00:02 WARN]: [Essentials] \x1b[38;2;255;255;85mYou are running an unsupported server version!\x1b[0m", 1),
    ("[12:00:03 ERROR]: Could not load 'plugins/Broken.jar'", 2),
    ("\tat org.bukkit.plugin.java.JavaPluginLoader.getPluginDescription(JavaPluginLoader.java:178)", 2),
    ("[12:00:04 INFO]: \x1b[1;4;95mUnderlined magenta\x1b[24;39m back to normal, \x1b[30mblack\x1b[0m and §0dark §1blue§r", 0),
    ("[12:00:05 INFO]: Done (4.512s)! For help, type \"help\"", 0),
    ("> list", 3),
    ("§6There are §c0§6 of a max of §c20§6 players online§r: ", 0),
    ("§x§f§f§7§7§0§0hex orange §x§3§3§9§9§f§fhex blue §e中文訊息 §a綠色", 0),
];

fn console_steps() -> Vec<Step> {
    let set = |dark: bool| {
        move |ui: &AppWindow, _: &SettingsState| {
            let lines: Vec<LogLine> = SAMPLE_CONSOLE.iter().map(|(t, l)| LogLine { text: (*t).into(), level: *l }).collect();
            let md = crate::view::log_markdown(&lines, dark);
            ui.set_log_text(slint::StyledText::from_markdown(&md).unwrap_or_else(|_| slint::StyledText::from_plain_text(&md)));
            // The log view takes new text when the serial changes.
            ui.set_log_serial(ui.get_log_serial() + 1000);
        }
    };
    vec![
        run(|ui, _| {
            ui.global::<Theme>().set_appearance(1);
            ui.set_detail_tab(0);
        }),
        Step::Wait,
        Step::Wait,
        run(set(false)),
        Step::SaveMain("main-console-colors-light.png"),
        run(|ui, _| ui.global::<Theme>().set_appearance(2)),
        Step::Wait,
        Step::Wait,
        run(set(true)),
        Step::SaveMain("main-console-colors-dark.png"),
        run(|ui, _| ui.global::<Theme>().set_appearance(0)),
    ]
}

fn edit_steps(path: String) -> Vec<Step> {
    let folder = path.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
    let mut v = vec![run(|ui, _| ui.set_detail_tab(3)), Step::Wait, Step::Wait];
    v.push(Step::SaveMain("main-files.png"));
    v.push(run(move |ui, _| {
        ui.set_files_dir(folder.clone().into());
        ui.invoke_load_files();
    }));
    v.push(Step::Wait);
    v.push(run(move |ui, _| ui.invoke_open_file(path.clone().into())));
    v.push(Step::Wait);
    v.push(Step::SaveMain("main-file-open.png"));
    v.push(run(|ui, _| {
        let text = format!("# edited in abmpt-gui\n{}", ui.get_edit_text());
        ui.set_edit_text(text.into());
        ui.set_edit_dirty(true);
        ui.set_confirm_target(ui.get_edit_path());
        ui.set_confirm_action("discard".into());
    }));
    v.push(Step::SaveMain("main-file-discard-confirm.png"));
    v.push(run(|ui, _| ui.set_confirm_action("".into())));
    v.push(Step::SaveMain("main-file-dirty.png"));
    v.push(run(|ui, _| ui.invoke_save_file()));
    v.push(Step::Wait);
    v.push(Step::SaveMain("main-file-saved.png"));
    v
}

pub fn start(ui: &AppWindow) {
    let Some(dir) = std::env::var_os("ABMPT_GUI_CAPTURE").map(PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let steps = steps(std::env::var("ABMPT_GUI_CAPTURE_SELECT").ok());
    let ui = ui.as_weak();
    let next = Rc::new(Cell::new(0));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(1500), move || {
        let Some(ui) = ui.upgrade() else { return };
        let sw = ui.global::<SettingsState>();
        let save = |w: &slint::Window, name: &str| {
            if let Ok(img) = w.take_snapshot() {
                let _ = image::save_buffer(dir.join(name), img.as_bytes(), img.width(), img.height(), image::ColorType::Rgba8);
            }
        };
        let n = next.get();
        next.set(n + 1);
        match steps.get(n) {
            Some(Step::Wait) => {}
            Some(Step::Run(f)) => f(&ui, &sw),
            Some(Step::SaveMain(name)) => {
                ui.global::<WindowCtl>().set_view(0);
                save(ui.window(), name);
            }
            Some(Step::SaveBots(name)) => {
                ui.global::<WindowCtl>().set_view(2);
                save(ui.window(), name);
            }
            Some(Step::SaveSettings(name)) => {
                ui.global::<WindowCtl>().set_view(1);
                save(ui.window(), name);
            }
            None => {
                let _ = slint::quit_event_loop();
            }
        }
    });
    std::mem::forget(timer);
}
