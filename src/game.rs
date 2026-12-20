//! Game state reading, page rules, demo state and overlay geometry.

use crate::data::{refresh_interval_secs, Settings, UserSettings};
use crate::win;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overworld,
    BattleMain,
    BattleMove,
}

impl Page {
    pub fn name_cn(self) -> &'static str {
        match self {
            Page::Overworld => "野外",
            Page::BattleMain => "战斗",
            Page::BattleMove => "技能",
        }
    }

    pub fn long_cn(self) -> &'static str {
        match self {
            Page::Overworld => "野外地图",
            Page::BattleMain => "战斗面板",
            Page::BattleMove => "技能倍率",
        }
    }

    pub fn status_cn(self) -> &'static str {
        match self {
            Page::Overworld => "野外",
            Page::BattleMain => "战斗中·指令",
            Page::BattleMove => "战斗中·技能",
        }
    }

    pub fn all() -> [Page; 3] {
        [Page::Overworld, Page::BattleMain, Page::BattleMove]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SnapshotSource {
    None,
    Real,
    Demo,
}

#[derive(Clone, Debug)]
pub struct GameSnapshot {
    pub battle_flag: u8,
    pub context_menu: u8,
    pub map_id: u16,
    pub player_id: u16,
    pub player_style: u8,
    pub enemy_id: u16,
    pub enemy_style: u8,
    pub skills: [u16; 4],
    pub memory_ok: bool,
    pub source: SnapshotSource,
}

impl Default for GameSnapshot {
    fn default() -> Self {
        Self {
            battle_flag: 0,
            context_menu: 0,
            map_id: 0,
            player_id: 0,
            player_style: 0,
            enemy_id: 0,
            enemy_style: 0,
            skills: [0; 4],
            memory_ok: false,
            source: SnapshotSource::None,
        }
    }
}

impl GameSnapshot {
    pub fn in_battle(&self) -> bool {
        self.battle_flag != 0
    }

    /// Original MainWindow.ScreenTransition:
    /// battle_flag != 0 && menu != 2 -> BattleMain
    /// battle_flag != 0 && menu == 2 -> BattleMove
    /// otherwise -> Overworld
    pub fn page(&self) -> Page {
        if self.in_battle() {
            if self.context_menu == 2 {
                Page::BattleMove
            } else {
                Page::BattleMain
            }
        } else {
            Page::Overworld
        }
    }
}

/// Built-in simulated game used by "演示预览" and --self-test.
#[derive(Clone, Debug)]
pub struct DemoState {
    pub rect: win::RectI,
    pub battle_flag: u8,
    pub context_menu: u8,
    pub map_id: u16,
    pub player_id: u16,
    pub player_style: u8,
    pub enemy_id: u16,
    pub enemy_style: u8,
    pub skills: [u16; 4],
    pub stage: usize,
    pub cycle_time: f64,
}

impl DemoState {
    pub fn new(skills: [u16; 4]) -> Self {
        let mut s = Self {
            rect: win::RectI {
                x: 200,
                y: 120,
                w: 960,
                h: 760,
            },
            battle_flag: 0,
            context_menu: 0,
            map_id: 1,
            player_id: 1, // Reimu Normal (Void/Illusion)
            player_style: 0,
            enemy_id: 2, // Marisa Normal (Light/Electric)
            enemy_style: 0,
            skills,
            stage: 0,
            cycle_time: 0.0,
        };
        s.set_stage(0);
        s
    }

    pub fn set_stage(&mut self, stage: usize) {
        self.stage = stage % 3;
        match self.stage {
            0 => {
                self.battle_flag = 0;
                self.context_menu = 0;
                self.map_id = 1;
            }
            1 => {
                self.battle_flag = 1;
                self.context_menu = 10;
                self.map_id = 1;
            }
            _ => {
                self.battle_flag = 1;
                self.context_menu = 2;
                self.map_id = 1;
            }
        }
    }

    pub fn snapshot(&self) -> GameSnapshot {
        GameSnapshot {
            battle_flag: self.battle_flag,
            context_menu: self.context_menu,
            map_id: self.map_id,
            player_id: self.player_id,
            player_style: self.player_style,
            enemy_id: self.enemy_id,
            enemy_style: self.enemy_style,
            skills: self.skills,
            memory_ok: true,
            source: SnapshotSource::Demo,
        }
    }
}

/// One poll result from the background target worker. The render thread only
/// ever reads these plain values; it never calls GetWindowRect/IsIconic/
/// ReadProcessMemory on the game process itself.
#[derive(Clone, Debug)]
pub struct TargetState {
    pub rect: win::RectI,
    pub minimized: bool,
    pub alive: bool,
    pub snapshot: GameSnapshot,
    pub mem_ok: bool,
    pub mem_error: Option<String>,
}

/// Polls a bound game window (geometry + memory) on a detached worker thread
/// at the configured 30 Hz interval. A blocking Win32 call or ReadProcessMemory
/// on a busy game process (for example during a battle transition) can only
/// stall this worker; the UI thread keeps drawing and stays responsive.
pub struct TargetWorker {
    pub rx: Receiver<TargetState>,
    stop: Arc<AtomicBool>,
}

impl TargetWorker {
    pub fn spawn(info: &win::WindowInfo, cfg: &Settings) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel::<TargetState>();
        let stop_worker = stop.clone();
        let hwnd = info.hwnd;
        let pid = info.pid;
        let initial_rect = info.rect;
        let cfg = cfg.clone();
        let interval_ms = (refresh_interval_secs(cfg.content_refresh_rate) * 1000.0).round() as u64;
        let interval = Duration::from_millis(interval_ms.max(1));
        std::thread::Builder::new()
            .name("tpdp-target-poller".to_string())
            .spawn(move || {
                let handle = win::open_process(pid, win::GAME_PROCESS_ACCESS);
                let mut base = 0usize;
                let mut mem_error: Option<String> = None;
                if handle == 0 {
                    mem_error = Some(format!(
                        "无法打开游戏进程（OpenProcess 失败，PID {}）。请确认游戏正在运行，并尝试以相同权限运行本工具。",
                        pid
                    ));
                } else {
                    match win::module_base(handle) {
                        Some(b) => base = b,
                        None => {
                            mem_error = Some(
                                "无法读取游戏主模块地址（GetModuleInformation 失败），内存地址将无法读取。"
                                    .to_string(),
                            );
                        }
                    }
                }
                let mut rect = initial_rect;
                while !stop_worker.load(Ordering::Relaxed) {
                    let alive = win::is_window(hwnd)
                        && (handle == 0 || win::is_process_alive(handle));
                    if !alive {
                        let _ = tx.send(TargetState {
                            rect,
                            minimized: false,
                            alive: false,
                            snapshot: GameSnapshot::default(),
                            mem_ok: false,
                            mem_error: mem_error.clone(),
                        });
                        break;
                    }
                    if let Some(r) = win::get_window_rect(hwnd) {
                        rect = r;
                    }
                    let minimized = win::is_iconic(hwnd);
                    let snapshot = if handle != 0 && base != 0 {
                        read_real(handle, base, &cfg)
                    } else {
                        GameSnapshot {
                            source: SnapshotSource::Real,
                            ..Default::default()
                        }
                    };
                    let mem_ok = snapshot.memory_ok;
                    if tx
                        .send(TargetState {
                            rect,
                            minimized,
                            alive: true,
                            snapshot,
                            mem_ok,
                            mem_error: mem_error.clone(),
                        })
                        .is_err()
                    {
                        break;
                    }
                    // Sleep in small slices so stopping a binding is prompt.
                    let mut slept = Duration::ZERO;
                    while slept < interval && !stop_worker.load(Ordering::Relaxed) {
                        let slice = Duration::from_millis(8).min(interval - slept);
                        std::thread::sleep(slice);
                        slept += slice;
                    }
                }
                if handle != 0 {
                    win::close_handle(handle);
                }
            })
            .ok();
        TargetWorker { rx, stop }
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for TargetWorker {
    fn drop(&mut self) {
        // Deliberately do not join: a worker blocked in a stuck Win32 call must
        // never be able to freeze the UI thread while unbinding or exiting.
        self.stop();
    }
}

pub struct Binding {
    pub target: win::WindowInfo,
    pub is_demo: bool,
    pub demo: Option<DemoState>,
    pub worker: Option<TargetWorker>,
    pub latest: Option<TargetState>,
    pub got_state: bool,
    pub mem_ok: bool,
    pub mem_error: Option<String>,
    pub mem_state_known: bool,
}

impl Binding {
    pub fn demo(skills: [u16; 4], rect: win::RectI) -> Self {
        let mut demo = DemoState::new(skills);
        demo.rect = rect;
        demo.set_stage(1); // start demo on the battle panel
        let target = win::WindowInfo {
            hwnd: 0,
            title: "演示窗口 · 模拟游戏（内置演示，不读取真实游戏）".to_string(),
            pid: 0,
            exe: "内置演示".to_string(),
            rect,
            minimized: false,
            likely_game: false,
            is_demo: true,
        };
        Binding {
            target,
            is_demo: true,
            demo: Some(demo),
            worker: None,
            latest: None,
            got_state: true,
            mem_ok: true,
            mem_error: None,
            mem_state_known: true,
        }
    }

    pub fn real(info: &win::WindowInfo, cfg: &Settings) -> Self {
        let worker = TargetWorker::spawn(info, cfg);
        Binding {
            target: info.clone(),
            is_demo: false,
            demo: None,
            worker: Some(worker),
            latest: None,
            got_state: false,
            mem_ok: false,
            mem_error: None,
            mem_state_known: false,
        }
    }

    pub fn close(&mut self) {
        if let Some(w) = self.worker.take() {
            w.stop();
        }
    }

    /// Drains the worker channel and returns true when a new state arrived.
    pub fn poll_worker(&mut self) -> (bool, bool) {
        let mut got = false;
        let mut disconnected = false;
        if let Some(w) = self.worker.as_ref() {
            loop {
                match w.rx.try_recv() {
                    Ok(st) => {
                        self.latest = Some(st);
                        self.got_state = true;
                        got = true;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        (got, disconnected)
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        self.close();
    }
}

/// GameHook.ReadAddress: base + offset, little-endian.
pub fn read_real(handle: isize, base: usize, cfg: &Settings) -> GameSnapshot {
    let mut s = GameSnapshot {
        source: SnapshotSource::Real,
        ..Default::default()
    };
    if handle == 0 || base == 0 {
        return s;
    }
    let rd = |off: u32, buf: &mut [u8]| -> bool {
        let addr = base.wrapping_add(off as usize);
        win::read_bytes(handle, addr, buf)
    };

    let mut b_flag = [0u8; 1];
    let mut b_menu = [0u8; 1];
    let mut b_map = [0u8; 2];
    let mut b_player = [0u8; 3]; // u16 id + u8 style
    let mut b_enemy = [0u8; 3];
    let mut b_skills = [0u8; 8];

    let ok1 = rd(cfg.addr_battle_flag, &mut b_flag);
    let ok2 = rd(cfg.addr_battle_context_menu, &mut b_menu);
    let ok3 = rd(cfg.addr_map_id, &mut b_map);
    let ok4 = rd(cfg.addr_player_puppet, &mut b_player);
    let ok5 = rd(cfg.addr_enemy_puppet, &mut b_enemy);
    let ok6 = rd(cfg.addr_player_skills, &mut b_skills);

    s.battle_flag = b_flag[0];
    s.context_menu = b_menu[0];
    s.map_id = u16::from_le_bytes([b_map[0], b_map[1]]);
    s.player_id = u16::from_le_bytes([b_player[0], b_player[1]]);
    s.player_style = b_player[2];
    s.enemy_id = u16::from_le_bytes([b_enemy[0], b_enemy[1]]);
    s.enemy_style = b_enemy[2];
    for i in 0..4 {
        s.skills[i] = u16::from_le_bytes([b_skills[i * 2], b_skills[i * 2 + 1]]);
    }
    s.memory_ok = ok1 && ok2 && ok3 && ok4 && ok5 && ok6;
    s
}

/// Original MainWindow.Reposition geometry (without moving the game window):
///   num  = max(game.height - titlebar_height, 0)
///   num2 = (int)(num * aspect_ratio)
///   num3 = max((num2 - game.width) / 2, 0)
///   helper = (game.x - num3, game.y, num2, game.height)
/// `main_left.Height = main_right.Height = num` and `page.Height = num`, so
/// the page/sidebars are exactly this many pixels tall (the helper window's
/// outer height stays game.height; the top titlebar_height strip is chrome).
pub fn compute_content_height(target: win::RectI, cfg: &Settings) -> i32 {
    (target.h - cfg.titlebar_height as i32).max(0)
}

fn overlay_width(target: win::RectI, cfg: &Settings) -> i32 {
    let content_h = compute_content_height(target, cfg) as f64;
    let mut overlay_w = (content_h * cfg.aspect_ratio) as i32;
    if overlay_w < 1 {
        overlay_w = 1;
    }
    overlay_w
}

pub fn compute_overlay_rect(target: win::RectI, cfg: &Settings, us: &UserSettings) -> win::RectI {
    let h = target.h.max(1);
    let overlay_w = overlay_width(target, cfg);
    let side = ((overlay_w - target.w) / 2).max(0);
    win::RectI {
        x: target.x - side + us.offset_x,
        y: target.y + us.offset_y,
        w: overlay_w,
        h,
    }
}

pub fn compute_side(target: win::RectI, cfg: &Settings) -> i32 {
    let overlay_w = overlay_width(target, cfg);
    ((overlay_w - target.w) / 2).max(0)
}

/// Original MainWindow.Reposition:
///   page.Width = Math.Max(num2 - App.WINDOW_WIDTH_OFFSET, 0)
pub fn compute_page_width(target: win::RectI, cfg: &Settings) -> i32 {
    (overlay_width(target, cfg) - cfg.window_width_offset as i32).max(0)
}

/// When the 16:9 flanking layout leaves less than this many pixels on each
/// side (for example a maximized / fullscreen 16:9 game window, where the
/// original formula yields side_margin = 0 and the helper would be completely
/// hidden behind the game), the rebuilt helper switches to a compact side
/// panel that shows both sidebars next to each other and stays visible.
pub const COMPACT_MIN_SIDE: i32 = 40;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Layout {
    pub rect: win::RectI,
    pub sidebar_w: i32,
    pub compact: bool,
}

/// Full helper-window layout decision. Normal windows use the exact original
/// MainWindow.Reposition formula. Only when that formula leaves no visible
/// room (side_margin < COMPACT_MIN_SIDE) do we fall back to a compact panel
/// (estimated rebuild behaviour, see MECHANICS.md).
///
/// UserSettings (estimated rebuild addition, user request): the manual
/// position offset (offset_x / offset_y) is added to the computed window
/// position, and compact_auto=false disables the compact fallback so the
/// original flanking formula is always used (the person can then move the
/// helper with the offset settings).
pub fn compute_layout(
    target: win::RectI,
    cfg: &Settings,
    screen: (i32, i32),
    us: &UserSettings,
) -> Layout {
    let overlay_w = overlay_width(target, cfg);
    let side = ((overlay_w - target.w) / 2).max(0);
    if side >= COMPACT_MIN_SIDE || !us.compact_auto {
        return Layout {
            rect: win::RectI {
                x: target.x - side + us.offset_x,
                y: target.y + us.offset_y,
                w: overlay_w,
                h: target.h.max(1),
            },
            sidebar_w: side,
            compact: false,
        };
    }
    // Compact side panel: two sidebars side by side, as tall as the game
    // window (clamped to the screen), placed beside the game if possible.
    let sw = screen.0.max(320);
    let sh = screen.1.max(240);
    let panel_side = (((sw as f32) * 0.16).round() as i32).clamp(150, 280);
    let w = panel_side * 2;
    let h = target.h.clamp(320, sh);
    let right_x = target.x + target.w;
    let left_x = target.x - w;
    let x = if right_x + w <= sw {
        right_x
    } else if left_x >= 0 {
        left_x
    } else {
        (sw - w).max(0)
    };
    let y = target.y.clamp(0, (sh - h).max(0));
    Layout {
        rect: win::RectI {
            x: x + us.offset_x,
            y: y + us.offset_y,
            w,
            h,
        },
        sidebar_w: panel_side,
        compact: true,
    }
}

/// UserSettings sidebar content insets in screen pixels (estimated rebuild addition):
///   - left sidebar:  (gap_left, indent_top)  -> gap on its game-facing (right) edge,
///                    content moves away from the game window;
///   - right sidebar: (gap_right, indent_top) -> gap on its game-facing (left) edge.
/// Returns (game_facing_inset_px, top_inset_px).
pub fn sidebar_inset_pixels(left: bool, us: &UserSettings, scale: f32) -> (f32, f32) {
    let scale = scale.max(0.0);
    let gap = if left {
        us.gap_left.max(0) as f32
    } else {
        us.gap_right.max(0) as f32
    };
    (gap * scale, us.indent_top.max(0) as f32 * scale)
}

/// Given the sidebar rectangles on screen, applies UserSettings insets and
/// returns (full_left, content_left, full_right, content_right). Shared by the
/// live docked view, the picker preview and the settings preview so the
/// settings behave identically everywhere.
pub fn sidebar_rects(
    left: win::RectF,
    right: win::RectF,
    us: &UserSettings,
    scale: f32,
) -> (win::RectF, win::RectF, win::RectF, win::RectF) {
    let (gap_l, top_l) = sidebar_inset_pixels(true, us, scale);
    let (gap_r, top_r) = sidebar_inset_pixels(false, us, scale);
    let content_left = win::RectF {
        x: left.x,
        y: left.y + top_l,
        w: (left.w - gap_l).max(0.0),
        h: (left.h - top_l).max(0.0),
    };
    let content_right = win::RectF {
        x: right.x + gap_r,
        y: right.y + top_r,
        w: (right.w - gap_r).max(0.0),
        h: (right.h - top_r).max(0.0),
    };
    (left, content_left, right, content_right)
}

// ---------------------------------------------------------------------------
// Launch-game feature (estimated rebuild addition, user request):
// choose a game directory, resolve the game executable inside it, launch it
// from the tool with the directory as working directory, then auto-bind.
// ---------------------------------------------------------------------------

/// Preferred game executables (order = priority). The first two are the
/// supported builds listed in the original CN-Fixed README; the rest cover the
/// unpatched / alternate names found in the same install folder.
pub const GAME_EXE_CANDIDATES: [&str; 6] = [
    "SoD-Extended-CN-Final.exe",
    "sod_extended.exe",
    "幻想人形演舞-ユメノカケラ-.exe",
    "TPDP Shard of Dreams.exe",
    "Shard of Dreams.exe",
    "幻想人形演舞-梦之碎片-.exe",
];

fn is_exe_file(p: &Path) -> bool {
    p.is_file()
        && p.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("exe"))
            .unwrap_or(false)
}

fn candidate_priority(name: &str) -> Option<usize> {
    let lower = name.to_lowercase();
    GAME_EXE_CANDIDATES
        .iter()
        .position(|c| c.to_lowercase() == lower)
}

fn looks_like_game_exe(name: &str) -> bool {
    let lower = name.to_lowercase();
    if lower.contains("helper")
        || lower.contains("updater")
        || lower.contains("アップデーター")
        || lower.contains("unins")
        || lower.contains("arcpatch")
        || lower.contains("setup")
        || lower.contains("install")
        || lower.contains("crash")
        || lower.contains("dxgi")
    {
        return false;
    }
    lower.contains("sod")
        || lower.contains("tpdp")
        || lower.contains("shard")
        || name.contains("幻想人形演舞")
        || name.contains("ユメノカケラ")
        || name.contains("梦之碎片")
}

fn scan_game_exe_in_dir(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut exes: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| is_exe_file(p))
        .collect();
    exes.sort_by(|a, b| a.to_string_lossy().to_lowercase().cmp(&b.to_string_lossy().to_lowercase()));
    // 1) exact preferred names, in priority order
    for cand in GAME_EXE_CANDIDATES {
        let cl = cand.to_lowercase();
        if let Some(p) = exes.iter().find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.to_lowercase() == cl)
                .unwrap_or(false)
        }) {
            return Some(p.clone());
        }
    }
    // 2) best-priority fuzzy match
    let mut fuzzy: Vec<(usize, PathBuf)> = exes
        .iter()
        .filter_map(|p| {
            let name = p.file_name()?.to_str()?;
            if looks_like_game_exe(name) {
                Some((candidate_priority(name).unwrap_or(99), p.clone()))
            } else {
                None
            }
        })
        .collect();
    fuzzy.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    fuzzy.into_iter().next().map(|(_, p)| p)
}

fn scan_game_exe_recursive(dir: &Path, depth: u32) -> Option<PathBuf> {
    if let Some(p) = scan_game_exe_in_dir(dir) {
        return Some(p);
    }
    if depth == 0 {
        return None;
    }
    let entries = fs::read_dir(dir).ok()?;
    let mut subdirs: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    subdirs.sort();
    for sub in subdirs {
        let name = sub
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        if name.contains("helper")
            || name.starts_with('.')
            || name == "save"
            || name == "dat"
            || name == "content"
            || name == "resources"
            || name == "config"
        {
            continue;
        }
        if let Some(p) = scan_game_exe_recursive(&sub, depth - 1) {
            return Some(p);
        }
    }
    None
}

/// Resolves the game executable inside a folder chosen by the person.
/// Checks the folder itself first (preferred names, then fuzzy game-like
/// names), then up to 2 levels of subfolders (so picking the parent install
/// folder such as "...\4.0" or its parent still finds the game).
pub fn resolve_game_exe(dir: &Path) -> Option<PathBuf> {
    if dir.is_file() {
        return if is_exe_file(dir) { Some(dir.to_path_buf()) } else { None };
    }
    if !dir.is_dir() {
        return None;
    }
    scan_game_exe_recursive(dir, 2)
}

/// A sentinel used by --self-test to verify the Win32 ReadProcessMemory path.
#[used]
static SELF_SENTINEL: [u8; 4] = [0x5A, 0xC3, 0x3C, 0xA5];

pub fn self_memory_read_test() -> Result<[u8; 4], String> {
    let pid = win::current_pid();
    let handle = win::open_process(pid, win::GAME_PROCESS_ACCESS);
    if handle == 0 {
        return Err("OpenProcess(self) 失败".to_string());
    }
    let base = match win::module_base(handle) {
        Some(b) => b,
        None => {
            win::close_handle(handle);
            return Err("module_base(self) 失败".to_string());
        }
    };
    let addr = &SELF_SENTINEL as *const [u8; 4] as usize;
    let mut buf = [0u8; 4];
    let ok = win::read_bytes(handle, addr, &mut buf);
    win::close_handle(handle);
    if !ok {
        return Err(format!(
            "ReadProcessMemory 失败（base=0x{:X}, addr=0x{:X}）",
            base, addr
        ));
    }
    if buf == SELF_SENTINEL {
        Ok(buf)
    } else {
        Err(format!("ReadProcessMemory 返回了不同内容：{:02X?}", buf))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Settings {
        Settings::default()
    }

    fn us() -> UserSettings {
        UserSettings::default()
    }

    #[test]
    fn overlay_geometry_matches_960x760_game() {
        let target = win::RectI {
            x: 100,
            y: 50,
            w: 960,
            h: 760,
        };
        let r = compute_overlay_rect(target, &cfg(), &us());
        assert_eq!(r, win::RectI { x: -60, y: 50, w: 1280, h: 760 });
        assert_eq!(compute_side(target, &cfg()), 160);
        assert_eq!(compute_page_width(target, &cfg()), 1264);
    }

    #[test]
    fn page_rules_match_screen_transition() {
        let mut s = GameSnapshot::default();
        assert_eq!(s.page(), Page::Overworld);
        s.battle_flag = 1;
        s.context_menu = 10;
        assert_eq!(s.page(), Page::BattleMain);
        s.context_menu = 2;
        assert_eq!(s.page(), Page::BattleMove);
        s.battle_flag = 0;
        s.context_menu = 2;
        assert_eq!(s.page(), Page::Overworld);
    }

    #[test]
    fn layout_uses_original_formula_and_compact_fallback() {
        let cfg = cfg();
        let screen = (1920, 1080);
        // Standard 960x760 game window unchanged from MainWindow.Reposition.
        let normal_target = win::RectI { x: 160, y: 20, w: 960, h: 760 };
        assert_eq!(compute_content_height(normal_target, &cfg), 720);
        assert_eq!(compute_content_height(win::RectI { x: 0, y: 0, w: 1100, h: 820 }, &cfg), 780);
        let normal = compute_layout(normal_target, &cfg, screen, &us());
        assert!(!normal.compact);
        assert_eq!(normal.sidebar_w, 160);
        assert_eq!(normal.rect, win::RectI { x: 0, y: 20, w: 1280, h: 760 });
        // Larger 4:3-ish window resized by the player still uses flanking.
        let resized = compute_layout(
            win::RectI { x: 100, y: 80, w: 1100, h: 820 },
            &cfg,
            screen,
            &us(),
        );
        assert!(!resized.compact);
        assert_eq!(resized.sidebar_w, 143);
        assert_eq!(resized.rect, win::RectI { x: -43, y: 80, w: 1386, h: 820 });
        // A 16:9 / fullscreen game leaves side_margin 0 in the original
        // formula, so the rebuilt helper switches to a compact side panel.
        let wide = compute_layout(
            win::RectI { x: 40, y: 60, w: 1600, h: 900 },
            &cfg,
            screen,
            &us(),
        );
        assert!(wide.compact);
        assert_eq!(wide.sidebar_w, 280);
        assert_eq!(wide.rect, win::RectI { x: 1360, y: 60, w: 560, h: 900 });
    }

    #[test]
    fn user_settings_shift_layout_and_disable_compact() {
        let cfg = cfg();
        let screen = (1920, 1080);
        let target = win::RectI { x: 160, y: 20, w: 960, h: 760 };
        let mut s = us();
        s.offset_x = 25;
        s.offset_y = -15;
        let shifted = compute_layout(target, &cfg, screen, &s);
        assert!(!shifted.compact);
        assert_eq!(shifted.rect, win::RectI { x: 25, y: 5, w: 1280, h: 760 });
        assert_eq!(compute_overlay_rect(target, &cfg, &s), shifted.rect);

        // Turning off compact_auto keeps the original flanking formula even
        // for a 16:9 game window (side_margin 0), so the person can position
        // the helper themselves with the offsets.
        s.compact_auto = false;
        let wide_target = win::RectI { x: 40, y: 60, w: 1600, h: 900 };
        let wide = compute_layout(wide_target, &cfg, screen, &s);
        assert!(!wide.compact);
        assert_eq!(wide.sidebar_w, 0);
        // overlay_w = int((900-40) * 16/9) = int(1528.888) = 1528
        assert_eq!(wide.rect, win::RectI { x: 65, y: 45, w: 1528, h: 900 });

        // default settings still enable the compact fallback
        let default_wide = compute_layout(wide_target, &cfg, screen, &us());
        assert!(default_wide.compact);
    }

    #[test]
    fn sidebar_inset_pixels_follow_user_settings() {
        let mut s = us();
        assert_eq!(sidebar_inset_pixels(true, &s, 1.0), (0.0, 0.0));
        assert_eq!(sidebar_inset_pixels(false, &s, 1.0), (0.0, 0.0));
        s.gap_left = 12;
        s.gap_right = 20;
        s.indent_top = 8;
        assert_eq!(sidebar_inset_pixels(true, &s, 1.0), (12.0, 8.0));
        assert_eq!(sidebar_inset_pixels(false, &s, 1.0), (20.0, 8.0));
        assert_eq!(sidebar_inset_pixels(true, &s, 0.5), (6.0, 4.0));

        let left = win::RectF { x: 0.0, y: 40.0, w: 160.0, h: 720.0 };
        let right = win::RectF { x: 1120.0, y: 40.0, w: 160.0, h: 720.0 };
        let (fl, cl, fr, cr) = sidebar_rects(left, right, &s, 1.0);
        assert_eq!(fl, left);
        assert_eq!(fr, right);
        assert_eq!(cl, win::RectF { x: 0.0, y: 48.0, w: 148.0, h: 712.0 });
        assert_eq!(cr, win::RectF { x: 1140.0, y: 48.0, w: 140.0, h: 712.0 });
    }

    #[test]
    fn resolve_game_exe_prefers_supported_builds_and_searches_subfolders() {
        let base = std::env::temp_dir().join(format!(
            "tpdp_resolve_exe_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("game")).unwrap();
        fs::write(base.join("game/sod_extended.exe"), b"x").unwrap();
        fs::write(base.join("game/SoD-Extended-CN-Final.exe"), b"x").unwrap();
        fs::write(base.join("game/readme.txt"), b"x").unwrap();
        fs::write(base.join("game/updater.exe"), b"x").unwrap();
        let picked = resolve_game_exe(&base.join("game")).unwrap();
        assert_eq!(
            picked.file_name().and_then(|n| n.to_str()),
            Some("SoD-Extended-CN-Final.exe")
        );

        // Picking the parent folder finds the exe in a nested 4.0 folder.
        fs::create_dir_all(base.join("install/4.0")).unwrap();
        fs::write(base.join("install/4.0/幻想人形演舞-ユメノカケラ-.exe"), b"x").unwrap();
        let nested = resolve_game_exe(&base.join("install")).unwrap();
        assert!(nested.ends_with("4.0/幻想人形演舞-ユメノカケラ-.exe"));

        // A folder with no game executable returns None.
        fs::create_dir_all(base.join("empty")).unwrap();
        fs::write(base.join("empty/notes.txt"), b"x").unwrap();
        assert!(resolve_game_exe(&base.join("empty")).is_none());

        // Selecting an exe file directly also works.
        assert_eq!(
            resolve_game_exe(&base.join("game/sod_extended.exe")),
            Some(base.join("game/sod_extended.exe"))
        );

        let _ = fs::remove_dir_all(&base);
    }
}
