//! Windows launch and recovery. No changes to the package or the user's profile.
use crate::{compat, target, Result, IDLE, RETRY};
use std::{env, ffi::OsStr, os::windows::ffi::OsStrExt, path::PathBuf, ptr::null,
    sync::mpsc::{self, Receiver}, thread, time::{Duration, Instant}};

const GUARD: &str = r"Local\CodexCustomTheme.Session.v2";
const GRACE: Duration = Duration::from_secs(15);
const EXIT_WAIT: Duration = Duration::from_secs(120);

#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(attrs: usize, owner: i32, name: *const u16) -> usize;
    fn OpenMutexW(access: u32, inherit: i32, name: *const u16) -> usize;
    fn CloseHandle(handle: usize) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> usize;
    fn WaitForSingleObject(handle: usize, ms: u32) -> u32;
    fn GetPackageFamilyName(process: usize, len: *mut u32, family: *mut u16) -> i32;
    fn QueryFullProcessImageNameW(process: usize, flags: u32, buf: *mut u16, len: *mut u32) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: usize, text: *const u16, title: *const u16, flags: u32) -> i32;
    fn EnumWindows(callback: extern "system" fn(usize, isize) -> i32, param: isize) -> i32;
    fn IsWindowVisible(hwnd: usize) -> i32;
    fn GetWindowThreadProcessId(hwnd: usize, pid: *mut u32) -> u32;
    fn GetClassNameW(hwnd: usize, buf: *mut u16, count: i32) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(hwnd: usize, op: *const u16, file: *const u16, args: *const u16,
                     cwd: *const u16, show: i32) -> isize;
}
#[link(name = "iphlpapi")]
extern "system" {
    fn GetExtendedTcpTable(table: *mut u32, size: *mut u32, sort: i32, family: u32, class: u32, reserved: u32) -> u32;
}

struct Handle(usize);
impl Drop for Handle {
    fn drop(&mut self) { unsafe { CloseHandle(self.0); } }
}

fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

pub fn alert(text: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(0, wide(text).as_ptr(), wide("Codex Custom Theme").as_ptr(), flags) }
}

fn claim() -> Result<Option<Handle>> {
    let name = wide(GUARD);
    let h = unsafe { CreateMutexW(0, 0, name.as_ptr()) };
    let error = std::io::Error::last_os_error();
    if h == 0 { return Err(error.into()); }
    let handle = Handle(h);
    Ok((error.raw_os_error() != Some(183)).then_some(handle))
}

fn owner_present() -> bool {
    let h = unsafe { OpenMutexW(0x100000, 0, wide(GUARD).as_ptr()) };
    if h == 0 { return false; }
    drop(Handle(h));
    true
}

fn codex_process(pid: u32) -> Option<Handle> {
    let h = unsafe { OpenProcess(0x1000 | 0x100000, 0, pid) }; // query limited + synchronize
    if h == 0 { return None; }
    let process = Handle(h);
    let mut name = [0u16; 512];
    let mut len = name.len() as u32;
    if unsafe { QueryFullProcessImageNameW(h, 0, name.as_mut_ptr(), &mut len) } == 0 { return None; }
    let path = String::from_utf16_lossy(&name[..len as usize]);
    if !path.rsplit('\\').next()?.eq_ignore_ascii_case("ChatGPT.exe") { return None; }
    len = name.len() as u32;
    if unsafe { GetPackageFamilyName(h, &mut len, name.as_mut_ptr()) } != 0 { return None; }
    let family = String::from_utf16_lossy(&name[..len.saturating_sub(1) as usize]);
    family.eq_ignore_ascii_case("OpenAI.Codex_2p2nqsd0c76g0").then_some(process)
}

// IPv4 TCP_TABLE_OWNER_PID_LISTENER consists of a count and six DWORDs per row.
pub fn owns_port(port: u16) -> bool {
    let mut buf = [0u32; 1537];
    let mut size = std::mem::size_of_val(&buf) as u32;
    let mut extra;
    let mut table = &mut buf[..];
    let query = |p, n| unsafe { GetExtendedTcpTable(p, n, 0, 2, 3, 0) };
    let mut status = query(table.as_mut_ptr(), &mut size);
    if status == 122 && size <= 4 * 1024 * 1024 {
        extra = vec![0; (size as usize).div_ceil(4)];
        table = &mut extra;
        status = query(table.as_mut_ptr(), &mut size);
    }
    status == 0 && table[1..].chunks_exact(6).take(table[0] as usize).any(|r|
        r[1].to_ne_bytes() == [127,0,0,1] && u16::from_be(r[2] as u16) == port &&
        codex_process(r[5]).is_some())
}

