//! Thin Win32 helpers: window list, window placement, process memory access.
//!
//! The rebuilt helper uses the same kinds of Win32 calls as the original
//! .NET program (EnumWindows/GetWindowRect/SetWindowPos/OpenProcess/
//! ReadProcessMemory) so it stays a plain local desktop helper.

#![allow(dead_code)]

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RectI {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Debug)]
pub struct WindowInfo {
    pub hwnd: isize,
    pub title: String,
    pub pid: u32,
    pub exe: String,
    pub rect: RectI,
    pub minimized: bool,
    pub likely_game: bool,
    pub is_demo: bool,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MODULEINFO {
    base: *mut c_void,
    size: u32,
    entry: *mut c_void,
}

type EnumWindowsProc = extern "system" fn(isize, isize) -> i32;

const GWL_STYLE: i32 = -16;
const GWL_EXSTYLE: i32 = -20;
const GW_HWNDPREV: u32 = 3;

const WS_CAPTION: u32 = 0x00C0_0000;
const WS_THICKFRAME: u32 = 0x0004_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
const WS_POPUP: u32 = 0x8000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;

const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const WS_EX_APPWINDOW: u32 = 0x0004_0000;

pub const HWND_TOP: isize = 0;
pub const HWND_BOTTOM: isize = 1;
pub const HWND_TOPMOST: isize = -1;
pub const HWND_NOTOPMOST: isize = -2;

pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_FRAMECHANGED: u32 = 0x0020;
pub const SWP_SHOWWINDOW: u32 = 0x0040;

const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const SW_MINIMIZE: i32 = 6;
const SW_RESTORE: i32 = 9;

const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const IDC_ARROW: usize = 32512;
const COLOR_WINDOW: isize = 5;

const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
pub const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
pub const PROCESS_VM_READ: u32 = 0x0010;
pub const GAME_PROCESS_ACCESS: u32 = 0x0410; // same 1040 decimal as the original

type WndProc = unsafe extern "system" fn(isize, u32, usize, isize) -> isize;

#[allow(non_snake_case)]
#[repr(C)]
struct WNDCLASSW {
    style: u32,
    lpfnWndProc: Option<WndProc>,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: isize,
    hIcon: isize,
    hCursor: isize,
    hbrBackground: isize,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
}

#[repr(C)]
struct MSG {
    hwnd: isize,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: POINT,
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(lpEnumFunc: EnumWindowsProc, lParam: isize) -> i32;
    fn IsWindow(hWnd: isize) -> i32;
    fn IsWindowVisible(hWnd: isize) -> i32;
    fn IsIconic(hWnd: isize) -> i32;
    fn GetWindowTextLengthW(hWnd: isize) -> i32;
    fn GetWindowTextW(hWnd: isize, lpString: *mut u16, nMaxCount: i32) -> i32;
    fn GetClassNameW(hWnd: isize, lpClassName: *mut u16, nMaxCount: i32) -> i32;
    fn GetWindowThreadProcessId(hWnd: isize, lpdwProcessId: *mut u32) -> u32;
    fn GetWindowRect(hWnd: isize, lpRect: *mut RECT) -> i32;
    fn GetClientRect(hWnd: isize, lpRect: *mut RECT) -> i32;
    fn GetWindow(hWnd: isize, uCmd: u32) -> isize;
    fn GetWindowLongPtrW(hWnd: isize, nIndex: i32) -> isize;
    fn SetWindowLongPtrW(hWnd: isize, nIndex: i32, dwNewLong: isize) -> isize;
    fn SetWindowPos(
        hWnd: isize,
        hWndInsertAfter: isize,
        X: i32,
        Y: i32,
        cx: i32,
        cy: i32,
        uFlags: u32,
    ) -> i32;
    fn ShowWindow(hWnd: isize, nCmdShow: i32) -> i32;
    fn GetCursorPos(lpPoint: *mut POINT) -> i32;
    fn GetSystemMetrics(nIndex: i32) -> i32;
    fn SetForegroundWindow(hWnd: isize) -> i32;
    fn BringWindowToTop(hWnd: isize) -> i32;
    fn GetForegroundWindow() -> isize;
    fn DefWindowProcW(hWnd: isize, Msg: u32, wParam: usize, lParam: isize) -> isize;
    fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> u16;
    fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: isize,
        hMenu: isize,
        hInstance: isize,
        lpParam: *mut c_void,
    ) -> isize;
    fn PostMessageW(hWnd: isize, Msg: u32, wParam: usize, lParam: isize) -> i32;
    fn GetMessageW(lpMsg: *mut MSG, hWnd: isize, wMsgFilterMin: u32, wMsgFilterMax: u32) -> i32;
    fn TranslateMessage(lpMsg: *const MSG) -> i32;
    fn DispatchMessageW(lpMsg: *const MSG) -> isize;
    fn PostQuitMessage(nExitCode: i32);
    fn LoadCursorW(hInstance: isize, lpCursorName: *const u16) -> isize;
    fn UpdateWindow(hWnd: isize) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> isize;
    fn CloseHandle(hObject: isize) -> i32;
    fn ReadProcessMemory(
        hProcess: isize,
        lpBaseAddress: *const c_void,
        lpBuffer: *mut c_void,
        nSize: usize,
        lpNumberOfBytesRead: *mut usize,
    ) -> i32;
    fn QueryFullProcessImageNameW(
        hProcess: isize,
        dwFlags: u32,
        lpExeName: *mut u16,
        lpdwSize: *mut u32,
    ) -> i32;
    fn GetCurrentProcessId() -> u32;
    fn GetExitCodeProcess(hProcess: isize, lpExitCode: *mut u32) -> i32;
    fn K32EnumProcessModules(
        hProcess: isize,
        lphModule: *mut isize,
        cb: u32,
        lpcbNeeded: *mut u32,
    ) -> i32;
    fn K32GetModuleInformation(
        hProcess: isize,
        hModule: isize,
        lpmodinfo: *mut MODULEINFO,
        cb: u32,
    ) -> i32;
    fn GetModuleHandleW(lpModuleName: *const u16) -> isize;
    fn GetLastError() -> u32;
    fn TerminateProcess(hProcess: isize, uExitCode: u32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn SHBrowseForFolderW(lpbi: *const BROWSEINFOW) -> *mut c_void;
    fn SHGetPathFromIDListW(pidl: *const c_void, pszPath: *mut u16) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(pvReserved: *mut c_void, dwCoInit: u32) -> i32;
    fn CoUninitialize();
    fn CoTaskMemFree(pv: *const c_void);
}

pub fn current_pid() -> u32 {
    unsafe { GetCurrentProcessId() }
}

fn wide_string(s: &str) -> Vec<u16> {
    let mut buf: Vec<u16> = s.encode_utf16().collect();
    // Win32 W APIs expect a NUL-terminated UTF-16 string. Without the
    // terminator RegisterClassW/CreateWindowExW could read heap bytes past
    // the buffer and fail intermittently with ERROR_INVALID_PARAMETER (87)
    // or ERROR_CANNOT_FIND_WND_CLASS (1407).
    buf.push(0);
    buf
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn window_title(hwnd: isize) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let got = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if got <= 0 {
            return String::new();
        }
        from_wide(&buf[..got as usize])
    }
}

