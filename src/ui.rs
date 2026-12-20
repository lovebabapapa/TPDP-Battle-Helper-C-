//! Drawing helpers and the original-style sidebars (rebuilt for a Chinese UI).

use macroquad::prelude::*;
use macroquad::text::{measure_text, TextDimensions, TextParams};
use macroquad::texture::FilterMode;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::data::{
    map_id_text, multiplier_icon_key, multiplier_label, skill_multipliers_if_valid, stat_bar_rgb,
    stat_normalised, Dex, Element, PuppetEntry, StyleEntry, STAT_DENOM_FATK, STAT_DENOM_FDEF,
    STAT_DENOM_HP, STAT_DENOM_SATK, STAT_DENOM_SDEF, STAT_DENOM_SPD,
};
use crate::game::Page;

// ---------------------------------------------------------------------------
// Recording (used by --self-test to verify that the HUD is really drawn)
// ---------------------------------------------------------------------------

thread_local! {
    static REC: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static RECORD_ON: Cell<bool> = const { Cell::new(false) };
    static TEXT_DRAWS: Cell<u32> = const { Cell::new(0) };
    static TEX_DRAWS: Cell<u32> = const { Cell::new(0) };
}

pub fn begin_frame(record: bool) {
    RECORD_ON.with(|c| c.set(record));
    REC.with(|r| r.borrow_mut().clear());
    TEXT_DRAWS.with(|c| c.set(0));
    TEX_DRAWS.with(|c| c.set(0));
}

fn record_text(s: &str) {
    if RECORD_ON.with(|c| c.get()) {
        REC.with(|r| r.borrow_mut().push(s.to_string()));
    }
}

pub fn frame_texts() -> Vec<String> {
    REC.with(|r| r.borrow().clone())
}

pub fn text_draw_count() -> u32 {
    TEXT_DRAWS.with(|c| c.get())
}

pub fn texture_draw_count() -> u32 {
    TEX_DRAWS.with(|c| c.get())
}

// ---------------------------------------------------------------------------
// Colors
// ---------------------------------------------------------------------------

pub fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

pub fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}

pub const C_INK: Color = Color::new(0.086, 0.212, 0.353, 1.0); // #16365a
pub const C_MUTED: Color = Color::new(0.42, 0.52, 0.62, 1.0);
pub const C_PRIMARY: Color = Color::new(0.17, 0.49, 0.91, 1.0); // #2b7de9
pub const C_CARD: Color = Color::new(1.0, 1.0, 1.0, 1.0);
pub const C_BORDER: Color = Color::new(0.81, 0.89, 0.97, 1.0);
pub const C_GOOD: Color = Color::new(0.18, 0.64, 0.31, 1.0);
pub const C_WARN: Color = Color::new(0.86, 0.55, 0.10, 1.0);
pub const C_BAD: Color = Color::new(0.85, 0.24, 0.24, 1.0);

// ---------------------------------------------------------------------------
// Art (font + textures)
// ---------------------------------------------------------------------------

pub struct Art {
    pub root: PathBuf,
    pub font: Option<Font>,
    pub type_tex: HashMap<Element, Texture2D>,
    pub eff_tex: HashMap<String, Texture2D>,
    pub bg: Option<Texture2D>,
    pub map_unknown: Option<Texture2D>,
    pub maps: HashMap<u16, Option<Texture2D>>,
    pub map_dir: PathBuf,
}

async fn load_tex(path: &Path) -> Option<Texture2D> {
    if !path.exists() {
        return None;
    }
    match load_texture(&path.to_string_lossy()).await {
        Ok(t) => {
            t.set_filter(FilterMode::Nearest);
            Some(t)
        }
        Err(_) => None,
    }
}

async fn load_cjk_font(root: &Path) -> Option<Font> {
    let mut candidates: Vec<PathBuf> = vec![
        PathBuf::from("C:/Windows/Fonts/simhei.ttf"),
        PathBuf::from("C:/Windows/Fonts/simfang.ttf"),
        PathBuf::from("C:/Windows/Fonts/simkai.ttf"),
        PathBuf::from("C:/Windows/Fonts/msyh.ttc"),
        PathBuf::from("C:/Windows/Fonts/simsun.ttc"),
    ];
    candidates.push(root.join("Resources/Fonts/simhei.ttf"));
    candidates.push(root.join("Resources/Fonts/font.ttf"));
    for c in candidates {
        if !c.exists() {
            continue;
        }
        let s = c.to_string_lossy().to_string();
        if let Ok(f) = load_ttf_font(&s).await {
            return Some(f);
        }
    }
    None
}

