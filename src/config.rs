//! Settings, saved as JSON in `~/.config/abmpt-gui/config.json`
//! (Windows: `%USERPROFILE%\.config\abmpt-gui\config.json`). `ABMPT_GUI_CONFIG` names
//! another file. Versions before this layout used `%APPDATA%\abmpt-gui\config.json`;
//! that file is moved over on first start.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// One service the GUI connects to. Each source has its own connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Source {
    /// Stable id, used in selection keys (`<id>/<instance>`); never shown.
    pub id: String,
    /// Name shown in the list.
    pub name: String,
    /// `KINDS`: "abmpt" or "testdummy".
    pub kind: String,
    /// Host name or IP address.
    pub host: String,
    /// SSH port (`ABMPT_SSH_PORT` for ABMPT, `TESTDUMMY_SSH_PORT` for TestDummy).
    pub port: u16,
    /// OpenSSH private key file. Its passphrase is never saved.
    pub key_path: String,
    /// Shown in the instance list and connected at start.
    pub visible: bool,
}

impl Default for Source {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            kind: KINDS[0].into(),
            host: String::new(),
            port: DEFAULT_PORT,
            key_path: String::new(),
            visible: true,
        }
    }
}

impl Source {
    pub fn host_id(&self) -> String {
        host_id(&self.host, self.port)
    }

    /// The name, or the address when it has none.
    pub fn label(&self) -> String {
        if !self.name.trim().is_empty() {
            self.name.trim().to_string()
        } else if !self.host.trim().is_empty() {
            self.host_id()
        } else {
            "?".into()
        }
    }

    pub fn is_abmpt(&self) -> bool {
        self.kind == KINDS[0]
    }
}

/// Source types: ABMPT-MCP (instances) and ABMPT-TestDummy (bots, `testdummy-admin` channel).
pub const KINDS: [&str; 2] = ["abmpt", "testdummy"];

/// A new id not used by `taken`.
pub fn new_source_id(taken: &[Source]) -> String {
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    (0u128..)
        .map(|n| format!("s{:x}", (seed + n) & 0xff_ffff_ffff))
        .find(|id| !taken.iter().any(|s| &s.id == id))
        .unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sources: Vec<Source>,
    /// Single-service settings of versions before sources; read once, moved into `sources`.
    #[serde(skip_serializing_if = "String::is_empty")]
    host: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    port: Option<u16>,
    #[serde(skip_serializing_if = "String::is_empty")]
    key_path: String,
    /// Trusted host key fingerprints, keyed by `host:port` (trust on first use).
    pub known_hosts: BTreeMap<String, String>,
    /// "system", "light" or "dark".
    pub appearance: String,
    /// "noto", "noto-bold" or "system".
    pub font: String,
    /// "system", "zh-TW" or "en".
    pub language: String,
    /// Main window as last closed, in logical pixels.
    pub window: Option<WindowSize>,
    pub follow_log: bool,
    pub hide_rcon: bool,
    /// Console commands go to the server's console input (stdin) instead of RCON.
    pub console_stdin: bool,
    /// Open folders of each instance's config file tree (`<source>/<instance>` → folder paths).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub file_tree_open: BTreeMap<String, Vec<String>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sources: Vec::new(),
            host: String::new(),
            port: None,
            key_path: String::new(),
            known_hosts: BTreeMap::new(),
            appearance: "system".into(),
            font: "noto".into(),
            language: "system".into(),
            window: None,
            follow_log: true,
            hide_rcon: true,
            console_stdin: false,
            file_tree_open: BTreeMap::new(),
        }
    }
}

pub const DEFAULT_PORT: u16 = 3302;
/// Default SSH port of TestDummy's admin channel.
pub const TESTDUMMY_PORT: u16 = 3401;

/// The default port for a source type (`KINDS` index).
pub fn default_port(kind: i32) -> u16 {
    if kind == 1 { TESTDUMMY_PORT } else { DEFAULT_PORT }
}

impl Settings {
    /// The trusted fingerprint of a source's address.
    pub fn known_fingerprint(&self, src: &Source) -> Option<&str> {
        self.known_hosts.get(&src.host_id()).map(String::as_str).filter(|f| !f.is_empty())
    }

    pub fn source(&self, id: &str) -> Option<&Source> {
        self.sources.iter().find(|s| s.id == id)
    }

    /// Move the single-service fields of older versions into a source.
    fn adopt_legacy(&mut self) {
        let host = std::mem::take(&mut self.host);
        let port = self.port.take();
        let key_path = std::mem::take(&mut self.key_path);
        if self.sources.is_empty() && !host.trim().is_empty() {
            let id = new_source_id(&self.sources);
            self.sources.push(Source {
                id,
                name: "ABMPT".into(),
                host,
                port: port.unwrap_or(DEFAULT_PORT),
                key_path,
                ..Default::default()
            });
        }
        // Ids are required; a hand-edited file may lack them or repeat one.
        for i in 0..self.sources.len() {
            let dup = self.sources[..i].iter().any(|s| s.id == self.sources[i].id);
            if self.sources[i].id.is_empty() || dup {
                self.sources[i].id = new_source_id(&self.sources);
            }
        }
    }
}

