#![windows_subsystem = "windows"]

use codex_theme::Result;
use std::{env, ffi::OsStr, fs, os::windows::ffi::OsStrExt, path::PathBuf, ptr::null};

#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(attrs: usize, owner: i32, name: *const u16) -> usize;
    fn CloseHandle(handle: usize) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(hwnd: usize, op: *const u16, file: *const u16, args: *const u16,
                     cwd: *const u16, show: i32) -> isize;
}
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: usize, message: *const u16, title: *const u16, flags: u32) -> i32;
}

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain(Some(0)).collect()
}

fn alert(text: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(0, wide(text).as_ptr(), wide("Codex Custom Theme").as_ptr(), flags) }
}

fn start_codex() -> Result<()> {
    let alias = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("Missing LOCALAPPDATA")?)
        .join(r"Microsoft\WindowsApps\chatgpt-desktop.exe");
    // App execution aliases are special reparse points. Let Windows resolve the MSIX alias.
    let args = wide("--remote-debugging-address=127.0.0.1 --remote-debugging-port=0");
    let code = unsafe { ShellExecuteW(0, null(), wide(&alias).as_ptr(), args.as_ptr(), null(), 1) };
    if code <= 32 {
        return Err(format!("Windows could not start Codex ({code}). Check the OpenAI.Codex package and chatgpt-desktop.exe alias.").into());
    }
    Ok(())
}

fn start() -> Result<()> {
    let name = wide(r"Local\CodexCustomTheme.Portable.v1");
    let guard = unsafe { CreateMutexW(0, 0, name.as_ptr()) };
    let last = std::io::Error::last_os_error();
    if guard == 0 { return Err(last.into()); }
    let result = if last.raw_os_error() == Some(183) {
        // An existing portable instance owns the theme. Bring Codex back to the foreground.
        start_codex()
    } else {
        codex_theme::run_portable(|| {
            let consent = r"data\accepted-local-cdp-v1";
            if !std::path::Path::new(consent).exists() {
                let text = "Tiện ích cộng đồng sẽ mở Codex với cổng gỡ lỗi cục bộ (127.0.0.1) và áp dụng theme. Phần mềm khác trên máy có thể truy cập phiên này. Chỉ tiếp tục trên máy bạn tin cậy.\n\nThis unofficial theme enables local debugging for Codex. Other local programs may access this session. Only continue on a trusted PC.\n\nTiếp tục? / Continue?";
                if alert(text, 0x124) != 6 { std::process::exit(0); }
                fs::write(consent, b"local-cdp-v1\n")?;
            }
            start_codex()
        })
    };
    unsafe { CloseHandle(guard); }
    result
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