fn window_class(hwnd: isize) -> String {
    unsafe {
        let mut buf = [0u16; 128];
        let got = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if got <= 0 {
            return String::new();
        }
        from_wide(&buf[..got as usize])
    }
}

pub fn window_class_name(hwnd: isize) -> String {
    window_class(hwnd)
}

pub fn is_window(hwnd: isize) -> bool {
    hwnd != 0 && unsafe { IsWindow(hwnd) != 0 }
}

pub fn is_window_visible(hwnd: isize) -> bool {
    hwnd != 0 && unsafe { IsWindowVisible(hwnd) != 0 }
}

pub fn is_iconic(hwnd: isize) -> bool {
    hwnd != 0 && unsafe { IsIconic(hwnd) != 0 }
}

pub fn get_window_rect(hwnd: isize) -> Option<RectI> {
    if hwnd == 0 {
        return None;
    }
    let mut r = RECT::default();
    let ok = unsafe { GetWindowRect(hwnd, &mut r) != 0 };
    if !ok {
        return None;
    }
    Some(RectI {
        x: r.left,
        y: r.top,
        w: r.right - r.left,
        h: r.bottom - r.top,
    })
}

pub fn client_rect(hwnd: isize) -> Option<RectI> {
    if hwnd == 0 {
        return None;
    }
    let mut r = RECT::default();
    let ok = unsafe { GetClientRect(hwnd, &mut r) != 0 };
    if !ok {
        return None;
    }
    Some(RectI {
        x: r.left,
        y: r.top,
        w: r.right - r.left,
        h: r.bottom - r.top,
    })
}