impl Art {
    pub async fn load(root: PathBuf) -> Art {
        let font = load_cjk_font(&root).await;
        let mut type_tex = HashMap::new();
        for el in Element::all().iter().copied() {
            let p = root.join(format!("Resources/Types/type_{}.png", el.key()));
            if let Some(t) = load_tex(&p).await {
                type_tex.insert(el, t);
            }
        }
        let mut eff_tex = HashMap::new();
        for key in ["blank", "x0", "x0.25", "x0.5", "x1", "x2", "x4"] {
            for side in ["left", "right"] {
                let name = format!("{}_{}", key, side);
                let p = root.join(format!("Resources/Effectiveness/{}.png", name));
                if let Some(t) = load_tex(&p).await {
                    eff_tex.insert(name, t);
                }
            }
        }
        let bg = load_tex(&root.join("Resources/UI/background_blue.png")).await;
        let map_unknown = load_tex(&root.join("Resources/UI/map_unknown.png")).await;
        let map_dir = root.join("Content/Map");
        Art {
            root,
            font,
            type_tex,
            eff_tex,
            bg,
            map_unknown,
            maps: HashMap::new(),
            map_dir,
        }
    }

    pub async fn ensure_map(&mut self, map_id: u16) -> bool {
        if self.maps.contains_key(&map_id) {
            return self.maps.get(&map_id).and_then(|o| o.as_ref()).is_some();
        }
        let name = format!("Map{}.png", map_id_text(map_id));
        let path = self.map_dir.join(&name);
        let tex = load_tex(&path).await;
        let ok = tex.is_some();
        self.maps.insert(map_id, tex);
        ok
    }

    pub fn type_texture(&self, el: Element) -> Option<&Texture2D> {
        self.type_tex.get(&el)
    }

    pub fn eff_texture(&self, key: &str) -> Option<&Texture2D> {
        self.eff_tex.get(key)
    }

    pub fn map_texture(&self, map_id: u16) -> Option<&Texture2D> {
        self.maps
            .get(&map_id)
            .and_then(|o| o.as_ref())
            .or(self.map_unknown.as_ref())
    }
}

// ---------------------------------------------------------------------------
// Text helpers
// ---------------------------------------------------------------------------

pub fn text(art: &Art, s: &str, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    record_text(s);
    TEXT_DRAWS.with(|c| c.set(c.get() + 1));
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font: art.font.as_ref(),
            font_size: size.max(1.0) as u16,
            color,
            ..Default::default()
        },
    )
}

pub fn measure(art: &Art, s: &str, size: f32) -> TextDimensions {
    measure_text(s, art.font.as_ref(), size.max(1.0) as u16, 1.0)
}

pub fn text_width(art: &Art, s: &str, size: f32) -> f32 {
    measure(art, s, size).width
}

pub fn text_center(art: &Art, s: &str, cx: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    let w = text_width(art, s, size);
    text(art, s, cx - w * 0.5, y, size, color)
}

pub fn text_right(art: &Art, s: &str, right: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    let w = text_width(art, s, size);
    text(art, s, right - w, y, size, color)
}

