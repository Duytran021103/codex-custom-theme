#![windows_subsystem = "windows"]

use codex_theme::{alert, Result};
use std::{env, ffi::OsStr, fs};

fn start() -> Result<()> {
    codex_theme::run_portable(|| {
        let consent = r"data\accepted-local-cdp-v1";
        if !std::path::Path::new(consent).exists() {
            let text = "Tiện ích cộng đồng sẽ mở Codex với cổng gỡ lỗi cục bộ (127.0.0.1) và áp dụng theme. Phần mềm khác trên máy có thể truy cập phiên này. Chỉ tiếp tục trên máy bạn tin cậy.\n\nThis unofficial theme enables local debugging for Codex. Other local programs may access this session. Only continue on a trusted PC.\n\nTiếp tục? / Continue?";
            if alert(text, 0x124) != 6 { std::process::exit(0); }
            fs::write(consent, b"local-cdp-v1\n")?;
        }
        Ok(())
    })
}

fn main() {
    if env::args_os().nth(1).as_deref() == Some(OsStr::new("--check")) {
        std::process::exit(if codex_theme::check_bundle().is_ok() { 0 } else { 1 });
    }
    if let Err(error) = start() {
        alert(&format!("{error}\n\nXem README.md để khắc phục. / See README.md for help."), 0x10);
        std::process::exit(1);
    }
}
