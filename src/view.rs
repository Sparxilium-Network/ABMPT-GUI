//! Turning the service's JSON replies into rows, facts and chart paths for the window.

use serde_json::Value;
use slint::{Color, ModelRc, SharedString, VecModel};

use crate::{
    AccountRow, Chart, CoreJarRow, Fact, FileRow, Hist, InstRow, LogLine, PluginRow, PropRow,
    i18n::{tr, trf},
};

pub fn status_color(status: &str) -> Color {
    match status {
        "running" => Color::from_rgb_u8(0x3c, 0xb3, 0x71),
        "starting" | "stopping" | "initializing" => Color::from_rgb_u8(0xe0, 0xa0, 0x20),
        "created" => Color::from_rgb_u8(0x50, 0x90, 0xe0),
        _ => Color::from_rgb_u8(0x90, 0x90, 0x90),
    }
}

/// A source's connection: -1 not supported yet, 0 idle, 1 connecting, 2 connected, 3 failed.
pub fn conn_color(state: i32) -> Color {
    match state {
        1 => Color::from_rgb_u8(0xe0, 0xa0, 0x20),
        2 => Color::from_rgb_u8(0x3c, 0xb3, 0x71),
        3 => Color::from_rgb_u8(0xe0, 0x50, 0x50),
        _ => Color::from_rgb_u8(0xb0, 0xb0, 0xb0),
    }
}

/// Current TPS: Paper's 1-minute average, or Folia's median region.
pub fn tps_now(s: &Value) -> Option<f64> {
    s["tps"][0].as_f64().or_else(|| s["region_tps"][1].as_f64())
}

pub fn stats_of<'a>(stats: &'a Value, name: &str) -> Option<&'a Value> {
    stats["instances"].as_array()?.iter().find(|s| s["name"] == name)
}

/// "2G" / "512M" -> MB.
pub fn memory_mb(m: &str) -> Option<f64> {
    let m = m.trim();
    let (n, unit) = m.split_at(m.len().checked_sub(1)?);
    let n: f64 = n.parse().ok()?;
    match unit {
        "G" | "g" => Some(n * 1024.0),
        "M" | "m" => Some(n),
        _ => None,
    }
}

fn fmt_mb(mb: f64) -> String {
    if mb >= 1024.0 { format!("{:.1} GB", mb / 1024.0) } else { format!("{mb:.0} MB") }
}

fn fmt_uptime(secs: u64) -> String {
    let (d, h, m) = (secs / 86400, secs / 3600 % 24, secs / 60 % 60);
    if d > 0 {
        format!("{d}d {h}h {m}m")
    } else if h > 0 {
        format!("{h}h {m}m")
    } else {
        format!("{m}m {}s", secs % 60)
    }
}

/// Position of a row in the proxy tree.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Top { children: bool },
    Child { last: bool },
}

/// Instances in list order: each proxy followed by its backends, indented under it.
pub fn rows(list: &[Value], stats: &Value) -> Vec<InstRow> {
    let name = |i: &Value| i["name"].as_str().unwrap_or("").to_string();
    let has_proxy = |i: &Value| i["proxy"].as_str().is_some_and(|p| list.iter().any(|x| x["name"] == p));
    let mut ordered: Vec<(&Value, Place)> = Vec::new();
    for top in list.iter().filter(|i| !has_proxy(i)) {
        let kids: Vec<&Value> = list.iter().filter(|i| i["proxy"] == top["name"]).collect();
        ordered.push((top, Place::Top { children: !kids.is_empty() }));
        for (n, b) in kids.iter().enumerate() {
            ordered.push((b, Place::Child { last: n + 1 == kids.len() }));
        }
    }
    ordered
        .into_iter()
        .enumerate()
        .map(|(idx, (i, place))| {
            let n = name(i);
            let s = stats_of(stats, &n);
            let status = i["status"].as_str().unwrap_or("?").to_string();
            let busy = i["busy"].as_str().map(|b| format!(" · {b}")).unwrap_or_default();
            InstRow {
                depth: matches!(place, Place::Child { .. }) as i32,
                proxy: i["kind"] == "velocity",
                has_children: place == Place::Top { children: true },
                last_child: place == Place::Child { last: true },
                group_start: idx > 0 && matches!(place, Place::Top { .. }),
                status_color: status_color(&status),
                status: format!("{}{busy}", crate::i18n::status(&status)).into(),
                players: i["online_players"].as_u64().map(|p| p.to_string()).unwrap_or("-".into()).into(),
                cpu: s.and_then(|s| s["cpu_percent"].as_f64()).map(|c| format!("{c:.0}%")).unwrap_or("-".into()).into(),
                mem: s.and_then(|s| s["rss_mb"].as_f64()).map(fmt_mb).unwrap_or("-".into()).into(),
                tps: s.and_then(tps_now).map(|t| format!("{t:.1}")).unwrap_or("-".into()).into(),
                name: n.into(),
                ..Default::default()
            }
        })
        .collect()
}

/// Split a `bot-list` reply into the bots (each given `name` = its bot name, so they are
/// found like instances) and the rest (`maxBots`, `idleTimeoutMinutes`).
pub fn split_bot_list(r: Result<Value, String>) -> (Result<Value, String>, Result<Value, String>) {
    match r {
        Ok(Value::Object(mut m)) => {
            let bots = match m.remove("bots") {
                Some(Value::Array(a)) => a
                    .into_iter()
                    .filter_map(|mut b| {
                        let name = b["bot"].as_str()?.to_string();
                        b["name"] = Value::String(name);
                        Some(b)
                    })
                    .collect(),
                _ => Vec::new(),
            };
            (Ok(Value::Array(bots)), Ok(Value::Object(m)))
        }
        Ok(_) => (Err("unexpected reply from bot-list".into()), Ok(Value::Null)),
        Err(e) => (Err(e.clone()), Err(e)),
    }
}

/// `bot-log` text: `lastId=<n>`, then one message per line (`(no messages)` when none).
/// None when the first line is not `lastId=`.
pub fn parse_bot_log(text: &str) -> Option<(u64, Vec<LogLine>)> {
    let mut lines = text.lines();
    let last = lines.next()?.strip_prefix("lastId=")?.trim().parse().ok()?;
    let out = lines
        .filter(|l| !l.is_empty() && *l != "(no messages)" && *l != "(more entries available)")
        .map(|l| LogLine { text: l.into(), level: l.contains(" [event]") as i32 })
        .collect();
    Some((last, out))
}

pub fn bot_color(state: &str) -> Color {
    match state {
        "online" => Color::from_rgb_u8(0x3c, 0xb3, 0x71),
        "connecting" => Color::from_rgb_u8(0xe0, 0xa0, 0x20),
        _ => Color::from_rgb_u8(0x90, 0x90, 0x90),
    }
}

