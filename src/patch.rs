//! Local style/selector overrides only. Never evaluate scripts from the working directory.
use crate::{compat, Result, Session};
use serde_json::Value;
use std::{fs, path::Path, time::{Duration, Instant, SystemTime}};

const EMBEDDED: &str = include_str!("../engine/theme.css");
const FILES: [&str; 2] = ["engine/theme.css", "selectors.json"];
const MAX_CSS: u64 = 128 * 1024;
type Stamp = [Option<(SystemTime, u64)>; 2];

fn stamp() -> Stamp {
    FILES.map(|file| {
        let m = fs::metadata(file).ok()?;
        Some((m.modified().ok()?, m.len()))
    })
}

// Reject truncated copies, network imports and live filters. This is a guard for
// trusted theme files, not a sandbox for arbitrary third-party stylesheets.
fn valid(css: &str) -> bool {
    if !["[data-cct]", "#cct-dialog", "--cct-primary", "backdrop-filter:none"]
        .iter().all(|key| css.contains(key)) || css.contains(['\\', '\0']) {
        return false;
    }
    let mut depth = 0;
    let mut clean = String::with_capacity(css.len());
    let mut rest = css;
    while let Some((head, comment)) = rest.split_once("/*") {
        clean.push_str(head);
        let Some((_, tail)) = comment.split_once("*/") else { return false };
        rest = tail;
    }
    clean.push_str(rest);
    clean.retain(|c| !c.is_whitespace());
    clean.make_ascii_lowercase();
    if ["@import", "url(", "image-set(", "blur(", "@font-face", "http:", "https:", "file:"]
        .iter().any(|s| clean.contains(s)) { return false; }
    for b in clean.bytes() {
        match b {
            b'{' => depth += 1,
            b'}' if depth > 0 => depth -= 1,
            b'}' => return false,
            _ => {}
        }
    }
    depth == 0 && clean.ends_with('}')
}

fn read() -> Option<String> {
    let path = Path::new(FILES[0]);
    if fs::metadata(path).ok()?.len() > MAX_CSS { return None; }
    let s = fs::read_to_string(path).ok()?;
    valid(&s).then_some(s)
}

pub fn status() -> &'static str {
    match read() {
        Some(s) if s == EMBEDDED => "bundled",
        Some(_) => "override",
        None => "embedded-fallback",
    }
}

pub fn css() -> String {
    read().unwrap_or_else(|| EMBEDDED.to_owned())
}

pub struct Watch {
    files: Stamp,
    probe: Instant,
    heartbeat: Instant,
}

impl Watch {
    pub fn new() -> Self {
        Self { files: stamp(), probe: Instant::now(), heartbeat: Instant::now() }
    }

    pub fn tick(&mut self, s: &mut Session, ctx: i64) -> Result<bool> {
        if self.probe.elapsed() < Duration::from_secs(4) { return Ok(true); }
        self.probe = Instant::now();
        let next = stamp();
        let changed = self.files != next;
        if !changed && self.heartbeat.elapsed() < Duration::from_secs(30) { return Ok(true); }
        let expr = if changed {
            let style = if self.files[0] != next[0] {
                Some(css())
            } else { None };
            let custom = if self.files[1] != next[1] {
                let defaults: Value = serde_json::from_str(compat::DEFAULTS)?;
                serde_json::to_string(&compat::selectors(&defaults))?
            } else { "undefined".into() };
            format!("window.__cctRefresh?.({}, {}) === true", serde_json::to_string(&style)?, custom)
        } else { "window.__cctRefresh?.() === true".into() };
        self.files = next;
        self.heartbeat = Instant::now();
        Ok(s.eval(ctx, expr)? == true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_css_requires_a_complete_zero_blur_sheet() {
        assert!(valid(EMBEDDED));
        assert!(valid(&format!("{EMBEDDED}\n#cct-bar {{ opacity:.9 }}")));
        for snippet in ["@import 'external';", "a{filter:BLUR(1px)}", "a{background:url(test)}",
                        "a{filter:b/**/lur(4px)}", "/*", "a{", "}"] {
            assert!(!valid(&format!("{EMBEDDED}\n{snippet}")));
        }
    }
}
