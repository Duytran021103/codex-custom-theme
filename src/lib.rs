mod cdp;
mod compat;
mod gallery;
mod wallpaper;
mod ws;
mod patch;
mod runtime;
pub use runtime::alert;

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    env, fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use wallpaper::{Viewport, Wallpaper};
use ws::{WsClient, WsEvent};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

const IDLE: Duration = Duration::from_millis(3000);
const READ: Duration = Duration::from_millis(1500);
const RETRY: Duration = Duration::from_millis(3000);
const WORLD: &str = "CodexCustomTheme";
const PAGE: &str = "app://-/index.html";
const CONFIG: &str = r"data\theme_config.json";

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    #[serde(default = "default_enabled")]
    enabled: bool,
    preset: String,
    album: String,
    index: usize,
    dimming: u8,
    #[serde(default = "default_tab_blur")]
    tab_blur: u8,
    auto_accent: bool,
    #[serde(default = "default_reply_frame", deserialize_with = "read_reply_frame")]
    reply_frame: String,
    #[serde(default = "default_reply_opacity")]
    reply_opacity: u8,
    #[serde(default)]
    extra: Vec<String>,
}

fn default_enabled() -> bool {
    true
}

fn default_tab_blur() -> u8 {
    6
}

fn default_reply_frame() -> String {
    "bubble".into()
}

// The retired wire ID was also a product name. Keep it only as a Base64
// compatibility key, never as a display label or a value in new exports.
const RETIRED_REPLY_FRAME_B64: &str = "YW50aWdyYXZpdHk=";

fn read_reply_frame<'de, D: serde::Deserializer<'de>>(reader: D) -> std::result::Result<String, D::Error> {
    let mode = String::deserialize(reader)?;
    if !valid_reply_frame(&mode)
        && STANDARD.decode(RETIRED_REPLY_FRAME_B64).is_ok_and(|id| id == mode.as_bytes())
    {
        return Ok(default_reply_frame());
    }
    Ok(mode)
}

fn default_reply_opacity() -> u8 {
    52
}

fn valid_reply_frame(value: &str) -> bool {
    matches!(value, "bubble" | "none")
}

fn albums(c: &Config) -> Value {
    gallery::scan_gallery(Path::new(gallery::DEFAULT_GALLERY_ROOT), &c.extra)["albums"].take()
}

fn import_config(value: Value, current: &Config) -> Result<Config> {
    let mut next: Config = serde_json::from_value(value)
        .map_err(|_| "Cấu hình JSON không hợp lệ. Hãy chọn tệp đã xuất từ Studio.")?;
    // Never probe UNC shares or device paths supplied by an imported file.
    fn local(raw: &str) -> bool {
        let path = Path::new(raw.trim());
        #[cfg(windows)]
        if let Some(std::path::Component::Prefix(prefix)) = path.components().next() {
            use std::path::Prefix;
            return matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
                && path.is_absolute();
        }
        !path.as_os_str().is_empty() && !raw.trim().starts_with(['\\', '/'])
    }
    let selected = next.album.trim();
    if !local(selected) || !Path::new(selected).is_dir() {
        return Err("Không tìm thấy album trên máy. Hãy kiểm tra thư mục ảnh rồi nhập lại.".into());
    }
    let key = gallery::canonical_key(Path::new(selected));
    let mut folders = current.extra.clone();
    folders.extend(next.extra.into_iter().filter(|path| local(path)));
    folders.push(selected.to_owned());
    // Reuse gallery ordering and canonical deduplication, preferring portable paths.
    let gallery = gallery::scan_gallery(Path::new(gallery::DEFAULT_GALLERY_ROOT), &folders);
    let entries = gallery["albums"].as_array().unwrap();
    let album = entries.iter().find(|a| {
        gallery::canonical_key(Path::new(a["path"].as_str().unwrap())) == key
    }).ok_or("Không tìm thấy album trên máy. Hãy kiểm tra thư mục ảnh rồi nhập lại.")?;
    if album["count"] == 0 {
        return Err("Album đã chọn không có ảnh được hỗ trợ.".into());
    }
    next.album = album["path"].as_str().unwrap().to_owned();
    next.extra = entries.iter().filter(|a| a["isExtra"] == true)
        .map(|a| a["path"].as_str().unwrap().to_owned()).collect();
    Ok(next)
}

