mod data;
mod game;
mod ui;
mod win;

use data::{
    map_id_text, multiplier_label, refresh_interval_secs, skill_multiplier, Dex, Element,
    SettingField, Settings, UserSettings,
};
use game::{Binding, GameSnapshot, Page, SnapshotSource};
use macroquad::prelude::*;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use ui::{rgb, rgba, Art, SidebarData, SidebarSide};

const BASE_W: f32 = 1280.0;
const BASE_H: f32 = 760.0;
const LIST_H: f32 = 166.0;
const ROW_H: f32 = 40.0;
const LAUNCH_POLL_SECS: f64 = 0.25;
const LAUNCH_TIMEOUT_SECS: f64 = 45.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "TPDP 战斗助手 · 中文版".to_string(),
        window_width: BASE_W as i32,
        window_height: BASE_H as i32,
        // Our own borderless window is resized programmatically to follow the
        // game window; keep the underlying miniquad window resizable so the
        // OS never clamps external SetWindowPos size changes.
        window_resizable: true,
        high_dpi: false,
        ..Default::default()
    }
}

fn find_asset_root() -> PathBuf {
    let mut candidates: Vec<PathBuf> = Vec::new();
    candidates.push(PathBuf::from("."));
    candidates.push(PathBuf::from("app"));
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.to_path_buf());
            candidates.push(dir.join(".."));
            candidates.push(dir.join("..").join(".."));
            candidates.push(dir.join("..").join("..").join(".."));
        }
    }
    for c in &candidates {
        if c.join("Config/AppSettings.toml").exists() {
            return c.clone();
        }
    }
    PathBuf::from(".")
}