/// Key of `known_hosts`; IPv6 addresses get brackets.
pub fn host_id(host: &str, port: u16) -> String {
    let host = host.trim();
    if host.contains(':') && !host.starts_with('[') { format!("[{host}]:{port}") } else { format!("{host}:{port}") }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowSize {
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

impl WindowSize {
    pub const MAIN_MIN: [f32; 2] = [900.0, 560.0];
    /// Larger than any real display; rejects corrupt values.
    const MAX: f32 = 16384.0;

    /// The size to open with, at least `min`, or `None` when the saved one is unusable.
    pub fn usable(self, min: [f32; 2]) -> Option<Self> {
        let ok = |v: f32| v.is_finite() && v <= Self::MAX;
        (ok(self.width) && ok(self.height)).then(|| Self {
            width: self.width.max(min[0]),
            height: self.height.max(min[1]),
            maximized: self.maximized,
        })
    }
}

pub const APPEARANCES: [&str; 3] = ["system", "light", "dark"];
pub const FONTS: [&str; 3] = ["noto", "noto-bold", "system"];
pub const LANGUAGES: [&str; 3] = ["system", "zh-TW", "en"];

/// Position of `code` in a choice list (0 when unknown).
pub fn index_of(list: &[&str], code: &str) -> i32 {
    list.iter().position(|a| *a == code).unwrap_or(0) as i32
}

/// Code at `index` in a choice list (the first one when out of range).
pub fn code_at(list: &[&'static str], index: i32) -> &'static str {
    list.get(index.max(0) as usize).copied().unwrap_or(list[0])
}

/// `~/.ssh`, where the key list is read from.
pub fn ssh_dir() -> Option<PathBuf> {
    Some(home()?.join(".ssh"))
}

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
}

pub fn path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ABMPT_GUI_CONFIG").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    Some(home()?.join(".config").join("abmpt-gui").join("config.json"))
}

/// Where versions before 2026-12-08 saved the file on Windows.
fn legacy_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("abmpt-gui").join("config.json"))
}

/// Read the settings. `notice` describes anything the user should know (moved or broken file).
pub fn load() -> (Settings, Option<String>) {
    let Some(p) = path() else {
        return (Settings::default(), Some("No user directory; settings are not saved.".into()));
    };
    let mut notice = None;
    if !p.exists()
        && std::env::var_os("ABMPT_GUI_CONFIG").is_none()
        && let Some(old) = legacy_path().filter(|o| o.is_file())
    {
        notice = Some(match migrate(&old, &p) {
            Ok(()) => format!("Settings moved from {} to {}.", old.display(), p.display()),
            Err(e) => format!("Could not move settings from {}: {e:#}", old.display()),
        });
    }
    let (s, n) = load_from(&p);
    (s, n.or(notice))
}

/// Copy the old file to the new place, then delete the old one. Fields of the earlier
/// HTTPS design (url, token) are dropped when it is read.
fn migrate(old: &Path, new: &Path) -> Result<()> {
    let text = std::fs::read_to_string(old)?;
    write_atomic(new, &text)?;
    std::fs::remove_file(old)?;
    if let Some(dir) = old.parent() {
        let _ = std::fs::remove_dir(dir); // only when empty
    }
    Ok(())
}

/// Missing file: defaults. Broken file: renamed to `config.json.corrupt`, defaults.
fn load_from(p: &Path) -> (Settings, Option<String>) {
    let Ok(text) = std::fs::read_to_string(p) else {
        return (Settings::default(), None);
    };
    match serde_json::from_str::<Settings>(&text) {
        Ok(mut s) => {
            s.adopt_legacy();
            (s, None)
        }
        Err(e) => {
            let bad = p.with_extension("json.corrupt");
            let _ = std::fs::rename(p, &bad);
            (Settings::default(), Some(format!("Settings file was unreadable ({e}); kept as {}.", bad.display())))
        }
    }
}

pub fn save(s: &Settings) -> Result<()> {
    let p = path().context("no user directory")?;
    save_to(&p, s)
}

fn save_to(p: &Path, s: &Settings) -> Result<()> {
    write_atomic(p, &serde_json::to_string_pretty(s)?)
}