fn validate(c: &Config) -> Result<(Value, Value)> {
    if !valid_reply_frame(&c.reply_frame) {
        return Err("replyFrame must be bubble or none".into());
    }
    if c.reply_opacity > 100 {
        return Err("replyOpacity must be between 0 and 100".into());
    }
    if c.tab_blur > 20 {
        return Err("tabBlur must be between 0 and 20".into());
    }
    let presets: Value = serde_json::from_str(include_str!("../themes/themes.json"))?;
    let gallery = albums(c);
    if presets.get(&c.preset).is_none()
        || c.dimming > 100
        || !gallery
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["path"] == c.album)
    {
        return Err("Invalid preset, dimming or album".into());
    }
    Ok((presets, gallery))
}

fn persist(c: &Config) -> Result<()> {
    fs::write(r"data\theme_config.tmp", serde_json::to_vec_pretty(c)?)?;
    fs::rename(r"data\theme_config.tmp", CONFIG)?;
    Ok(())
}

fn port_paths() -> Vec<PathBuf> {
    let mut bases = Vec::new();
    if let Some(p) = env::var_os("LOCALAPPDATA") {
        let p = PathBuf::from(p);
        bases.push(p.join(r"Packages\OpenAI.Codex_2p2nqsd0c76g0\LocalCache\Roaming\Codex"));
        bases.push(p.join("Codex"));
    }
    if let Some(p) = env::var_os("APPDATA") {
        bases.push(PathBuf::from(p).join("Codex"));
    }
    if let Some(p) = env::var_os("USERPROFILE") {
        let p = PathBuf::from(p);
        bases.push(p.join(r"AppData\Local\Packages\OpenAI.Codex_2p2nqsd0c76g0\LocalCache\Roaming\Codex"));
        bases.push(p.join(r"AppData\Roaming\Codex"));
    }
    bases
        .into_iter()
        .flat_map(|b| [b.join(r"web\chatgpt-desktop\DevToolsActivePort"), b.join("DevToolsActivePort")])
        .collect()
}

fn target() -> Option<String> {
    let mut seen = Vec::new();
    for f in port_paths() {
        let Some(port) = fs::read_to_string(f)
            .ok()
            .and_then(|s| s.lines().next()?.parse::<u16>().ok())
        else {
            continue;
        };
        if port == 0 || seen.contains(&port) { continue; }
        seen.push(port);
        if !runtime::owns_port(port) { continue; }
        for t in cdp::fetch_targets(port, READ).unwrap_or_default() {
            if t.target_type == "page"
                && local_page(&t.url)
                && t.web_socket_debugger_url
                    == format!("ws://127.0.0.1:{port}/devtools/page/{}", t.id)
            {
                return Some(t.web_socket_debugger_url);
            }
        }
    }
    None
}

fn local_page(url: &str) -> bool {
    url.split(['?', '#']).next() == Some(PAGE)
}

struct Session {
    ws: WsClient,
    id: u64,
    events: VecDeque<Value>,
}