fn lighten(c: Color, add: f32) -> Color {
    Color::new(
        (c.r + add).min(1.0),
        (c.g + add).min(1.0),
        (c.b + add).min(1.0),
        c.a,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Picker,
    Docked,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusKind {
    Info,
    Good,
    Warn,
    Bad,
}

#[derive(Clone, Debug)]
enum UiAction {
    Refresh,
    BindSelected,
    SelectRow(usize),
    PreviewDemo,
    ToggleAutoFollow,
    PreviewTab(Page),
    SwapWindow,
    CloseApp,
    MinimizeApp,
    DockedPage(Page),
    ToggleDockFollow,
    OpenSettings,
    CloseSettings,
    SettingStep(SettingField, i32),
    ResetSettings,
    ToggleCompactAuto,
    ChooseGameDir,
    LaunchGame,
    CancelLaunch,
}

struct ClickRegion {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    action: UiAction,
}

/// State while waiting for a game launched from the tool to open its window.
struct PendingLaunch {
    child_pid: u32,
    exe: PathBuf,
    dir: PathBuf,
    started: Instant,
    pre_windows: HashSet<isize>,
}

struct App {
    root: PathBuf,
    art: Art,
    dex: Dex,
    cfg: Settings,
    user_settings: UserSettings,
    user_settings_path: PathBuf,
    load_error: Option<String>,

    mode: Mode,
    windows: Vec<win::WindowInfo>,
    selected: Option<usize>,
    list_scroll: f32,
    list_rect: Rect,
    preview_tab: Page,
    bound: Option<Binding>,
    auto_follow: bool,
    page: Page,
    snapshot: GameSnapshot,
    // Last valid puppet ids/styles actually displayed (original PageBattleMain
    // / PageBattleMove skip transient invalid reads and keep the previous
    // frame) and the last valid four-skill multipliers (original
    // PageBattleMove keeps its old icons while the update gate is closed).
    shown_player: Option<(u16, u8)>,
    shown_enemy: Option<(u16, u8)>,
    skill_mults: [Option<f64>; 4],

    overlay_target: Option<win::RectI>,
    overlay_applied: Option<win::RectI>,
    sidebar_w: f32,
    compact_layout: bool,
    zorder_mode: u8,

    status: String,
    status_kind: StatusKind,

    own_hwnd: isize,
    own_rect: Option<win::RectI>,
    borderless_done: bool,
    screenshot_mode: bool,
    test_mode: bool,

    time: f64,
    last_time: f64,
    last_dt: f32,
    last_content: f64,
    last_reposition: f64,
    prev_target_minimized: bool,

    record: bool,
    click_regions: Vec<ClickRegion>,
    mouse_design: (f32, f32),
    dragging: bool,
    drag_offset: (i32, i32),
    exit_requested: bool,
    last_ensured_map: Option<u16>,

    // Settings page / launch-game flow (rebuild additions)
    settings_prev_mode: Mode,
    pending_launch: Option<PendingLaunch>,
    launch_extra_args: Vec<String>,
    launch_note: String,
    launch_note_kind: StatusKind,
    last_launch_poll: f64,
}

impl App {
    fn new(
        root: PathBuf,
        art: Art,
        cfg: Settings,
        user_settings: UserSettings,
        user_settings_path: PathBuf,
        dex: Dex,
        load_error: Option<String>,
        screenshot_mode: bool,
    ) -> App {
        let launch_note = if !user_settings.game_dir.is_empty() {
            if Path::new(&user_settings.game_exe).is_file() {
                format!(
                    "已记住游戏目录：{}（点击「启动游戏并自动绑定」直接启动）",
                    user_settings.game_dir
                )
            } else {
                format!(
                    "已记住游戏目录：{}（未找到主程序，请重新选择目录）",
                    user_settings.game_dir
                )
            }
        } else {
            "尚未选择游戏目录；点击「启动游戏并自动绑定」会先让你选择游戏目录".to_string()
        };
        let launch_note_kind = if !user_settings.game_dir.is_empty()
            && Path::new(&user_settings.game_exe).is_file()
        {
            StatusKind::Info
        } else {
            StatusKind::Info
        };
        let mut app = App {
            root,
            art,
            dex,
            cfg,
            user_settings,
            user_settings_path,
            load_error,
            mode: Mode::Picker,
            windows: Vec::new(),
            selected: None,
            list_scroll: 0.0,
            list_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            preview_tab: Page::BattleMain,
            bound: None,
            auto_follow: true,
            page: Page::Overworld,
            snapshot: GameSnapshot::default(),
            shown_player: None,
            shown_enemy: None,
            skill_mults: [None; 4],
            overlay_target: None,
            overlay_applied: None,
            sidebar_w: 0.0,
            compact_layout: false,
            zorder_mode: 0,
            status: String::new(),
            status_kind: StatusKind::Info,
            own_hwnd: 0,
            own_rect: None,
            borderless_done: false,
            screenshot_mode,
            test_mode: false,
            time: 0.0,
            last_time: 0.0,
            last_dt: 0.0,
            last_content: 0.0,
            last_reposition: 0.0,
            prev_target_minimized: false,
            record: false,
            click_regions: Vec::new(),
            mouse_design: (-100.0, -100.0),
            dragging: false,
            drag_offset: (0, 0),
            exit_requested: false,
            last_ensured_map: None,
            settings_prev_mode: Mode::Picker,
            pending_launch: None,
            launch_extra_args: Vec::new(),
            launch_note,
            launch_note_kind,
            last_launch_poll: -1.0,
        };
        app.refresh_windows();
        let likely = app.windows.iter().filter(|w| w.likely_game).count();
        if let Some(e) = &app.load_error {
            app.status = format!("数据文件读取警告：{}（界面仍可预览，但人形/技能数据可能不完整）", e);
            app.status_kind = StatusKind::Warn;
        } else if likely > 0 {
            let first_title = app
                .windows
                .iter()
                .find(|w| w.likely_game)
                .map(|w| w.title.clone())
                .unwrap_or_default();
            app.status = format!(
                "发现疑似游戏窗口「{}」，请选中后点击「绑定所选窗口」。",
                ui::truncate(&app.art, &first_title, 26.0, 12.5)
            );
            app.status_kind = StatusKind::Info;
        } else {
            app.status = "请先启动游戏，然后在列表中选中游戏窗口并点击「绑定所选窗口」。".to_string();
            app.status_kind = StatusKind::Info;
        }
        app
    }

    fn refresh_windows(&mut self) {
        let prev = self
            .selected
            .and_then(|i| self.windows.get(i))
            .map(|w| (w.hwnd, w.is_demo, w.title.clone()));
        let mut wins = win::list_windows(&self.cfg.game_titles);
        wins.push(win::WindowInfo {
            hwnd: 0,
            title: "演示窗口 · 模拟游戏（内置演示，不读取真实游戏）".to_string(),
            pid: 0,
            exe: "内置演示".to_string(),
            rect: win::RectI {
                x: 0,
                y: 0,
                w: 960,
                h: 760,
            },
            minimized: false,
            likely_game: false,
            is_demo: true,
        });
        self.windows = wins;
        if let Some((hwnd, is_demo, title)) = prev {
            self.selected = self
                .windows
                .iter()
                .position(|w| w.hwnd == hwnd && w.is_demo == is_demo && w.title == title);
        }
        if let Some(i) = self.selected {
            if i >= self.windows.len() {
                self.selected = None;
            }
        }
        self.clamp_scroll();
    }

    fn clamp_scroll(&mut self) {
        let max_scroll = (self.windows.len() as f32 * ROW_H - (LIST_H - 6.0)).max(0.0);
        self.list_scroll = self.list_scroll.clamp(0.0, max_scroll);
    }

    fn ensure_window_setup(&mut self, screenshot_mode: bool) {
        if self.borderless_done {
            return;
        }
        self.own_hwnd = win::find_own_window();
        if self.own_hwnd != 0 {
            win::make_borderless(self.own_hwnd);
            let (sw, sh) = win::screen_size();
            let x = ((sw as f32 - BASE_W) * 0.5).max(0.0) as i32;
            let y = ((sh as f32 - BASE_H) * 0.5).max(0.0) as i32;
            let r = win::RectI {
                x,
                y,
                w: BASE_W as i32,
                h: BASE_H as i32,
            };
            win::set_window_rect(self.own_hwnd, r, win::HWND_TOP, true);
            win::set_docked_exstyle(self.own_hwnd, false);
            self.own_rect = Some(r);
            if screenshot_mode {
                win::place_behind_all_no_activate(self.own_hwnd);
            }
            self.borderless_done = true;
        }
    }

    fn needed_map_id(&self) -> u16 {
        // Map textures are only shown on the overworld page. In battle the
        // map_id address can hold transient/unrelated data, so do not load
        // textures for it while a battle page is active.
        if self.mode == Mode::Docked && self.page == Page::Overworld {
            self.snapshot.map_id
        } else {
            1
        }
    }

    fn apply_action(&mut self, action: UiAction) {
        match action {
            UiAction::Refresh => {
                self.refresh_windows();
                let real = self.windows.iter().filter(|w| !w.is_demo).count();
                let likely = self.windows.iter().filter(|w| w.likely_game).count();
                self.status = format!(
                    "窗口列表已刷新：共 {} 个可绑定窗口（其中疑似游戏 {} 个），最下方是内置演示窗口。",
                    real, likely
                );
                self.status_kind = StatusKind::Info;
            }
            UiAction::SelectRow(i) => {
                if i < self.windows.len() {
                    self.selected = Some(i);
                    let t = self.windows[i].title.clone();
                    self.status = format!(
                        "已选中：{}。点击「绑定所选窗口」开始匹配。",
                        ui::truncate(&self.art, &t, 30.0, 12.5)
                    );
                    self.status_kind = StatusKind::Info;
                }
            }
            UiAction::BindSelected => self.bind_selected(),
            UiAction::PreviewDemo => {
                if let Some(i) = self.windows.iter().position(|w| w.is_demo) {
                    self.selected = Some(i);
                    self.bind_selected();
                }
            }
            UiAction::ToggleAutoFollow | UiAction::ToggleDockFollow => self.toggle_auto_follow(),
            UiAction::PreviewTab(p) => {
                self.preview_tab = p;
            }
            UiAction::SwapWindow => {
                if self.bound.is_some() {
                    self.unbind(
                        "请选择新的游戏窗口，然后点击「绑定所选窗口」。",
                        StatusKind::Info,
                    );
                }
                self.refresh_windows();
                self.status = "已解除绑定，请重新选择窗口。".to_string();
                self.status_kind = StatusKind::Info;
            }
            UiAction::CloseApp => {
                self.exit_requested = true;
            }
            UiAction::MinimizeApp => {
                if self.own_hwnd != 0 {
                    win::minimize_window(self.own_hwnd);
                }
            }
            UiAction::DockedPage(p) => self.manual_page(p),
            UiAction::OpenSettings => self.open_settings(),
            UiAction::CloseSettings => self.close_settings(),
            UiAction::SettingStep(field, delta) => self.step_setting(field, delta),
            UiAction::ResetSettings => self.reset_settings(),
            UiAction::ToggleCompactAuto => self.toggle_compact_auto(),
            UiAction::ChooseGameDir => {
                if self.pending_launch.is_none() {
                    self.choose_game_dir(false);
                }
            }
            UiAction::LaunchGame => self.launch_game_action(),
            UiAction::CancelLaunch => {
                if self.pending_launch.take().is_some() {
                    self.status = "已取消等待自动绑定（游戏仍在运行，可以稍后在列表中手动选择窗口）。".to_string();
                    self.status_kind = StatusKind::Info;
                    self.launch_note = "已取消等待自动绑定".to_string();
                    self.launch_note_kind = StatusKind::Info;
                }
            }
        }
    }

    fn bind_selected(&mut self) {
        let Some(idx) = self.selected else {
            self.status = "请先在列表中选择一个窗口，再点击「绑定所选窗口」。".to_string();
            self.status_kind = StatusKind::Warn;
            return;
        };
        let Some(info) = self.windows.get(idx).cloned() else {
            return;
        };
        self.bind_info(info);
    }

    fn bind_info(&mut self, info: win::WindowInfo) {
        if self.bound.is_some() {
            self.unbind("", StatusKind::Info);
        }
        self.shown_player = None;
        self.shown_enemy = None;
        self.skill_mults = [None; 4];

        if info.is_demo {
            let (sw, sh) = win::screen_size();
            let w = 960;
            let h = 760;
            let rect = win::RectI {
                x: ((sw - w) / 2).max(0),
                y: ((sh - h) / 2).max(0),
                w,
                h,
            };
            let b = Binding::demo(self.dex.demo_skills, rect);
            self.bound = Some(b);
            self.mode = Mode::Docked;
            self.page = Page::BattleMain;
            self.prev_target_minimized = false;
            self.overlay_applied = None;
            self.overlay_target = None;
            self.zorder_mode = 0;
            self.compact_layout = false;
            self.tick_content_now();
            self.place_on_bind();
            self.status = "已绑定演示窗口（内置模拟游戏）。正在展示中文界面预览；自动跟随开关控制演示是否循环切换页面。".to_string();
            self.status_kind = StatusKind::Good;
            return;
        }

        self.ensure_window_setup(false);
        let b = Binding::real(&info, &self.cfg);
        self.bound = Some(b);
        self.mode = Mode::Docked;
        self.prev_target_minimized = false;
        self.page = Page::Overworld;
        self.snapshot = GameSnapshot::default();
        self.overlay_applied = None;
        self.overlay_target = None;
        self.zorder_mode = 0;
        self.compact_layout = false;
        self.tick_content_now();
        self.place_on_bind();
        let title_short = ui::truncate(&self.art, &info.title, 34.0, 12.5);
        self.status = format!(
            "已绑定：{}（PID {}）。正在连接游戏数据…{}",
            title_short,
            info.pid,
            if self.auto_follow {
                "自动跟随已开启：将跟随窗口位置与大小、最小化/恢复，固定在游戏窗口下一层，并自动切换野外/战斗/技能页。"
            } else {
                "自动跟随已关闭：可点击左侧边栏按钮手动切换页面。"
            }
        );
        self.status_kind = StatusKind::Good;
    }

    fn unbind(&mut self, msg: &str, kind: StatusKind) {
        let in_settings = self.mode == Mode::Settings;
        if let Some(mut b) = self.bound.take() {
            b.close();
        }
        if in_settings {
            self.settings_prev_mode = Mode::Picker;
        } else {
            self.mode = Mode::Picker;
        }
        self.snapshot = GameSnapshot::default();
        self.shown_player = None;
        self.shown_enemy = None;
        self.skill_mults = [None; 4];
        self.overlay_target = None;
        self.overlay_applied = None;
        self.sidebar_w = 0.0;
        self.compact_layout = false;
        self.prev_target_minimized = false;
        self.page = Page::Overworld;
        self.status = msg.to_string();
        self.status_kind = kind;
        if self.own_hwnd != 0 && !in_settings {
            if self.zorder_mode == 2 {
                win::set_topmost_no_activate(self.own_hwnd, false);
            }
            self.zorder_mode = 0;
            win::set_docked_exstyle(self.own_hwnd, false);
            let (sw, sh) = win::screen_size();
            let r = win::RectI {
                x: ((sw as f32 - BASE_W) * 0.5).max(0.0) as i32,
                y: ((sh as f32 - BASE_H) * 0.5).max(0.0) as i32,
                w: BASE_W as i32,
                h: BASE_H as i32,
            };
            win::set_window_rect(self.own_hwnd, r, win::HWND_TOP, false);
            self.own_rect = Some(r);
            win::bring_to_front(self.own_hwnd);
        }
    }

    // -----------------------------------------------------------------------
    // Settings page (position offsets / sidebar indents) and launch-game flow
    // -----------------------------------------------------------------------

    fn save_user_settings(&mut self) {
        if let Err(e) = self.user_settings.save(&self.user_settings_path) {
            self.status = format!("保存设置失败：{}", e);
            self.status_kind = StatusKind::Warn;
        }
    }

    fn open_settings(&mut self) {
        if self.mode == Mode::Settings {
            return;
        }
        self.settings_prev_mode = self.mode;
        self.mode = Mode::Settings;
        self.ensure_window_setup(false);
        if self.own_hwnd != 0 {
            if self.zorder_mode == 2 {
                win::set_topmost_no_activate(self.own_hwnd, false);
            }
            self.zorder_mode = 0;
            win::set_docked_exstyle(self.own_hwnd, false);
            let (sw, sh) = win::screen_size();
            let r = win::RectI {
                x: ((sw - BASE_W as i32) / 2).max(0),
                y: ((sh - BASE_H as i32) / 2).max(0),
                w: BASE_W as i32,
                h: BASE_H as i32,
            };
            win::set_window_rect(self.own_hwnd, r, win::HWND_TOP, false);
            self.own_rect = Some(r);
            self.overlay_applied = None;
            win::bring_to_front(self.own_hwnd);
        }
        self.status = "设置：可调整助手整体位置偏移与侧栏内容缩进，修改立即生效并自动保存。".to_string();
        self.status_kind = StatusKind::Info;
    }

    fn close_settings(&mut self) {
        if self.mode != Mode::Settings {
            return;
        }
        self.save_user_settings();
        let docked = self.settings_prev_mode == Mode::Docked && self.bound.is_some();
        if docked {
            self.mode = Mode::Docked;
            self.overlay_applied = None;
            self.overlay_target = None;
            self.zorder_mode = 0;
            self.place_on_bind();
            self.status = "设置已保存并生效。".to_string();
            self.status_kind = StatusKind::Good;
        } else {
            self.mode = Mode::Picker;
            self.status = "设置已保存并生效。".to_string();
            self.status_kind = StatusKind::Good;
        }
    }

    fn step_setting(&mut self, field: SettingField, delta: i32) {
        let v = self.user_settings.adjust(field, delta);
        self.save_user_settings();
        self.status = format!("已调整 {} = {:+} px（修改立即生效并自动保存）", field.label_cn(), v);
        self.status_kind = StatusKind::Info;
    }

    fn reset_settings(&mut self) {
        self.user_settings.reset_geometry();
        self.save_user_settings();
        self.status = "已恢复默认位置与缩进（游戏目录保持记忆）。".to_string();
        self.status_kind = StatusKind::Info;
    }

    fn toggle_compact_auto(&mut self) {
        self.user_settings.compact_auto = !self.user_settings.compact_auto;
        self.save_user_settings();
        self.status = if self.user_settings.compact_auto {
            "已开启：宽屏/全屏游戏时自动切换为紧凑侧栏。".to_string()
        } else {
            "已关闭：始终按原版贴合公式摆放，可用位置偏移自行调整。".to_string()
        };
        self.status_kind = StatusKind::Info;
    }

    fn choose_game_dir(&mut self, launch_after: bool) {
        let Some(dir) = win::select_folder_dialog(
            self.own_hwnd,
            "请选择游戏所在目录（包含游戏主程序的文件夹）",
        ) else {
            return;
        };
        match game::resolve_game_exe(&dir) {
            Some(exe) => {
                self.user_settings.game_dir = dir.to_string_lossy().to_string();
                self.user_settings.game_exe = exe.to_string_lossy().to_string();
                self.save_user_settings();
                let exe_name = exe
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.launch_note = format!("已选择目录：{}（主程序：{}）", dir.display(), exe_name);
                self.launch_note_kind = StatusKind::Good;
                self.status = format!(
                    "已选择游戏目录：{}，主程序 {}。点击「启动游戏并自动绑定」即可启动。",
                    dir.display(),
                    exe_name
                );
                self.status_kind = StatusKind::Good;
                if launch_after {
                    self.start_launch_with(&dir, &exe);
                }
            }
            None => {
                let msg = format!(
                    "在「{}」中没有找到支持的游戏主程序（支持 SoD-Extended-CN-Final.exe / sod_extended.exe / 幻想人形演舞-ユメノカケラ-.exe）。",
                    dir.display()
                );
                self.status = msg.clone();
                self.status_kind = StatusKind::Warn;
                self.launch_note = "所选目录未找到游戏主程序，请选择游戏根目录".to_string();
                self.launch_note_kind = StatusKind::Warn;
            }
        }
    }

    fn launch_game_action(&mut self) {
        if self.pending_launch.is_some() {
            self.status = "正在等待已启动的游戏窗口出现，请稍候…".to_string();
            self.status_kind = StatusKind::Info;
            return;
        }
        let dir = PathBuf::from(&self.user_settings.game_dir);
        let mut exe = PathBuf::from(&self.user_settings.game_exe);
        let dir_ok = !self.user_settings.game_dir.is_empty() && dir.is_dir();
        // If the remembered directory still exists but the executable was
        // moved/replaced, resolve it again inside that folder.
        if dir_ok && !exe.is_file() {
            if let Some(found) = game::resolve_game_exe(&dir) {
                self.user_settings.game_exe = found.to_string_lossy().to_string();
                self.save_user_settings();
                exe = found;
            }
        }
        let exe_ok = !self.user_settings.game_exe.is_empty() && exe.is_file();
        if !exe_ok {
            // No (valid) saved game yet: let the person pick the game folder,
            // then launch it straight away (request: choose folder, launch and auto-bind).
            self.choose_game_dir(true);
            return;
        }
        let launch_dir = if dir_ok {
            dir
        } else {
            exe.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."))
        };
        self.start_launch_with(&launch_dir, &exe);
    }

    fn start_launch_with(&mut self, dir: &Path, exe: &Path) {
        let pre_windows: HashSet<isize> = win::list_windows(&self.cfg.game_titles)
            .into_iter()
            .filter(|w| !w.is_demo)
            .map(|w| w.hwnd)
            .collect();
        match win::spawn_process(exe, dir, &self.launch_extra_args) {
            Ok(pid) => {
                self.pending_launch = Some(PendingLaunch {
                    child_pid: pid,
                    exe: exe.to_path_buf(),
                    dir: dir.to_path_buf(),
                    started: Instant::now(),
                    pre_windows,
                });
                let name = exe
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.launch_note = format!("已启动 {}（PID {}），等待游戏窗口出现…", name, pid);
                self.launch_note_kind = StatusKind::Info;
                self.status = format!("已启动 {}，正在等待游戏窗口出现后自动绑定…", name);
                self.status_kind = StatusKind::Info;
                self.last_launch_poll = -1.0;
            }
            Err(e) => {
                let msg = format!(
                    "无法启动游戏：{}。请确认主程序有效（{}），或以相同权限运行本工具。",
                    e,
                    exe.display()
                );
                self.status = msg.clone();
                self.status_kind = StatusKind::Bad;
                self.launch_note = msg;
                self.launch_note_kind = StatusKind::Bad;
            }
        }
    }

    /// Polls for the window of the game we launched (about every 250 ms) and
    /// binds it through the same Binding::real path as manual selection.
    fn poll_pending_launch(&mut self) {
        let Some(p) = self.pending_launch.as_ref() else {
            return;
        };
        let pid = p.child_pid;
        let elapsed = p.started.elapsed().as_secs_f64();
        let pre = p.pre_windows.clone();
        let exe_lower = p
            .exe
            .to_string_lossy()
            .to_lowercase();
        let exe_name_lower = p
            .exe
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let dir_lower = fs::canonicalize(&p.dir)
            .ok()
            .map(|d| d.to_string_lossy().to_lowercase())
            .unwrap_or_else(|| p.dir.to_string_lossy().to_lowercase());
        let own_pid = win::current_pid();
        let exe_display = p
            .exe
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        let wins = win::list_windows(&self.cfg.game_titles);
        let mut best: Option<(u8, win::WindowInfo)> = None;
        for w in wins {
            if w.is_demo || w.pid == own_pid || pre.contains(&w.hwnd) {
                continue;
            }
            let exe_path = win::query_exe_path(w.pid)
                .unwrap_or_default()
                .to_lowercase();
            let in_dir = !dir_lower.is_empty() && exe_path.starts_with(&dir_lower);
            let same_exe = exe_path == exe_lower
                || exe_path.ends_with(&format!("\\{}", exe_name_lower));
            let score = if w.pid == pid {
                Some(0u8)
            } else if same_exe {
                Some(1)
            } else if in_dir {
                Some(2)
            } else if w.likely_game {
                Some(3)
            } else {
                None
            };
            if let Some(sc) = score {
                if best.as_ref().map(|(b, _)| sc < *b).unwrap_or(true) {
                    best = Some((sc, w));
                }
            }
        }
        if let Some((_, info)) = best {
            self.pending_launch = None;
            let title = info.title.clone();
            let target_pid = info.pid;
            self.bind_info(info);
            if self.mode == Mode::Docked {
                let title_short = ui::truncate(&self.art, &title, 34.0, 12.5);
                self.status = format!(
                    "已启动游戏并自动绑定：{}（PID {}）。{}",
                    title_short,
                    target_pid,
                    if self.auto_follow {
                        "自动跟随已开启。"
                    } else {
                        "自动跟随已关闭，可手动切换页面。"
                    }
                );
                self.status_kind = StatusKind::Good;
                self.launch_note = format!("已启动并绑定：{}", title_short);
                self.launch_note_kind = StatusKind::Good;
            }
            return;
        }
        if elapsed >= LAUNCH_TIMEOUT_SECS {
            self.pending_launch = None;
            self.status = "等待游戏窗口超时（45 秒）。请确认游戏已正常启动，也可以在下方窗口列表中手动选择并绑定。".to_string();
            self.status_kind = StatusKind::Warn;
            self.launch_note = "等待游戏窗口超时，可重试或手动绑定".to_string();
            self.launch_note_kind = StatusKind::Warn;
            return;
        }
        if !win::is_pid_alive(pid) && elapsed >= 1.5 {
            // The launcher process may hand off to another process (for
            // example a wrapper that starts the real game or focuses an
            // already running instance). If a likely-game window exists,
            // bind it through the normal path.
            let wins2 = win::list_windows(&self.cfg.game_titles);
            let existing = wins2
                .iter()
                .find(|w| !w.is_demo && w.likely_game && !pre.contains(&w.hwnd))
                .cloned()
                .or_else(|| {
                    if elapsed >= 2.5 {
                        wins2
                            .iter()
                            .find(|w| !w.is_demo && w.likely_game)
                            .cloned()
                    } else {
                        None
                    }
                });
            if let Some(info) = existing {
                self.pending_launch = None;
                let title = info.title.clone();
                let was_running_before = pre.contains(&info.hwnd);
                self.bind_info(info);
                if self.mode == Mode::Docked {
                    let title_short = ui::truncate(&self.art, &title, 34.0, 12.5);
                    self.status = format!(
                        "{}并已自动绑定：{}。",
                        if was_running_before {
                            "启动的进程已退出，但检测到已在运行的游戏窗口"
                        } else {
                            "启动的进程已交接，检测到游戏窗口"
                        },
                        title_short
                    );
                    self.status_kind = StatusKind::Good;
                    self.launch_note = format!("已自动绑定：{}", title_short);
                    self.launch_note_kind = StatusKind::Good;
                }
                return;
            }
            // No window yet and our process is gone: give a spawned child a
            // few more seconds, then report failure instead of waiting 45 s.
            let any_new_window = win::list_windows(&self.cfg.game_titles)
                .iter()
                .any(|w| !w.is_demo && !pre.contains(&w.hwnd));
            if elapsed >= 8.0 && !any_new_window {
                self.pending_launch = None;
                self.status = "启动的进程已退出，且没有出现游戏窗口。请确认选择的是游戏主程序并能正常运行，或以管理员权限运行本工具。".to_string();
                self.status_kind = StatusKind::Warn;
                self.launch_note = "启动的进程已退出，未找到游戏窗口".to_string();
                self.launch_note_kind = StatusKind::Warn;
                return;
            }
        }
        self.launch_note = if !win::is_pid_alive(pid) {
            format!("启动进程已退出，继续等待游戏窗口… {:.0} 秒", elapsed)
        } else {
            format!(
                "已启动 {}（PID {}），等待游戏窗口出现… {:.0} 秒",
                exe_display, pid, elapsed
            )
        };
        self.launch_note_kind = StatusKind::Info;
    }

    fn toggle_auto_follow(&mut self) {
        self.auto_follow = !self.auto_follow;
        if self.bound.is_none() {
            self.status = if self.auto_follow {
                "自动跟随已开启：绑定游戏窗口后将自动跟随。".to_string()
            } else {
                "自动跟随已关闭：绑定后助手会停在原地，可手动切换页面。".to_string()
            };
            self.status_kind = if self.auto_follow {
                StatusKind::Good
            } else {
                StatusKind::Info
            };
            return;
        }
        if self.auto_follow {
            self.tick_content_now();
            self.follow_now(true);
            self.status = "自动跟随已开启：跟随窗口位置与大小、最小化/恢复，并自动切换页面。".to_string();
            self.status_kind = StatusKind::Good;
        } else {
            self.status = "自动跟随已关闭：助手停在当前位置，可在左侧边栏手动切换 野外/战斗/技能。".to_string();
            self.status_kind = StatusKind::Info;
        }
    }

    fn manual_page(&mut self, p: Page) {
        if self.bound.is_some() && self.auto_follow {
            self.status = "自动跟随已开启：页面由游戏状态自动切换；关闭「自动跟随」后可手动切换。".to_string();
            self.status_kind = StatusKind::Info;
        } else {
            self.page = p;
            self.status = format!("已手动切换到：{}。", p.long_cn());
            self.status_kind = StatusKind::Info;
        }
    }

    fn tick_content_now(&mut self) {
        let Some(mut b) = self.bound.take() else {
            return;
        };

        let mut unbind_msg: Option<(String, StatusKind)> = None;
        if b.is_demo {
            if let Some(d) = b.demo.as_ref() {
                b.target.rect = d.rect;
            }
            b.target.minimized = false;
            if !self.test_mode && self.auto_follow {
                if let Some(d) = b.demo.as_mut() {
                    d.cycle_time += self.last_dt as f64;
                    if d.cycle_time >= 6.0 {
                        d.cycle_time = 0.0;
                        let next = (d.stage + 1) % 3;
                        d.set_stage(next);
                    }
                }
            }
            self.snapshot = b
                .demo
                .as_ref()
                .map(|d| d.snapshot())
                .unwrap_or_default();
            if self.auto_follow {
                let p = self.snapshot.page();
                if p != self.page {
                    self.page = p;
                    // MainWindow.ScreenTransition (RVA 0x2704): on an actual
                    // page change it resets LastRepositionTime = 0.0, so the
                    // next Reposition runs immediately instead of waiting
                    // for the 33 ms reposition throttle.
                    self.last_reposition = 0.0;
                }
            }
            self.refresh_display_cache();
            self.bound = Some(b);
            return;
        }

        // Real target: only read what the background worker already polled.
        // No Win32 process/window calls happen on the render thread here, so a
        // busy or hung game can never freeze the helper UI.
        let (_got_state, disconnected) = b.poll_worker();
        let prev_known = b.mem_state_known;
        let prev_mem = b.mem_ok;
        if let Some(st) = b.latest.clone() {
            b.target.rect = st.rect;
            b.target.minimized = st.minimized;
            b.mem_ok = st.mem_ok;
            b.mem_error = st.mem_error.clone();
            b.mem_state_known = true;
            let title_short = ui::truncate(&self.art, &b.target.title, 26.0, 12.5);
            if !st.alive {
                let t = ui::truncate(&self.art, &b.target.title, 26.0, 12.5);
                unbind_msg = Some((
                    format!("绑定的游戏窗口已关闭（{}），已自动解除绑定。", t),
                    StatusKind::Warn,
                ));
            } else {
                self.snapshot = st.snapshot.clone();
                if st.mem_ok {
                    if !prev_mem {
                        self.status = format!(
                            "已绑定：{}。内存读取正常，自动跟随中。",
                            title_short
                        );
                        self.status_kind = StatusKind::Good;
                    }
                } else if !prev_known || prev_mem {
                    if !prev_known {
                        if let Some(e) = st.mem_error.as_ref() {
                            self.status = format!(
                                "已绑定窗口：{}（仅跟随窗口位置）。{}",
                                title_short, e
                            );
                        } else {
                            self.status = format!(
                                "已绑定：{}，但暂时读不到游戏内存（地址可能不匹配当前版本）。仍会跟随窗口位置。",
                                title_short
                            );
                        }
                    } else {
                        self.status = format!(
                            "已绑定：{}，但暂时读不到游戏内存（地址可能不匹配当前版本）。仍会跟随窗口位置。",
                            title_short
                        );
                    }
                    self.status_kind = StatusKind::Warn;
                }
                if self.auto_follow {
                    let p = self.snapshot.page();
                    if p != self.page {
                        self.page = p;
                        // MainWindow.ScreenTransition (RVA 0x2704):
                        // LastRepositionTime = 0.0 on page switch.
                        self.last_reposition = 0.0;
                    }
                }
            }
        } else if disconnected {
            let t = ui::truncate(&self.art, &b.target.title, 26.0, 12.5);
            unbind_msg = Some((
                format!("无法继续读取窗口：{}，已自动解除绑定。", t),
                StatusKind::Warn,
            ));
        }
        if let Some((msg, kind)) = unbind_msg {
            drop(b);
            self.bound = None;
            self.unbind(&msg, kind);
            return;
        }
        self.refresh_display_cache();
        self.bound = Some(b);
    }

    /// Original PageBattleMain.Loop / PageBattleMove.Loop display rule:
    ///   if (playerChanged && playerValid) { ... }
    ///   if (enemyChanged && enemyValid) { ... }
    ///   if ((skillChanged || enemyChanged) && skillsValid && enemyValid) { ... }
    /// Transient invalid reads (for example during a puppet-switch animation)
    /// are skipped, so the previous valid panel and skill icons stay visible.
    fn refresh_display_cache(&mut self) {
        let (pid, pstyle) = (self.snapshot.player_id, self.snapshot.player_style);
        if self.dex.resolve(pid, pstyle).is_some() {
            self.shown_player = Some((pid, pstyle));
        }
        let (eid, estyle) = (self.snapshot.enemy_id, self.snapshot.enemy_style);
        if self.dex.resolve(eid, estyle).is_some() {
            self.shown_enemy = Some((eid, estyle));
        }
        let enemy_style = self
            .dex
            .resolve(eid, estyle)
            .map(|(_, s)| s);
        if let Some(m) =
            data::skill_multipliers_if_valid(&self.snapshot.skills, enemy_style, &self.dex)
        {
            self.skill_mults = m;
        }
    }

    fn follow_now(&mut self, force: bool) {
        if !self.auto_follow {
            return;
        }
        self.apply_overlay_now(force);
    }

    /// Initial placement on bind even if the auto-follow switch is already off;
    /// later periodic follow_now() ticks stop while the switch stays off.
    fn place_on_bind(&mut self) {
        if self.auto_follow {
            self.follow_now(true);
        } else {
            self.apply_overlay_now(true);
        }
    }

    /// Positions/resizes our own window using the latest polled target rect.
    /// Every Win32 call here targets ONLY our own window (no game HWND as
    /// reference), so it can never deadlock against the game's UI thread.
    fn apply_overlay_now(&mut self, force: bool) {
        let Some(b) = self.bound.as_ref() else {
            return;
        };
        let is_demo = b.is_demo;
        let target_rect = if is_demo {
            b.demo.as_ref().map(|d| d.rect).unwrap_or(b.target.rect)
        } else {
            b.target.rect
        };
        let minimized = !is_demo && b.target.minimized;
        let screen = win::screen_size();
        let layout = game::compute_layout(target_rect, &self.cfg, screen, &self.user_settings);
        let desired = layout.rect;
        let side = layout.sidebar_w as f32;
        self.overlay_target = Some(desired);
        self.sidebar_w = side;
        if self.mode != Mode::Docked || self.own_hwnd == 0 {
            self.compact_layout = layout.compact;
            return;
        }
        if minimized {
            self.compact_layout = layout.compact;
            if !self.prev_target_minimized {
                self.prev_target_minimized = true;
                win::minimize_window(self.own_hwnd);
            }
            return;
        }
        if self.prev_target_minimized {
            self.prev_target_minimized = false;
            win::show_no_activate(self.own_hwnd);
        }

        win::set_docked_exstyle(self.own_hwnd, true);
        // Z-order: the compact fallback is topmost so it stays visible even
        // when the game covers the whole screen. Normal docked mode is kept
        // directly below the game window by enforce_zorder() on the update
        // tick (only writing when the visible z-order actually changed).
        if !is_demo {
            let want_mode: u8 = if layout.compact { 2 } else { 1 };
            if self.zorder_mode != want_mode {
                if self.zorder_mode == 2 {
                    win::set_topmost_no_activate(self.own_hwnd, false);
                }
                if want_mode == 2 {
                    win::set_topmost_no_activate(self.own_hwnd, true);
                }
                self.zorder_mode = want_mode;
            }
        }

        let actual = win::get_window_rect(self.own_hwnd);
        let need_move =
            force || self.overlay_applied != Some(desired) || actual != Some(desired);
        if need_move {
            win::set_own_rect(self.own_hwnd, desired);
            let after = win::get_window_rect(self.own_hwnd);
            self.own_rect = after;
            self.overlay_applied = Some(desired);
        }
        self.compact_layout = layout.compact;
    }

    /// Keeps our window in the layer directly below the bound game window
    /// while in normal (non-compact) docked layout. Runs on the UI thread so
    /// SetWindowPos never waits for this thread to pump messages. In the
    /// steady state this performs only a cheap z-order check (own GetWindow +
    /// non-blocking IsWindowVisible) and makes no cross-process write; the
    /// write happens only when another visible window slipped between.
    fn enforce_zorder(&mut self) {
        if self.mode != Mode::Docked || self.own_hwnd == 0 || self.compact_layout {
            return;
        }
        let Some(b) = self.bound.as_ref() else {
            return;
        };
        if b.is_demo || b.target.hwnd == 0 || b.target.minimized {
            return;
        }
        let game_hwnd = b.target.hwnd;
        if !win::is_directly_below(self.own_hwnd, game_hwnd) {
            win::place_after(self.own_hwnd, game_hwnd);
        }
    }

    fn update(&mut self, input: bool) {
        let now = get_time();
        let dt = (now - self.last_time).max(0.0).min(0.25) as f32;
        self.last_dt = dt;
        self.last_time = now;
        self.time = now;

        if !self.borderless_done {
            self.ensure_window_setup(self.screenshot_mode && !self.test_mode);
        }

        let content_interval = refresh_interval_secs(self.cfg.content_refresh_rate);
        if now - self.last_content >= content_interval {
            self.last_content = now - (now % content_interval);
            self.tick_content_now();
        }
        if self.pending_launch.is_some() && now - self.last_launch_poll >= LAUNCH_POLL_SECS {
            self.last_launch_poll = now - (now % LAUNCH_POLL_SECS);
            self.poll_pending_launch();
        }
        if self.mode != Mode::Settings {
            let repro_interval = refresh_interval_secs(self.cfg.reposition_refresh_rate);
            if now - self.last_reposition >= repro_interval {
                self.last_reposition = now - (now % repro_interval);
                self.follow_now(false);
                self.enforce_zorder();
            }
        }

        if input {
            self.handle_input();
        }
    }

    fn handle_input(&mut self) {
        let (mx_raw, my_raw) = mouse_position();
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);
        let (mx, my) = if matches!(self.mode, Mode::Picker | Mode::Settings) {
            (mx_raw * BASE_W / sw, my_raw * BASE_H / sh)
        } else {
            (mx_raw, my_raw)
        };
        self.mouse_design = (mx, my);

        if is_mouse_button_pressed(MouseButton::Left) {
            let mut hit: Option<UiAction> = None;
            for r in self.click_regions.iter().rev() {
                if mx >= r.x && mx <= r.x + r.w && my >= r.y && my <= r.y + r.h {
                    hit = Some(r.action.clone());
                    break;
                }
            }
            if let Some(a) = hit {
                self.apply_action(a);
            } else if matches!(self.mode, Mode::Picker | Mode::Settings)
                && my >= 0.0
                && my <= 64.0
                && self.own_hwnd != 0
            {
                let (cx, cy) = win::cursor_screen();
                if let Some(r) = win::own_rect(self.own_hwnd) {
                    self.dragging = true;
                    self.drag_offset = (cx - r.x, cy - r.y);
                }
            }
        }

        if self.dragging {
            if is_mouse_button_down(MouseButton::Left) {
                let (cx, cy) = win::cursor_screen();
                win::move_window_no_activate(
                    self.own_hwnd,
                    cx - self.drag_offset.0,
                    cy - self.drag_offset.1,
                );
                if let Some(r) = win::own_rect(self.own_hwnd) {
                    self.own_rect = Some(r);
                }
            } else {
                self.dragging = false;
            }
        }

        if self.mode == Mode::Picker {
            let (_, wy) = mouse_wheel();
            if wy.abs() > 0.01 && !self.dragging {
                let lr = self.list_rect;
                if mx >= lr.x && mx <= lr.x + lr.w && my >= lr.y && my <= lr.y + lr.h {
                    self.list_scroll -= wy * 28.0;
                    self.clamp_scroll();
                }
            }
        }

        if is_key_pressed(KeyCode::F5) {
            self.apply_action(UiAction::Refresh);
        }
        if is_key_pressed(KeyCode::Enter) && self.mode == Mode::Picker {
            self.apply_action(UiAction::BindSelected);
        }
    }

    // -----------------------------------------------------------------------
    // Drawing
    // -----------------------------------------------------------------------

    fn draw_frame(&mut self) {
        self.click_regions.clear();
        ui::begin_frame(self.record || self.test_mode);
        match self.mode {
            Mode::Picker => self.draw_picker(),
            Mode::Docked => self.draw_docked(),
            Mode::Settings => self.draw_settings(),
        }
    }

    fn button(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        fill: Color,
        text_col: Color,
        border: Option<Color>,
        action: UiAction,
        enabled: bool,
        radius: f32,
    ) {
        let (mx, my) = self.mouse_design;
        let hovered = enabled && mx >= x && mx <= x + w && my >= y && my <= y + h;
        let mut fill2 = if !enabled {
            Color::new(fill.r, fill.g, fill.b, fill.a * 0.4)
        } else if hovered {
            lighten(fill, 0.07)
        } else {
            fill
        };
        if fill2.a < 1.0 {
            // keep hover/disabled readable on the light card
            fill2 = Color::new(fill2.r, fill2.g, fill2.b, 1.0);
        }
        match border {
            Some(b) => ui::round_panel(x, y, w, h, radius, fill2, b, 1.5),
            None => ui::fill_round_rect(x, y, w, h, radius, fill2),
        }
        let tc = if enabled {
            text_col
        } else {
            Color::new(text_col.r, text_col.g, text_col.b, 1.0)
        };
        ui::text_center(&self.art, label, x + w * 0.5, y + h * 0.5 + 5.0, 14.5, tc);
        if enabled {
            self.click_regions.push(ClickRegion {
                x,
                y,
                w,
                h,
                action,
            });
        }
    }

    fn small_button(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        fill: Color,
        text_col: Color,
        action: UiAction,
    ) {
        let (mx, my) = self.mouse_design;
        let hover = mx >= x && mx <= x + w && my >= y && my <= y + h;
        let c = if hover { lighten(fill, 0.10) } else { fill };
        ui::fill_round_rect(x, y, w, h, h * 0.3, c);
        let fs = (h * 0.55).clamp(9.5, 11.5);
        ui::text_center(&self.art, label, x + w * 0.5, y + h * 0.5 + fs * 0.35, fs, text_col);
        self.click_regions.push(ClickRegion { x, y, w, h, action });
    }

    fn win_button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, action: UiAction) {
        let (mx, my) = self.mouse_design;
        let hover = mx >= x && mx <= x + w && my >= y && my <= y + h;
        ui::fill_round_rect(
            x,
            y,
            w,
            h,
            6.0,
            if hover {
                rgba(255, 255, 255, 0.24)
            } else {
                rgba(255, 255, 255, 0.09)
            },
        );
        ui::text_center(&self.art, label, x + w * 0.5, y + h * 0.5 + 6.0, 18.0, WHITE);
        self.click_regions.push(ClickRegion { x, y, w, h, action });
    }

    fn draw_picker(&mut self) {
        clear_background(rgb(232, 243, 255));
        draw_circle(1180.0, 40.0, 210.0, rgba(170, 210, 255, 0.35));
        draw_circle(30.0, 740.0, 230.0, rgba(180, 215, 255, 0.38));

        // --- Header
        draw_rectangle(0.0, 0.0, BASE_W, 66.0, rgb(22, 54, 95));
        draw_rectangle(0.0, 63.0, BASE_W, 3.0, rgb(58, 160, 255));
        ui::fill_round_rect(24.0, 14.0, 38.0, 38.0, 9.0, rgb(43, 125, 233));
        ui::text_center(&self.art, "战", 43.0, 42.0, 23.0, WHITE);
        ui::text(&self.art, "TPDP 战斗助手", 76.0, 41.0, 30.0, WHITE);
        ui::text(
            &self.art,
            "幻想人形演舞·梦之碎片 —— 中文战斗信息提示",
            320.0,
            40.0,
            16.0,
            rgb(188, 220, 255),
        );
        let bound_title = self.bound.as_ref().map(|b| b.target.title.clone());
        let (pill, pill_text, pill_fg) = match &bound_title {
            Some(t) => (
                rgba(34, 160, 86, 0.95),
                format!("● 已绑定：{}", ui::truncate(&self.art, t, 165.0, 13.0)),
                WHITE,
            ),
            None => (
                rgba(245, 176, 50, 0.96),
                "● 未绑定游戏窗口".to_string(),
                rgb(32, 36, 44),
            ),
        };
        ui::fill_round_rect(818.0, 16.0, 272.0, 34.0, 17.0, pill);
        ui::text(&self.art, &pill_text, 832.0, 38.0, 13.0, pill_fg);
        self.button(
            1100.0,
            16.0,
            102.0,
            34.0,
            "设置",
            rgb(43, 125, 233),
            WHITE,
            None,
            UiAction::OpenSettings,
            true,
            8.0,
        );
        self.win_button(1218.0, 16.0, 28.0, 34.0, "—", UiAction::MinimizeApp);
        self.win_button(1250.0, 16.0, 26.0, 34.0, "×", UiAction::CloseApp);

        let (mx, my) = self.mouse_design;
        let windows = self.windows.clone();
        let selected = self.selected;
        let status_text = self.status.clone();
        let status_kind = self.status_kind;

        // --- Left card: launch game + manual window matching + auto-follow switch
        ui::shadow_rect(26.0, 88.0, 548.0, 652.0, 14.0, 0.10);
        ui::round_panel(24.0, 84.0, 548.0, 652.0, 14.0, ui::C_CARD, ui::C_BORDER, 1.5);

        // ① Launch game from the tool: choose game directory -> launch -> auto-bind
        ui::text(&self.art, "① 从工具启动游戏", 46.0, 116.0, 20.0, ui::C_INK);
        ui::text(
            &self.art,
            "选择游戏目录后，一键启动游戏并自动绑定窗口。",
            46.0,
            138.0,
            12.5,
            ui::C_MUTED,
        );
        let dir_empty = self.user_settings.game_dir.is_empty();
        let dir_display = if dir_empty {
            "尚未选择游戏目录".to_string()
        } else {
            self.user_settings.game_dir.clone()
        };
        ui::round_panel(
            46.0,
            148.0,
            352.0,
            34.0,
            8.0,
            rgb(244, 249, 255),
            ui::C_BORDER,
            1.2,
        );
        let dir_text = ui::truncate(&self.art, &dir_display, 330.0, 12.5);
        ui::text(
            &self.art,
            &dir_text,
            58.0,
            170.0,
            12.5,
            if dir_empty { ui::C_MUTED } else { ui::C_INK },
        );
        let launching = self.pending_launch.is_some();
        self.button(
            406.0,
            148.0,
            144.0,
            34.0,
            "选择游戏目录",
            rgb(238, 245, 255),
            ui::C_INK,
            Some(ui::C_BORDER),
            UiAction::ChooseGameDir,
            !launching,
            8.0,
        );

        let exe_path = Path::new(&self.user_settings.game_exe);
        let (exe_line, exe_col) = if dir_empty {
            (
                "支持 SoD-Extended-CN-Final.exe / sod_extended.exe / 幻想人形演舞-ユメノカケラ-.exe"
                    .to_string(),
                ui::C_MUTED,
            )
        } else if exe_path.is_file() {
            (
                format!(
                    "主程序：{}",
                    exe_path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default()
                ),
                rgb(20, 125, 65),
            )
        } else {
            (
                "未找到游戏主程序，请重新选择游戏目录".to_string(),
                rgb(170, 105, 15),
            )
        };
        let exe_text = ui::truncate(&self.art, &exe_line, 500.0, 11.5);
        ui::text(&self.art, &exe_text, 46.0, 200.0, 11.5, exe_col);

        self.button(
            46.0,
            210.0,
            268.0,
            38.0,
            if launching {
                "已启动，等待游戏窗口…"
            } else {
                "启动游戏并自动绑定"
            },
            if launching {
                rgb(120, 150, 190)
            } else {
                rgb(24, 140, 74)
            },
            WHITE,
            None,
            UiAction::LaunchGame,
            true,
            9.0,
        );
        if launching {
            self.button(
                322.0,
                210.0,
                112.0,
                38.0,
                "取消等待",
                rgb(238, 245, 255),
                ui::C_INK,
                Some(ui::C_BORDER),
                UiAction::CancelLaunch,
                true,
                9.0,
            );
        }
        let launch_col = match self.launch_note_kind {
            StatusKind::Info => rgb(45, 75, 110),
            StatusKind::Good => rgb(20, 125, 65),
            StatusKind::Warn => rgb(170, 105, 15),
            StatusKind::Bad => ui::C_BAD,
        };
        let launch_lines = ui::wrap_lines(&self.art, &self.launch_note.clone(), 500.0, 11.5);
        let mut ly = 266.0;
        for line in launch_lines.iter().take(2) {
            ui::text(&self.art, line, 48.0, ly, 11.5, launch_col);
            ly += 15.0;
        }

        draw_rectangle(46.0, 294.0, 504.0, 1.0, ui::C_BORDER);

        // ② Manual window matching
        ui::text(&self.art, "② 手动匹配游戏窗口", 46.0, 322.0, 20.0, ui::C_INK);
        ui::text(
            &self.art,
            "先启动游戏，再在列表里选中它的窗口，然后点击下方按钮绑定。",
            46.0,
            344.0,
            12.0,
            ui::C_MUTED,
        );

        let list_x = 46.0;
        let list_y = 356.0;
        let list_w = 504.0;
        let list_h = LIST_H;
        ui::round_panel(list_x, list_y, list_w, list_h, 10.0, rgb(244, 249, 255), ui::C_BORDER, 1.2);
        self.list_rect = Rect::new(list_x + 2.0, list_y + 2.0, list_w - 4.0, list_h - 4.0);
        let max_scroll = (windows.len() as f32 * ROW_H - (list_h - 6.0)).max(0.0);
        self.list_scroll = self.list_scroll.clamp(0.0, max_scroll);
        let scroll = self.list_scroll;
        let first = (scroll / ROW_H).floor() as usize;
        let frac = scroll - first as f32 * ROW_H;
        let mut row_y = list_y + 3.0 - frac;
        let mut new_clicks: Vec<ClickRegion> = Vec::new();
        for (i, w) in windows.iter().enumerate().skip(first) {
            if row_y >= list_y + list_h - 4.0 {
                break;
            }
            if row_y + ROW_H <= list_y + 2.0 {
                row_y += ROW_H;
                continue;
            }
            let rx = list_x + 3.0;
            let rw = list_w - 6.0;
            let ry = row_y + 1.0;
            let rh = ROW_H - 2.0;
            let is_sel = selected == Some(i);
            let hover = mx >= rx && mx <= rx + rw && my >= ry && my <= ry + rh;
            let bg = if is_sel {
                ui::C_PRIMARY
            } else if hover {
                rgba(43, 125, 233, 0.14)
            } else if i % 2 == 0 {
                rgba(255, 255, 255, 0.90)
            } else {
                rgba(228, 240, 255, 0.70)
            };
            ui::fill_round_rect(rx, ry, rw, rh, 7.0, bg);
            let title_col = if is_sel { WHITE } else { ui::C_INK };
            let sub_col = if is_sel {
                rgba(225, 239, 255, 0.95)
            } else {
                ui::C_MUTED
            };
            let tag_w = if w.likely_game {
                62.0
            } else if w.is_demo {
                42.0
            } else {
                0.0
            };
            let title = ui::truncate(&self.art, &w.title, rw - 24.0 - tag_w, 14.0);
            ui::text(&self.art, &title, rx + 12.0, ry + 17.0, 14.0, title_col);
            let sub = if w.is_demo {
                format!("{} · 960×760 · 无需游戏", w.exe)
            } else {
                format!("{} · PID {} · {}×{}", w.exe, w.pid, w.rect.w, w.rect.h)
            };
            let sub = ui::truncate(&self.art, &sub, rw - 24.0 - tag_w, 11.0);
            ui::text(&self.art, &sub, rx + 12.0, ry + 31.0, 11.0, sub_col);
            if tag_w > 0.0 {
                let (tag, col) = if w.is_demo {
                    ("演示", rgb(108, 72, 196))
                } else {
                    ("推荐游戏", rgb(28, 150, 84))
                };
                let tx = rx + rw - tag_w - 6.0;
                let ty = ry + rh * 0.5 - 9.0;
                ui::fill_round_rect(
                    tx,
                    ty,
                    tag_w,
                    18.0,
                    9.0,
                    if is_sel { rgba(255, 255, 255, 0.25) } else { col },
                );
                ui::text_center(&self.art, tag, tx + tag_w * 0.5, ty + 13.0, 10.5, WHITE);
            }
            new_clicks.push(ClickRegion {
                x: rx,
                y: ry,
                w: rw,
                h: rh,
                action: UiAction::SelectRow(i),
            });
            row_y += ROW_H;
        }
        self.click_regions.append(&mut new_clicks);

        if max_scroll > 0.0 {
            let track_x = list_x + list_w - 7.0;
            let track_y = list_y + 5.0;
            let track_h = list_h - 10.0;
            ui::fill_round_rect(track_x, track_y, 3.0, track_h, 1.5, rgba(40, 95, 160, 0.12));
            let ratio = ((list_h - 6.0) / (windows.len() as f32 * ROW_H)).clamp(0.15, 1.0);
            let thumb_h = track_h * ratio;
            let thumb_y = track_y + (scroll / max_scroll) * (track_h - thumb_h);
            ui::fill_round_rect(track_x, thumb_y, 3.0, thumb_h, 1.5, rgba(43, 125, 233, 0.55));
        }

        // Buttons
        self.button(
            46.0,
            534.0,
            140.0,
            36.0,
            "刷新窗口列表",
            rgb(238, 245, 255),
            ui::C_INK,
            Some(ui::C_BORDER),
            UiAction::Refresh,
            true,
            9.0,
        );
        self.button(
            194.0,
            534.0,
            176.0,
            36.0,
            "绑定所选窗口",
            ui::C_PRIMARY,
            WHITE,
            None,
            UiAction::BindSelected,
            self.selected.is_some(),
            9.0,
        );
        self.button(
            378.0,
            534.0,
            172.0,
            36.0,
            "演示预览",
            rgb(108, 72, 196),
            WHITE,
            None,
            UiAction::PreviewDemo,
            true,
            9.0,
        );

        // Status line
        let status_col = match status_kind {
            StatusKind::Info => rgb(45, 75, 110),
            StatusKind::Good => rgb(20, 125, 65),
            StatusKind::Warn => rgb(170, 105, 15),
            StatusKind::Bad => ui::C_BAD,
        };
        let status_lines = ui::wrap_lines(&self.art, &status_text, 500.0, 12.0);
        let mut sy = 590.0;
        for line in status_lines.iter().take(2) {
            ui::text(&self.art, line, 48.0, sy, 12.0, status_col);
            sy += 17.0;
        }

        draw_rectangle(46.0, 620.0, 504.0, 1.0, ui::C_BORDER);
        ui::text(&self.art, "③ 自动跟随游戏开关", 46.0, 646.0, 19.0, ui::C_INK);

        let on = self.auto_follow;
        let tx = 436.0;
        let ty = 624.0;
        let tw = 64.0;
        let th = 30.0;
        let track = if on { ui::C_GOOD } else { rgb(150, 160, 172) };
        let sw_hover = mx >= tx - 6.0 && mx <= tx + tw + 94.0 && my >= ty - 6.0 && my <= ty + th + 6.0;
        ui::fill_round_rect(tx, ty, tw, th, th * 0.5, if sw_hover { lighten(track, 0.06) } else { track });
        let knob_x = if on { tx + tw - th * 0.5 - 3.0 } else { tx + th * 0.5 + 3.0 };
        draw_circle(knob_x, ty + th * 0.5, th * 0.5 - 4.0, WHITE);
        ui::text(
            &self.art,
            if on { "已开启" } else { "已关闭" },
            tx + tw + 10.0,
            ty + 20.0,
            13.5,
            if on { rgb(20, 125, 65) } else { rgb(100, 110, 122) },
        );
        self.click_regions.push(ClickRegion {
            x: tx - 6.0,
            y: ty - 6.0,
            w: tw + 94.0,
            h: th + 12.0,
            action: UiAction::ToggleAutoFollow,
        });

        let bullets = [
            "跟随窗口位置与大小、最小化 / 恢复",
            "自动切换：野外地图 → 战斗面板 → 技能倍率",
            "游戏关闭后自动解除绑定（不修改游戏）",
        ];
        let mut by = 676.0;
        for b in bullets {
            // Drawn check mark (SimHei has no ✓ glyph).
            draw_line(50.0, by - 4.0, 53.0, by - 1.0, 2.0, ui::C_GOOD);
            draw_line(53.0, by - 1.0, 58.0, by - 9.0, 2.0, ui::C_GOOD);
            ui::text(&self.art, b, 66.0, by, 12.5, rgb(35, 66, 102));
            by += 20.0;
        }

        // --- Right card: live preview of the original-style panels
        ui::shadow_rect(590.0, 88.0, 668.0, 652.0, 14.0, 0.10);
        ui::round_panel(588.0, 84.0, 668.0, 652.0, 14.0, ui::C_CARD, ui::C_BORDER, 1.5);
        ui::text(&self.art, "界面预览（演示数据）", 610.0, 118.0, 20.0, ui::C_INK);
        ui::text(
            &self.art,
            "未连接真实游戏，仅展示中文界面与规则",
            610.0,
            140.0,
            12.5,
            ui::C_MUTED,
        );

        let mut tab_clicks: Vec<ClickRegion> = Vec::new();
        for (i, p) in Page::all().iter().copied().enumerate() {
            let tab_x = 942.0 + i as f32 * 100.0;
            let tab_y = 98.0;
            let tab_w = 92.0;
            let tab_h = 30.0;
            let active = self.preview_tab == p;
            let hover = mx >= tab_x && mx <= tab_x + tab_w && my >= tab_y && my <= tab_y + tab_h;
            let fill = if active {
                ui::C_PRIMARY
            } else if hover {
                rgb(214, 232, 252)
            } else {
                rgb(236, 245, 255)
            };
            ui::fill_round_rect(tab_x, tab_y, tab_w, tab_h, 8.0, fill);
            ui::text_center(
                &self.art,
                p.long_cn(),
                tab_x + tab_w * 0.5,
                tab_y + 20.5,
                13.5,
                if active { WHITE } else { ui::C_INK },
            );
            tab_clicks.push(ClickRegion {
                x: tab_x,
                y: tab_y,
                w: tab_w,
                h: tab_h,
                action: UiAction::PreviewTab(p),
            });
        }

        let px = 608.0;
        let py = 164.0;
        let pw = 628.0;
        let ph = 552.0;
        ui::round_panel(px, py, pw, ph, 12.0, rgb(20, 36, 60), rgb(38, 72, 116), 1.5);
        let side_w = 154.0;
        let left_rect = Rect::new(px, py, side_w, ph);
        let right_rect = Rect::new(px + pw - side_w, py, side_w, ph);
        let center_rect = Rect::new(px + side_w, py, pw - 2.0 * side_w, ph);
        let page = self.preview_tab;
        self.draw_mock_game(center_rect, page, 1, true);

        let player = self.dex.resolve(1, 0);
        let enemy = self.dex.resolve(2, 0);
        let enemy_style = enemy.map(|(_, s)| s);
        let skills = self.dex.demo_skills;
        match page {
            Page::BattleMain | Page::BattleMove => {
                let left_data = SidebarData {
                    side: SidebarSide::Left,
                    page,
                    puppet: player,
                    enemy_style,
                    skills,
                    skill_mults: None,
                    dex: &self.dex,
                    top_pad: 0.0,
                    empty_note: "未找到演示人形数据",
                };
                ui::draw_battle_sidebar(&self.art, left_rect, left_rect, &left_data);
                let right_data = SidebarData {
                    side: SidebarSide::Right,
                    page,
                    puppet: enemy,
                    enemy_style,
                    skills,
                    skill_mults: None,
                    dex: &self.dex,
                    top_pad: 0.0,
                    empty_note: "未找到演示人形数据",
                };
                ui::draw_battle_sidebar(&self.art, right_rect, right_rect, &right_data);
            }
            Page::Overworld => {
                ui::tile_bg(&self.art, left_rect.x, left_rect.y, left_rect.w, left_rect.h);
                draw_rectangle_lines(
                    left_rect.x + 0.5,
                    left_rect.y + 0.5,
                    left_rect.w - 1.0,
                    left_rect.h - 1.0,
                    1.0,
                    rgba(40, 95, 160, 0.35),
                );
                let cx = left_rect.x + left_rect.w * 0.08;
                let mut cy = left_rect.y + left_rect.h * 0.10;
                ui::text(&self.art, "野外地图", cx, cy, 17.0, ui::C_INK);
                cy += 28.0;
                ui::text(&self.art, "当前地图编号", cx, cy, 12.0, rgb(45, 75, 110));
                cy += 8.0;
                ui::text(&self.art, "001", cx, cy + 34.0, 32.0, ui::C_INK);
                cy += 60.0;
                cy = ui::text_wrapped(
                    &self.art,
                    "未进入战斗时，右侧显示当前地图缩略图。",
                    cx,
                    cy,
                    left_rect.w * 0.84,
                    12.0,
                    18.0,
                    rgb(45, 75, 110),
                );
                cy += 10.0;
                let _ = ui::text_wrapped(
                    &self.art,
                    "进入战斗后，两侧自动替换为人形属性、弱点与能力值面板。",
                    cx,
                    cy,
                    left_rect.w * 0.84,
                    11.5,
                    17.0,
                    ui::C_MUTED,
                );
                ui::draw_minimap(&self.art, right_rect, right_rect, 1, 0.0);
            }
        }
        self.click_regions.append(&mut tab_clicks);

        ui::text_center(
            &self.art,
            "仅在本地读取游戏内存地址，不注入、不修改游戏 · 图标与数据来自原版文件（个人使用） · 按 F5 刷新窗口列表",
            640.0,
            752.0,
            12.0,
            rgb(95, 115, 140),
        );
    }

    // -----------------------------------------------------------------------
    // Settings page: position offsets + sidebar content indents (user request)
    // -----------------------------------------------------------------------

    fn setting_row(&mut self, x: f32, y: f32, w: f32, field: SettingField) {
        let value = field.value(&self.user_settings);
        ui::text(&self.art, field.label_cn(), x, y + 14.0, 15.5, ui::C_INK);
        let desc = ui::truncate(&self.art, field.desc_cn(), w - 170.0, 11.0);
        ui::text(&self.art, &desc, x, y + 32.0, 11.0, ui::C_MUTED);
        let step = field.step();
        self.button(
            x + w - 160.0,
            y - 2.0,
            34.0,
            30.0,
            "－",
            rgb(238, 245, 255),
            ui::C_INK,
            Some(ui::C_BORDER),
            UiAction::SettingStep(field, -step),
            value > field.min(),
            7.0,
        );
        ui::fill_round_rect(
            x + w - 122.0,
            y - 2.0,
            58.0,
            30.0,
            7.0,
            rgb(244, 249, 255),
        );
        let vtxt = format!("{:+} px", value);
        ui::text_center(
            &self.art,
            &vtxt,
            x + w - 93.0,
            y + 18.0,
            14.0,
            if value == 0 { ui::C_MUTED } else { ui::C_PRIMARY },
        );
        self.button(
            x + w - 60.0,
            y - 2.0,
            34.0,
            30.0,
            "＋",
            rgb(238, 245, 255),
            ui::C_INK,
            Some(ui::C_BORDER),
            UiAction::SettingStep(field, step),
            value < field.max(),
            7.0,
        );
    }

    fn draw_settings(&mut self) {
        clear_background(rgb(232, 243, 255));
        draw_circle(1180.0, 40.0, 210.0, rgba(170, 210, 255, 0.35));
        draw_circle(30.0, 740.0, 230.0, rgba(180, 215, 255, 0.38));

        // Header
        draw_rectangle(0.0, 0.0, BASE_W, 66.0, rgb(22, 54, 95));
        draw_rectangle(0.0, 63.0, BASE_W, 3.0, rgb(58, 160, 255));
        ui::fill_round_rect(24.0, 14.0, 38.0, 38.0, 9.0, rgb(43, 125, 233));
        ui::text_center(&self.art, "设", 43.0, 42.0, 22.0, WHITE);
        ui::text(&self.art, "位置与缩进设置", 76.0, 41.0, 28.0, WHITE);
        ui::text(
            &self.art,
            "自己调整助手窗口位置与侧栏缩进，修改立即生效并自动保存",
            330.0,
            40.0,
            14.5,
            rgb(188, 220, 255),
        );
        self.button(
            1118.0,
            16.0,
            136.0,
            34.0,
            "← 返回",
            rgb(43, 125, 233),
            WHITE,
            None,
            UiAction::CloseSettings,
            true,
            8.0,
        );

        // Left card: adjustable controls
        ui::shadow_rect(26.0, 88.0, 560.0, 652.0, 14.0, 0.10);
        ui::round_panel(24.0, 84.0, 560.0, 652.0, 14.0, ui::C_CARD, ui::C_BORDER, 1.5);
        ui::text(&self.art, "① 窗口位置调整（相对游戏窗口）", 46.0, 116.0, 19.0, ui::C_INK);
        ui::text(
            &self.art,
            "让助手窗口整体左右/上下偏移，窗口边框或分辨率不同时可在此微调。",
            46.0,
            137.0,
            11.5,
            ui::C_MUTED,
        );
        self.setting_row(46.0, 158.0, 504.0, SettingField::OffsetX);
        self.setting_row(46.0, 214.0, 504.0, SettingField::OffsetY);

        draw_rectangle(46.0, 274.0, 504.0, 1.0, ui::C_BORDER);
        ui::text(&self.art, "② 侧栏内容缩进", 46.0, 298.0, 19.0, ui::C_INK);
        ui::text(
            &self.art,
            "调整左右侧栏内容与游戏窗口、顶部的间距，觉得贴得太近或太远时可自己调。",
            46.0,
            319.0,
            11.5,
            ui::C_MUTED,
        );
        self.setting_row(46.0, 340.0, 504.0, SettingField::GapLeft);
        self.setting_row(46.0, 396.0, 504.0, SettingField::GapRight);
        self.setting_row(46.0, 452.0, 504.0, SettingField::IndentTop);

        draw_rectangle(46.0, 512.0, 504.0, 1.0, ui::C_BORDER);
        ui::text(&self.art, "③ 宽屏自动紧凑侧栏", 46.0, 536.0, 19.0, ui::C_INK);
        let on = self.user_settings.compact_auto;
        let tx = 462.0;
        let ty = 518.0;
        let tw = 60.0;
        let th = 30.0;
        let track = if on { ui::C_GOOD } else { rgb(150, 160, 172) };
        let (mx, my) = self.mouse_design;
        let hover = mx >= tx - 6.0 && mx <= tx + tw + 90.0 && my >= ty - 6.0 && my <= ty + th + 6.0;
        ui::fill_round_rect(tx, ty, tw, th, th * 0.5, if hover { lighten(track, 0.06) } else { track });
        let knob_x = if on { tx + tw - th * 0.5 - 3.0 } else { tx + th * 0.5 + 3.0 };
        draw_circle(knob_x, ty + th * 0.5, th * 0.5 - 4.0, WHITE);
        ui::text(
            &self.art,
            if on { "已开启" } else { "已关闭" },
            tx + tw + 8.0,
            ty + 20.0,
            13.0,
            if on { rgb(20, 125, 65) } else { rgb(100, 110, 122) },
        );
        self.click_regions.push(ClickRegion {
            x: tx - 6.0,
            y: ty - 6.0,
            w: tw + 90.0,
            h: th + 12.0,
            action: UiAction::ToggleCompactAuto,
        });
        let compact_desc = "开启：游戏窗口过宽、左右侧栏放不下时，自动切换为屏幕边缘的双栏面板。关闭：始终按原版贴合公式摆放，可用上方位置偏移自行调整。";
        let mut cy = 562.0;
        for line in ui::wrap_lines(&self.art, compact_desc, 500.0, 11.0).iter().take(2) {
            ui::text(&self.art, line, 46.0, cy, 11.0, ui::C_MUTED);
            cy += 16.0;
        }

        self.button(
            46.0,
            668.0,
            160.0,
            38.0,
            "恢复默认",
            rgb(238, 245, 255),
            ui::C_INK,
            Some(ui::C_BORDER),
            UiAction::ResetSettings,
            true,
            9.0,
        );
        self.button(
            378.0,
            668.0,
            172.0,
            38.0,
            "保存并返回",
            ui::C_PRIMARY,
            WHITE,
            None,
            UiAction::CloseSettings,
            true,
            9.0,
        );
        ui::text(
            &self.art,
            "每次调整都会立即生效并保存到 Config/UserSettings.toml。",
            46.0,
            722.0,
            10.5,
            ui::C_MUTED,
        );

        // Right card: live schematic preview
        ui::shadow_rect(602.0, 88.0, 656.0, 652.0, 14.0, 0.10);
        ui::round_panel(600.0, 84.0, 656.0, 652.0, 14.0, ui::C_CARD, ui::C_BORDER, 1.5);
        ui::text(&self.art, "实时预览", 622.0, 116.0, 19.0, ui::C_INK);
        ui::text(
            &self.art,
            "示意图：以 960×760 游戏窗口为例，蓝框为助手，浅蓝为左右侧栏内容",
            622.0,
            137.0,
            11.5,
            ui::C_MUTED,
        );
        let canvas = Rect::new(620.0, 152.0, 616.0, 430.0);
        ui::round_panel(
            canvas.x,
            canvas.y,
            canvas.w,
            canvas.h,
            12.0,
            rgb(20, 36, 60),
            rgb(38, 72, 116),
            1.5,
        );
        // virtual desktop 1920x1080 with a 960x760 game window centered
        let vw = 1920.0_f32;
        let vh = 1080.0_f32;
        let vs = (canvas.w / vw).min(canvas.h / vh);
        let ox = canvas.x + (canvas.w - vw * vs) * 0.5;
        let oy = canvas.y + (canvas.h - vh * vs) * 0.5;
        let map_rect = |x: f32, y: f32, w: f32, h: f32| -> Rect {
            Rect::new(ox + x * vs, oy + y * vs, (w * vs).max(0.0), (h * vs).max(0.0))
        };
        let vtarget = win::RectI {
            x: 480,
            y: 160,
            w: 960,
            h: 760,
        };
        let layout = game::compute_layout(vtarget, &self.cfg, (1920, 1080), &self.user_settings);
        let tb = self.cfg.titlebar_height as i32;
        let (left_base, right_base) = if layout.compact {
            (
                win::RectF {
                    x: layout.rect.x as f32,
                    y: (layout.rect.y + tb) as f32,
                    w: layout.sidebar_w as f32,
                    h: (layout.rect.h - tb).max(0) as f32,
                },
                win::RectF {
                    x: (layout.rect.x + layout.sidebar_w) as f32,
                    y: (layout.rect.y + tb) as f32,
                    w: layout.sidebar_w as f32,
                    h: (layout.rect.h - tb).max(0) as f32,
                },
            )
        } else {
            (
                win::RectF {
                    x: layout.rect.x as f32,
                    y: (layout.rect.y + tb) as f32,
                    w: layout.sidebar_w as f32,
                    h: (layout.rect.h - tb).max(0) as f32,
                },
                win::RectF {
                    x: (layout.rect.x + layout.rect.w - layout.sidebar_w) as f32,
                    y: (layout.rect.y + tb) as f32,
                    w: layout.sidebar_w as f32,
                    h: (layout.rect.h - tb).max(0) as f32,
                },
            )
        };
        let (full_l, content_l, full_r, content_r) =
            game::sidebar_rects(left_base, right_base, &self.user_settings, 1.0);
        // helper window outline
        let hr = map_rect(
            layout.rect.x as f32,
            layout.rect.y as f32,
            layout.rect.w as f32,
            layout.rect.h as f32,
        );
        ui::fill_round_rect(hr.x, hr.y, hr.w, hr.h, 4.0, rgba(43, 125, 233, 0.16));
        draw_rectangle_lines(hr.x, hr.y, hr.w, hr.h, 2.0, rgb(88, 170, 255));
        // game window
        let gr = map_rect(
            vtarget.x as f32,
            vtarget.y as f32,
            vtarget.w as f32,
            vtarget.h as f32,
        );
        ui::fill_round_rect(gr.x, gr.y, gr.w, gr.h, 3.0, rgba(12, 26, 46, 0.92));
        draw_rectangle_lines(gr.x, gr.y, gr.w, gr.h, 2.0, rgb(80, 200, 130));
        // sidebars (full background + content)
        for (full, content) in [(full_l, content_l), (full_r, content_r)] {
            let fr = map_rect(full.x, full.y, full.w, full.h);
            ui::fill_round_rect(fr.x, fr.y, fr.w, fr.h, 2.0, rgba(120, 170, 230, 0.30));
            let cr = map_rect(content.x, content.y, content.w, content.h);
            ui::fill_round_rect(cr.x, cr.y, cr.w, cr.h, 2.0, rgba(205, 232, 255, 0.92));
        }
        // legend tags inside canvas
        ui::text(&self.art, "游戏窗口 960×760", gr.x + 8.0, gr.y + 20.0, 12.0, rgb(180, 235, 200));
        let tag = format!(
            "助手窗口 {}×{}（{}）",
            layout.rect.w,
            layout.rect.h,
            if layout.compact { "紧凑侧栏" } else { "贴合游戏" }
        );
        ui::text(
            &self.art,
            &tag,
            (hr.x + 8.0).clamp(canvas.x + 6.0, (canvas.x + canvas.w - 220.0).max(canvas.x + 6.0)),
            (hr.y + hr.h - 10.0).clamp(canvas.y + 16.0, canvas.y + canvas.h - 8.0),
            11.5,
            rgb(150, 205, 255),
        );

        let us = &self.user_settings;
        ui::text(
            &self.art,
            &format!(
                "水平偏移 X：{:+} px      垂直偏移 Y：{:+} px",
                us.offset_x, us.offset_y
            ),
            622.0,
            610.0,
            13.5,
            ui::C_INK,
        );
        ui::text(
            &self.art,
            &format!(
                "左侧缩进：{} px      右侧缩进：{} px      顶部缩进：{} px",
                us.gap_left, us.gap_right, us.indent_top
            ),
            622.0,
            638.0,
            13.5,
            ui::C_INK,
        );
        ui::text(
            &self.art,
            &format!(
                "宽屏自动紧凑侧栏：{}",
                if us.compact_auto { "开启" } else { "关闭（始终原版贴合，用偏移自行摆放）" }
            ),
            622.0,
            666.0,
            13.5,
            ui::C_INK,
        );
        ui::text(
            &self.art,
            "修改立即生效；默认值（全部 0、紧凑侧栏开启）与原版贴合公式完全一致。",
            622.0,
            696.0,
            11.5,
            ui::C_MUTED,
        );
    }

    fn draw_mock_game(&self, rect: Rect, page: Page, map_id: u16, preview: bool) {
        if rect.w < 40.0 || rect.h < 40.0 {
            return;
        }
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, rgb(18, 32, 54));
        let step = (rect.w * 0.08).clamp(18.0, 34.0);
        let mut gx = rect.x + step;
        while gx < rect.x + rect.w - 1.0 {
            draw_line(gx, rect.y, gx, rect.y + rect.h, 1.0, rgba(120, 170, 230, 0.06));
            gx += step;
        }
        let mut gy = rect.y + step;
        while gy < rect.y + rect.h - 1.0 {
            draw_line(rect.x, gy, rect.x + rect.w, gy, 1.0, rgba(120, 170, 230, 0.06));
            gy += step;
        }

        let badge = if preview { "演示画面" } else { "演示模式" };
        let bw = ui::text_width(&self.art, badge, 11.5) + 18.0;
        ui::fill_round_rect(rect.x + 10.0, rect.y + 10.0, bw, 22.0, 11.0, rgba(108, 72, 196, 0.95));
        ui::text(&self.art, badge, rect.x + 19.0, rect.y + 26.0, 11.5, WHITE);

        let state = page.status_cn();
        let sw = ui::text_width(&self.art, state, 11.5) + 18.0;
        ui::fill_round_rect(
            rect.x + rect.w - sw - 10.0,
            rect.y + 10.0,
            sw,
            22.0,
            11.0,
            rgba(43, 125, 233, 0.92),
        );
        ui::text(
            &self.art,
            state,
            rect.x + rect.w - sw - 1.0,
            rect.y + 26.0,
            11.5,
            WHITE,
        );

        let cx = rect.x + rect.w * 0.5;
        match page {
            Page::Overworld => {
                let m = (rect.w.min(rect.h) * 0.48).max(60.0);
                let mx = cx - m * 0.5;
                let my = rect.y + rect.h * 0.5 - m * 0.5;
                ui::round_panel(
                    mx - 4.0,
                    my - 4.0,
                    m + 8.0,
                    m + 8.0,
                    12.0,
                    rgb(30, 50, 80),
                    rgba(120, 170, 230, 0.45),
                    1.5,
                );
                if let Some(tex) = self.art.map_texture(map_id) {
                    ui::draw_tex(tex, mx, my, m, m, WHITE);
                } else {
                    ui::text_center(&self.art, "未知地区", cx, my + m * 0.55, 15.0, rgb(190, 215, 245));
                }
                ui::text_center(
                    &self.art,
                    "游戏画面（演示预览）",
                    cx,
                    my + m + 34.0,
                    14.0,
                    rgb(190, 215, 245),
                );
                let sub = "真实使用时助手贴在游戏窗口两侧";
                let ss = 11.5;
                if ui::text_width(&self.art, sub, ss) < rect.w - 20.0 {
                    ui::text_center(&self.art, sub, cx, my + m + 58.0, ss, rgb(140, 170, 205));
                }
            }
            _ => {
                let arena_r = (rect.w.min(rect.h) * 0.30).max(40.0);
                let cy = rect.y + rect.h * 0.44;
                draw_circle(cx, cy, arena_r * 1.15, rgba(43, 125, 233, 0.12));
                draw_circle(cx, cy, arena_r * 0.85, rgba(43, 125, 233, 0.10));

                let player_types = self
                    .dex
                    .resolve(1, 0)
                    .map(|(_, s)| (s.type1, s.type2))
                    .unwrap_or((Element::Void, None));
                let enemy_types = self
                    .dex
                    .resolve(2, 0)
                    .map(|(_, s)| (s.type1, s.type2))
                    .unwrap_or((Element::Light, None));
                let tex_size = (rect.w * 0.20).clamp(44.0, 90.0);
                let icon_h = tex_size * (68.0 / 128.0);
                let lx = rect.x + rect.w * 0.16;
                let rx = rect.x + rect.w * 0.84 - tex_size;
                let iy = cy - arena_r * 0.55;
                if let Some(tex) = self.art.type_texture(player_types.0) {
                    ui::draw_tex(tex, lx, iy, tex_size, icon_h, WHITE);
                }
                if let Some(t2) = player_types.1 {
                    if let Some(tex) = self.art.type_texture(t2) {
                        ui::draw_tex(tex, lx + tex_size * 0.18, iy + icon_h * 0.68, tex_size * 0.72, icon_h * 0.72, WHITE);
                    }
                }
                if let Some(tex) = self.art.type_texture(enemy_types.0) {
                    ui::draw_tex(tex, rx, iy, tex_size, icon_h, WHITE);
                }
                if let Some(t2) = enemy_types.1 {
                    if let Some(tex) = self.art.type_texture(t2) {
                        ui::draw_tex(tex, rx + tex_size * 0.18, iy + icon_h * 0.68, tex_size * 0.72, icon_h * 0.72, WHITE);
                    }
                }
                ui::text_center(
                    &self.art,
                    "我方",
                    lx + tex_size * 0.5,
                    iy + icon_h + 24.0,
                    13.0,
                    rgb(160, 205, 255),
                );
                ui::text_center(
                    &self.art,
                    "敌方",
                    rx + tex_size * 0.5,
                    iy + icon_h + 24.0,
                    13.0,
                    rgb(255, 190, 170),
                );
                let vs_size = (rect.w * 0.12).clamp(20.0, 38.0);
                ui::text_center(&self.art, "VS", cx, cy + vs_size * 0.35, vs_size, rgb(255, 225, 130));
                let desc = match page {
                    Page::BattleMain => "战斗 · 指令菜单",
                    Page::BattleMove => "战斗 · 技能菜单",
                    Page::Overworld => "野外探索",
                };
                ui::text_center(
                    &self.art,
                    desc,
                    cx,
                    cy + arena_r * 1.15 + 22.0,
                    14.0,
                    rgb(190, 215, 245),
                );
                ui::text_center(
                    &self.art,
                    "游戏画面（演示预览）",
                    cx,
                    rect.y + rect.h - 46.0,
                    13.0,
                    rgb(190, 215, 245),
                );
                let sub = "点击左侧“换窗”可重新选择窗口";
                if ui::text_width(&self.art, sub, 11.5) < rect.w - 16.0 {
                    ui::text_center(
                        &self.art,
                        sub,
                        cx,
                        rect.y + rect.h - 24.0,
                        11.5,
                        rgb(140, 170, 205),
                    );
                }
            }
        }
    }

    fn draw_overworld_left(&self, full_rect: Rect, rect: Rect, top_pad: f32) {
        ui::tile_bg(&self.art, full_rect.x, full_rect.y, full_rect.w, full_rect.h);
        draw_rectangle_lines(
            full_rect.x + 0.5,
            full_rect.y + 0.5,
            full_rect.w - 1.0,
            full_rect.h - 1.0,
            1.0,
            rgba(40, 95, 160, 0.35),
        );
        if rect.w < 20.0 || rect.h < 40.0 {
            return;
        }
        let x = rect.x + rect.w * 0.08;
        let w = rect.w * 0.84;
        let mut y = rect.y + top_pad + rect.h * 0.11;
        let big = (rect.h * 0.028).clamp(14.0, 20.0);
        ui::text(&self.art, "野外地图", x, y, big, ui::C_INK);
        y += big + 10.0;
        let small = (rect.h * 0.019).clamp(10.5, 13.5);
        ui::text(&self.art, "当前地图编号", x, y + 4.0, small, rgb(45, 75, 110));
        y += 12.0;
        let idbig = (rect.h * 0.06).clamp(22.0, 42.0);
        ui::text(
            &self.art,
            &map_id_text(self.snapshot.map_id),
            x,
            y + idbig,
            idbig,
            ui::C_INK,
        );
        y += idbig + 16.0;
        y = ui::text_wrapped(
            &self.art,
            "未进入战斗时，右侧显示当前地图缩略图；进入战斗后自动切换到战斗/技能面板。",
            x,
            y,
            w,
            small,
            small + 6.0,
            rgb(45, 75, 110),
        );
        y += 12.0;
        let st = if self.auto_follow {
            "自动跟随：开启"
        } else {
            "自动跟随：关闭（可手动切换页面）"
        };
        y = ui::text_wrapped(&self.art, st, x, y, w, small, small + 6.0, rgb(20, 125, 65));
        y += 12.0;
        let is_demo = self
            .bound
            .as_ref()
            .map(|b| b.is_demo)
            .unwrap_or(false)
            || self.test_mode;
        let note = if is_demo {
            "演示模式：内置模拟数据，不读取真实游戏。"
        } else {
            "已绑定游戏窗口：关闭游戏后会自动解除绑定。"
        };
        let _ = ui::text_wrapped(&self.art, note, x, y, w, small * 0.95, small + 5.0, ui::C_MUTED);
        ui::text(
            &self.art,
            "点顶部“换窗”可换窗口",
            x,
            rect.y + rect.h - 16.0,
            small * 0.9,
            rgb(45, 75, 110),
        );
    }

    fn draw_docked_controls(
        &mut self,
        left_x: f32,
        right_x: f32,
        side: f32,
        page_y: f32,
        show_tabs: bool,
        is_demo: bool,
    ) {
        if side < 80.0 {
            return;
        }
        // Top chrome strip. Original MainWindow.Reposition keeps the helper
        // window at game.height while page/sidebars are only `num = height -
        // TITLEBAR_HEIGHT` tall, so the top titlebar_height strip is chrome.
        // The rebuild is borderless, so it draws its controls in that strip.
        let bar_h = page_y.max(0.0);
        // Top strip of the left sidebar: auto-follow toggle, settings, swap window, close.
        draw_rectangle(left_x, 0.0, side, bar_h, rgba(22, 54, 95, 0.95));
        let m = side * 0.02;
        let gap = side * 0.02;
        let toggle_w = side * 0.34;
        let settings_w = side * 0.20;
        let swap_w = side * 0.18;
        let close_w = side * 0.14;
        let x0 = left_x + m;
        let x_set = x0 + toggle_w + gap;
        let x_swap = x_set + settings_w + gap;
        let x_close = x_swap + swap_w + gap;
        let btn_h = (bar_h - 12.0).clamp(16.0, 24.0);
        let btn_y = ((bar_h - btn_h) * 0.5).max(0.0);
        let on = self.auto_follow;
        self.small_button(
            x0,
            btn_y,
            toggle_w,
            btn_h,
            if on { "跟随:开" } else { "跟随:关" },
            if on { ui::C_GOOD } else { rgb(122, 133, 146) },
            WHITE,
            UiAction::ToggleDockFollow,
        );
        self.small_button(
            x_set,
            btn_y,
            settings_w,
            btn_h,
            "设置",
            rgb(43, 125, 233),
            WHITE,
            UiAction::OpenSettings,
        );
        self.small_button(
            x_swap,
            btn_y,
            swap_w,
            btn_h,
            "换窗",
            rgb(72, 98, 134),
            WHITE,
            UiAction::SwapWindow,
        );
        self.small_button(
            x_close,
            btn_y,
            close_w,
            btn_h,
            "×",
            rgb(178, 72, 72),
            WHITE,
            UiAction::CloseApp,
        );

        // Top strip of the right sidebar: current state chip.
        draw_rectangle(right_x, 0.0, side, bar_h, rgba(22, 54, 95, 0.95));
        let page = self.page;
        let chip = format!(
            "{}{}·{}",
            if is_demo { "演示·" } else { "" },
            page.status_cn(),
            if self.auto_follow { "自动" } else { "手动" }
        );
        ui::text_center(
            &self.art,
            &chip,
            right_x + side * 0.5,
            bar_h * 0.45 + 4.0,
            10.5,
            WHITE,
        );
        if let Some(b) = self.bound.as_ref() {
            if !b.is_demo {
                let title = ui::truncate(&self.art, &b.target.title, side * 0.88, 9.5);
                ui::text_center(
                    &self.art,
                    &title,
                    right_x + side * 0.5,
                    (bar_h - 4.0).max(10.0),
                    9.5,
                    rgba(205, 228, 255, 0.95),
                );
            }
        }

        if show_tabs {
            // Manual tabs sit at the top of the original page area.
            let y = page_y;
            let h = 22.0;
            let w = side / 3.0;
            let mut clicks: Vec<ClickRegion> = Vec::new();
            let (mx, my) = self.mouse_design;
            for (i, p) in Page::all().iter().copied().enumerate() {
                let x = left_x + i as f32 * w;
                let active = self.page == p;
                let hover = mx >= x && mx <= x + w && my >= y && my <= y + h;
                let fill = if active {
                    ui::C_PRIMARY
                } else if hover {
                    rgb(210, 230, 252)
                } else {
                    rgb(236, 245, 255)
                };
                draw_rectangle(x + 1.0, y, w - 2.0, h, fill);
                ui::text_center(
                    &self.art,
                    p.name_cn(),
                    x + w * 0.5,
                    y + 15.5,
                    11.5,
                    if active { WHITE } else { ui::C_INK },
                );
                clicks.push(ClickRegion {
                    x,
                    y,
                    w: w - 2.0,
                    h,
                    action: UiAction::DockedPage(p),
                });
            }
            self.click_regions.append(&mut clicks);
        }
    }

    fn draw_docked(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        clear_background(rgb(18, 32, 54));
        let scale = self
            .overlay_applied
            .filter(|a| a.w > 0)
            .map(|a| sw / a.w as f32)
            .unwrap_or(1.0);
        // Original Reposition: window.Height = game.height, page.Height =
        // Math.Max(game.height - TITLEBAR_HEIGHT, 0) and main_left/right
        // .Height = num. With a borderless window the top TITLEBAR_HEIGHT
        // strip is our chrome bar; the sidebar pages start below it.
        let page_y = (self.cfg.titlebar_height as f32 * scale).clamp(0.0, sh);
        let page_h = (sh - page_y).max(0.0);
        draw_rectangle(0.0, 0.0, sw, page_y, rgba(22, 54, 95, 0.95));
        let (side, left_rect, right_rect, center_rect) = if self.compact_layout {
            // Large / fullscreen game: the helper becomes a two-sidebar panel
            // that fills its own compact window so both sides stay visible.
            let side = (sw * 0.5).max(0.0);
            (
                side,
                Rect::new(0.0, page_y, side, page_h),
                Rect::new(side, page_y, side, page_h),
                Rect::new(0.0, page_y, 0.0, page_h),
            )
        } else {
            let side = (self.sidebar_w * scale).max(0.0).min(sw * 0.5);
            // MainWindow.Reposition: page.Width = max(overlay_w - WINDOW_WIDTH_OFFSET, 0).
            // The WPF window spent these 16 px on its non-client border; the borderless
            // rebuild keeps the same page width as an 8 px inset on each side.
            let page_w = self
                .bound
                .as_ref()
                .map(|b| {
                    let target = if b.is_demo {
                        b.demo.as_ref().map(|d| d.rect).unwrap_or(b.target.rect)
                    } else {
                        b.target.rect
                    };
                    (game::compute_page_width(target, &self.cfg) as f32 * scale).min(sw)
                })
                .unwrap_or_else(|| (sw - self.cfg.window_width_offset as f32 * scale).max(0.0));
            let offset_total = (sw - page_w).max(0.0);
            let inset = offset_total * 0.5;
            (
                side,
                Rect::new(inset, page_y, side, page_h),
                Rect::new(sw - inset - side, page_y, side, page_h),
                Rect::new(inset + side, page_y, (page_w - 2.0 * side).max(0.0), page_h),
            )
        };
        let is_demo = self.bound.as_ref().map(|b| b.is_demo).unwrap_or(false);
        let show_tabs = !self.auto_follow;
        let top_pad = if show_tabs { 22.0 } else { 0.0 };

        // Apply the user's sidebar content indent settings (default 0 = original layout).
        let left_full = left_rect;
        let right_full = right_rect;
        let (_, cl, _, cr) = game::sidebar_rects(
            win::RectF {
                x: left_full.x,
                y: left_full.y,
                w: left_full.w,
                h: left_full.h,
            },
            win::RectF {
                x: right_full.x,
                y: right_full.y,
                w: right_full.w,
                h: right_full.h,
            },
            &self.user_settings,
            scale,
        );
        let left_content = Rect::new(cl.x, cl.y, cl.w, cl.h);
        let right_content = Rect::new(cr.x, cr.y, cr.w, cr.h);

        if is_demo {
            self.draw_mock_game(center_rect, self.page, self.snapshot.map_id, false);
        } else {
            draw_rectangle(center_rect.x, center_rect.y, center_rect.w, center_rect.h, rgb(18, 32, 54));
            if center_rect.w > 220.0 {
                let (mxp, myp) = (center_rect.x + center_rect.w * 0.5, center_rect.y + center_rect.h * 0.5);
                ui::text_center(&self.art, "游戏画面区域", mxp, myp, 20.0, rgba(120, 160, 205, 0.45));
                ui::text_center(
                    &self.art,
                    "助手已贴在游戏窗口两侧（固定在游戏窗口下一层，不遮挡、不抢焦点）",
                    mxp,
                    myp + 28.0,
                    13.0,
                    rgba(120, 160, 205, 0.35),
                );
            }
        }

        let page = self.page;
        let skills = self.snapshot.skills;
        let memory_ok = self.snapshot.memory_ok;
        let source = self.snapshot.source;
        {
            let player = self
                .shown_player
                .and_then(|(id, style)| self.dex.resolve(id, style));
            let enemy = self
                .shown_enemy
                .and_then(|(id, style)| self.dex.resolve(id, style));
            let enemy_style = enemy.map(|(_, s)| s);
            let empty_note = if source == SnapshotSource::Real && !memory_ok {
                "未读取到游戏内存\n请确认游戏版本与 AppSettings.toml 中的地址"
            } else if source == SnapshotSource::None {
                "等待游戏数据…"
            } else {
                "未识别的人形数据\n请等待战斗开始或在游戏中选择人形"
            };
            match page {
                Page::Overworld => {
                    self.draw_overworld_left(left_full, left_content, top_pad);
                    ui::draw_minimap(&self.art, right_full, right_content, self.snapshot.map_id, top_pad);
                }
                Page::BattleMain | Page::BattleMove => {
                    let left_data = SidebarData {
                        side: SidebarSide::Left,
                        page,
                        puppet: player,
                        enemy_style,
                        skills,
                        skill_mults: Some(self.skill_mults),
                        dex: &self.dex,
                        top_pad,
                        empty_note,
                    };
                    ui::draw_battle_sidebar(&self.art, left_full, left_content, &left_data);
                    let right_data = SidebarData {
                        side: SidebarSide::Right,
                        page,
                        puppet: enemy,
                        enemy_style,
                        skills,
                        skill_mults: Some(self.skill_mults),
                        dex: &self.dex,
                        top_pad,
                        empty_note,
                    };
                    ui::draw_battle_sidebar(&self.art, right_full, right_content, &right_data);
                }
            }
        }

        self.draw_docked_controls(left_rect.x, right_rect.x, side, page_y, show_tabs, is_demo);
    }
}