/// A sign-in link the GUI may open in the browser: https on a Microsoft host only, since the URL
/// comes from the service. Hosts: microsoft.com, live.com, microsoftonline.com and their subdomains.
pub fn link_ok(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = &rest[..end];
    if host.is_empty() || host.contains(['@', ':', '\\']) || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let host = host.to_ascii_lowercase();
    ["microsoft.com", "live.com", "microsoftonline.com"]
        .iter()
        .any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

fn account_color(status: &str) -> Color {
    match status {
        "ok" => Color::from_rgb_u8(0x3c, 0xb3, 0x71),
        "pending" => Color::from_rgb_u8(0xe0, 0xa0, 0x20),
        "failed" | "needs-login" => Color::from_rgb_u8(0xe0, 0x50, 0x50),
        _ => Color::from_rgb_u8(0x90, 0x90, 0x90),
    }
}

/// `account-list` of the admin channel: the accounts, then the sign-ins still waiting or failed.
pub fn account_rows(v: &Value) -> Vec<AccountRow> {
    let s = |a: &Value, k: &str| a[k].as_str().unwrap_or("").to_string();
    let mut rows = Vec::new();
    for a in v["accounts"].as_array().into_iter().flatten() {
        let status = s(a, "status");
        let used: Vec<&str> = a["usedBy"].as_array().map(|u| u.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        rows.push(AccountRow {
            key: s(a, "uuid").into(),
            name: s(a, "name").into(),
            uuid: s(a, "uuid").into(),
            status_text: match status.as_str() {
                "ok" => tr("account.status_ok"),
                "needs-login" => tr("account.status_needs_login"),
                other => other,
            }
            .into(),
            status_color: account_color(&status),
            used_by: used.join(", ").into(),
            error: s(a, "error").into(),
            needs_login: status == "needs-login",
            ..Default::default()
        });
    }
    for g in v["signIns"].as_array().into_iter().flatten() {
        let status = s(g, "status");
        let login = &g["login"];
        let pending = status == "pending";
        let has_code = pending && login["userCode"].is_string();
        rows.push(AccountRow {
            key: s(g, "id").into(),
            name: tr(if pending { "account.signin_pending" } else { "account.signin_failed" }).into(),
            status_text: tr(if pending { "account.status_pending" } else { "account.status_failed" }).into(),
            status_color: account_color(&status),
            error: s(g, "error").into(),
            sign_in: true,
            pending,
            code: if has_code { s(login, "userCode").into() } else { "".into() },
            link: if has_code { login["link"].as_str().or(login["verificationUri"].as_str()).unwrap_or("").into() } else { "".into() },
            expires: if has_code { fmt_iso(&login["expiresAt"]).into() } else { "".into() },
            ..Default::default()
        });
    }
    rows
}

/// Bots under a TestDummy source: name, state and the server it joined.
pub fn bot_rows(list: &[Value]) -> Vec<InstRow> {
    list.iter()
        .enumerate()
        .map(|(idx, b)| {
            let state = b["state"].as_str().unwrap_or("?");
            let server = b["server"].as_str().unwrap_or("");
            InstRow {
                name: b["name"].as_str().unwrap_or("").into(),
                status: format!("{} · {server}", crate::i18n::bot_state(state)).into(),
                status_color: bot_color(state),
                group_start: idx > 0,
                ..Default::default()
            }
        })
        .collect()
}

/// The header note of a connected TestDummy source: bot count and limit.
pub fn bot_summary(count: usize, info: &Value) -> String {
    match info["maxBots"].as_u64() {
        Some(max) => trf("bot.summary_max", &[("count", &count), ("max", &max)]),
        None => trf("bot.summary", &[("count", &count)]),
    }
}

/// `2026-12-17T10:00:00.000Z` → `2026-12-17 10:00:00 UTC`.
fn fmt_iso(v: &Value) -> String {
    let Some(t) = v.as_str() else { return String::new() };
    match t.strip_suffix('Z').and_then(|t| t.split_once('T')) {
        Some((d, time)) => format!("{d} {} UTC", time.split('.').next().unwrap_or(time)),
        None => t.to_string(),
    }
}

/// The facts shown for a selected bot.
pub fn bot_facts(b: &Value) -> Vec<Fact> {
    let mut f = Vec::new();
    let mut add = |k: &'static str, v: String| {
        if !v.is_empty() {
            f.push(Fact { key: tr(k).into(), value: v.into() });
        }
    };
    let str_of = |k: &str| b[k].as_str().unwrap_or("").to_string();
    add("bot.fact_server", str_of("server"));
    add("bot.fact_account", str_of("account"));
    add("bot.fact_version", str_of("version"));
    add("bot.fact_last_error", str_of("lastError"));
    add("bot.fact_disconnect", str_of("lastDisconnectReason"));
    add("bot.fact_created", fmt_iso(&b["createdAt"]));
    add("bot.fact_last_used", fmt_iso(&b["lastUsed"]));
    add("bot.fact_removed_after", fmt_iso(&b["removedIfIdleUntil"]));
    f
}

pub fn host_text(stats: &Value) -> String {
    let h = &stats["host"];
    let mut parts = Vec::new();
    if let Some(c) = h["cpus"].as_u64() {
        parts.push(trf("host.cpus", &[("count", &c)]));
    }
    if let Some(l) = h["load_avg"][0].as_f64() {
        parts.push(trf("host.load", &[("load", &format!("{l:.2}"))]));
    }
    if let (Some(t), Some(a)) = (h["mem_total_mb"].as_f64(), h["mem_available_mb"].as_f64()) {
        parts.push(trf("host.memory", &[("free", &fmt_mb(a)), ("total", &fmt_mb(t))]));
    }
    if parts.is_empty() { String::new() } else { trf("host.line", &[("parts", &parts.join(" · "))]) }
}

pub fn facts(d: &Value, s: Option<&Value>) -> Vec<Fact> {
    let mut f = Vec::new();
    let mut add = |k: &'static str, v: String| {
        if !v.is_empty() {
            f.push(Fact { key: tr(k).into(), value: v.into() });
        }
    };
    let str_of = |k: &str| d[k].as_str().unwrap_or("").to_string();
    let kind = tr(if d["kind"] == "velocity" { "fact.kind_proxy" } else { "fact.kind_server" });
    add("fact.kind", kind.into());
    add("fact.proxy", str_of("proxy"));
    let backends: Vec<_> = d["backends"].as_array().into_iter().flatten().filter_map(|b| b.as_str()).collect();
    add("fact.backends", backends.join(", "));
    add("fact.core_jar", str_of("core_jar"));
    add("fact.game_port", d["game_port"].as_u64().map(|p| p.to_string()).unwrap_or_default());
    add("fact.memory", str_of("memory"));
    add("fact.java", str_of("java"));
    add("fact.autostart", tr(if d["autostart"].as_bool() == Some(true) { "common.yes" } else { "common.no" }).into());
    add("fact.online_players", d["online_players"].as_u64().map(|p| p.to_string()).unwrap_or_default());
    if let Some(s) = s {
        add("fact.uptime", s["uptime_secs"].as_u64().map(fmt_uptime).unwrap_or_default());
        add("fact.pid", s["pid"].as_u64().map(|p| p.to_string()).unwrap_or_default());
        add("fact.threads", s["threads"].as_u64().map(|p| p.to_string()).unwrap_or_default());
        let three = |k: &str| {
            let t: Vec<_> = s[k].as_array().into_iter().flatten().filter_map(|x| x.as_f64()).map(|x| format!("{x:.2}")).collect();
            t.join(" / ")
        };
        add("fact.tps", three("tps"));
        add("fact.region_tps", three("region_tps"));
    }
    add("fact.busy", str_of("busy"));
    add("fact.last_exit", str_of("last_exit"));
    f
}

