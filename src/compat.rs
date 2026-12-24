use crate::Result;
use serde_json::{json, Value};
use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub const DEFAULTS: &str = include_str!("../selectors.json");
const DIRECTORY: &str = "data";
const STATE: &str = "compatibility.json";
const ISSUE: &str = "last-issue.json";

// No PowerShell subprocess or package-directory scanning on the daemon's idle loop.
#[cfg(windows)]
pub fn installed_version() -> Option<String> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetPackagesByPackageFamily(
            family: *const u16,
            count: *mut u32,
            names: *mut *mut u16,
            length: *mut u32,
            buffer: *mut u16,
        ) -> i32;
    }
    let family: Vec<u16> = "OpenAI.Codex_2p2nqsd0c76g0\0".encode_utf16().collect();
    let (mut count, mut length) = (0, 0);
    // The API writes the required sizes first, then a packed list of UTF-16 names.
    let status = unsafe {
        GetPackagesByPackageFamily(
            family.as_ptr(), &mut count, std::ptr::null_mut(), &mut length, std::ptr::null_mut(),
        )
    };
    const ERROR_INSUFFICIENT_BUFFER: i32 = 122;
    if status != ERROR_INSUFFICIENT_BUFFER || !(1..=64).contains(&count) || !(1..=32768).contains(&length) {
        return None;
    }
    let mut names = vec![std::ptr::null_mut(); count as usize];
    let mut buffer = vec![0u16; length as usize];
    let status = unsafe {
        GetPackagesByPackageFamily(
            family.as_ptr(), &mut count, names.as_mut_ptr(), &mut length, buffer.as_mut_ptr(),
        )
    };
    if status != 0 {
        return None;
    }
    buffer.split(|c| *c == 0)
        .filter_map(|name| package_version(&String::from_utf16_lossy(name)))
        .max()
        .map(|[a,b,c,d]| format!("{a}.{b}.{c}.{d}"))
}

#[cfg(not(windows))]
pub fn installed_version() -> Option<String> {
    None
}

pub fn version_changed(version: Option<&str>) -> bool {
    let last = read_json(&Path::new(DIRECTORY).join(STATE)).unwrap_or(Value::Null);
    version.is_some() && last["version"].as_str().is_some_and(|old| Some(old) != version)
}

fn package_version(full: &str) -> Option<[u16; 4]> {
    let version = full.strip_prefix("OpenAI.Codex_")?.split('_').next()?;
    let mut parts = version.split('.');
    let mut values = [0; 4];
    for part in &mut values {
        *part = parts.next()?.parse().ok()?;
    }
    parts.next().is_none().then_some(values)
}

fn read_small_file(path: &Path) -> Option<Vec<u8>> {
    if fs::metadata(path).ok()?.len() > 32768 {
        return None;
    }
    fs::read(path).ok()
}

fn without_bom(data: &[u8]) -> &[u8] {
    data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(data)
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(without_bom(&read_small_file(path)?)).ok()
}

// The renderer already receives the built-in selectors. Send only override groups.
fn overrides(data: &[u8], defaults: &Value) -> Value {
    let bytes = without_bom(data);
    if bytes == DEFAULTS.as_bytes() {
        return json!({});
    }
    let mut custom = serde_json::from_slice(bytes).unwrap_or(Value::Null);
    if let Some(groups) = custom.as_object_mut() {
        groups.retain(|name, value| defaults.get(name) != Some(value));
    }
    custom
}

pub fn selectors(defaults: &Value) -> Value {
    read_small_file(Path::new("selectors.json"))
        .map(|bytes| overrides(&bytes, defaults))
        .unwrap_or(Value::Null)
}

fn write_json(path: &Path, data: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data)?;
    fs::rename(tmp, path)?;
    Ok(())
}

// Never persist CDP payloads, DOM strings or error messages. Only known flags and counts.
fn checks(input: &Value) -> Value {
    let mut out = json!({});
    for key in [
        "ok", "chatSurface", "home", "unknownSurface", "sharpWallpaper", "wallpaper",
        "transparentHeader", "mainVisible", "backingClear", "controlVisible", "sidebar", "sidebarEdge",
        "studioReady", "composer", "composerFrame", "composerLayersClear", "userBubble", "replyFrame",
        "selectorsFallback", "diagnosticError",
    ] {
        if let Some(v) = input[key].as_bool() {
            out[key] = json!(v);
        }
    }
    for key in ["liveBlur", "areas", "answers", "opaquePanels", "repairedPanels"] {
        if let Some(n) = input[key].as_u64() {
            out[key] = json!(n.min(65535));
        }
    }
    out
}

pub struct Monitor {
    version: Option<String>,
    changed: bool,
    preflight: bool,
    checked_thread: bool,
    last_issue: Option<bool>,
}

impl Monitor {
    pub fn new() -> Self {
        let version = installed_version();
        let last = read_json(&Path::new(DIRECTORY).join(STATE)).unwrap_or(Value::Null);
        Self::from_state(version, &last)
    }