// ---------------------------------------------------------------------------
// Window enumeration
// ---------------------------------------------------------------------------

struct ListCtx<'a> {
    own_pid: u32,
    titles: &'a [String],
    out: Vec<WindowInfo>,
}

fn likely_game_title(title: &str, titles: &[String]) -> bool {
    for t in titles {
        // GameHook.Init (RVA 0x232C / VA 0x40232C):
        //   mainWindowTitle.IndexOf(windowName) == 0
        // i.e. the configured game title must be a PREFIX of the window title.
        let needle = t.trim();
        if !needle.is_empty() && title.starts_with(needle) {
            return true;
        }
    }
    false
}

fn likely_game_exe(exe: &str) -> bool {
    let e = exe.to_lowercase();
    e == "sod_extended.exe"
        || e == "sod-extended-cn-final.exe"
        || e == "幻想人形演舞-ユメノカケラ-.exe"
        || e.contains("tpdp")
        || e.contains("幻想人形演舞")
}

extern "system" fn enum_list_proc(hwnd: isize, lparam: isize) -> i32 {
    let result = std::panic::catch_unwind(|| unsafe {
        let ctx = &mut *(lparam as *mut ListCtx);
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let title = window_title(hwnd);
        if title.trim().is_empty() {
            return 1;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == ctx.own_pid {
            return 1;
        }
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if ex_style & WS_EX_TOOLWINDOW != 0 {
            return 1;
        }
        let cls = window_class(hwnd);
        if matches!(
            cls.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow"
        ) {
            return 1;
        }
        let Some(rect) = get_window_rect(hwnd) else {
            return 1;
        };
        if rect.w <= 0 || rect.h <= 0 {
            return 1;
        }
        let exe = query_exe_name(pid);
        let likely_game = likely_game_title(&title, ctx.titles) || likely_game_exe(&exe);
        ctx.out.push(WindowInfo {
            hwnd,
            title,
            pid,
            exe,
            rect,
            minimized: IsIconic(hwnd) != 0,
            likely_game,
            is_demo: false,
        });
        1
    });
    result.unwrap_or(1)
}

pub fn list_windows(game_titles: &[String]) -> Vec<WindowInfo> {
    let mut ctx = ListCtx {
        own_pid: current_pid(),
        titles: game_titles,
        out: Vec::new(),
    };
    unsafe {
        EnumWindows(enum_list_proc, &mut ctx as *mut ListCtx as isize);
    }
    ctx.out.sort_by(|a, b| {
        (!a.likely_game)
            .cmp(&(!b.likely_game))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            .then_with(|| a.pid.cmp(&b.pid))
    });
    ctx.out
}

struct OwnCtx {
    own_pid: u32,
    best: isize,
    best_area: i64,
    best_preferred: bool,
}

extern "system" fn enum_own_proc(hwnd: isize, lparam: isize) -> i32 {
    let result = std::panic::catch_unwind(|| unsafe {
        let ctx = &mut *(lparam as *mut OwnCtx);
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != ctx.own_pid {
            return 1;
        }
        let visible = IsWindowVisible(hwnd) != 0;
        // Only visible windows: OpenGL/IME drivers create hidden helper windows
        // in our process (for example NVIDIA's "NVOpenGLPbuffer" dummy window)
        // whose titles are non-empty; picking one of those meant resizing and
        // moving the wrong HWND while the visible helper window never followed
        // the game at all.
        if !visible {
            return 1;
        }
        let title = window_title(hwnd);
        if title.trim().is_empty() {
            return 1;
        }
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if ex_style & WS_EX_TOOLWINDOW != 0 {
            return 1;
        }
        let cls = window_class(hwnd);
        if cls == "NVOpenGLPbuffer" || cls == "IME" || cls == "MSCTFIME UI" {
            return 1;
        }
        if let Some(r) = get_window_rect(hwnd) {
            let area = (r.w.max(0) as i64) * (r.h.max(0) as i64);
            let preferred = cls == "MINIQUADAPP";
            let better = ctx.best == 0
                || (preferred && !ctx.best_preferred)
                || (preferred == ctx.best_preferred && area > ctx.best_area);
            if better {
                ctx.best = hwnd;
                ctx.best_area = area;
                ctx.best_preferred = preferred;
            }
        }
        1
    });
    result.unwrap_or(1)
}

pub fn find_own_window() -> isize {
    let mut ctx = OwnCtx {
        own_pid: current_pid(),
        best: 0,
        best_area: 0,
        best_preferred: false,
    };
    unsafe {
        EnumWindows(enum_own_proc, &mut ctx as *mut OwnCtx as isize);
    }
    ctx.best
}

pub fn query_exe_name(pid: u32) -> String {
    match query_exe_path(pid) {
        Some(full) => full
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(&full)
            .to_string(),
        None => format!("PID {}", pid),
    }
}

/// Full image path of a process (QueryFullProcessImageNameW), or None.
pub fn query_exe_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h == 0 {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(h);
        if ok == 0 || size == 0 {
            return None;
        }
        Some(from_wide(&buf[..size as usize]))
    }
}