impl Session {
    fn msg(&mut self) -> Result<Option<Value>> {
        match self.ws.read_event()? {
            WsEvent::Text(t) => Ok(Some(serde_json::from_str(&t)?)),
            WsEvent::Ping(p) => {
                self.ws.send_pong(&p)?;
                Ok(None)
            }
            WsEvent::Close => Err("Closed".into()),
            _ => Ok(None),
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.id += 1;
        // Move the params, including any wallpaper payload, into the request once.
        let mut request = json!({ "id": self.id, "method": method });
        request["params"] = params;
        self.ws.send_text(&request.to_string())?;
        drop(request);
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(12) {
            if let Some(mut m) = self.msg()? {
                if m["id"] == self.id {
                    if let Some(details) = m["result"].get("exceptionDetails") {
                        let reason = details["exception"]["description"].as_str()
                            .or_else(|| details["text"].as_str())
                            .map(str::to_owned).unwrap_or_else(|| details.to_string());
                        return Err(format!("{method} failed: {reason}").into());
                    }
                    if let Some(error) = m.get("error") {
                        return Err(format!("{method} failed: {error}").into());
                    }
                    return Ok(m["result"].take());
                }
                if m.get("method").is_some() {
                    self.events.push_back(m);
                }
            }
        }
        Err("Timeout".into())
    }

    fn eval(&mut self, ctx: i64, expr: String) -> Result<Value> {
        let mut params = json!({ "contextId": ctx, "returnByValue": true });
        params["expression"] = Value::String(expr);
        Ok(self.call("Runtime.evaluate", params)?["result"]["value"].take())
    }
}

fn picture(c: &Config, viewport: Viewport, sharp: bool, blur: u8) -> Result<Value> {
    let mut picture = gallery::load_album_image(Path::new(&c.album), c.index, 0)?;
    let path = PathBuf::from(picture["filePath"].as_str().ok_or("Missing wallpaper path")?);
    let mut wallpaper = Wallpaper::open(path, viewport)?;
    if sharp {
        picture["dataUrl"] = Value::String(wallpaper.sharp()?);
    }
    picture["softDataUrl"] = wallpaper.soft(blur)?.map_or(Value::Null, Value::String);
    Ok(picture)
}

// Hidden windows may defer their first check. Use the existing CDP wakeups as a fallback.
fn finish_startup(started: &mut Option<Instant>, checked: bool) -> bool {
    started.take_if(|t| checked || t.elapsed() >= Duration::from_secs(5)).is_some()
}

#[cfg(windows)]
fn release_idle_pages() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn SetProcessWorkingSetSize(
            process: *mut std::ffi::c_void,
            min: usize,
            max: usize,
        ) -> i32;
    }
    // The image payload has been released. Allow Windows to reclaim cold pages once.
    unsafe {
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

fn run(url: &str, verify: bool) -> Result<()> {
    let mut s = Session {
        ws: WsClient::connect(url, READ)?,
        id: 0,
        events: VecDeque::new(),
    };
    s.call("Page.enable", json!({}))?;
    let tree = s.call("Page.getFrameTree", json!({}))?;
    let frame = &tree["frameTree"]["frame"];
    if !local_page(frame["url"].as_str().unwrap_or("")) {
        return Err("Unexpected page".into());
    }
    let ctx = s.call(
        "Page.createIsolatedWorld",
        json!({ "frameId": frame["id"], "worldName": WORLD }),
    )?["executionContextId"]
        .as_i64()
        .ok_or("Missing context")?;
    drop(tree);
    if verify {
        let saved: Config = serde_json::from_slice(&fs::read(CONFIG)?)?;
        let mut v = s.eval(ctx, include_str!("../engine/verify.js").into())?;
        if v["themeEnabled"] != saved.enabled {
            v["ok"] = json!(false);
            v["savedEnabled"] = json!(saved.enabled);
        }
        println!("{}", serde_json::to_string_pretty(&v)?);
        if v["ok"] != true {
            return Err("Verification failed".into());
        }
        return Ok(());
    }
    s.call(
        "Runtime.addBinding",
        json!({ "name": "codexThemeActionV2", "executionContextId": ctx }),
    )?;
    let mut c = read_config()?;
    // Keep the shortcut and Studio available without touching wallpaper folders while off.
    let (assets, gallery) = if c.enabled {
        validate(&c)?
    } else {
        (serde_json::from_str(include_str!("../themes/themes.json"))?, json!([]))
    };
    let mut viewport = Viewport::from_value(&s.eval(
        ctx,
        "({width:Math.ceil(innerWidth*devicePixelRatio),height:Math.ceil(innerHeight*devicePixelRatio)})".into(),
    )?);
    let mut icons = serde_json::Map::new();
    for name in [
        "wlop_corner",
        "wlop_ornament",
        "celestial_corner",
        "celestial_ornament",
    ] {
        let file = format!("assets/{name}.svg");
        let bytes = fs::read(Path::new("themes").join(&file))?;
        let mut icon = String::from("data:image/svg+xml;base64,");
        STANDARD.encode_string(bytes, &mut icon);
        icons.insert(file, Value::String(icon));
    }
    let mut monitor = compat::Monitor::new();
    let mut watcher = patch::Watch::new();
    let defaults: Value = serde_json::from_str(compat::DEFAULTS)?;
    let script = format!(
        "window.__CODEX_INITIAL_GALLERY__={};({})({},{},{},{},{},({}),{},{},cctRepair=>({}),{})",
        if c.enabled { picture(&c, viewport, true, c.tab_blur).unwrap_or(Value::Null) } else { Value::Null },
        include_str!("../engine/core.js"),
        serde_json::to_string(&c)?,
        gallery,
        assets,
        Value::Object(icons),
        serde_json::to_string(&patch::css())?,
        include_str!("../engine/compat.js"),
        defaults,
        compat::selectors(&defaults),
        include_str!("../engine/verify.js"),
        monitor.needs_preflight()
    );
    drop((defaults, assets, gallery));
    s.eval(ctx, script)?;
    let mut started = Some(Instant::now());
    let mut checked = false;
    loop {
        // The previous event, its parsed JSON and the report buffer have left scope.
        if finish_startup(&mut started, checked) {
            #[cfg(windows)]
            release_idle_pages();
        }
        if !watcher.tick(&mut s, ctx)? { return Ok(()); }
        let m = if let Some(m) = s.events.pop_front() {
            m
        } else if let Some(m) = s.msg()? {
            m
        } else {
            continue;
        };
        let p = &m["params"];
        match m["method"].as_str() {
            Some("Inspector.detached" | "Inspector.targetCrashed") => return Ok(()),
            Some("Page.frameNavigated") if p["frame"].get("parentId").is_none() => return Ok(()),
            Some("Runtime.bindingCalled")
                if p["executionContextId"] == ctx && p["name"] == "codexThemeActionV2" =>
            {
                let mut action: Value =
                    serde_json::from_str(p["payload"].as_str().unwrap_or("{}"))?;
                if action["op"] == "health" {
                    // Diagnostics must not interrupt the theme if the data disk is unavailable.
                    if monitor.record(&action["report"]).is_err() {
                        eprintln!("Theme health report unavailable");
                    }
                    checked = true;
                    continue;
                }
                if action["op"] == "wallpaper" {
                    if !c.enabled { continue; }
                    let resized = action.get("viewport").map(Viewport::from_value);
                    let requested_viewport = resized.unwrap_or(viewport);
                    let blur = action["blur"].as_u64().unwrap_or(c.tab_blur.into()).min(20) as u8;
                    let result = picture(&c, requested_viewport, resized.is_some(), blur)
                        .map(|image| {
                            viewport = requested_viewport;
                            let mut reply = json!({ "id":action["id"] });
                            reply["image"] = image;
                            reply
                        })
                        .unwrap_or_else(|e| json!({ "id":action["id"], "error":e.to_string() }));
                    s.eval(ctx, format!("window.__codexWallpaperReply({result})"))?;
                    continue;
                }
                let result = (|| -> Result<Value> {
                    let mut next = c.clone();
                    match action["op"].as_str() {
                        Some("setEnabled") => {
                            next.enabled = action["enabled"].as_bool().ok_or("Expected enabled boolean")?;
                            if !next.enabled {
                                persist(&next)?;
                                c = next;
                                return Ok(json!({ "config": c, "albums": [] }));
                            }
                            restore_album(&mut next)?;
                        }
                        Some("export") => {
                            fs::write("theme-export.json", serde_json::to_vec_pretty(&c)?)?;
                            return Ok(
                                json!({ "message": "Đã lưu theme-export.json vào thư mục ứng dụng" }),
                            );
                        }
                        Some("folder") => {
                            let Some(path) = gallery::pick_folder_dialog(Some(&c.album)) else {
                                return Ok(json!({ "cancelled": true }));
                            };
                            if !next.extra.contains(&path) {
                                next.extra.push(path.clone());
                            }
                            next.album = path;
                            next.index = 0;
                        }
                        Some("import") => {
                            next = import_config(action["config"].take(), &c)?;
                        }
                        Some("save") => {
                            next = serde_json::from_value(action["config"].take())?;
                            next.extra = c.extra.clone();
                        }
                        _ => return Err("Unknown operation".into()),
                    }
                    let (_, gallery) = validate(&next)?;
                    let changed = !c.enabled || next.album != c.album || next.index != c.index;
                    if !c.enabled && next.enabled {
                        viewport = Viewport::from_value(&action["viewport"]);
                    }
                    let img = if next.enabled && (changed || next.tab_blur != c.tab_blur) {
                        let img = picture(&next, viewport, changed, next.tab_blur)?;
                        next.index = img["index"].as_u64().unwrap_or(0) as usize;
                        img
                    } else {
                        Value::Null
                    };
                    persist(&next)?;
                    c = next;
                    let mut reply = json!({ "config": c });
                    reply["albums"] = gallery;
                    reply["image"] = img;
                    Ok(reply)
                })()
                .unwrap_or_else(|e| json!({ "error": e.to_string() }));
                s.eval(ctx, format!("window.__codexThemeReply({result})"))?;
            }
            _ => {}
        }
    }
}

// Only use the extracted copy. Never consult a build machine path or the caller's cwd.
fn ensure_project_root() -> Result<()> {
    let exe = env::current_exe()?;
    let dir = exe.parent().ok_or("Missing executable directory")?;
    let mut root = dir;
    if dir.join("theme_config.json").is_file() {
        root = dir;
    } else if dir.ends_with("tools") {
        root = dir.parent().ok_or("Missing package directory")?;
    } else if dir.ends_with("target/release") || dir.ends_with("target/debug") {
        root = dir.parent().and_then(Path::parent).ok_or("Missing source directory")?;
    }
    if !root.join("theme_config.json").is_file() || !root.join("themes/assets").is_dir() {
        return Err("Extract the entire ZIP before starting. / Hãy giải nén toàn bộ file ZIP.".into());
    }
    env::set_current_dir(root)?;
    fs::create_dir_all("data")?;
    Ok(())
}

fn read_config() -> Result<Config> {
    let defaults = || -> Result<Config> {
        Ok(serde_json::from_slice(&fs::read("theme_config.json")?)?)
    };
    if !Path::new(CONFIG).exists() {
        let c = defaults()?;
        validate(&c)?;
        persist(&c)?;
        return Ok(c);
    }
    let mut c: Config = serde_json::from_slice(&fs::read(CONFIG)?)?;
    if c.enabled { restore_album(&mut c)?; }
    Ok(c)
}

fn restore_album(c: &mut Config) -> Result<()> {
    // An external album may be unplugged or an absolute path may be stale after moving.
    if gallery::list_images_in_dir(Path::new(&c.album)).is_empty() {
        let fallback: Config = serde_json::from_slice(&fs::read("theme_config.json")?)?;
        c.album = fallback.album;
        c.index = 0;
    }
    Ok(())
}

pub fn check_bundle() -> Result<()> {
    ensure_project_root()?;
    let c = read_config()?;
    let (presets, gallery) = validate(&c)?;
    for name in ["wlop_corner", "wlop_ornament", "celestial_corner", "celestial_ornament"] {
        fs::metadata(format!("themes/assets/{name}.svg"))?;
    }
    let _: Value = serde_json::from_slice(&fs::read("selectors.json")?)?;
    let viewport = Viewport::from_value(&json!({"width":1920,"height":1080}));
    let img = picture(&c, viewport, true, c.tab_blur)?;
    println!("{}", json!({"ok":true,"presets":presets.as_object().unwrap().len(),
        "albums":gallery.as_array().unwrap().len(),"images":img["total"],
        "sharp":img["dataUrl"].is_string(),"soft":img["softDataUrl"].is_string()}));
    Ok(())
}

// A portable session has a finite lifetime. Do not install a service or touch other daemons.
pub fn run_portable(consent: impl FnOnce() -> Result<()>) -> Result<()> {
    ensure_project_root()?;
    let c = read_config()?;
    if !c.enabled { return runtime::portable(consent); }
    validate(&c)?;
    if gallery::list_images_in_dir(Path::new(&c.album)).is_empty() {
        return Err("No wallpaper. Add a JPG or PNG to wallpapers\\Cosmic.".into());
    }
    runtime::portable(consent)
}

pub fn run_verify() -> Result<()> {
    ensure_project_root()?;
    run(&target().ok_or("No local Codex target")?, true)
}

pub fn run_daemon() -> Result<()> {
    ensure_project_root()?;
    runtime::daemon()
}

pub fn run_cli() -> Result<()> {
    let mode = env::args().nth(1).unwrap_or_default();
    if mode == "status" {
        ensure_project_root()?;
        runtime::status();
        return Ok(());
    }
    if mode == "verify" {
        return run_verify();
    }
    if mode == "check" {
        return check_bundle();
    }
    if mode != "daemon" {
        return Err("Expected check, daemon, status or verify".into());
    }
    run_daemon()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_album_and_assets_are_bundled() {
        let c: Config = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        assert!(c.extra.is_empty());
        assert_eq!(Path::new(&c.album), Path::new("wallpapers/Cosmic"));
        let (presets, _) = validate(&c).unwrap();
        for p in presets.as_object().unwrap().values() {
            for field in ["sticker", "cornerSvg"] {
                if let Some(name) = p[field].as_str().filter(|name| !name.is_empty()) {
                    assert!(Path::new("themes").join(name).is_file());
                }
            }
        }
        for name in ["Horizon.jpg", "Orbit.jpg"] {
            assert_eq!(image::image_dimensions(Path::new(&c.album).join(name)).unwrap(), (2560, 1440));
        }
    }

    #[test]
    fn startup_cleanup_runs_once_after_check_or_timeout() {
        let mut normal = Some(Instant::now());
        assert!(!finish_startup(&mut normal, false));
        assert!(finish_startup(&mut normal, true));
        assert!(!finish_startup(&mut normal, true));
        let mut hidden = Some(Instant::now() - Duration::from_secs(6));
        assert!(finish_startup(&mut hidden, false));
        assert!(!finish_startup(&mut hidden, true));
    }

    #[test]
    fn only_shell() {
        assert!(local_page("app://-/index.html#/thread"));
        assert!(!local_page("app://-/index.html.other"));
        assert!(!local_page("https://chatgpt.com"));
    }

    #[test]
    fn defaults_match_catalog() {
        let c: Config = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        let presets: Value = serde_json::from_str(include_str!("../themes/themes.json")).unwrap();
        assert_eq!(presets.as_object().unwrap().len(), 8);
        assert!(presets.get(c.preset).is_some());
    }

    #[test]
    fn enabled_defaults_on_and_round_trips_without_changing_preferences() {
        let mut value: Value = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        value.as_object_mut().unwrap().remove("enabled");
        let mut c: Config = serde_json::from_value(value.clone()).unwrap();
        assert!(c.enabled);
        for enabled in [false, true] {
            c.enabled = enabled;
            value["enabled"] = json!(enabled);
            let restored: Config = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
            assert_eq!(serde_json::to_value(restored).unwrap(), value);
        }
        value["enabled"] = json!("false");
        assert!(serde_json::from_value::<Config>(value).is_err());
    }

    #[test]
    fn tab_blur_defaults_and_rejects_out_of_range() {
        let mut value: Value = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        value.as_object_mut().unwrap().remove("tabBlur");
        let mut config: Config = serde_json::from_value(value).unwrap();
        assert_eq!(config.tab_blur, 6);
        config.tab_blur = 21;
        assert_eq!(validate(&config).unwrap_err().to_string(), "tabBlur must be between 0 and 20");
    }
    #[test]
    fn reply_frame_migrates_old_settings_and_preserves_both_choices() {
        let mut value: Value = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        let retired = String::from_utf8(STANDARD.decode(RETIRED_REPLY_FRAME_B64).unwrap()).unwrap();
        for (saved, expected) in [(retired.as_str(), "bubble"), ("bubble", "bubble"), ("none", "none")] {
            value["replyFrame"] = json!(saved);
            let config: Config = serde_json::from_value(value.clone()).unwrap();
            let mut expected_config = value.clone();
            expected_config["replyFrame"] = json!(expected);
            assert_eq!(serde_json::to_value(config).unwrap(), expected_config);
        }
        assert!(!valid_reply_frame(&retired));
        value["replyFrame"] = json!(format!("{retired}-unknown"));
        let invalid: Config = serde_json::from_value(value).unwrap();
        assert!(validate(&invalid).is_err());
    }

    #[test]
    fn reply_frame_defaults_and_validates() {
        let mut value: Value = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        value.as_object_mut().unwrap().remove("replyFrame");
        let mut config: Config = serde_json::from_value(value).unwrap();
        assert_eq!(config.reply_frame, "bubble");
        for style in ["bubble", "none"] {
            assert!(valid_reply_frame(style));
        }
        config.reply_frame = "invalid".into();
        assert_eq!(
            validate(&config).unwrap_err().to_string(),
            "replyFrame must be bubble or none"
        );
    }

    #[test]
    fn reply_opacity_defaults_and_validates() {
        let mut value: Value = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        value.as_object_mut().unwrap().remove("replyOpacity");
        let mut config: Config = serde_json::from_value(value).unwrap();
        assert_eq!(config.reply_opacity, 52);
        config.reply_opacity = 0;
        assert!(validate(&config).is_ok());
        config.reply_opacity = 100;
        assert!(validate(&config).is_ok());
        config.reply_opacity = 101;
        assert_eq!(
            validate(&config).unwrap_err().to_string(),
            "replyOpacity must be between 0 and 100"
        );
    }

    #[test]
    fn import_merges_local_albums_and_keeps_portable_paths() {
        let mut current: Config = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        let dir = env::temp_dir().join(format!("codex-theme-import-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let image = dir.join("ảnh.jpg");
        fs::copy("wallpapers/Cosmic/Horizon.jpg", &image).unwrap();
        let folder = dir.to_string_lossy().into_owned();
        let mut value = serde_json::to_value(&current).unwrap();
        value["album"] = json!(folder);
        value["extra"] = json!([dir.join("."), dir.join("missing"), folder]);
        let imported = import_config(value.clone(), &current).unwrap();
        assert!(validate(&imported).is_ok());
        assert_eq!(imported.extra.len(), 1);
        assert_eq!(imported.album, imported.extra[0]);

        value["extra"] = json!([]);
        let from_album = import_config(value.clone(), &current).unwrap();
        assert_eq!(from_album.extra, [folder.clone()]);
        assert!(validate(&from_album).is_ok());

        current.extra.push(folder.clone());
        value["album"] = json!(env::current_dir().unwrap().join(&current.album));
        value["extra"] = json!([folder, &value["album"]]);
        let bundled = import_config(value, &current).unwrap();
        assert_eq!(bundled.album, current.album);
        assert_eq!(bundled.extra, current.extra);
        assert!(validate(&bundled).is_ok());
        fs::remove_file(image).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn import_skips_missing_extras_but_rejects_missing_selected_album() {
        let current: Config = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        let mut value = serde_json::to_value(&current).unwrap();
        value["extra"] = json!(["missing-album", "", r"\\host\share"]);
        assert!(import_config(value.clone(), &current).unwrap().extra.is_empty());
        for path in ["missing-album", "theme_config.json", r"\\host\share"] {
            value["album"] = json!(path);
            let err = import_config(value.clone(), &current).err().unwrap();
            assert!(err.to_string().contains("Không tìm thấy album"));
        }
    }

    #[test]
    fn matcha_light_has_readable_surfaces() {
        fn luminance(hex: &str, opacity: f64) -> f64 {
            assert!(hex.starts_with('#') && hex.len() == 7);
            let channel = |i: usize| {
                let c = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) * opacity / 255.;
                if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
        }
        let mut c: Config = serde_json::from_str(include_str!("../theme_config.json")).unwrap();
        c.preset = "Kyoto Matcha Light".into();
        c.auto_accent = false;
        let (presets, _) = validate(&c).unwrap();
        let preset = &presets[&c.preset];
        assert_eq!(preset["isLight"], true);
        let text = luminance(preset["textColor"].as_str().unwrap(), 1.);
        // Minimum reply opacity against black is the darkest possible light surface.
        for (field, opacity) in [("inputCardBg", 1.), ("modalBg", 1.), ("modalBg", 0.84)] {
            let bg = luminance(preset[field].as_str().unwrap(), opacity);
            assert!((bg + 0.05) / (text + 0.05) >= 4.5, "{field}");
        }
    }

    #[test]
    fn no_live_blur() {
        assert!(!include_str!("../engine/theme.css").contains("blur("));
    }
}