/// Rows of the Plugins tab from `plugin_list` (installed jars and their backups).
pub fn plugin_rows(v: &Value) -> Vec<PluginRow> {
    let backups = |name: &str| {
        v["backups"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|b| b["plugin"] == name)
            .and_then(|b| b["backups"].as_array())
            .map_or(0, Vec::len)
    };
    v["installed"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            let name = p["name"].as_str().unwrap_or("?");
            PluginRow {
                name: name.into(),
                version: p["version"].as_str().unwrap_or(tr("plugins.no_version")).into(),
                file: p["file"].as_str().unwrap_or("").into(),
                backups: backups(name) as i32,
            }
        })
        .collect()
}

/// Status line after `plugin_deploy` (always without restart).
pub fn deploy_summary(name: &str, v: &Value) -> String {
    let plugin = v["plugin"].as_str().unwrap_or("?");
    let version = v["version"].as_str().unwrap_or("");
    let mut t = trf("plugins.deployed", &[("plugin", &plugin), ("version", &version), ("name", &name)]);
    let replaced: Vec<&str> = v["replaced"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if !replaced.is_empty() {
        t.push(' ');
        t.push_str(&trf("plugins.replaced", &[("files", &replaced.join(", "))]));
    }
    t
}

/// Rows of the server.properties form from `properties_get`'s `settable` list. The type
/// label is `boolean`, `integer LO..HI`, `one of: a, b` or `text (...)`.
/// After a language change: the property descriptions shown in the form, in the new language.
pub fn retranslate_props(props: &ModelRc<PropRow>) {
    use slint::Model;
    for i in 0..props.row_count() {
        if let Some(mut row) = props.row_data(i)
            && let Some(desc) = crate::i18n::prop_desc(&row.key)
        {
            row.desc = desc.into();
            props.set_row_data(i, row);
        }
    }
}

pub fn prop_rows(v: &Value) -> Vec<PropRow> {
    v["settable"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            let ty = p["type"].as_str().unwrap_or("");
            let (kind, options, hint): (i32, Vec<SharedString>, String) = if ty == "boolean" {
                (0, vec![], String::new())
            } else if let Some(list) = ty.strip_prefix("one of: ") {
                (1, list.split(", ").map(SharedString::from).collect(), String::new())
            } else if let Some(range) = ty.strip_prefix("integer ") {
                (2, vec![], range.replace("..", " – "))
            } else {
                (3, vec![], String::new())
            };
            let value = p["value"].as_str();
            let mut options = options;
            // The combo box needs its value in the list (an unset field has "").
            if kind == 1 && !options.iter().any(|o| o == value.unwrap_or("")) {
                options.insert(0, value.unwrap_or("").into());
            }
            PropRow {
                key: p["key"].as_str().unwrap_or("?").into(),
                value: value.unwrap_or("").into(),
                unset: value.is_none(),
                kind,
                options: ModelRc::from(std::rc::Rc::new(VecModel::from(options))),
                hint: hint.into(),
                new_world: p["effect"] == "new_world",
                desc: crate::i18n::prop_desc(p["key"].as_str().unwrap_or(""))
                    .or(p["description"].as_str())
                    .unwrap_or("")
                    .into(),
            }
        })
        .collect()
}

/// The value `properties_set` expects for an edited field.
pub fn prop_value(kind: i32, text: &str) -> Value {
    match kind {
        0 => Value::Bool(text == "true"),
        _ => Value::String(text.to_string()),
    }
}

/// Status line after `properties_set`.
pub fn props_summary(v: &Value) -> String {
    let changed = v["changed"].as_array().map_or(0, Vec::len);
    let mut t = if changed == 0 {
        tr("props.unchanged").to_string()
    } else {
        trf("props.saved", &[("count", &changed)])
    };
    if v["changed"].as_array().into_iter().flatten().any(|c| c["effect"] == "new_world") {
        t.push(' ');
        t.push_str(tr("props.new_world_note"));
    }
    t
}

pub fn core_rows(v: &Value) -> Vec<CoreJarRow> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|j| CoreJarRow {
            name: j["name"].as_str().unwrap_or("?").into(),
            label: j["original_filename"].as_str().or(j["label"].as_str()).unwrap_or("").into(),
            size: fmt_size(j["size"].as_u64().unwrap_or(0)).into(),
            imported: j["imported_at"].as_str().unwrap_or("").into(),
        })
        .collect()
}