fn visible_codex() -> Option<(u32, Handle)> {
    extern "system" fn visit(hwnd: usize, arg: isize) -> i32 {
        let mut class = [0u16; 64];
        let mut pid = 0;
        unsafe {
            if IsWindowVisible(hwnd) == 0 { return 1; }
            let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
            if n <= 0 || !class[..n as usize].iter().copied().eq("Chrome_WidgetWin_1".encode_utf16()) { return 1; }
            GetWindowThreadProcessId(hwnd, &mut pid);
            if let Some(process) = codex_process(pid) {
                *(arg as *mut Option<(u32, Handle)>) = Some((pid, process));
                return 0;
            }
        }
        1
    }
    let mut found: Option<(u32, Handle)> = None;
    unsafe { EnumWindows(visit, &mut found as *mut _ as isize); }
    found
}

fn launch() -> Result<()> {
    let alias = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("Missing LOCALAPPDATA")?)
        .join(r"Microsoft\WindowsApps\chatgpt-desktop.exe");
    let args = wide("--remote-debugging-address=127.0.0.1 --remote-debugging-port=0");
    let code = unsafe { ShellExecuteW(0, null(), wide(&alias).as_ptr(), args.as_ptr(), null(), 1) };
    if code <= 32 {
        return Err(format!("Windows could not start Codex ({code}). Check the chatgpt-desktop.exe alias.").into());
    }
    Ok(())
}

pub fn status() {
    let version = compat::installed_version();
    let active = target().is_some();
    println!("{}", serde_json::json!({
        "version":version, "versionChanged":compat::version_changed(version.as_deref()),
        "appVisible":visible_codex().is_some(), "localCDP":active, "sessionOwner":owner_present(),
        "css":crate::patch::status()
    }));
}

struct Prompt {
    process: Handle,
    choice: Receiver<bool>,
    armed: Option<Instant>,
}

impl Prompt {
    fn ask(process: Handle, updated: bool) -> Self {
        let (tx, choice) = mpsc::channel();
        thread::spawn(move || {
            let prefix = if updated { "Codex vừa cập nhật. / Codex was updated.\n\n" } else { "" };
            let message = format!("{prefix}Theme chưa kết nối được với Codex. Cho phép mở lại một lần với cổng cục bộ sau khi bạn tự thoát?\n\nNếu chọn Yes, hãy lưu công việc rồi chọn Quit ở khay hệ thống trong 2 phút. Theme sẽ không tự đóng ứng dụng.\n\nTheme connection unavailable. Choose Yes to reopen once with local debugging after you save your work and Quit from the tray within 2 minutes. Choose No to keep this session unchanged.");
            let _ = tx.send(alert(&message, 0x124) == 6);
        });
        Self { process, choice, armed: None }
    }

    // The UI thread never owns the reconnect loop. Receipt of a new CDP target cancels this request.
    fn poll(&mut self) -> Option<bool> {
        if self.armed.is_none() {
            match self.choice.try_recv() {
                Ok(true) => self.armed = Some(Instant::now()),
                Err(mpsc::TryRecvError::Empty) => return None,
                _ => return Some(false),
            }
        }
        let exited = unsafe { WaitForSingleObject(self.process.0, 0) } == 0;
        reopen(self.armed?.elapsed(), exited)
    }
}

fn reopen(elapsed: Duration, exited: bool) -> Option<bool> {
    if elapsed >= EXIT_WAIT { Some(false) } else if exited { Some(true) } else { None }
}

// Time the visible process, not the daemon (which may have been idle all day).
fn visible_for(since: &mut Option<(u32, Instant)>, pid: Option<u32>, now: Instant) -> Duration {
    if since.map(|(id, _)| id) != pid {
        *since = pid.map(|id| (id, now));
    }
    since.map_or(Duration::ZERO, |(_, start)| now.saturating_duration_since(start))
}

fn should_ask(elapsed: Duration, pid: u32, notified: Option<u32>) -> bool {
    elapsed >= GRACE && pid != 0 && notified != Some(pid)
}

pub fn daemon() -> Result<()> {
    let Some(_guard) = claim()? else { return Ok(()) };
    serve(false)
}