pub fn is_pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h == 0 {
            return false;
        }
        let mut code: u32 = 0;
        let ok = GetExitCodeProcess(h, &mut code) != 0;
        CloseHandle(h);
        ok && code == 259 // STILL_ACTIVE
    }
}

pub fn terminate_process(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        let h = OpenProcess(0x0001, 0, pid); // PROCESS_TERMINATE
        if h == 0 {
            return false;
        }
        let ok = TerminateProcess(h, 0) != 0;
        CloseHandle(h);
        ok
    }
}

/// Spawns a process with the chosen working directory (used by the launch-game
/// feature and by --self-test's mock game process). Returns the child PID.
pub fn spawn_process(exe: &Path, dir: &Path, args: &[String]) -> Result<u32, String> {
    let mut cmd = std::process::Command::new(exe);
    if dir.is_dir() {
        cmd.current_dir(dir);
    }
    for a in args {
        cmd.arg(a);
    }
    match cmd.spawn() {
        Ok(child) => Ok(child.id()),
        Err(e) => Err(e.to_string()),
    }
}

// ---------------------------------------------------------------------------
// Native folder chooser (used by the launch-game feature)
// ---------------------------------------------------------------------------

#[allow(non_snake_case)]
#[repr(C)]
struct BROWSEINFOW {
    hwndOwner: isize,
    pidlRoot: *const c_void,
    pszDisplayName: *mut u16,
    lpszTitle: *const u16,
    ulFlags: u32,
    lpfn: Option<extern "system" fn(isize, u32, isize, isize) -> i32>,
    lParam: isize,
    iImage: i32,
}