/// A core jar name from a file name: `Folia-26.3-26.jar` -> `folia-26-3-26`.
pub fn jar_name_from_file(file: &str) -> String {
    let stem = file.strip_suffix(".jar").or(file.strip_suffix(".JAR")).unwrap_or(file);
    let mut out = String::new();
    for c in stem.chars() {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').chars().take(32).collect::<String>().trim_end_matches('-').to_string()
}

/// Status line after `instance_create`.
/// Versions offered for a download (newest first; pre-releases only with `unstable`) and a
/// hint for each: the Java it needs and whether PaperMC still supports it.
pub fn core_versions(v: &Value, unstable: bool) -> (Vec<String>, Vec<String>) {
    v.as_array()
        .into_iter()
        .flatten()
        .filter(|e| unstable || e["prerelease"] != true)
        .filter(|e| e["builds"].as_u64().unwrap_or(0) > 0)
        .filter_map(|e| {
            let id = e["version"].as_str()?.to_string();
            let mut hint = e["java_minimum"].as_u64().map(|j| trf("core.hint_java", &[("java", &j)])).unwrap_or_default();
            if e["support"] == "UNSUPPORTED" {
                if !hint.is_empty() {
                    hint.push_str(" · ");
                }
                hint.push_str(tr("core.hint_unsupported"));
            }
            Some((id, hint))
        })
        .unzip()
}

/// Status line after core_jar_download.
pub fn core_download_summary(v: &Value) -> String {
    let name = v["core_jar"]["name"].as_str().unwrap_or("?");
    if v["already_present"] == true {
        return trf("core.already_present", &[("name", &name)]);
    }
    let b = &v["build"];
    trf(
        "core.downloaded",
        &[
            ("name", &name),
            ("project", &b["project"].as_str().unwrap_or("?")),
            ("version", &b["version"].as_str().unwrap_or("?")),
            ("build", &b["build"].as_u64().unwrap_or(0)),
        ],
    )
}

pub fn create_summary(name: &str, v: &Value) -> String {
    // The instance summary is flattened into the reply.
    let port = v["game_port"].as_u64().unwrap_or(0);
    let mut t = trf("create.done", &[("name", &name), ("port", &port)]);
    let all = v["default_plugins"].as_array().cloned().unwrap_or_default();
    let ok: Vec<String> = all
        .iter()
        .filter(|p| p["installed"] == true)
        .map(|p| format!("{} {}", p["plugin"].as_str().unwrap_or("?"), p["version"].as_str().unwrap_or("")).trim().to_string())
        .collect();
    let failed: Vec<&str> = all.iter().filter(|p| p["installed"] != true).filter_map(|p| p["plugin"].as_str()).collect();
    if !ok.is_empty() {
        t.push(' ');
        t.push_str(&trf("create.plugins", &[("plugins", &ok.join(", "))]));
    }
    if !failed.is_empty() {
        t.push(' ');
        t.push_str(&trf("create.not_installed", &[("plugins", &failed.join(", "))]));
    }
    t
}

/// `file_read` puts a note above a file with masked values; the editor shows the file without
/// it (the hint under the editor says the same). The service also drops it on write.
pub fn strip_read_note(text: String) -> String {
    match text.split_once('\n') {
        Some((first, rest)) if first.starts_with("# [abmpt] ") && first.contains("__ABMPT_REDACTED__") => rest.to_string(),
        _ => text,
    }
}

/// Text files the service lets you edit (same list as the service's file_write).
const CONFIG_EXTS: &[&str] = &[
    "yml", "yaml", "json", "json5", "properties", "toml", "conf", "hocon", "cfg", "ini", "txt", "xml", "lang", "csv",
];

pub fn is_config_file(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, x)| CONFIG_EXTS.contains(&x.to_ascii_lowercase().as_str()))
}

pub fn fmt_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    }
}

/// Editable files from a `file_list` reply: entries look like `path  (123 bytes)` for files
/// and `path/` for folders. Returns the rows and whether the listing was cut short.
pub fn file_rows(v: &Value) -> (Vec<FileRow>, bool) {
    let rows = v["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let (path, rest) = e.as_str()?.rsplit_once("  (")?;
            let bytes: u64 = rest.strip_suffix(" bytes)")?.parse().ok()?;
            is_config_file(path).then(|| FileRow {
                path: path.into(),
                name: path.into(),
                size: fmt_size(bytes).into(),
                ..Default::default()
            })
        })
        .collect();
    (rows, v["truncated"].as_bool().unwrap_or(false))
}

#[derive(Default)]
struct Folder<'a> {
    dirs: std::collections::BTreeMap<String, Folder<'a>>,
    files: Vec<(&'a str, &'a FileRow)>,
    count: usize,
}

/// Tree rows for the files below `dir`: folders first, then files, each sorted by name
/// (case-insensitive); only folders in `open` (paths relative to the instance) show what is
/// inside. A folder's size column shows how many files it holds.
pub fn file_tree(files: &[FileRow], dir: &str, open: &[String]) -> Vec<FileRow> {
    let prefix = if dir.is_empty() { String::new() } else { format!("{dir}/") };
    let mut root = Folder::default();
    for f in files {
        let rel = f.path.strip_prefix(prefix.as_str()).unwrap_or(&f.path);
        let mut parts: Vec<&str> = rel.split('/').filter(|p| !p.is_empty()).collect();
        let Some(name) = parts.pop() else { continue };
        let mut node = &mut root;
        node.count += 1;
        for p in parts {
            node = node.dirs.entry(p.to_string()).or_default();
            node.count += 1;
        }
        node.files.push((name, f));
    }
    let mut out = Vec::new();
    emit(&root, &prefix, 0, open, &mut out);
    out
}

fn emit(node: &Folder, base: &str, depth: i32, open: &[String], out: &mut Vec<FileRow>) {
    let mut dirs: Vec<_> = node.dirs.iter().collect();
    dirs.sort_by_key(|(n, _)| n.to_lowercase());
    for (name, sub) in dirs {
        let path = format!("{base}{name}");
        let is_open = open.contains(&path);
        out.push(FileRow {
            path: path.as_str().into(),
            name: name.as_str().into(),
            size: trf("files.folder_count", &[("count", &sub.count.to_string())]).into(),
            depth,
            folder: true,
            open: is_open,
        });
        if is_open {
            emit(sub, &format!("{path}/"), depth + 1, open, out);
        }
    }
    let mut files = node.files.clone();
    files.sort_by_key(|(n, _)| n.to_lowercase());
    for (name, f) in files {
        out.push(FileRow { name: name.into(), depth, ..f.clone() });
    }
}

/// Folders above `path` (relative to the instance), outermost first; none when `path` is not
/// below `dir`.
pub fn ancestors(path: &str, dir: &str) -> Vec<String> {
    let rel = if dir.is_empty() {
        path
    } else {
        match path.strip_prefix(dir).and_then(|r| r.strip_prefix('/')) {
            Some(r) => r,
            None => return Vec::new(),
        }
    };
    let parts: Vec<&str> = rel.split('/').collect();
    let base = if dir.is_empty() { String::new() } else { format!("{dir}/") };
    (1..parts.len()).map(|i| format!("{base}{}", parts[..i].join("/"))).collect()
}