    fn from_state(version: Option<String>, last: &Value) -> Self {
        let changed = version.is_none() || last["version"].as_str() != version.as_deref();
        Self {
            version,
            changed,
            preflight: changed || last["checks"]["studioReady"] != true,
            checked_thread: false,
            last_issue: None,
        }
    }

    pub fn needs_preflight(&self) -> bool {
        self.preflight
    }

    pub fn record(&mut self, input: &Value) -> Result<()> {
        self.record_to(Path::new(DIRECTORY), input)
    }

    fn record_to(&mut self, dir: &Path, input: &Value) -> Result<()> {
        let issue = input["ok"] != true || input["selectorsFallback"] == true
            || input["unknownSurface"] == true || self.version.is_none();
        let thread = input["chatSurface"] == true && input["home"] == false;
        // Store the first real thread even when Codex opened on Home. No writes per tab.
        if self.last_issue == Some(false) && !issue && (!thread || self.checked_thread) {
            return Ok(());
        }
        #[derive(serde::Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Snapshot<'a> {
            version: Option<&'a str>,
            version_changed: bool,
            checked_at_unix: u64,
            checks: Value,
        }
        let data = serde_json::to_vec_pretty(&Snapshot {
            version: self.version.as_deref(),
            version_changed: self.changed,
            checked_at_unix: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
            checks: checks(input),
        })?;
        fs::create_dir_all(dir)?;
        if issue {
            write_json(&dir.join(ISSUE), &data)?;
        }
        write_json(&dir.join(STATE), &data)?;
        self.last_issue = Some(issue);
        self.checked_thread |= thread && !issue;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_numeric_and_package_specific() {
        assert_eq!(package_version("OpenAI.Codex_26.12.42.0_x64__example"), Some([26,12,42,0]));
        assert_eq!(package_version("OpenAI.CodexPrimaryRuntime_26.12.42.0_x64"), None);
        assert_eq!(package_version("OpenAI.Codex_26.12.invalid.0_x64"), None);
    }

    #[test]
    fn studio_preflight_on_upgrade_or_failed_check() {
        let state = json!({"version":"26.12.42.0","checks":{"studioReady":true}});
        let version = Some("26.12.42.0".to_string());
        assert!(!Monitor::from_state(version.clone(), &state).needs_preflight());
        assert!(Monitor::from_state(Some("26.12.43.0".into()), &state).needs_preflight());
        let failed = json!({"version":"26.12.42.0","checks":{"studioReady":false}});
        assert!(Monitor::from_state(version.clone(), &failed).needs_preflight());
        assert!(Monitor::from_state(version, &Value::Null).needs_preflight());
        assert!(Monitor::from_state(None, &state).needs_preflight());
    }

    #[test]
    fn isolated_reports_keep_only_the_last_issue_and_track_recovery() -> Result<()> {
        let dir = Path::new(DIRECTORY).join(format!("test-health-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let mut monitor = Monitor::from_state(Some("1.2.3.4".into()), &Value::Null);
        let good = json!({"ok":true,"studioReady":true});
        monitor.record_to(&dir, &good)?;
        assert!(!dir.join(ISSUE).exists());
        monitor.record_to(&dir, &json!({"ok":false,"sidebar":false}))?;
        monitor.record_to(&dir, &json!({"ok":false,"studioReady":false,"text":"private"}))?;
        monitor.record_to(&dir, &good)?;
        assert_eq!(read_json(&dir.join(STATE)).unwrap()["checks"], good);
        let issue = read_json(&dir.join(ISSUE)).unwrap();
        assert_eq!(issue["checks"], json!({"ok":false,"studioReady":false}));
        fs::remove_file(dir.join(STATE))?;
        fs::remove_file(dir.join(ISSUE))?;
        fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn diagnostics_drop_arbitrary_values() {
        let input = json!({"ok":true, "wallpaper":"private", "message":"private", "areas":999999,
            "composer":{"title":"text"}, "liveBlur":0});
        assert_eq!(checks(&input), json!({"ok":true, "areas":65535, "liveBlur":0}));
    }

    #[test]
    fn selector_overrides_preserve_custom_and_invalid_groups() {
        let defaults: Value = serde_json::from_str(DEFAULTS).unwrap();
        assert_eq!(overrides(DEFAULTS.as_bytes(), &defaults), json!({}));
        let mut edited = defaults.clone();
        edited["home"] = json!(["[data-new-home]"]);
        edited["page"] = Value::Null;
        let text = format!("\u{feff}{}", edited);
        assert_eq!(overrides(text.as_bytes(), &defaults), json!({"home":["[data-new-home]"],"page":null}));
        assert!(overrides(b"{invalid", &defaults).is_null());
    }

    #[test]
    fn bundled_selector_groups_are_nonempty() {
        let defaults: Value = serde_json::from_str(DEFAULTS).unwrap();
        for name in [
            "page", "main", "backing", "sidebar", "navigation", "titlebar", "toolbar",
            "transcript", "thread", "footer", "home", "homeTab", "other", "otherTab",
            "composer", "input", "bubble", "answer", "reply", "markdown", "exclude",
        ] {
            assert!(!defaults[name].as_array().unwrap().is_empty(), "{name}");
        }
    }
}