// ---------------------------------------------------------------------------
// --self-test / --screenshot helpers
// ---------------------------------------------------------------------------

struct TestStep {
    name: &'static str,
    passed: bool,
    detail: String,
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn write_test_json(path: &Path, steps: &[TestStep]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let mut s = String::from("{\n  \"version\": 1,\n  \"steps\": [\n");
    for (i, st) in steps.iter().enumerate() {
        s.push_str(&format!(
            "    {{\"step\": \"{}\", \"passed\": {}, \"detail\": \"{}\"}}{}\n",
            st.name,
            if st.passed { "true" } else { "false" },
            json_escape(&st.detail),
            if i + 1 < steps.len() { "," } else { "" }
        ));
    }
    s.push_str("  ]\n}\n");
    fs::write(path, s)
}

async fn render_frames(
    app: &mut App,
    n: usize,
    collected: &mut Vec<String>,
) -> (u32, u32, (usize, usize, usize)) {
    let mut max_tc = 0u32;
    let mut max_xc = 0u32;
    let mut stats = (0usize, 0usize, 0usize);
    for i in 0..n {
        app.update(false);
        app.draw_frame();
        let texts = ui::frame_texts();
        collected.extend(texts);
        max_tc = max_tc.max(ui::text_draw_count());
        max_xc = max_xc.max(ui::texture_draw_count());
        if i + 1 == n {
            // Read the frame that was just drawn, before swapping buffers.
            stats = analyze_screen();
        }
        next_frame().await;
    }
    (max_tc, max_xc, stats)
}

/// Runs the normal update/draw loop for at least `secs` wall-clock seconds
/// (used by self-test segments that wait for the background window poller).
async fn advance_seconds(app: &mut App, secs: f64, collected: &mut Vec<String>) {
    let start = get_time();
    let mut frames = 0usize;
    while get_time() - start < secs && frames < 900 {
        app.update(false);
        app.draw_frame();
        collected.extend(ui::frame_texts());
        next_frame().await;
        frames += 1;
    }
}

fn analyze_screen() -> (usize, usize, usize) {
    let img = get_screen_data();
    let bytes = &img.bytes;
    if bytes.len() < 4 {
        return (0, 0, 0);
    }
    let bg = (bytes[0], bytes[1], bytes[2]);
    let mut colors: HashSet<(u8, u8, u8)> = HashSet::new();
    let mut non_bg = 0usize;
    let mut sampled = 0usize;
    let stride = 4 * 4;
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        let (r, g, b) = (bytes[i], bytes[i + 1], bytes[i + 2]);
        colors.insert((r, g, b));
        sampled += 1;
        if (r, g, b) != bg {
            non_bg += 1;
        }
        i += stride;
    }
    (non_bg, colors.len(), sampled)
}