/// Write a temporary file next to `p`, then rename it over `p`: a crash never leaves half a file.
fn write_atomic(p: &Path, text: &str) -> Result<()> {
    let dir = p.parent().context("settings path has no directory")?;
    std::fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
    let tmp = p.with_extension("json.tmp");
    {
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        use std::io::Write;
        let mut f = o.open(&tmp).with_context(|| format!("write {}", tmp.display()))?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, p).with_context(|| format!("replace {}", p.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("abmpt-gui-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn round_trip() {
        let d = tmpdir("rt");
        let p = d.join("sub").join("config.json");
        let src = Source {
            id: "s1".into(),
            name: "Lab".into(),
            host: "192.168.1.10".into(),
            key_path: "C:/Users/me/.ssh/id_ed25519".into(),
            ..Default::default()
        };
        let mut s = Settings {
            sources: vec![src.clone(), Source { id: "s2".into(), kind: "testdummy".into(), visible: false, ..Default::default() }],
            appearance: "dark".into(),
            language: "en".into(),
            window: Some(WindowSize { width: 1000.0, height: 700.0, maximized: true }),
            ..Default::default()
        };
        s.known_hosts.insert(src.host_id(), "SHA256:abc".into());
        save_to(&p, &s).unwrap();
        let text = std::fs::read_to_string(&p).unwrap();
        let top: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert!(["host", "port", "key_path"].iter().all(|k| top.get(k).is_none()), "legacy fields are not written");
        let (back, n) = load_from(&p);
        assert!(n.is_none());
        assert_eq!(back, s);
        assert_eq!(back.known_fingerprint(&src), Some("SHA256:abc"));
        assert_eq!(back.source("s2").map(|s| s.label()), Some("?".into()));
        assert!(!p.with_extension("json.tmp").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn host_ids() {
        assert_eq!(host_id(" h ", 3308), "h:3308");
        assert_eq!(host_id("fe80::1", 22), "[fe80::1]:22");
    }

    #[test]
    fn corrupt_file_is_kept_aside() {
        let d = tmpdir("bad");
        let p = d.join("config.json");
        std::fs::write(&p, "{broken").unwrap();
        let (s, n) = load_from(&p);
        assert_eq!(s, Settings::default());
        assert!(n.unwrap().contains("unreadable"));
        assert!(d.join("config.json.corrupt").exists() && !p.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn files_of_the_https_design_load_with_defaults() {
        let s: Settings =
            serde_json::from_str(r#"{"url":"u","token":"","token_protected":"00","save_token":true,"ca_path":"","appearance":"dark"}"#)
                .unwrap();
        assert_eq!(s.appearance, "dark");
        assert_eq!((s.font.as_str(), s.language.as_str()), ("noto", "system"));
        assert!(s.follow_log && s.hide_rcon && s.window.is_none() && s.sources.is_empty());
    }

    #[test]
    fn migrate_moves_the_file() {
        let d = tmpdir("mig");
        let old = d.join("appdata").join("abmpt-gui").join("config.json");
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        std::fs::write(&old, r#"{"host":"u"}"#).unwrap();
        let new = d.join(".config").join("abmpt-gui").join("config.json");
        migrate(&old, &new).unwrap();
        assert_eq!(load_from(&new).0.sources[0].host, "u");
        assert!(!old.exists() && !old.parent().unwrap().exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn single_service_settings_become_a_source() {
        let d = tmpdir("legacy");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"host":"10.0.0.5","port":2222,"key_path":"k","known_hosts":{"10.0.0.5:2222":"SHA256:x"}}"#).unwrap();
        let (s, _) = load_from(&p);
        assert_eq!(s.sources.len(), 1);
        let src = &s.sources[0];
        assert_eq!((src.host.as_str(), src.port, src.key_path.as_str(), src.kind.as_str()), ("10.0.0.5", 2222, "k", "abmpt"));
        assert!(src.visible && !src.id.is_empty());
        assert_eq!(s.known_fingerprint(src), Some("SHA256:x"));
        // Saved without the old fields; loading again keeps one source.
        save_to(&p, &s).unwrap();
        let (again, _) = load_from(&p);
        assert_eq!(again, s);
        // Missing and repeated ids are replaced.
        let mut t: Settings = serde_json::from_str(r#"{"sources":[{"id":"a"},{"id":"a"},{}]}"#).unwrap();
        t.adopt_legacy();
        let ids: Vec<_> = t.sources.iter().map(|s| s.id.clone()).collect();
        assert!(ids.iter().all(|i| !i.is_empty()) && ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn window_size_limits() {
        let w = WindowSize { width: 100.0, height: 9000.0, maximized: false }.usable(WindowSize::MAIN_MIN).unwrap();
        assert_eq!([w.width, w.height], [900.0, 9000.0]);
        assert!(WindowSize { width: f32::NAN, height: 1.0, maximized: false }.usable(WindowSize::MAIN_MIN).is_none());
        assert_eq!(code_at(&APPEARANCES, index_of(&APPEARANCES, "dark")), "dark");
        assert_eq!(index_of(&LANGUAGES, "weird"), 0);
        assert_eq!(code_at(&FONTS, 9), "noto");
    }
}