pub fn truncate(art: &Art, s: &str, max_w: f32, size: f32) -> String {
    if text_width(art, s, size) <= max_w {
        return s.to_string();
    }
    let ell = "…";
    let ell_w = text_width(art, ell, size);
    let mut out = String::new();
    let mut w = 0.0;
    for ch in s.chars() {
        let cw = text_width(art, &ch.to_string(), size);
        if w + cw + ell_w > max_w {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push_str(ell);
    out
}

/// Character-level wrapping that works for Chinese text too.
pub fn wrap_lines(art: &Art, s: &str, max_w: f32, size: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for raw in s.split('\n') {
        if raw.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut line = String::new();
        let mut w = 0.0;
        for ch in raw.chars() {
            let cw = text_width(art, &ch.to_string(), size);
            if w + cw > max_w && !line.is_empty() {
                lines.push(line);
                line = String::new();
                w = 0.0;
            }
            line.push(ch);
            w += cw;
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}

/// Draws wrapped text and returns the y coordinate after the last line.
pub fn text_wrapped(
    art: &Art,
    s: &str,
    x: f32,
    y: f32,
    max_w: f32,
    size: f32,
    line_h: f32,
    color: Color,
) -> f32 {
    let mut cy = y;
    for line in wrap_lines(art, s, max_w, size) {
        text(art, &line, x, cy, size, color);
        cy += line_h;
    }
    cy
}

// ---------------------------------------------------------------------------
// Shape helpers
// ---------------------------------------------------------------------------

pub fn fill_round_rect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if r < 0.5 {
        draw_rectangle(x, y, w, h, color);
        return;
    }
    draw_rectangle(x + r, y, w - 2.0 * r, h, color);
    draw_rectangle(x, y + r, w, h - 2.0 * r, color);
    draw_circle(x + r, y + r, r, color);
    draw_circle(x + w - r, y + r, r, color);
    draw_circle(x + r, y + h - r, r, color);
    draw_circle(x + w - r, y + h - r, r, color);
}

/// Filled rounded panel with a border of thickness `border`.
pub fn round_panel(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    fill: Color,
    border: Color,
    thickness: f32,
) {
    if thickness > 0.0 {
        fill_round_rect(x, y, w, h, r, border);
        fill_round_rect(
            x + thickness,
            y + thickness,
            w - thickness * 2.0,
            h - thickness * 2.0,
            (r - thickness).max(0.0),
            fill,
        );
    } else {
        fill_round_rect(x, y, w, h, r, fill);
    }
}

pub fn shadow_rect(x: f32, y: f32, w: f32, h: f32, r: f32, alpha: f32) {
    fill_round_rect(x, y, w, h, r, rgba(20, 50, 90, alpha));
}

pub fn draw_tex(tex: &Texture2D, x: f32, y: f32, w: f32, h: f32, color: Color) {
    TEX_DRAWS.with(|c| c.set(c.get() + 1));
    draw_texture_ex(
        tex,
        x,
        y,
        color,
        DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            ..Default::default()
        },
    );
}

/// Draws the original 64x64 blue-striped background image tiled over a rect.
pub fn tile_bg(art: &Art, x: f32, y: f32, w: f32, h: f32) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    if let Some(bg) = art.bg.as_ref() {
        let tile = 64.0;
        let mut yy = y;
        while yy < y + h - 0.01 {
            let dh = (y + h - yy).min(tile);
            let mut xx = x;
            while xx < x + w - 0.01 {
                let dw = (x + w - xx).min(tile);
                draw_tex(bg, xx, yy, dw, dh, WHITE);
                xx += tile;
            }
            yy += tile;
        }
    } else {
        // Procedural fallback with the same pale blue stripes.
        let mut yy = y;
        let mut i = 0;
        while yy < y + h {
            let color = if i % 2 == 0 {
                rgb(226, 240, 255)
            } else {
                rgb(206, 228, 252)
            };
            draw_rectangle(x, yy, w, (y + h - yy).min(8.0), color);
            yy += 8.0;
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Sidebar content (original PageBattleMain / PageBattleMove rules)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SidebarSide {
    Left,
    Right,
}

pub struct SidebarData<'a> {
    pub side: SidebarSide,
    pub page: Page,
    pub puppet: Option<(&'a PuppetEntry, &'a StyleEntry)>,
    pub enemy_style: Option<&'a StyleEntry>,
    pub skills: [u16; 4],
    /// Last valid four-skill multipliers kept by the docked view (original
    /// PageBattleMove keeps its previous images while the update gate is
    /// closed). None means "compute live" (used by the picker preview).
    pub skill_mults: Option<[Option<f64>; 4]>,
    pub dex: &'a Dex,
    pub top_pad: f32,
    pub empty_note: &'a str,
}

fn weakness_label_color(idx: usize) -> Color {
    // Colours follow the original full_resistance_label / label_* images.
    match idx {
        0 => rgb(44, 190, 60),   // super weak (4x): bright green
        1 => rgb(150, 190, 40),  // weak (2x): olive green
        2 => rgb(255, 138, 20),  // resistant (0.5x): orange
        3 => rgb(225, 55, 50),   // super resistant (0.25x): red
        _ => rgb(122, 60, 180),  // immune (0x): purple
    }
}

fn stat_label_color(idx: usize) -> Color {
    match idx {
        0 => rgb(235, 70, 190), // HP
        1 => rgb(225, 55, 50),  // FAtk
        2 => rgb(55, 135, 245),  // FDef
        3 => rgb(105, 60, 160),  // SAtk
        4 => rgb(238, 160, 30),  // SDef
        _ => rgb(50, 195, 90),   // Spd
    }
}

/// Draws one original-style sidebar side for BattleMain / BattleMove.
/// `full_rect` is the whole sidebar area (background tile + border);
/// `rect` is the content area after the user's indent settings (gap toward the
/// game edge and top indent). With default settings both are identical.
pub fn draw_battle_sidebar(art: &Art, full_rect: Rect, rect: Rect, d: &SidebarData) {
    if full_rect.w < 20.0 || full_rect.h < 40.0 {
        return;
    }
    tile_bg(art, full_rect.x, full_rect.y, full_rect.w, full_rect.h);
    // Soft inner border
    draw_rectangle_lines(
        full_rect.x + 0.5,
        full_rect.y + 0.5,
        full_rect.w - 1.0,
        full_rect.h - 1.0,
        1.0,
        rgba(40, 95, 160, 0.35),
    );

    let x = rect.x;
    let y = rect.y;
    let w = rect.w;
    let h = rect.h;
    if w < 20.0 || h < 40.0 {
        return;
    }

    let left = d.side == SidebarSide::Left;
    let top = y + d.top_pad;

    // PageBattleMain/PageBattleMove keep each side's type/weakness panel
    // independent: an invalid/unknown puppet only skips its own panel update.
    // On the move page the four skill icons depend solely on the enemy puppet
    // and the four non-zero skill ids (PageBattleMove.Loop), so they must still
    // be drawn below even if this side's puppet is not known.
    if let Some((_species, style)) = d.puppet {
    // --- Type icons (original: width 0.6*sidebar, top 0.02h / 0.1h, hugging
    // the game side: left sidebar margin.Right=0.1w, right margin.Left=0.1w).
    let tw = w * 0.6;
    let th = tw * (68.0 / 128.0);
    let tx = if left { x + w * 0.3 } else { x + w * 0.1 };
    let ty1 = top + h * 0.02;
    let mut types_bottom = ty1 + th;
    if let Some(tex) = art.type_texture(style.type1) {
        draw_tex(tex, tx, ty1, tw, th, WHITE);
    }
    if let Some(t2) = style.type2 {
        if let Some(tex) = art.type_texture(t2) {
            let ty2 = (top + h * 0.1).max(ty1 + th + h * 0.008);
            draw_tex(tex, tx, ty2, tw, th, WHITE);
            types_bottom = ty2 + th;
        } else {
            types_bottom = ty1 + th;
        }
    } else {
        types_bottom = ty1 + th;
    }

    // --- Weakness / resistance groups.
    let label_size = (h * 0.0175).clamp(10.0, 14.0);
    let icon_w = w * 0.25;
    let icon_h = icon_w * (68.0 / 128.0);
    let icon_margin_x = w * 0.05;
    let content_x = x + w * 0.04;
    let content_right = x + w * 0.98;
    let mut yy = (top + h * 0.2).max(types_bottom + h * 0.012);
    let groups: [(&str, Vec<Element>); 5] = [
        ("超弱（×4）", style.super_weak_to()),
        ("弱（×2）", style.weak_to()),
        ("抵抗（×0.5）", style.resistant_to()),
        ("强抵抗（×0.25）", style.super_resistant_to()),
        ("免疫（×0）", style.immune_to()),
    ];
    let mut any_group = false;
    for (gi, (label, types)) in groups.iter().enumerate() {
        if types.is_empty() {
            continue;
        }
        any_group = true;
        let color = weakness_label_color(gi);
        text(art, label, content_x, yy + label_size, label_size, color);
        yy += label_size + h * 0.008;
        let mut ix = content_x;
        for el in types.iter().copied() {
            let step = icon_margin_x + icon_w;
            if ix > content_x + 0.5 && ix + step > content_right {
                ix = content_x;
                yy += icon_h + h * 0.004;
            }
            if let Some(tex) = art.type_texture(el) {
                draw_tex(tex, ix + icon_margin_x, yy, icon_w, icon_h, WHITE);
            } else {
                draw_rectangle(ix + icon_margin_x, yy, icon_w, icon_h, rgb(180, 200, 225));
                text_center(art, el.name_cn(), ix + icon_margin_x + icon_w * 0.5, yy + icon_h * 0.72, icon_h * 0.5, C_INK);
            }
            ix += step;
        }
        yy += icon_h + h * 0.012;
    }
    if !any_group {
        text(art, "无特殊弱点 / 抗性", content_x, top + h * 0.22, label_size, rgb(52, 82, 112));
    }

        if d.page == Page::BattleMain {
            // --- Base stats: original bottom-anchored rows, normalised bars.
            let stat_size = (h * 0.022).clamp(10.5, 16.0);
            let bar_h = h * 0.02;
            let bar_max_w = w * 0.5;
            let bar_x = x + w * 0.45;
            let label_right = bar_x - w * 0.012;
            // (Chinese label, value, normaliser, bottom margin, colour index)
            let rows = [
                ("生命", style.hp, STAT_DENOM_HP, 0.19_f64, 0usize),
                ("集弹", style.fatk, STAT_DENOM_FATK, 0.155, 1),
                ("集防", style.fdef, STAT_DENOM_FDEF, 0.12, 2),
                ("散弹", style.satk, STAT_DENOM_SATK, 0.085, 3),
                ("散防", style.sdef, STAT_DENOM_SDEF, 0.05, 4),
                ("速度", style.spd, STAT_DENOM_SPD, 0.015, 5),
            ];
            for (label, value, denom, bottom_margin, ci) in rows {
                let n = stat_normalised(value, denom);
                let row_bottom = y + h - (bottom_margin as f32) * h;
                let col = stat_label_color(ci);
                text_right(art, label, label_right, row_bottom - h * 0.003, stat_size, col);

                let bar_y = row_bottom - h * 0.005 - bar_h;
                // Subtle full-width track (new styling; original only drew the fill).
                fill_round_rect(bar_x, bar_y, bar_max_w, bar_h, bar_h * 0.35, rgba(30, 70, 120, 0.16));
                let fill_w = bar_max_w * n as f32;
                let (r, g, b) = stat_bar_rgb(n);
                if fill_w > 0.5 {
                    fill_round_rect(bar_x, bar_y, fill_w, bar_h, bar_h * 0.35, rgb(r, g, b));
                }
            }
        }
    } else {
        let size = (h * 0.021).clamp(11.0, 15.0);
        let lines = wrap_lines(art, d.empty_note, w * 0.82, size);
        let total = lines.len() as f32 * (size + 6.0);
        let mut cy = y + (h - total) * 0.42 + size;
        for line in lines {
            text_center(art, &line, x + w * 0.5, cy, size, rgb(52, 82, 112));
            cy += size + 6.0;
        }
    }

    if d.page == Page::BattleMove {
            // --- Skill effectiveness icons: left side shows skills 1 & 3,
            // right side shows skills 2 & 4 (original PageBattleMove).
            // Original PageBattleMove.xaml: player_skills_left is
            // HorizontalAlignment=Right inside main_left and each image is
            // HorizontalAlignment=Right (width 0.8w), so on the left sidebar
            // the icons sit flush against the game-facing edge (x = w - 0.8w).
            // On the right sidebar player_skills_right is HorizontalAlignment
            // Left and every image is HorizontalAlignment Left (x = 0). Both
            // columns therefore touch the game frame. The rebuilt multiplier
            // caption above each icon is aligned to the outer (screen-facing)
            // edge of that icon column instead, away from the game frame.
            let skill_size = (h * 0.0155).clamp(9.0, 12.5);
            let icon_w = w * 0.8;
            let icon_h = icon_w * 0.5;
            let ix = if left { x + w - icon_w } else { x };
            let slots: [(usize, f32); 2] = if left {
                [(0usize, 0.23_f32), (2usize, 0.055_f32)]
            } else {
                [(1usize, 0.23_f32), (3usize, 0.055_f32)]
            };
            let side_key = if left { "left" } else { "right" };
            // Original PageBattleMove.Loop + SetPlayerSkills:
            //   if ((skillChanged || enemyChanged) && flag3 && flag2) SetPlayerSkills(...)
            // flag3 = all four skill ids non-zero, flag2 = valid enemy puppet.
            // While that gate is closed the WPF image controls keep their
            // previous source (they start as blank_* from XAML). The docked
            // view therefore renders the last valid multiplier array cached by
            // the app; the picker preview has no history and computes live.
            let live_mults = d.skill_mults.unwrap_or_else(|| {
                skill_multipliers_if_valid(&d.skills, d.enemy_style, d.dex).unwrap_or([None; 4])
            });
            for (slot_idx, bottom_margin) in slots {
                let skill_num = slot_idx + 1;
                let iy = y + h - bottom_margin * h - icon_h;
                let mult = live_mults[slot_idx];
                let key = format!("{}_{}", multiplier_icon_key(mult), side_key);
                if let Some(tex) = art.eff_texture(&key) {
                    draw_tex(tex, ix, iy, icon_w, icon_h, WHITE);
                } else {
                    fill_round_rect(ix, iy, icon_w, icon_h, 6.0, rgb(205, 228, 250));
                    text_center(
                        art,
                        multiplier_label(mult).as_str(),
                        ix + icon_w * 0.5,
                        iy + icon_h * 0.62,
                        skill_size + 1.0,
                        C_INK,
                    );
                }
                let cap = format!("技能{} · {}", skill_num, multiplier_label(mult));
                let cap_w = text_width(art, &cap, skill_size);
                let cap_y = iy - h * 0.008;
                // Per user feedback: the multiplier hint above each icon sits
                // near the outer edge of the screen rather than next to the
                // game frame. Left sidebar: left-aligned to the icon column's
                // outer (left) edge. Right sidebar: right-aligned to the icon
                // column's outer (right) edge.
                let cap_left = if left { ix } else { ix + icon_w - cap_w };
                fill_round_rect(
                    cap_left - 4.0,
                    cap_y - skill_size,
                    cap_w + 8.0,
                    skill_size + 5.0,
                    4.0,
                    rgba(255, 255, 255, 0.84),
                );
                text(art, &cap, cap_left, cap_y, skill_size, rgb(20, 54, 90));
            }
    }
}

/// Draws the original overworld minimap block (map id 3 digits, 0.85*sidebar
/// width, top margin 0.02h) plus a Chinese map id caption.
/// `full_rect` is the whole sidebar area (tile background + border), `rect` is
/// the content area after the user's indent settings.
pub fn draw_minimap(art: &Art, full_rect: Rect, rect: Rect, map_id: u16, top_pad: f32) {
    if full_rect.w < 20.0 || full_rect.h < 40.0 {
        return;
    }
    tile_bg(art, full_rect.x, full_rect.y, full_rect.w, full_rect.h);
    draw_rectangle_lines(
        full_rect.x + 0.5,
        full_rect.y + 0.5,
        full_rect.w - 1.0,
        full_rect.h - 1.0,
        1.0,
        rgba(40, 95, 160, 0.35),
    );
    let x = rect.x;
    let y = rect.y;
    let w = rect.w;
    let h = rect.h;
    if w < 20.0 || h < 40.0 {
        return;
    }

    let id_text = map_id_text(map_id);
    let mw = w * 0.85;
    let mh = w * 0.85;
    let mx = x + (w - mw) * 0.5;
    let my = y + top_pad + h * 0.02;
    round_panel(mx - 3.0, my - 3.0, mw + 6.0, mh + 6.0, 10.0, rgb(255, 255, 255), rgba(40, 95, 160, 0.45), 1.5);
    if let Some(tex) = art.map_texture(map_id) {
        draw_tex(tex, mx, my, mw, mh, WHITE);
    } else {
        let size = (h * 0.02).clamp(11.0, 15.0);
        text_center(art, "未知地区", mx + mw * 0.5, my + mh * 0.55, size, C_INK);
    }

    let size = (h * 0.021).clamp(11.0, 15.0);
    let cy = my + mh + h * 0.045;
    text_center(art, "当前地图编号", x + w * 0.5, cy, size, rgb(45, 75, 110));
    let big = (h * 0.05).clamp(22.0, 38.0);
    text_center(art, &id_text, x + w * 0.5, cy + big + h * 0.01, big, C_INK);
    let small = (h * 0.015).clamp(9.5, 12.0);
    text_center(
        art,
        "来自游戏地图数据",
        x + w * 0.5,
        cy + big + h * 0.01 + small + h * 0.018,
        small,
        C_MUTED,
    );
}