/// Shows the Windows folder picker (SHBrowseForFolderW). Blocking/modal; call
/// from the UI thread when the person clicks "选择游戏目录".
pub fn select_folder_dialog(owner: isize, title: &str) -> Option<PathBuf> {
    unsafe {
        let init = CoInitializeEx(ptr::null_mut(), 0x2); // COINIT_APARTMENTTHREADED
        let need_uninit = init == 0 || init == 1;
        let title_w = wide_string(title);
        let mut display = [0u16; 260];
        let bi = BROWSEINFOW {
            hwndOwner: owner,
            pidlRoot: ptr::null(),
            pszDisplayName: display.as_mut_ptr(),
            lpszTitle: title_w.as_ptr(),
            // BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_EDITBOX
            ulFlags: 0x0001 | 0x0040 | 0x0010,
            lpfn: None,
            lParam: 0,
            iImage: 0,
        };
        let pidl = SHBrowseForFolderW(&bi);
        let mut result: Option<PathBuf> = None;
        if !pidl.is_null() {
            let mut path_buf = [0u16; 32768];
            if SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr()) != 0 {
                let s = from_wide(&path_buf);
                if !s.trim().is_empty() {
                    result = Some(PathBuf::from(s));
                }
            }
            CoTaskMemFree(pidl);
        }
        if need_uninit {
            CoUninitialize();
        }
        result
    }
}

// ---------------------------------------------------------------------------
// Window placement of our own helper window
// ---------------------------------------------------------------------------

