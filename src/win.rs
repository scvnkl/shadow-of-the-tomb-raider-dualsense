use crate::shared::CloseHandle;
use std::io;
use std::ptr::null;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::thread::sleep;
use std::time::Duration;
static STOP: AtomicBool = AtomicBool::new(false);
static DONE: AtomicBool = AtomicBool::new(false);
pub fn stopping() -> bool {
    STOP.load(SeqCst)
}
pub fn done() {
    DONE.store(true, SeqCst)
}
pub fn init() -> io::Result<()> {
    let name: Vec<_> = "Local\\TombPad.SOTTR.1\0".encode_utf16().collect();
    unsafe {
        let h = CreateMutexW(0, 0, name.as_ptr());
        if h == 0 || GetLastError() == 183 {
            return Err(io::Error::other(
                "TombPad already running or unavailable. / TombPad уже запущен или недоступен",
            ));
        }
        if SetConsoleCtrlHandler(stop, 1) == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}
pub fn open_driver_page() -> io::Result<()> {
    open_uri("https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0\0")
}
pub fn launch() -> io::Result<()> {
    open_uri("com.epicgames.launcher://apps/4b5461ca8d1c488787b5200b420de066:a61625d8a2e04a4aaf033312c649616c:890d9cf396d04922a1559333df419fed?action=launch\0")
}
fn open_uri(text: &str) -> io::Result<()> {
    let uri: Vec<_> = text.encode_utf16().collect();
    if unsafe { ShellExecuteW(0, null(), uri.as_ptr(), null(), null(), 1) } <= 32 {
        return Err(io::Error::other(
            "Could not open link. / Не удалось открыть ссылку.",
        ));
    }
    Ok(())
}
unsafe extern "system" fn stop(code: u32) -> i32 {
    STOP.store(true, SeqCst);
    if code >= 2 {
        for _ in 0..50 {
            if DONE.load(SeqCst) {
                break;
            }
            sleep(Duration::from_millis(20));
        }
    }
    1
}
#[link(name = "kernel32")]
extern "system" {
    fn SetConsoleCtrlHandler(cb: unsafe extern "system" fn(u32) -> i32, add: i32) -> i32;
    fn CreateMutexW(sa: usize, initial: i32, name: *const u16) -> isize;
    fn GetLastError() -> u32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn QueryFullProcessImageNameW(h: isize, flags: u32, buf: *mut u16, len: *mut u32) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> isize;
    fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        verb: *const u16,
        path: *const u16,
        args: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
}
pub fn foreground() -> bool {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        if pid == 0 {
            return false;
        }
        let h = OpenProcess(0x1000, 0, pid);
        if h == 0 {
            return false;
        }
        let mut name = [0u16; 1024];
        let mut len = name.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, name.as_mut_ptr(), &mut len);
        CloseHandle(h);
        ok != 0
            && String::from_utf16_lossy(&name[..len as usize])
                .to_ascii_lowercase()
                .ends_with("\\sottr.exe")
    }
}
#[repr(C)]
struct Entry {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    priority: i32,
    flags: u32,
    name: [u16; 260],
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
    fn Process32FirstW(h: isize, e: *mut Entry) -> i32;
    fn Process32NextW(h: isize, e: *mut Entry) -> i32;
}
pub fn game_running() -> bool {
    unsafe {
        let h = CreateToolhelp32Snapshot(2, 0);
        if h == -1 {
            return true;
        }
        let mut e: Entry = std::mem::zeroed();
        e.size = size_of::<Entry>() as u32;
        let mut result = Process32FirstW(h, &mut e);
        while result != 0 {
            let n = e.name.iter().position(|v| *v == 0).unwrap_or(260);
            if String::from_utf16_lossy(&e.name[..n]).eq_ignore_ascii_case("SOTTR.exe") {
                break;
            }
            result = Process32NextW(h, &mut e);
        }
        CloseHandle(h);
        result != 0
    }
}