// A new process may take time to publish its DevToolsActivePort after an MSIX update.
pub fn serve(portable: bool) -> Result<()> {
    let mut seen = false;
    let mut failures = 0;
    let mut missing = Instant::now();
    let mut last_probe = None;
    let mut notified = None;
    let mut visible_since = None;
    let mut prompt: Option<Prompt> = None;
    let mut updated = false;
    loop {
        if let Some(url) = target() {
            prompt = None;
            visible_since = None;
            seen = true;
            let start = Instant::now();
            let result = super::run(&url, false);
            if result.is_ok() || start.elapsed() > GRACE { failures = 0; }
            if let Err(error) = result {
                failures += 1;
                if portable && failures >= 3 { return Err(error); }
                eprintln!("{error}");
            }
            missing = Instant::now();
            last_probe = None;
            updated = false;
            thread::sleep(RETRY);
            continue;
        }

        let elapsed = missing.elapsed();
        if let Some(decision) = prompt.as_mut().and_then(Prompt::poll) {
            prompt = None;
            if decision && target().is_none() && visible_codex().is_none() {
                if let Err(e) = launch() {
                    if portable { return Err(e); }
                    eprintln!("{e}");
                }
                missing = Instant::now();
                last_probe = None;
                seen = false;
                continue;
            }
            if portable { return Ok(()); }
        }
        // No process snapshots, shell commands or file writes on the disconnected path.
        if prompt.is_none() && last_probe.is_none_or(|p: Instant| p.elapsed() >= Duration::from_secs(12)) {
            let app = visible_codex();
            let waiting = visible_for(&mut visible_since, app.as_ref().map(|(pid, _)| *pid), Instant::now());
            if !updated && (portable || app.as_ref().is_some_and(|(pid, _)| Some(*pid) != notified)) {
                updated = compat::version_changed(compat::installed_version().as_deref());
            }
            if let Some((pid, handle)) = app {
                if should_ask(waiting, pid, notified) {
                    prompt = Some(Prompt::ask(handle, updated));
                    notified = Some(pid);
                }
            } else if portable {
                let grace = if updated { 90 } else if seen { 12 } else { 45 };
                if elapsed >= Duration::from_secs(grace) {
                    return if seen { Ok(()) } else {
                        Err("Codex chưa sẵn sàng. Chọn Quit ở khay hệ thống rồi mở lại Codex Theme.exe. / Quit Codex from the tray and retry.".into())
                    };
                }
            }
            last_probe = Some(Instant::now());
        }
        thread::sleep(IDLE);
    }
}

pub fn portable(consent: impl FnOnce() -> Result<()>) -> Result<()> {
    consent()?;
    let Some(_guard) = claim()? else {
        if target().is_some() || visible_codex().is_none() { launch()?; }
        return Ok(());
    };
    if target().is_none() && visible_codex().is_none() { launch()?; }
    serve(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grace_starts_when_a_window_appears_even_after_long_idle() {
        let now = Instant::now();
        let mut since = None;
        let later = now + Duration::from_secs(600);
        assert_eq!(visible_for(&mut since, None, now), Duration::ZERO);
        assert_eq!(visible_for(&mut since, Some(42), later), Duration::ZERO);
        assert_eq!(visible_for(&mut since, Some(42), later + GRACE), GRACE);
        assert_eq!(visible_for(&mut since, Some(43), later + GRACE), Duration::ZERO);
        assert_eq!(visible_for(&mut since, None, later + GRACE), Duration::ZERO);
        assert!(since.is_none());
    }

    #[test]
    fn missing_endpoint_is_debounced_per_process() {
        assert!(!should_ask(GRACE - Duration::from_secs(1), 7, None));
        assert!(!should_ask(GRACE, 0, None));
        assert!(should_ask(GRACE, 7, None));
        assert!(!should_ask(GRACE, 7, Some(7)));
        assert!(should_ask(GRACE, 8, Some(7)));
    }

    #[test]
    fn approved_relaunch_requires_exit_before_deadline() {
        assert_eq!(reopen(Duration::ZERO, false), None);
        assert_eq!(reopen(Duration::from_secs(30), true), Some(true));
        assert_eq!(reopen(EXIT_WAIT, true), Some(false));
    }

    #[test]
    fn unrelated_loopback_listener_is_not_codex() {
        let socket = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        assert!(!owns_port(socket.local_addr().unwrap().port()));
    }
}