pub fn make_borderless(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let new_style = (style
            & !(WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX))
            | WS_POPUP
            | WS_VISIBLE;
        SetWindowLongPtrW(hwnd, GWL_STYLE, new_style as isize);
        SetWindowPos(
            hwnd,
            HWND_TOP,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

pub fn set_docked_exstyle(hwnd: isize, docked: bool) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let mut new_style = style;
        if docked {
            new_style |= WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
            new_style &= !WS_EX_APPWINDOW;
        } else {
            new_style &= !(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW);
            new_style |= WS_EX_APPWINDOW;
        }
        if new_style != style {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style as isize);
            SetWindowPos(
                hwnd,
                HWND_TOP,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

pub fn has_noactivate(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        style & WS_EX_NOACTIVATE != 0
    }
}

pub fn set_window_rect(hwnd: isize, rect: RectI, insert_after: isize, no_activate: bool) {
    if hwnd == 0 {
        return;
    }
    let mut flags = SWP_SHOWWINDOW;
    if no_activate {
        flags |= SWP_NOACTIVATE;
    }
    unsafe {
        SetWindowPos(
            hwnd,
            insert_after,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            flags,
        );
    }
}

pub fn place_after(hwnd: isize, after_hwnd: isize) {
    if hwnd == 0 || after_hwnd == 0 {
        return;
    }
    unsafe {
        SetWindowPos(
            hwnd,
            after_hwnd,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Returns the window immediately above `hwnd` in z-order (0 at the top).
pub fn window_above(hwnd: isize) -> isize {
    if hwnd == 0 {
        return 0;
    }
    unsafe { GetWindow(hwnd, GW_HWNDPREV) }
}

/// Walks the z-order upward from `hwnd` and returns the first visible
/// top-level window. Hidden helper windows such as the thread's "Default IME"
/// window sit in the raw z-order chain but are not visible layers.
pub fn visible_window_above(hwnd: isize) -> isize {
    let mut cur = window_above(hwnd);
    let mut guard = 0;
    while cur != 0 && guard < 256 {
        if is_window_visible(cur) {
            return cur;
        }
        cur = window_above(cur);
        guard += 1;
    }
    0
}

/// True when the game window is immediately above the helper window among
/// visible windows, i.e. the helper sits in the layer directly below the game.
pub fn is_directly_below(hwnd: isize, game_hwnd: isize) -> bool {
    hwnd != 0
        && game_hwnd != 0
        && is_window_visible(game_hwnd)
        && visible_window_above(hwnd) == game_hwnd
}

pub fn show_no_activate(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

pub fn restore_no_activate(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        // SW_SHOWNOACTIVATE also de-iconifies, but never steals focus from the game.
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

/// Resizes/moves our own borderless window without touching the z-order and
/// without activating it. The z-order is managed once via `send_to_bottom`
/// (normal docked mode) or `set_topmost_no_activate` (compact side panel), so
/// the drawing thread never makes a synchronous call that references another
/// process's window.
pub fn set_own_rect(hwnd: isize, rect: RectI) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        SetWindowPos(
            hwnd,
            0,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

/// Put our window at the bottom of the normal z-order (below the game window).
/// Only references our own window, so it cannot block on the game's UI thread.
pub fn send_to_bottom(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        SetWindowPos(
            hwnd,
            HWND_BOTTOM,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

pub fn set_topmost_no_activate(hwnd: isize, topmost: bool) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        SetWindowPos(
            hwnd,
            if topmost { HWND_TOPMOST } else { HWND_NOTOPMOST },
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Used by --screenshot: keep the helper behind other windows and never focus it.
pub fn place_behind_all_no_activate(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetWindowPos(
            hwnd,
            HWND_BOTTOM,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

pub fn hide_window(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
    }
}

pub fn bring_to_front(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        SetWindowPos(
            hwnd,
            HWND_TOP,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        );
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
    }
}

pub fn minimize_window(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        ShowWindow(hwnd, SW_MINIMIZE);
    }
}

pub fn move_window_no_activate(hwnd: isize, x: i32, y: i32) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        SetWindowPos(hwnd, HWND_TOP, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

pub fn own_rect(hwnd: isize) -> Option<RectI> {
    get_window_rect(hwnd)
}

pub fn screen_size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) }
}

pub fn cursor_screen() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

pub fn foreground_window() -> isize {
    unsafe { GetForegroundWindow() }
}

// ---------------------------------------------------------------------------
// Process memory
// ---------------------------------------------------------------------------

pub fn open_process(pid: u32, access: u32) -> isize {
    unsafe { OpenProcess(access, 0, pid) }
}

pub fn close_handle(handle: isize) {
    if handle != 0 {
        unsafe {
            CloseHandle(handle);
        }
    }
}

pub fn is_process_alive(handle: isize) -> bool {
    if handle == 0 {
        return false;
    }
    let mut code: u32 = 0;
    let ok = unsafe { GetExitCodeProcess(handle, &mut code) != 0 };
    ok && code == 259 // STILL_ACTIVE
}

pub fn module_base(handle: isize) -> Option<usize> {
    if handle == 0 {
        return None;
    }
    unsafe {
        let mut modules = [0isize; 1024];
        let mut needed: u32 = 0;
        let ok = K32EnumProcessModules(
            handle,
            modules.as_mut_ptr(),
            (modules.len() * std::mem::size_of::<isize>()) as u32,
            &mut needed,
        );
        if ok == 0 || needed == 0 || modules[0] == 0 {
            return None;
        }
        let mut info = MODULEINFO {
            base: ptr::null_mut(),
            size: 0,
            entry: ptr::null_mut(),
        };
        let ok2 = K32GetModuleInformation(
            handle,
            modules[0],
            &mut info,
            std::mem::size_of::<MODULEINFO>() as u32,
        );
        if ok2 == 0 || info.base.is_null() {
            return None;
        }
        Some(info.base as usize)
    }
}

pub fn read_bytes(handle: isize, address: usize, out: &mut [u8]) -> bool {
    if handle == 0 || address == 0 {
        return false;
    }
    let mut read: usize = 0;
    let ok = unsafe {
        ReadProcessMemory(
            handle,
            address as *const c_void,
            out.as_mut_ptr() as *mut c_void,
            out.len(),
            &mut read,
        ) != 0
    };
    ok && read == out.len()
}

// ---------------------------------------------------------------------------
// Mock target window (used by --self-test to prove real Win32 following and
// resizing on this machine)
// ---------------------------------------------------------------------------

unsafe extern "system" fn mock_wndproc(
    hwnd: isize,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    if msg == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Creates a normal top-level window titled `title` at `rect` on its own
/// message-loop thread and returns its HWND. Used only by self-tests.
pub fn spawn_mock_window(title: &str, rect: RectI) -> Result<isize, String> {
    let mut last_err = String::from("未启动模拟窗口线程");
    for _attempt in 0..3 {
        match spawn_mock_window_once(title, rect) {
            Ok(h) => return Ok(h),
            Err(e) => {
                last_err = e;
                std::thread::sleep(Duration::from_millis(120));
            }
        }
    }
    Err(last_err)
}

fn spawn_mock_window_once(title: &str, rect: RectI) -> Result<isize, String> {
    let (tx, rx) = std::sync::mpsc::channel::<Result<isize, String>>();
    let title = title.to_string();
    std::thread::Builder::new()
        .name("tpdp-mock-window".to_string())
        .spawn(move || unsafe {
            let hinst = GetModuleHandleW(ptr::null());
            let cls = wide_string("TPDPBattleHelperMockTarget");
            let wc = WNDCLASSW {
                style: 0x0002 | 0x0001, // CS_HREDRAW | CS_VREDRAW
                lpfnWndProc: Some(mock_wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: 0,
                hCursor: LoadCursorW(0, IDC_ARROW as *const u16),
                hbrBackground: COLOR_WINDOW + 1,
                lpszMenuName: ptr::null(),
                lpszClassName: cls.as_ptr(),
            };
            let atom = RegisterClassW(&wc);
            if atom == 0 {
                let reg_err = GetLastError();
                // 1410 = ERROR_CLASS_ALREADY_EXISTS (a retry after an earlier
                // attempt registered the class); anything else is a failure.
                if reg_err != 1410 {
                    let _ = tx.send(Err(format!(
                        "RegisterClassW 失败（GetLastError={}，hinst={:#x}）",
                        reg_err, hinst
                    )));
                    return;
                }
            }
            let title_w = wide_string(&title);
            let hwnd = CreateWindowExW(
                0,
                cls.as_ptr(),
                title_w.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                0,
                0,
                hinst,
                ptr::null_mut(),
            );
            if hwnd == 0 {
                let code = GetLastError();
                let _ = tx.send(Err(format!(
                    "CreateWindowExW 失败（RegisterClassW={}，GetLastError={}，hinst={:#x}）",
                    atom, code, hinst
                )));
                return;
            }
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            UpdateWindow(hwnd);
            let _ = tx.send(Ok(hwnd));
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        })
        .map_err(|e| format!("无法创建模拟窗口线程：{}", e))?;
    match rx.recv_timeout(Duration::from_secs(8)) {
        Ok(Ok(h)) if h != 0 => Ok(h),
        Ok(Ok(_)) => Err("模拟窗口返回空句柄".to_string()),
        Ok(Err(e)) => Err(e),
        Err(_) => Err("等待模拟窗口创建超时（8 秒）".to_string()),
    }
}

/// Moves/resizes a mock target window (test helper; safe from the test thread).
pub fn move_mock_window(hwnd: isize, rect: RectI) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        SetWindowPos(
            hwnd,
            0,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

pub fn destroy_mock_window(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
    }
    for _ in 0..100 {
        if !is_window(hwnd) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Stand-alone mock game process used by --self-test for the launch-game flow:
/// opens one plain visible window with the requested title/size on this
/// process's main thread and pumps messages until closed. Never touches
/// macroquad or the helper UI.
pub fn run_mock_game_process(title: &str, rect: RectI) -> ! {
    unsafe {
        let hinst = GetModuleHandleW(ptr::null());
        let cls = wide_string("TPDPBattleHelperMockGame");
        let wc = WNDCLASSW {
            style: 0x0002 | 0x0001, // CS_HREDRAW | CS_VREDRAW
            lpfnWndProc: Some(mock_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: 0,
            hCursor: LoadCursorW(0, IDC_ARROW as *const u16),
            hbrBackground: COLOR_WINDOW + 1,
            lpszMenuName: ptr::null(),
            lpszClassName: cls.as_ptr(),
        };
        let atom = RegisterClassW(&wc);
        if atom == 0 && GetLastError() != 1410 {
            std::process::exit(3);
        }
        let title_w = wide_string(title);
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title_w.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            0,
            0,
            hinst,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            std::process::exit(2);
        }
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        UpdateWindow(hwnd);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        std::process::exit(0);
    }
}