/// Pumps the normal update tick until the helper sits directly below
/// `game_hwnd` or the timeout expires. Used by --self-test to wait for
/// enforce_zorder() without depending on the render loop's frame timing.
fn wait_for_directly_below(app: &mut App, game_hwnd: isize, timeout_ms: u64) -> bool {
    let start = Instant::now();
    loop {
        app.update(false);
        if win::is_directly_below(app.own_hwnd, game_hwnd) {
            return true;
        }
        if start.elapsed().as_millis() as u64 >= timeout_ms {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
}

/// Saves the frame that is currently drawn (before `next_frame` swaps buffers).
/// get_screen_data returns OpenGL bottom-up rows, which export_png flips once.
fn save_screen_png(path: &Path) -> bool {
    let img = get_screen_data();
    if img.width == 0 || img.height == 0 {
        return false;
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    img.export_png(&path.to_string_lossy());
    true
}

async fn run_dump_pages(app: &mut App, dir: &str) {
    let out = Path::new(dir);
    let _ = fs::create_dir_all(out);
    app.user_settings_path = out.join("UserSettings.test.toml");
    app.user_settings = UserSettings::default();
    app.test_mode = true;
    app.record = false;
    app.ensure_window_setup(false);
    app.refresh_windows();
    app.art.ensure_map(1).await;
    app.last_ensured_map = Some(1);

    for _ in 0..6 {
        app.update(false);
        app.draw_frame();
        next_frame().await;
    }
    app.update(false);
    app.draw_frame();
    save_screen_png(&out.join("picker.png"));
    next_frame().await;

    // Settings page: default, then a sample adjusted preview.
    app.apply_action(UiAction::OpenSettings);
    for _ in 0..4 {
        app.update(false);
        app.draw_frame();
        next_frame().await;
    }
    app.update(false);
    app.draw_frame();
    save_screen_png(&out.join("settings.png"));
    next_frame().await;
    app.apply_action(UiAction::SettingStep(SettingField::OffsetX, 30));
    app.apply_action(UiAction::SettingStep(SettingField::OffsetY, -10));
    app.apply_action(UiAction::SettingStep(SettingField::GapLeft, 12));
    app.apply_action(UiAction::SettingStep(SettingField::GapRight, 8));
    app.apply_action(UiAction::SettingStep(SettingField::IndentTop, 10));
    for _ in 0..4 {
        app.update(false);
        app.draw_frame();
        next_frame().await;
    }
    app.update(false);
    app.draw_frame();
    save_screen_png(&out.join("settings_adjusted.png"));
    next_frame().await;
    app.apply_action(UiAction::ResetSettings);
    app.apply_action(UiAction::CloseSettings);
    for _ in 0..4 {
        app.update(false);
        app.draw_frame();
        next_frame().await;
    }

    if let Some(i) = app.windows.iter().position(|w| w.is_demo) {
        app.selected = Some(i);
    }
    app.apply_action(UiAction::BindSelected);
    if let Some(b) = app.bound.as_mut() {
        if let Some(d) = b.demo.as_mut() {
            d.rect = win::RectI {
                x: 160,
                y: 0,
                w: 960,
                h: 760,
            };
            d.set_stage(1);
        }
    }
    app.auto_follow = true;
    app.tick_content_now();
    app.follow_now(true);
    for _ in 0..6 {
        app.update(false);
        app.draw_frame();
        next_frame().await;
    }

    let shots: [(&str, usize); 3] = [
        ("battle_main.png", 1),
        ("battle_move.png", 2),
        ("overworld.png", 0),
    ];
    for (name, stage) in shots {
        if let Some(b) = app.bound.as_mut() {
            if let Some(d) = b.demo.as_mut() {
                d.set_stage(stage);
            }
        }
        app.tick_content_now();
        for _ in 0..4 {
            app.update(false);
            app.draw_frame();
            next_frame().await;
        }
        app.update(false);
        app.draw_frame();
        save_screen_png(&out.join(name));
        next_frame().await;
    }

    // Manual mode (auto-follow off): page tabs appear in the sidebar.
    app.apply_action(UiAction::ToggleDockFollow);
    if let Some(b) = app.bound.as_mut() {
        if let Some(d) = b.demo.as_mut() {
            d.set_stage(1);
        }
    }
    app.tick_content_now();
    app.page = Page::BattleMain;
    for _ in 0..4 {
        app.update(false);
        app.draw_frame();
        next_frame().await;
    }
    app.update(false);
    app.draw_frame();
    save_screen_png(&out.join("battle_main_manual.png"));
    next_frame().await;

    // Docked view with user sidebar indents applied (settings: 12/8/top 10).
    app.apply_action(UiAction::ToggleDockFollow); // back on
    app.apply_action(UiAction::SettingStep(SettingField::GapLeft, 12));
    app.apply_action(UiAction::SettingStep(SettingField::GapRight, 8));
    app.apply_action(UiAction::SettingStep(SettingField::IndentTop, 10));
    if let Some(b) = app.bound.as_mut() {
        if let Some(d) = b.demo.as_mut() {
            d.rect = win::RectI {
                x: 160,
                y: 20,
                w: 960,
                h: 760,
            };
            d.set_stage(2);
        }
    }
    app.tick_content_now();
    app.follow_now(true);
    for _ in 0..4 {
        app.update(false);
        app.draw_frame();
        next_frame().await;
    }
    app.update(false);
    app.draw_frame();
    save_screen_png(&out.join("battle_move_indented.png"));
    next_frame().await;
    app.apply_action(UiAction::ResetSettings);
    app.tick_content_now();
    app.follow_now(true);

    // Compact fallback layout for a wide / fullscreen game window.
    if let Some(b) = app.bound.as_mut() {
        if let Some(d) = b.demo.as_mut() {
            d.rect = win::RectI {
                x: 40,
                y: 60,
                w: 1600,
                h: 900,
            };
            d.set_stage(1);
        }
    }
    app.tick_content_now();
    app.follow_now(true);
    for _ in 0..4 {
        app.update(false);
        app.draw_frame();
        next_frame().await;
    }
    app.update(false);
    app.draw_frame();
    save_screen_png(&out.join("battle_compact.png"));
    next_frame().await;
}

/// Self-test for the launch-game feature: verifies executable discovery in a
/// chosen folder (including subfolders), then drives the real UI action
/// "启动游戏并自动绑定" which spawns a mock game process (this same exe with
/// --mock-game) from the chosen directory; the helper must detect its window
/// and auto-bind through the normal Binding::real path, follow it, and unbind
/// again when the game process closes.
async fn run_launch_flow_test(app: &mut App, collected: &mut Vec<String>) -> (bool, String) {
    let tmp_root = std::env::temp_dir().join(format!(
        "tpdp_launch_test_{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&tmp_root);
    let game_dir = tmp_root.join("game");
    let _ = fs::create_dir_all(&game_dir);
    let dummy1 = game_dir.join("sod_extended.exe");
    let dummy2 = game_dir.join("SoD-Extended-CN-Final.exe");
    let _ = fs::write(&dummy1, b"");
    let _ = fs::write(&dummy2, b"");
    let _ = fs::write(game_dir.join("readme.txt"), b"");
    let picked = game::resolve_game_exe(&game_dir);
    let resolve_ok = picked
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        == Some("SoD-Extended-CN-Final.exe");
    let nested_root = tmp_root.join("install");
    let nested = nested_root.join("4.0");
    let _ = fs::create_dir_all(&nested);
    let _ = fs::write(nested.join("幻想人形演舞-ユメノカケラ-.exe"), b"");
    let nested_ok = game::resolve_game_exe(&nested_root)
        .map(|p| p.starts_with(&nested))
        .unwrap_or(false);
    let _ = fs::remove_file(&dummy1);
    let _ = fs::remove_file(&dummy2);

    let cur = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => return (false, format!("无法获取当前程序路径：{}", e)),
    };
    let prev_dir = app.user_settings.game_dir.clone();
    let prev_exe = app.user_settings.game_exe.clone();
    let prev_follow = app.auto_follow;
    app.user_settings.game_dir = game_dir.to_string_lossy().to_string();
    app.user_settings.game_exe = cur.to_string_lossy().to_string();
    app.auto_follow = true;
    app.launch_extra_args = vec![
        "--mock-game".to_string(),
        "--title".to_string(),
        "TPDP Shard of Dreams 自检模拟游戏".to_string(),
        "--rect".to_string(),
        "160,20,960,760".to_string(),
    ];
    let t0 = Instant::now();
    app.apply_action(UiAction::LaunchGame);
    let spawned_pid = app.pending_launch.as_ref().map(|p| p.child_pid).unwrap_or(0);
    let mut bound_ok = false;
    let mut frames = 0usize;
    while t0.elapsed().as_secs_f64() < 8.0 && frames < 1200 {
        app.update(false);
        app.draw_frame();
        collected.extend(ui::frame_texts());
        next_frame().await;
        frames += 1;
        if app.mode == Mode::Docked
            && app
                .bound
                .as_ref()
                .map(|b| !b.is_demo && b.target.pid == spawned_pid)
                .unwrap_or(false)
        {
            bound_ok = true;
            break;
        }
        if app.pending_launch.is_none() && spawned_pid == 0 {
            break;
        }
        if app.pending_launch.is_none() && !bound_ok && t0.elapsed().as_secs_f64() > 4.0 {
            break;
        }
    }
    let pid_ok = spawned_pid != 0 && spawned_pid != win::current_pid();
    let mut follow_ok = false;
    let mut title_ok = false;
    let mut note_ok = false;
    let mut unbind_ok = false;
    let mut kill_ok = false;
    if bound_ok {
        let t1 = Instant::now();
        while t1.elapsed().as_secs_f64() < 0.4 {
            app.update(false);
            app.draw_frame();
            collected.extend(ui::frame_texts());
            next_frame().await;
        }
        let target_rect = app.bound.as_ref().map(|b| b.target.rect).unwrap_or_default();
        let expected =
            game::compute_layout(target_rect, &app.cfg, win::screen_size(), &app.user_settings)
                .rect;
        let actual = win::get_window_rect(app.own_hwnd);
        follow_ok = actual == Some(expected) && target_rect.w == 960 && target_rect.h == 760;
        title_ok = app
            .bound
            .as_ref()
            .map(|b| b.target.title.starts_with("TPDP Shard of Dreams"))
            .unwrap_or(false);
        note_ok = app.launch_note.contains("已启动并绑定");
        kill_ok = win::terminate_process(spawned_pid);
        let t2 = Instant::now();
        while t2.elapsed().as_secs_f64() < 3.0 {
            app.update(false);
            app.draw_frame();
            collected.extend(ui::frame_texts());
            next_frame().await;
            if app.mode == Mode::Picker && app.bound.is_none() {
                unbind_ok = true;
                break;
            }
        }
    } else if spawned_pid != 0 {
        let _ = win::terminate_process(spawned_pid);
    }
    app.launch_extra_args.clear();
    app.user_settings.game_dir = prev_dir;
    app.user_settings.game_exe = prev_exe;
    app.auto_follow = prev_follow;
    if app.mode != Mode::Picker || app.bound.is_some() {
        app.unbind("", StatusKind::Info);
    }
    let _ = fs::remove_dir_all(&tmp_root);
    let ok = resolve_ok
        && nested_ok
        && pid_ok
        && bound_ok
        && follow_ok
        && title_ok
        && note_ok
        && unbind_ok
        && kill_ok;
    let detail = format!(
        "启动游戏并自动绑定：目录识别主程序={}（优先 SoD-Extended-CN-Final.exe），子目录查找={}，选择目录→启动→PID={}，等待窗口后自动绑定={}，标题匹配={}，位置跟随={}，提示已绑定={}，关闭游戏后自动解除绑定={}，结束模拟进程={}",
        resolve_ok, nested_ok, spawned_pid, bound_ok, title_ok, follow_ok, note_ok, unbind_ok, kill_ok
    );
    (ok, detail)
}

async fn run_self_test(app: &mut App, path: &str) {
    app.test_mode = true;
    app.record = true;
    app.ensure_window_setup(false);
    app.refresh_windows();
    app.art.ensure_map(1).await;
    app.last_ensured_map = Some(1);

    // Keep the person's real Config/UserSettings.toml untouched: the self-test
    // writes settings to a temporary file and restores defaults in memory.
    let selftest_tmp = std::env::temp_dir().join(format!(
        "tpdp_selftest_{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&selftest_tmp);
    let _ = fs::create_dir_all(&selftest_tmp);
    let real_user_path = app.user_settings_path.clone();
    let real_user_settings = app.user_settings.clone();
    app.user_settings_path = selftest_tmp.join("UserSettings.toml");
    app.user_settings = UserSettings::default();

    let mut collected: Vec<String> = Vec::new();
    let mut max_tc = 0u32;
    let mut max_xc = 0u32;

    // Segment 0: normal startup picker screen.
    let (tc, xc, _stats) = render_frames(app, 24, &mut collected).await;
    max_tc = max_tc.max(tc);
    max_xc = max_xc.max(xc);

    // Segment 0b: settings page (position offsets + sidebar indents).
    app.apply_action(UiAction::OpenSettings);
    let settings_mode_ok = app.mode == Mode::Settings;
    let (tc, xc, _stats) = render_frames(app, 20, &mut collected).await;
    max_tc = max_tc.max(tc);
    max_xc = max_xc.max(xc);
    let mut settings_ui_ok = settings_mode_ok;
    app.apply_action(UiAction::SettingStep(SettingField::OffsetX, 25));
    settings_ui_ok &= app.user_settings.offset_x == 25;
    settings_ui_ok &= UserSettings::load(&app.user_settings_path).offset_x == 25;
    app.apply_action(UiAction::SettingStep(SettingField::OffsetY, -10));
    app.apply_action(UiAction::SettingStep(SettingField::GapLeft, 12));
    app.apply_action(UiAction::SettingStep(SettingField::GapRight, 6));
    app.apply_action(UiAction::SettingStep(SettingField::IndentTop, 8));
    settings_ui_ok &= app.user_settings.offset_y == -10
        && app.user_settings.gap_left == 12
        && app.user_settings.gap_right == 6
        && app.user_settings.indent_top == 8;
    settings_ui_ok &= game::sidebar_inset_pixels(true, &app.user_settings, 1.0) == (12.0, 8.0);
    settings_ui_ok &= game::sidebar_inset_pixels(false, &app.user_settings, 1.0) == (6.0, 8.0);
    app.apply_action(UiAction::ToggleCompactAuto);
    settings_ui_ok &= !app.user_settings.compact_auto;
    app.apply_action(UiAction::ResetSettings);
    settings_ui_ok &= app.user_settings.offset_x == 0
        && app.user_settings.offset_y == 0
        && app.user_settings.gap_left == 0
        && app.user_settings.gap_right == 0
        && app.user_settings.indent_top == 0
        && app.user_settings.compact_auto;
    app.apply_action(UiAction::CloseSettings);
    settings_ui_ok &= app.mode == Mode::Picker;
    let settings_saved = UserSettings::load(&app.user_settings_path) == app.user_settings;
    settings_ui_ok &= settings_saved;

    // ---- step: move (real Win32 window following + manual selection) ----
    let mut move_pass = true;
    let mut offset_ok = false;
    let mut reset_ok = false;

    // A) Real Win32 path: create a normal top-level window at 960x760, bind it
    // through the same binding/worker code players use, then move, resize,
    // toggle the auto-follow switch, and finally make it widescreen (compact
    // fallback). Every check measures our real HWND with GetWindowRect.
    let mut real_follow_ok = false;
    let mut real_resize_ok = false;
    let mut real_toggle_ok = false;
    let mut compact_ok = false;
    let mut no_focus_ok = false;
    let mut actual_text = String::new();
    let mock_rect_a = win::RectI { x: 160, y: 20, w: 960, h: 760 };
    let mock_rect_b = win::RectI { x: 280, y: 60, w: 960, h: 760 };
    let mock_rect_d = win::RectI { x: 100, y: 80, w: 1100, h: 820 };
    let mock_rect_c = win::RectI { x: 380, y: 80, w: 960, h: 760 };
    let mock_rect_e = win::RectI { x: 40, y: 60, w: 1600, h: 900 };
    let mock_result = win::spawn_mock_window("TPDP 自检模拟游戏窗口", mock_rect_a);
    if let Ok(mock) = &mock_result {
        let mock = *mock;
        let info = win::WindowInfo {
            hwnd: mock,
            title: "TPDP 自检模拟游戏窗口".to_string(),
            pid: win::current_pid(),
            exe: "自检模拟窗口".to_string(),
            rect: mock_rect_a,
            minimized: false,
            likely_game: true,
            is_demo: false,
        };
        app.bound = Some(Binding::real(&info, &app.cfg));
        app.mode = Mode::Docked;
        app.auto_follow = true;
        app.page = Page::Overworld;
        app.snapshot = GameSnapshot::default();
        app.prev_target_minimized = false;
        app.overlay_applied = None;
        app.overlay_target = None;
        app.zorder_mode = 0;
        app.compact_layout = false;
        app.place_on_bind();
        let _ = advance_seconds(app, 0.45, &mut collected).await;
        let expected_a = game::compute_layout(mock_rect_a, &app.cfg, win::screen_size(), &app.user_settings).rect;
        let actual_a = win::get_window_rect(app.own_hwnd);
        let render_a = (screen_width().round() as i32, screen_height().round() as i32);
        real_follow_ok = actual_a == Some(expected_a)
            && render_a == (expected_a.w, expected_a.h)
            && win::window_class_name(app.own_hwnd) == "MINIQUADAPP";
        let zorder_initial_ok = win::is_directly_below(app.own_hwnd, mock)
            || wait_for_directly_below(app, mock, 600);
        // Simulate another window slipping in between the game and the helper;
        // the update tick's z-order enforcement must restore the helper to the
        // layer directly below the game window.
        let mut zorder_broken = false;
        let mut zorder_refixed = false;
        let intruder_rect = win::RectI {
            x: 620,
            y: 220,
            w: 320,
            h: 220,
        };
        if let Ok(other) = win::spawn_mock_window("TPDP 自检其它窗口", intruder_rect) {
            win::place_after(other, mock); // other sits between game and helper
            zorder_broken = !win::is_directly_below(app.own_hwnd, mock);
            if !zorder_broken {
                // The OS occasionally ignores the cross-thread insertion for a
                // freshly created window. Break the layer explicitly by raising
                // the helper above the game; the next update tick must still
                // restore it to the layer directly below the game window.
                if let Some(r) = actual_a {
                    win::set_window_rect(app.own_hwnd, r, win::HWND_TOP, true);
                    zorder_broken = !win::is_directly_below(app.own_hwnd, mock);
                }
            }
            zorder_refixed = wait_for_directly_below(app, mock, 1200);
            win::destroy_mock_window(other);
        } else if actual_a.is_some() {
            win::set_window_rect(app.own_hwnd, actual_a.unwrap(), win::HWND_TOP, true);
            zorder_broken = !win::is_directly_below(app.own_hwnd, mock);
            zorder_refixed = wait_for_directly_below(app, mock, 1200);
        }
        no_focus_ok = win::has_noactivate(app.own_hwnd)
            && win::foreground_window() != app.own_hwnd;

        win::move_mock_window(mock, mock_rect_b);
        let _ = advance_seconds(app, 0.45, &mut collected).await;
        let expected_b = game::compute_layout(mock_rect_b, &app.cfg, win::screen_size(), &app.user_settings).rect;
        let actual_b = win::get_window_rect(app.own_hwnd);
        real_follow_ok &= actual_b == Some(expected_b) && actual_b != actual_a;

        win::move_mock_window(mock, mock_rect_d);
        let _ = advance_seconds(app, 0.45, &mut collected).await;
        let expected_d = game::compute_layout(mock_rect_d, &app.cfg, win::screen_size(), &app.user_settings).rect;
        let actual_d = win::get_window_rect(app.own_hwnd);
        let render_d = (screen_width().round() as i32, screen_height().round() as i32);
        real_resize_ok = actual_d == Some(expected_d)
            && render_d == (expected_d.w, expected_d.h)
            && expected_d.w != expected_a.w
            && expected_d.w == 1386
            && expected_d.h == 820;

        app.apply_action(UiAction::ToggleDockFollow); // -> off
        win::move_mock_window(mock, mock_rect_c);
        let _ = advance_seconds(app, 0.45, &mut collected).await;
        let actual_off = win::get_window_rect(app.own_hwnd);
        let stayed = actual_off == Some(expected_d);
        app.apply_action(UiAction::ToggleDockFollow); // -> on
        let _ = advance_seconds(app, 0.45, &mut collected).await;
        let expected_c = game::compute_layout(mock_rect_c, &app.cfg, win::screen_size(), &app.user_settings).rect;
        let actual_c = win::get_window_rect(app.own_hwnd);
        real_toggle_ok = app.auto_follow
            && stayed
            && actual_c == Some(expected_c)
            && actual_c != Some(expected_d);

        // User position-offset settings move the helper on top of follow.
        app.apply_action(UiAction::SettingStep(SettingField::OffsetX, 20));
        app.apply_action(UiAction::SettingStep(SettingField::OffsetY, -10));
        let _ = advance_seconds(app, 0.35, &mut collected).await;
        let expected_c2 = game::compute_layout(
            mock_rect_c,
            &app.cfg,
            win::screen_size(),
            &app.user_settings,
        )
        .rect;
        let actual_c2 = win::get_window_rect(app.own_hwnd);
        offset_ok = expected_c2.x == expected_c.x + 20
            && expected_c2.y == expected_c.y - 10
            && actual_c2 == Some(expected_c2);
        app.apply_action(UiAction::ResetSettings);
        let _ = advance_seconds(app, 0.35, &mut collected).await;
        let actual_c3 = win::get_window_rect(app.own_hwnd);
        reset_ok = actual_c3 == Some(expected_c);

        win::move_mock_window(mock, mock_rect_e);
        let _ = advance_seconds(app, 0.45, &mut collected).await;
        let expected_e = game::compute_layout(mock_rect_e, &app.cfg, win::screen_size(), &app.user_settings);
        let actual_e = win::get_window_rect(app.own_hwnd);
        let render_e = (screen_width().round() as i32, screen_height().round() as i32);
        compact_ok = expected_e.compact
            && app.compact_layout
            && actual_e == Some(expected_e.rect)
            && render_e == (expected_e.rect.w, expected_e.rect.h)
            && actual_e != Some(expected_c);

        actual_text = format!(
            "真实 Win32 窗口自检：960×760@(160,20)→实测({},{},{}×{})（渲染 {}×{}，窗口类={}），移动→({},{})，改尺寸 1100×820→助手 {}×{}（期望 {}×{}，渲染 {}×{}），关闭开关后停在 ({},{})，重开后跟随到 ({},{})，宽屏 1600×900→紧凑侧栏 {}×{}（渲染 {}×{}，紧凑={}），不抢焦点={}",
            actual_a.map(|r| r.x).unwrap_or(-1),
            actual_a.map(|r| r.y).unwrap_or(-1),
            actual_a.map(|r| r.w).unwrap_or(-1),
            actual_a.map(|r| r.h).unwrap_or(-1),
            render_a.0,
            render_a.1,
            win::window_class_name(app.own_hwnd),
            actual_b.map(|r| r.x).unwrap_or(-1),
            actual_b.map(|r| r.y).unwrap_or(-1),
            actual_d.map(|r| r.w).unwrap_or(-1),
            actual_d.map(|r| r.h).unwrap_or(-1),
            expected_d.w,
            expected_d.h,
            render_d.0,
            render_d.1,
            actual_off.map(|r| r.x).unwrap_or(-1),
            actual_off.map(|r| r.y).unwrap_or(-1),
            actual_c.map(|r| r.x).unwrap_or(-1),
            actual_c.map(|r| r.y).unwrap_or(-1),
            actual_e.map(|r| r.w).unwrap_or(-1),
            actual_e.map(|r| r.h).unwrap_or(-1),
            render_e.0,
            render_e.1,
            app.compact_layout,
            no_focus_ok
        );
        actual_text.push_str(&format!(
            "；固定在游戏窗口下一层：初始={}，插入其它窗口后已打断={}，自动重新固定={}",
            zorder_initial_ok,
            zorder_broken,
            zorder_refixed,
        ));
        actual_text.push_str(&format!(
            "；位置设置：水平+20/垂直-10 后助手同步偏移={}，恢复默认后回到原位={}",
            offset_ok, reset_ok
        ));
        app.unbind("", StatusKind::Info);
        win::destroy_mock_window(mock);
        move_pass &= real_follow_ok
            && real_resize_ok
            && real_toggle_ok
            && compact_ok
            && no_focus_ok
            && zorder_initial_ok
            && zorder_broken
            && zorder_refixed
            && offset_ok
            && reset_ok;
    } else {
        move_pass = false;
        actual_text = format!(
            "真实 Win32 窗口自检：无法创建模拟目标窗口（{}）",
            mock_result.err().unwrap_or_default()
        );
    }

    // A2) Launch-game flow: choose folder -> launch -> auto-bind.
    let (launch_ok, launch_detail) = run_launch_flow_test(app, &mut collected).await;

    // B) Manual selection UI + demo binding geometry (same rules as before).
    app.auto_follow = true;
    app.refresh_windows();
    let demo_idx = app.windows.iter().position(|w| w.is_demo).unwrap_or(usize::MAX);
    if demo_idx == usize::MAX {
        move_pass = false;
    }
    let before_sel = app.selected;
    if demo_idx != usize::MAX {
        app.apply_action(UiAction::SelectRow(demo_idx));
    }
    let sel_changed = before_sel != app.selected;
    move_pass &= sel_changed;
    app.apply_action(UiAction::BindSelected);
    let bound_demo = app.mode == Mode::Docked
        && app.bound.as_ref().map(|b| b.is_demo).unwrap_or(false);
    move_pass &= bound_demo;

    let rect_a = win::RectI { x: 160, y: 20, w: 960, h: 760 };
    let rect_b = win::RectI { x: 280, y: 60, w: 960, h: 760 };
    let rect_c = win::RectI { x: 380, y: 80, w: 960, h: 760 };
    if let Some(b) = app.bound.as_mut() {
        if let Some(d) = b.demo.as_mut() {
            d.rect = rect_a;
            d.set_stage(1);
        }
    }
    app.auto_follow = true;
    app.tick_content_now();
    app.follow_now(true);
    let expected_a = game::compute_overlay_rect(rect_a, &app.cfg, &app.user_settings);
    let overlay_a = app.overlay_target;
    let geom_ok = overlay_a == Some(expected_a)
        && expected_a.x == 0
        && expected_a.y == 20
        && expected_a.w == 1280
        && expected_a.h == 760;
    move_pass &= geom_ok;

    if let Some(b) = app.bound.as_mut() {
        if let Some(d) = b.demo.as_mut() {
            d.rect = rect_b;
        }
    }
    app.follow_now(true);
    let expected_b = game::compute_overlay_rect(rect_b, &app.cfg, &app.user_settings);
    let overlay_b = app.overlay_target;
    let dx = expected_b.x - expected_a.x;
    let dy = expected_b.y - expected_a.y;
    let moved_ok = overlay_b == Some(expected_b) && overlay_b != overlay_a && dx == 120 && dy == 40;
    move_pass &= moved_ok;

    app.apply_action(UiAction::ToggleDockFollow); // -> off
    let toggled_off = !app.auto_follow;
    if let Some(b) = app.bound.as_mut() {
        if let Some(d) = b.demo.as_mut() {
            d.rect = rect_c;
        }
    }
    app.follow_now(true);
    let stayed_ok = app.overlay_target == overlay_b;
    move_pass &= toggled_off && stayed_ok;

    app.apply_action(UiAction::ToggleDockFollow); // -> on
    app.follow_now(true);
    let expected_c = game::compute_overlay_rect(rect_c, &app.cfg, &app.user_settings);
    let overlay_c = app.overlay_target;
    let resumed_ok = app.auto_follow && overlay_c == Some(expected_c);
    move_pass &= resumed_ok;
    move_pass &= settings_ui_ok;

    let move_detail = format!(
        "{}。在窗口列表中选中并绑定“演示窗口”（选中变化：{}；已绑定演示：{}）：自动跟随开启时，目标 (160,20,960×760) → 助手位置 ({}, {}, {}×{})，目标移到 (280,60) 后助手同步到 ({}, {})，位移 (+{}, +{})；关闭开关后目标移到 (380,80) 助手不再跟随（保持 {}），重新开启后恢复跟随到 ({}, {})。",
        actual_text,
        sel_changed, bound_demo,
        expected_a.x, expected_a.y, expected_a.w, expected_a.h,
        expected_b.x, expected_b.y, dx, dy,
        overlay_b.map(|r| format!("({},{})", r.x, r.y)).unwrap_or_else(|| "无".to_string()),
        expected_c.x, expected_c.y
    ) + &format!(
        "设置页（位置/缩进）：打开设置页={}，调整偏移与缩进并自动保存={}，缩进像素生效={}，紧凑侧栏开关={}，恢复默认={}，保存并返回选择界面={}。",
        settings_mode_ok,
        settings_ui_ok,
        settings_ui_ok,
        settings_ui_ok,
        settings_ui_ok,
        settings_ui_ok
    );
    if move_pass {
        // keep states for next screens
    }

    // Segment 1: docked battle panel (stage 1).
    if let Some(b) = app.bound.as_mut() {
        if let Some(d) = b.demo.as_mut() {
            d.set_stage(1);
        }
    }
    app.tick_content_now();
    app.follow_now(true);
    let (tc, xc, _stats) = render_frames(app, 24, &mut collected).await;
    max_tc = max_tc.max(tc);
    max_xc = max_xc.max(xc);

    // ---- step: act (page switching + memory decoding + real Win32 read) ----
    let mut act_pass = true;
    act_pass &= launch_ok;
    let set_stage = |app: &mut App, stage: usize| {
        if let Some(b) = app.bound.as_mut() {
            if let Some(d) = b.demo.as_mut() {
                d.set_stage(stage);
            }
        }
        app.tick_content_now();
    };

    set_stage(app, 0);
    let page_overworld = app.page == Page::Overworld;
    let map_ok = app.snapshot.map_id == 1;
    set_stage(app, 1);
    let page_main = app.page == Page::BattleMain;
    let player_ok = app
        .dex
        .resolve(app.snapshot.player_id, app.snapshot.player_style)
        .map(|(p, s)| {
            p.name == "Reimu"
                && s.name.eq_ignore_ascii_case("NORMAL")
                && s.type1 == Element::Void
                && s.type2 == Some(Element::Illusion)
        })
        .unwrap_or(false);
    let enemy_ok = app
        .dex
        .resolve(app.snapshot.enemy_id, app.snapshot.enemy_style)
        .map(|(p, s)| {
            p.name == "Marisa"
                && s.type1 == Element::Light
                && s.type2 == Some(Element::Electric)
        })
        .unwrap_or(false);
    set_stage(app, 2);
    let page_move = app.page == Page::BattleMove;

    let enemy_style_opt = app
        .dex
        .resolve(app.snapshot.enemy_id, app.snapshot.enemy_style)
        .map(|(_, s)| s);
    let mults: Vec<Option<f64>> = (0..4)
        .map(|i| {
            let sk = app.dex.skill(app.snapshot.skills[i]);
            skill_multiplier(sk, enemy_style_opt)
        })
        .collect();
    let expected_mults = [Some(2.0), Some(0.25), Some(0.5), Some(1.0)];
    let mult_ok = mults.len() == 4
        && mults
            .iter()
            .zip(expected_mults.iter())
            .all(|(a, b)| match (a, b) {
                (Some(x), Some(y)) => (x - y).abs() < 1e-9,
                _ => false,
            });
    act_pass &= page_overworld && map_ok && page_main && player_ok && enemy_ok && page_move && mult_ok;

    // Rapid battle-state switching must keep the UI loop responsive (this is
    // what the old synchronous Win32/ReadProcessMemory loop used to stall on).
    let t_switch = Instant::now();
    let mut switch_ok_count = 0usize;
    for k in 0..90usize {
        set_stage(app, k % 3);
        let want = match k % 3 {
            0 => Page::Overworld,
            1 => Page::BattleMain,
            _ => Page::BattleMove,
        };
        if app.page == want {
            switch_ok_count += 1;
        }
    }
    let switch_ms = t_switch.elapsed().as_secs_f64() * 1000.0;
    let switch_ok = switch_ok_count == 90 && switch_ms < 1000.0;
    act_pass &= switch_ok;

    let mem_test = game::self_memory_read_test();
    act_pass &= mem_test.is_ok();

    let skill_names: Vec<String> = (0..4)
        .map(|i| {
            let name = app
                .dex
                .skill(app.snapshot.skills[i])
                .map(|s| s.name.clone())
                .unwrap_or_else(|| "?".to_string());
            format!("{}{}", name, multiplier_label(mults[i]))
        })
        .collect();
    let mem_line = match &mem_test {
        Ok(buf) => format!("Win32 ReadProcessMemory 自测读取哨兵 {:02X?} 成功", buf),
        Err(e) => format!("Win32 ReadProcessMemory 自测失败：{}", e),
    };
    let act_detail = format!(
        "页面自动切换 野外→战斗→技能：{} / {} / {}（地图编号 {}）；我方 {}（{}），敌方 {}（{}）；四个技能倍率：{}；连续切换战斗状态 90 次成功 {} 次、耗时 {:.1} ms（界面未阻塞）；{}。",
        page_overworld, page_main, page_move, app.snapshot.map_id,
        if player_ok { "Reimu 通常（无/幻）" } else { "未识别" },
        app.snapshot.player_id,
        if enemy_ok { "Marisa 通常（光/雷）" } else { "未识别" },
        app.snapshot.enemy_id,
        skill_names.join("、"),
        switch_ok_count, switch_ms,
        mem_line
    ) + &format!(" {}", launch_detail);

    // Segment 2: docked skill multiplier panel.
    let (tc, xc, _stats) = render_frames(app, 24, &mut collected).await;
    max_tc = max_tc.max(tc);
    max_xc = max_xc.max(xc);

    // Segment 3: docked overworld minimap.
    set_stage(app, 0);
    let (tc, xc, _stats) = render_frames(app, 24, &mut collected).await;
    max_tc = max_tc.max(tc);
    max_xc = max_xc.max(xc);

    // Segment 4: auto-follow off -> manual page tabs visible.
    app.apply_action(UiAction::ToggleDockFollow); // off
    app.page = Page::BattleMain;
    let (tc, xc, stats_last) = render_frames(app, 24, &mut collected).await;
    max_tc = max_tc.max(tc);
    max_xc = max_xc.max(xc);

    // ---- step: hud (Chinese HUD actually drawn on screen) ----
    let (non_bg, distinct, sampled) = stats_last;
    let required: &[(&str, &str)] = &[
        ("TPDP 战斗助手", "标题"),
        ("从工具启动游戏", "从工具启动游戏"),
        ("选择游戏目录", "选择游戏目录按钮"),
        ("启动游戏并自动绑定", "启动游戏并自动绑定按钮"),
        ("手动匹配游戏窗口", "手动匹配说明"),
        ("绑定所选窗口", "绑定按钮"),
        ("自动跟随游戏开关", "自动跟随开关"),
        ("界面预览", "界面预览"),
        ("位置与缩进设置", "设置页标题"),
        ("窗口位置调整", "位置调整选项"),
        ("侧栏内容缩进", "侧栏缩进选项"),
        ("实时预览", "设置页实时预览"),
        ("恢复默认", "恢复默认按钮"),
        ("弱（×2）", "弱点标签"),
        ("抵抗（×0.5）", "抵抗标签"),
        ("免疫（×0）", "免疫标签"),
        ("生命", "能力值 生命"),
        ("集弹", "能力值 集弹"),
        ("集防", "能力值 集防"),
        ("散弹", "能力值 散弹"),
        ("散防", "能力值 散防"),
        ("速度", "能力值 速度"),
        ("技能1", "技能1 倍率"),
        ("技能2", "技能2 倍率"),
        ("技能3", "技能3 倍率"),
        ("技能4", "技能4 倍率"),
        ("×2 克制", "×2 克制说明"),
        ("当前地图编号", "野外地图编号"),
        ("跟随:关", "关闭状态按钮"),
    ];
    let mut missing: Vec<&str> = Vec::new();
    for (needle, label) in required {
        if !collected.iter().any(|t| t.contains(needle)) {
            missing.push(label);
        }
    }
    let total_texts = collected.len();
    let pixel_ok = sampled > 0 && non_bg * 100 >= sampled * 5 && distinct >= 20;
    let counts_ok = total_texts >= 120 && max_tc >= 25 && max_xc >= 10;
    let hud_pass = missing.is_empty() && pixel_ok && counts_ok;
    let pct = if sampled > 0 { non_bg * 100 / sampled } else { 0 };
    let hud_detail = format!(
        "已绘制中文标题、手动匹配窗口列表、自动跟随开关、野外地图、战斗属性/弱点/能力值面板与技能倍率图标；累计记录中文文本 {} 条，单帧最多文字 {} 条 / 图片 {} 张；画面采样 {} 像素中非底色 {}（{}%），颜色 {} 种；缺失项：{}。",
        total_texts, max_tc, max_xc, sampled, non_bg, pct, distinct,
        if missing.is_empty() { "无".to_string() } else { missing.join("、") }
    );

    let steps = vec![
        TestStep {
            name: "move",
            passed: move_pass,
            detail: move_detail,
        },
        TestStep {
            name: "act",
            passed: act_pass,
            detail: act_detail,
        },
        TestStep {
            name: "hud",
            passed: hud_pass,
            detail: hud_detail,
        },
    ];
    let _ = write_test_json(Path::new(path), &steps);

    // Restore the person's settings path/values and remove the temp file.
    app.user_settings_path = real_user_path;
    app.user_settings = real_user_settings;
    let _ = fs::remove_dir_all(&selftest_tmp);
}

// ---------------------------------------------------------------------------

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().skip(1).any(|a| a == "--mock-game") {
        // Stand-alone mock game process used only by --self-test for the
        // launch-game flow: a plain Win32 window, no macroquad.
        let mut title = "TPDP Shard of Dreams 自检模拟游戏".to_string();
        let mut rect = win::RectI {
            x: 160,
            y: 20,
            w: 960,
            h: 760,
        };
        let mut i = 1;
        while i < args.len() {
            if args[i] == "--title" && i + 1 < args.len() {
                title = args[i + 1].clone();
                i += 2;
            } else if args[i] == "--rect" && i + 1 < args.len() {
                let parts: Vec<i32> = args[i + 1]
                    .split(',')
                    .filter_map(|s| s.trim().parse::<i32>().ok())
                    .collect();
                if parts.len() == 4 {
                    rect = win::RectI {
                        x: parts[0],
                        y: parts[1],
                        w: parts[2],
                        h: parts[3],
                    };
                }
                i += 2;
            } else {
                i += 1;
            }
        }
        win::run_mock_game_process(&title, rect);
    }
    macroquad::Window::from_config(window_conf(), amain());
}

async fn amain() {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot: Option<String> = None;
    let mut selftest: Option<String> = None;
    let mut dump_pages: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            screenshot = Some(args[i + 1].clone());
            i += 2;
        } else if args[i] == "--self-test" && i + 1 < args.len() {
            selftest = Some(args[i + 1].clone());
            i += 2;
        } else if args[i] == "--dump-pages" && i + 1 < args.len() {
            dump_pages = Some(args[i + 1].clone());
            i += 2;
        } else {
            i += 1;
        }
    }

    let root = find_asset_root();
    let art = Art::load(root.clone()).await;
    let cfg = Settings::load(&root.join("Config/AppSettings.toml"));
    let (dex, load_error) = match Dex::load(&root.join("Config")) {
        Ok(d) => (d, None),
        Err(e) => (Dex::default(), Some(e)),
    };
    let user_settings_path = root.join("Config/UserSettings.toml");
    let user_settings = UserSettings::load(&user_settings_path);
    let mut app = App::new(
        root,
        art,
        cfg,
        user_settings,
        user_settings_path,
        dex,
        load_error,
        screenshot.is_some(),
    );

    if let Some(ref path) = selftest {
        run_self_test(&mut app, path).await;
        std::process::exit(0);
    }
    if let Some(ref dir) = dump_pages {
        run_dump_pages(&mut app, dir).await;
        std::process::exit(0);
    }

    let mut frames: u32 = 0;
    loop {
        app.update(true);
        let needed = app.needed_map_id();
        if app.last_ensured_map != Some(needed) {
            app.last_ensured_map = Some(needed);
            app.art.ensure_map(needed).await;
        }
        app.draw_frame();
        frames += 1;
        if let Some(ref path) = screenshot {
            if frames >= 120 {
                save_screen_png(Path::new(path));
                break;
            }
        }
        next_frame().await;
        if app.exit_requested {
            break;
        }
    }
}