/// SVG path through `v` scaled to 0..max, newest point at the right edge of a 120 x 100 box.
pub fn path(v: &[f64], max: f64) -> String {
    if v.len() < 2 || max <= 0.0 {
        return String::new();
    }
    let x0 = 120.0 - (v.len() - 1) as f64;
    v.iter()
        .enumerate()
        .map(|(i, y)| {
            let y = 100.0 - (y / max).clamp(0.0, 1.0) * 100.0;
            format!("{} {:.1} {:.1}", if i == 0 { "M" } else { "L" }, x0 + i as f64, y)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn nice_max(m: f64, step: f64) -> f64 {
    ((m / step).ceil() * step).max(step)
}

pub fn charts(d: &Value, h: Option<&Hist>, s: Option<&Value>) -> Vec<Chart> {
    let empty = Hist::default();
    let h = h.unwrap_or(&empty);
    let v = |q: &std::collections::VecDeque<f64>| q.iter().copied().collect::<Vec<f64>>();
    let peak = |q: &[f64]| q.iter().copied().fold(0.0, f64::max);
    let (cpu, rss, tps, players) = (v(&h.cpu), v(&h.rss), v(&h.tps), v(&h.players));
    let cur = |k: &str| s.and_then(|s| s[k].as_f64());

    let cpu_max = nice_max(peak(&cpu).max(100.0), 100.0);
    let limit = d["memory"].as_str().and_then(memory_mb).unwrap_or(0.0);
    let mem_max = nice_max(peak(&rss).max(limit * 1.3), 512.0);
    let limit_path = if limit > 0.0 {
        let y = 100.0 - limit / mem_max * 100.0;
        format!("M 0 {y:.1} L 120 {y:.1}")
    } else {
        String::new()
    };
    let players_max = nice_max(peak(&players), 5.0);
    let is_proxy = d["kind"] == "velocity";

    vec![
        Chart {
            title: tr("chart.cpu").into(),
            now: cur("cpu_percent").map(|c| format!("{c:.1}%")).unwrap_or("-".into()).into(),
            path: path(&cpu, cpu_max).into(),
            limit_path: "".into(),
            top: format!("{cpu_max:.0}%").into(),
            bottom: "0".into(),
            line_color: Color::from_rgb_u8(0x40, 0x90, 0xe0),
        },
        Chart {
            title: tr("chart.memory").into(),
            now: cur("rss_mb").map(fmt_mb).unwrap_or("-".into()).into(),
            path: path(&rss, mem_max).into(),
            limit_path: limit_path.into(),
            top: fmt_mb(mem_max).into(),
            bottom: "0".into(),
            line_color: Color::from_rgb_u8(0x9a, 0x60, 0xd0),
        },
        Chart {
            title: tr(if is_proxy {
                "chart.tps_proxy"
            } else if s.is_some_and(|s| s["region_tps"].is_array()) {
                "chart.tps_folia"
            } else {
                "chart.tps_paper"
            })
            .into(),
            now: s.and_then(tps_now).map(|t| format!("{t:.2}")).unwrap_or("-".into()).into(),
            path: if is_proxy { String::new() } else { path(&tps, 20.0) }.into(),
            limit_path: "".into(),
            top: "20".into(),
            bottom: "0".into(),
            line_color: Color::from_rgb_u8(0x3c, 0xb3, 0x71),
        },
        Chart {
            title: tr("chart.players").into(),
            now: d["online_players"].as_u64().map(|p| p.to_string()).unwrap_or("-".into()).into(),
            path: path(&players, players_max).into(),
            limit_path: "".into(),
            top: format!("{players_max:.0}").into(),
            bottom: "0".into(),
            line_color: Color::from_rgb_u8(0xe0, 0x90, 0x30),
        },
    ]
}

/// Paper logs two lines for every RCON connection, including the service's own status reads.
/// Velocircon (RCON on a Velocity proxy) logs every connection, its login, the command and the
/// command's output at INFO; the service's own status reads (`glist`) cause most of them.
fn is_rcon_noise(l: &str) -> bool {
    (l.contains("Thread RCON Client") && (l.ends_with(" started") || l.ends_with(" shutting down")))
        || l.contains("/INFO] [velocircon]:")
}

/// Log text from logs_tail -> colored lines. A stack trace keeps the level of its entry.
pub fn log_lines(text: &str, hide_rcon: bool) -> Vec<LogLine> {
    let mut level = 0;
    text.lines()
        .enumerate()
        // The header naming where the lines come from (the log file, or the console output).
        .filter(|(i, l)| !(l.starts_with("# logs/latest.log:") || (*i == 0 && l.starts_with("# "))))
        .map(|(_, l)| (l, crate::ansi::strip(l)))
        .filter(|(_, p)| !(hide_rcon && is_rcon_noise(p)))
        .map(|(l, p)| {
            if p.starts_with('[') {
                level = if p.contains("ERROR]") || p.contains("FATAL]") {
                    2
                } else if p.contains("WARN]") {
                    1
                } else {
                    0
                };
            }
            LogLine { text: l.into(), level }
        })
        .collect()
}

/// A console command sent from the window, shown inside the log.
#[derive(Clone)]
pub struct CmdBlock {
    pub id: u64,
    /// Text of the log line that was last when the command was sent (None: the log was empty).
    pub anchor: Option<String>,
    /// The echoed command, then its result.
    pub lines: Vec<LogLine>,
}

/// The server log with each command block placed after its anchor line. A block whose anchor
/// is no longer in the log tail (or was empty) is older than every line shown, so it goes on top.
pub fn merge_log(logs: &[LogLine], blocks: &[CmdBlock]) -> Vec<LogLine> {
    // position = number of log lines before the block
    let mut placed: Vec<(usize, &CmdBlock)> = blocks
        .iter()
        .map(|b| {
            let at = b.anchor.as_deref().and_then(|a| logs.iter().rposition(|l| l.text.as_str() == a)).map_or(0, |i| i + 1);
            (at, b)
        })
        .collect();
    placed.sort_by_key(|(at, _)| *at);
    let mut out = Vec::with_capacity(logs.len() + placed.iter().map(|(_, b)| b.lines.len()).sum::<usize>());
    let mut next = placed.into_iter().peekable();
    for i in 0..=logs.len() {
        while let Some((_, b)) = next.next_if(|(at, _)| *at == i) {
            out.extend(b.lines.iter().cloned());
        }
        if let Some(l) = logs.get(i) {
            out.push(l.clone());
        }
    }
    out
}

/// Color of a log line level (1 warning, 2 error, 3 command echo); None = default text color.
fn level_color(level: i32) -> Option<&'static str> {
    match level {
        1 => Some("#d09020"),
        2 => Some("#e05050"),
        3 => Some("#4090e0"),
        _ => None,
    }
}

/// One log line as markdown text that shows exactly as written: ASCII punctuation is
/// backslash-escaped (no emphasis, links, HTML or entities), leading spaces and tabs become
/// no-break spaces (markdown would drop them), and an empty line becomes one no-break space.
fn escape_markdown(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + 8);
    escape_markdown_into(line, &mut true, &mut out);
    if out.is_empty() {
        out.push('\u{a0}');
    }
    out
}

/// Appends `part` of a line escaped as in [`escape_markdown`]; `leading` is true while only
/// spaces and tabs have been seen on the line so far.
pub fn escape_markdown_into(part: &str, leading: &mut bool, out: &mut String) {
    for ch in part.chars() {
        if *leading && (ch == ' ' || ch == '\t') {
            out.push_str(if ch == '\t' { "\u{a0}\u{a0}\u{a0}\u{a0}" } else { "\u{a0}" });
            continue;
        }
        *leading = false;
        if ch.is_ascii_punctuation() {
            out.push('\\');
        }
        if !ch.is_control() {
            out.push(ch);
        }
    }
}

/// The log as markdown for a `StyledText`: one paragraph per line, colored by level, and by
/// the line's own console colors (ANSI or `§` codes) where it has them, made readable on the
/// dark or light palette.
pub fn log_markdown(lines: &[LogLine], dark: bool) -> String {
    lines
        .iter()
        .map(|l| {
            let level = level_color(l.level);
            if !crate::ansi::has_codes(&l.text) {
                let text = escape_markdown(&l.text);
                return match level {
                    Some(c) => format!("<font color=\"{c}\">{text}</font>"),
                    None => text,
                };
            }
            let mut out = String::new();
            let mut leading = true;
            for (style, part) in crate::ansi::runs(&l.text) {
                let mut text = String::new();
                escape_markdown_into(&part, &mut leading, &mut text);
                if text.is_empty() {
                    continue;
                }
                let color = style.color.map(|c| crate::ansi::readable(c, dark));
                let text = if style.underline { format!("<u>{text}</u>") } else { text };
                match color.as_deref().or(level) {
                    Some(c) => out.push_str(&format!("<font color=\"{c}\">{text}</font>")),
                    None => out.push_str(&text),
                }
            }
            if out.is_empty() {
                out.push('\u{a0}');
            }
            out
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The verb of an action ("start", "stop", "restart") in the window's language.
pub fn action_word(action: &str) -> &'static str {
    match action {
        "start" => tr("action.start"),
        "stop" => tr("action.stop"),
        "restart" => tr("action.restart"),
        _ => "?",
    }
}

pub fn action_summary(action: &str, name: &str, r: Result<String, String>) -> String {
    let failed = |why: &str| trf("action.failed", &[("action", &action_word(action)), ("name", &name), ("error", &why)]);
    let t = match r {
        Err(e) => return failed(e.lines().next().unwrap_or("")),
        Ok(t) => t,
    };
    let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
    let boot = if action == "restart" { &v["boot"] } else { &v };
    let secs = |x: &Value| format!("{:.1}", x["seconds"].as_f64().unwrap_or(0.0));
    match action {
        "stop" if v["forced_kill"] == true => trf("action.stopped_forced", &[("name", &name), ("seconds", &secs(&v))]),
        "stop" => trf("action.stopped", &[("name", &name), ("seconds", &secs(&v))]),
        _ if boot["ok"] == true => trf(
            if action == "restart" {
                "action.restarted"
            } else {
                "action.started"
            },
            &[
                ("name", &name),
                ("seconds", &secs(boot)),
                ("errors", &boot["error_count"].as_u64().unwrap_or(0)),
                ("warnings", &boot["warning_count"].as_u64().unwrap_or(0)),
            ],
        ),
        _ => failed(boot["failure"].as_str().unwrap_or(tr("action.see_log"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ln(t: &str) -> LogLine {
        LogLine { text: t.into(), level: 0 }
    }
    fn texts(v: &[LogLine]) -> Vec<String> {
        v.iter().map(|l| l.text.to_string()).collect()
    }

    #[test]
    fn command_output_goes_after_its_anchor() {
        let logs = [ln("a"), ln("b"), ln("c")];
        let blocks = [
            CmdBlock { id: 1, anchor: Some("b".into()), lines: vec![ln("> list"), ln("0 players")] },
            CmdBlock { id: 2, anchor: Some("gone".into()), lines: vec![ln("> old")] },
            CmdBlock { id: 3, anchor: Some("c".into()), lines: vec![ln("> tps")] },
            CmdBlock { id: 4, anchor: Some("c".into()), lines: vec![ln("> next")] },
        ];
        assert_eq!(texts(&merge_log(&logs, &blocks)), ["> old", "a", "b", "> list", "0 players", "c", "> tps", "> next"]);
        assert_eq!(texts(&merge_log(&[], &blocks[..1])), ["> list", "0 players"]);
    }

    #[test]
    fn bot_list_and_log() {
        let reply = serde_json::json!({
            "maxBots": 10, "idleTimeoutMinutes": 30,
            "bots": [{"bot": "Alice", "server": "mc:25565", "state": "online", "createdAt": "2026-12-17T10:00:00.000Z"}, {"x": 1}]
        });
        let (list, info) = split_bot_list(Ok(reply));
        let list = list.unwrap();
        assert_eq!(list.as_array().unwrap().len(), 1);
        assert_eq!(list[0]["name"], "Alice");
        assert_eq!(info.unwrap()["maxBots"], 10);
        assert!(split_bot_list(Err("x".into())).0.is_err());
        assert_eq!(fmt_iso(&list[0]["createdAt"]), "2026-12-17 10:00:00 UTC");
        let rows = bot_rows(list.as_array().unwrap());
        assert_eq!(rows[0].name, "Alice");

        let (last, lines) = parse_bot_log("lastId=12\n#11 10:00:00 [chat] <Bob> hi\n#12 10:00:01 [event] spawned\n(more entries available)").unwrap();
        assert_eq!(last, 12);
        assert_eq!(lines.len(), 2);
        assert_eq!((lines[0].level, lines[1].level), (0, 1));
        assert_eq!(parse_bot_log("lastId=0\n(no messages)").unwrap(), (0, vec![]));
        assert!(parse_bot_log("No bot named x").is_none());
    }

    #[test]
    fn log_markdown_keeps_text_as_written() {
        let plain = |t: &str| slint::StyledText::from_plain_text(t);
        let md = |t: &str| slint::StyledText::from_markdown(&escape_markdown(t)).expect("parses");
        let tricky = "[12:00] *a* _b_ <b>c</b> &amp; [d](e) `f` # g 1. h \\ ~~i~~ ---";
        assert_eq!(md(tricky), plain(tricky));
        assert_eq!(md("- 1. ==="), plain("- 1. ==="));
        assert_eq!(md("\tat x.Y(Z.java:1)"), plain("\u{a0}\u{a0}\u{a0}\u{a0}at x.Y(Z.java:1)"));
        assert_eq!(md(""), plain("\u{a0}"));
        let lines = [
            LogLine { text: "warn".into(), level: 1 },
            LogLine { text: "plain".into(), level: 0 },
            LogLine { text: "> list".into(), level: 3 },
        ];
        let all = log_markdown(&lines, true);
        assert_eq!(all, "<font color=\"#d09020\">warn</font>\n\nplain\n\n<font color=\"#4090e0\">\\> list</font>");
        assert!(slint::StyledText::from_markdown(&all).is_ok());
    }

    #[test]
    fn console_colors() {
        // Paper's console with ANSI on: the level and noise checks see the text without codes.
        let text = "# console output (colors)\n\x1b[33m[12:00:00 WARN]: \x1b[0mslow\n  at x\n[12:00:01 INFO]: §aThere are §c0§a of 20\n\x1b[2m[12:00:02 INFO]: Thread RCON Client /127.0.0.1 started\x1b[0m";
        let lines = log_lines(text, true);
        assert_eq!(lines.len(), 3);
        assert_eq!((lines[0].level, lines[1].level, lines[2].level), (1, 1, 0));
        let md = log_markdown(&lines, true);
        let st = slint::StyledText::from_markdown(&md).expect("parses");
        let shown = format!("{st:?}");
        for want in ["\"[12:00:00 WARN]: slow\"", "\"\\u{a0}\\u{a0}at x\"", "\"[12:00:01 INFO]: There are 0 of 20\""] {
            assert!(shown.contains(want), "{want} in {shown}");
        }
        assert!(md.contains("#55ff55") && md.contains("#ff5555"), "{md}");
        // As Paper prints on Linux: the level color's reset (`ESC[m`) starts the next line.
        let text = "# console: showing 3 of 3 matching entries\n\x1b[33;1m[21:21:55 WARN]: careful\n\x1b[m\x1b[31;1m[21:21:56 ERROR]: broken\n\x1b[m[21:21:57 INFO]: \x1b[38;5;9mred\x1b[m fine";
        let lines = log_lines(text, true);
        assert_eq!(lines.iter().map(|l| l.level).collect::<Vec<_>>(), [1, 2, 0]);
        let md = log_markdown(&lines, true);
        assert!(md.starts_with("<font color=\"#ffff55\">\\[21\\:21\\:55 WARN\\]\\: careful</font>\n\n<font color=\"#ff5555\">"), "{md}");
        assert!(md.ends_with("INFO\\]\\: <font color=\"#ff5555\">red</font> fine"), "{md}");
        // A line made only of codes still takes up a line; § punctuation is escaped.
        assert_eq!(log_markdown(&[LogLine { text: "\x1b[0m".into(), level: 0 }], false), "\u{a0}");
        assert!(slint::StyledText::from_markdown(&log_markdown(&[LogLine { text: "§a*x*<b>§n[u]".into(), level: 2 }], false)).is_ok());
    }



    #[test]
    fn plugin_rows_count_backups() {
        let v = json!({
            "installed": [{"name": "LuckPerms", "version": "5.4", "file": "LuckPerms.jar"}, {"name": "X", "file": "x.jar"}],
            "backups": [{"plugin": "LuckPerms", "backups": ["a.jar", "b.jar"]}, {"plugin": "X", "backups": []}],
        });
        let r = plugin_rows(&v);
        assert_eq!((r[0].name.as_str(), r[0].backups), ("LuckPerms", 2));
        assert_eq!(r[1].backups, 0);
        assert_eq!(r[1].version.as_str(), "(no version)");
    }

    #[test]
    fn prop_rows_from_types() {
        let v = json!({"settable": [
            {"key": "pvp", "value": "true", "type": "boolean", "effect": "restart", "description": "d"},
            {"key": "difficulty", "value": "peaceful", "type": "one of: peaceful, easy, normal, hard", "effect": "new_world", "description": "d"},
            {"key": "view-distance", "value": null, "type": "integer 3..32", "effect": "restart", "description": "d"},
            {"key": "motd", "value": "hi", "type": "text (single line, max 512 chars)", "effect": "restart", "description": "d"},
        ]});
        let r = prop_rows(&v);
        assert_eq!(r.iter().map(|p| p.kind).collect::<Vec<_>>(), [0, 1, 2, 3]);
        use slint::Model;
        assert_eq!(r[1].options.row_count(), 4);
        assert!(r[1].new_world && !r[0].new_world);
        assert!(r[2].unset);
        assert_eq!(r[2].hint.as_str(), "3 – 32");
        assert_eq!(prop_value(0, "true"), json!(true));
        assert_eq!(prop_value(2, "12"), json!("12"));
    }

    #[test]
    fn jar_names() {
        assert_eq!(jar_name_from_file("Folia-26.3-26.jar"), "folia-26-3-26");
        assert_eq!(jar_name_from_file("velocity 4.3.1 (45).jar"), "velocity-4-3-1-45");
        assert_eq!(jar_name_from_file("-x-.jar"), "x");
    }

    #[test]
    fn create_summary_lists_plugins() {
        let v = json!({"game_port": 65001, "default_plugins": [
            {"plugin": "luckperms", "installed": true, "version": "5.5"},
            {"plugin": "freedomchat", "installed": false, "error": "x"},
        ]});
        let t = create_summary("a", &v);
        assert!(t.contains("65001") && t.contains("luckperms 5.5") && t.contains("freedomchat"), "{t}");
    }

    #[test]
    fn read_note_stripped() {
        let t = "# [abmpt] 1 sensitive value(s) shown as __ABMPT_REDACTED__. Leave ...\na: 1\n";
        assert_eq!(strip_read_note(t.into()), "a: 1\n");
        assert_eq!(strip_read_note("# [abmpt] mine\na: 1\n".into()), "# [abmpt] mine\na: 1\n");
    }

    #[test]
    fn file_rows_keep_editable_files() {
        let v = json!({"path": "", "truncated": true, "entries": [
            "plugins/",
            "plugins/LuckPerms/  ",
            "plugins/LuckPerms/config.yml  (2048 bytes)",
            "plugins/LuckPerms.jar  (100 bytes)",
            "world/  (not expanded)",
            "server.properties  (900 bytes)",
            "weird name (1).yml  (5 bytes)",
        ]});
        let (rows, cut) = file_rows(&v);
        let paths: Vec<_> = rows.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(paths, ["plugins/LuckPerms/config.yml", "server.properties", "weird name (1).yml"]);
        assert_eq!(rows[0].size.as_str(), "2.0 KB");
        assert!(cut);
    }

    #[test]
    fn file_tree_folds_folders() {
        let f = |p: &str| FileRow { path: p.into(), name: p.into(), size: "1 B".into(), ..Default::default() };
        let files = [
            f("plugins/luckperms/translations/en.yml"),
            f("plugins/luckperms/config.yml"),
            f("plugins/Essentials/config.yml"),
            f("lang/messages_zh.properties"),
            f("lang/messages_en.properties"),
            f("server.properties"),
        ];
        let show = |rows: Vec<FileRow>| rows.iter().map(|r| format!("{}{}{}", " ".repeat(r.depth as usize), r.name, if r.folder { "/" } else { "" })).collect::<Vec<_>>();
        assert_eq!(show(file_tree(&files, "", &[])), ["lang/", "plugins/", "server.properties"]);
        let open = ["plugins".to_string(), "plugins/luckperms".to_string(), "lang".to_string()];
        assert_eq!(
            show(file_tree(&files, "", &open)),
            ["lang/", " messages_en.properties", " messages_zh.properties", "plugins/", " Essentials/", " luckperms/", "  translations/", "  config.yml", "server.properties"]
        );
        let rows = file_tree(&files, "", &open);
        assert_eq!((rows[3].path.as_str(), rows[3].open), ("plugins", true));
        assert_eq!(rows[7].path.as_str(), "plugins/luckperms/config.yml");
        // Listed below a folder: paths stay relative to the instance.
        let rows = file_tree(&files[..3], "plugins", &["plugins/luckperms".into()]);
        assert_eq!(show(rows.clone()), ["Essentials/", "luckperms/", " translations/", " config.yml"]);
        assert_eq!(rows[2].path.as_str(), "plugins/luckperms/translations");
        assert_eq!(ancestors("plugins/a/b/c.yml", "plugins"), ["plugins/a", "plugins/a/b"]);
        assert_eq!(ancestors("lang/x.properties", ""), ["lang"]);
        assert!(ancestors("lang/x.properties", "plugins").is_empty());
    }

    #[test]
    fn memory_units() {
        assert_eq!(memory_mb("2G"), Some(2048.0));
        assert_eq!(memory_mb("512M"), Some(512.0));
        assert_eq!(memory_mb(""), None);
    }

    #[test]
    fn path_scales_and_right_aligns() {
        assert_eq!(path(&[0.0], 10.0), "");
        assert_eq!(path(&[0.0, 10.0], 10.0), "M 119.0 100.0 L 120.0 0.0");
    }

    #[test]
    fn rows_put_backends_under_their_proxy() {
        let list = json!([
            {"name": "a", "kind": "server", "status": "stopped"},
            {"name": "lobby", "kind": "server", "proxy": "proxy", "status": "running"},
            {"name": "proxy", "kind": "velocity", "status": "running"},
        ]);
        let r = rows(list.as_array().unwrap(), &Value::Null);
        let names: Vec<_> = r.iter().map(|r| (r.name.to_string(), r.depth, r.proxy)).collect();
        assert_eq!(names, [("a".into(), 0, false), ("proxy".into(), 0, true), ("lobby".into(), 1, false)]);
        assert!(r[1].has_children && r[1].group_start && !r[0].group_start);
        assert!(r[2].last_child && !r[2].group_start);
    }

    #[test]
    fn log_levels_carry_to_stack_lines() {
        let l = log_lines("# logs/latest.log: showing 2 of 2\n[12:00:00 WARN]: w\n[12:00:01 ERROR]: e\n\tat x.y\n[12:00:02 INFO]: i", true);
        let lv: Vec<_> = l.iter().map(|l| l.level).collect();
        assert_eq!(lv, [1, 2, 2, 0]);
    }

    #[test]
    fn velocircon_info_hidden_but_not_warnings() {
        let t = "[23:02:04] [Netty epoll Worker #3/INFO] [velocircon]: New connection from /127.0.0.1:42850
                 [23:02:04] [Velocity - Task Executor #2/INFO] [velocircon]: [/glist] 0 players are currently connected to the proxy.
                 [23:02:05] [Netty epoll Worker #3/WARN] [velocircon]: something odd
                 [23:02:06] [Velocity - Task Executor #2/INFO] [luckperms]: hello";
        let lines = log_lines(t, true);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].text.contains("something odd") && lines[1].text.contains("luckperms"));
        assert_eq!(log_lines(t, false).len(), 4);
    }

    #[test]
    fn rcon_noise_hidden_on_request() {
        let t = "[12:58:26 INFO]: Thread RCON Client /127.0.0.1 started\n\
                 [12:58:26 INFO]: Thread RCON Client /127.0.0.1 shutting down\n[12:58:27 INFO]: hello";
        assert_eq!(log_lines(t, true).len(), 1);
        assert_eq!(log_lines(t, false).len(), 3);
    }

    #[test]
    fn accounts() {
        assert!(link_ok("https://www.microsoft.com/link?otc=ABCD1234"));
        assert!(link_ok("https://login.live.com/oauth20_remoteconnect.srf"));
        assert!(link_ok("https://microsoft.com/devicelogin"));
        for bad in [
            "http://www.microsoft.com/link",
            "https://evilmicrosoft.com/link",
            "https://microsoft.com.evil.example/link",
            "https://user@microsoft.com/",
            "https://microsoft.com:8443/",
            "https://www.microsoft.com/link\nx",
            "javascript:alert(1)",
        ] {
            assert!(!link_ok(bad), "{bad}");
        }
        let v = serde_json::json!({
            "accounts": [
                {"name": "Bob", "uuid": "0b0b", "status": "needs-login", "usedBy": ["Bob", "x"], "error": "expired"},
                {"name": "Carol", "uuid": "ca01", "status": "ok", "usedBy": []}
            ],
            "signIns": [
                {"id": "signin-1", "status": "pending", "login": {"id": "signin-1", "userCode": "ABCD1234",
                 "verificationUri": "https://www.microsoft.com/link", "link": "https://www.microsoft.com/link?otc=ABCD1234",
                 "expiresAt": "2026-12-17T10:15:00.000Z"}},
                {"id": "signin-2", "status": "failed", "error": "declined"}
            ]
        });
        let r = account_rows(&v);
        assert_eq!(r.len(), 4);
        assert_eq!((r[0].key.as_str(), r[0].name.as_str()), ("0b0b", "Bob"));
        assert!(r[0].needs_login && !r[0].sign_in);
        assert_eq!((r[0].used_by.as_str(), r[0].error.as_str()), ("Bob, x", "expired"));
        assert!(!r[1].needs_login);
        assert!(r[2].sign_in && r[2].pending);
        assert_eq!((r[2].key.as_str(), r[2].code.as_str()), ("signin-1", "ABCD1234"));
        assert_eq!(r[2].link.as_str(), "https://www.microsoft.com/link?otc=ABCD1234");
        assert_eq!(r[2].expires.as_str(), "2026-12-17 10:15:00 UTC");
        assert!(r[3].sign_in && !r[3].pending && r[3].code.is_empty());
        assert_eq!(r[3].error.as_str(), "declined");
        assert!(account_rows(&serde_json::json!({})).is_empty());
    }
}
