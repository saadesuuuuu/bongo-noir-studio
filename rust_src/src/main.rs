#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod input;
mod ui_theme;
mod wardrobe;

use config::BongoConfig;
use eframe::egui::{
    self, Color32, ColorImage, Mesh, Pos2, Rect, RichText, Rounding, Shape, Stroke, TextureHandle,
    TextureOptions, Vec2,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use ui_theme::{icon_button, paint_icon, tokens, VectorIcon};
use wardrobe::{AccessoryCategory, CATALOG, PRESETS};

/// Logical coordinate system remains 612x354 while textures are 2x Super-Resolution (1224x708)
const LOGICAL_W: f32 = 612.0;
const LOGICAL_H: f32 = 354.0;
const DEFAULT_WIN_W: f32 = 820.0;
const DEFAULT_WIN_H: f32 = 474.0;
const ASSET_SCALE: f32 = 2.0; // 1224x708 assets mapped onto 612x354 logical stage for 2x Retina sharpness

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UiTab {
    Wardrobe,
    ModeAndDevice,
    Keybinds,
    StudioDisplay,
}

#[derive(Debug, Clone)]
enum KeyBindTarget {
    OsuKey1,
    OsuKey2,
    OsuWave,
    OsuSmoke,
    TaikoLeftRim,
    TaikoLeftCentre,
    TaikoRightCentre,
    TaikoRightRim,
    CatchLeft,
    CatchRight,
    CatchDash,
    Mania4K(usize),
    Mania7K(usize),
}

struct LoadedSprite {
    tex: TextureHandle,
    logical_size: Vec2,
    uv_bounds: Rect, // Tight non-transparent UV crop for crisp thumbnail previews!
}

struct BongoApp {
    base_dir: PathBuf,
    config_path: PathBuf,
    cfg: BongoConfig,
    sprites: HashMap<String, LoadedSprite>,

    osu_key_state: u8,
    osu_left_down: bool,
    osu_right_down: bool,
    osu_wave_down: bool,
    osu_prev_smoke_down: bool,
    osu_smoke_toggled: bool,

    taiko_key_state: [u8; 2],
    taiko_rim_down: [bool; 2],
    taiko_centre_down: [bool; 2],

    catch_key_state: u8,
    catch_left_down: bool,
    catch_right_down: bool,

    show_panel: bool,
    active_tab: UiTab,
    active_acc_cat: AccessoryCategory,
    listening_bind: Option<KeyBindTarget>,
    bind_started_at: Option<Instant>,
    status_toast: Option<(String, Instant)>,
    last_topmost_applied: bool,
    preset_counter: usize,
}

impl BongoApp {
    fn new(cc: &eframe::CreationContext<'_>, base_dir: PathBuf) -> Self {
        Self::configure_studio_theme(&cc.egui_ctx);
        let config_path = base_dir.join("config.json");
        let cfg = BongoConfig::load_or_create(&config_path);

        let mut app = Self {
            base_dir,
            config_path,
            cfg,
            sprites: HashMap::new(),
            osu_key_state: 0,
            osu_left_down: false,
            osu_right_down: false,
            osu_wave_down: false,
            osu_prev_smoke_down: false,
            osu_smoke_toggled: false,
            taiko_key_state: [0, 0],
            taiko_rim_down: [false, false],
            taiko_centre_down: [false, false],
            catch_key_state: 0,
            catch_left_down: false,
            catch_right_down: false,
            show_panel: false,
            active_tab: UiTab::Wardrobe,
            active_acc_cat: AccessoryCategory::Hat,
            listening_bind: None,
            bind_started_at: None,
            status_toast: Some((
                "Klik kanan pada layar atau tekan Tab untuk membuka Studio Aksesoris".into(),
                Instant::now(),
            )),
            last_topmost_applied: false,
            preset_counter: 0,
        };
        app.preload_all_textures(&cc.egui_ctx);
        app
    }

    fn configure_studio_theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = tokens::surface_drawer();
        visuals.panel_fill = tokens::surface_drawer();
        visuals.widgets.noninteractive.bg_fill = tokens::SURFACE_CARD;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, tokens::TEXT_SECONDARY);
        visuals.widgets.inactive.bg_fill = tokens::SURFACE_CARD;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, tokens::TEXT_PRIMARY);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, tokens::BORDER_SUBTLE);
        visuals.widgets.hovered.bg_fill = tokens::SURFACE_CARD_HOVER;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, tokens::BORDER_STRONG);
        visuals.widgets.active.bg_fill = tokens::ACCENT_PRIMARY;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, tokens::ACCENT_SOFT);
        visuals.selection.bg_fill = tokens::ACCENT_PRIMARY;
        visuals.selection.stroke = Stroke::new(1.0_f32, tokens::TEXT_PRIMARY);
        visuals.window_rounding = Rounding::same(tokens::RADIUS_LG);
        visuals.window_stroke = Stroke::new(1.0_f32, tokens::BORDER_SUBTLE);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(tokens::SPACE_SM, tokens::SPACE_SM);
        style.spacing.window_margin = egui::Margin::same(tokens::SPACE_MD);
        style.spacing.button_padding = Vec2::new(10.0, 6.0);
        style.visuals = visuals;
        ctx.set_style(style);
    }

    fn preload_all_textures(&mut self, ctx: &egui::Context) {
        self.sprites.clear();
        let core_paths = [
            "img/osu/mousebg.png",
            "img/osu/tabletbg.png",
            "img/osu/mouse.png",
            "img/osu/tablet.png",
            "img/osu/up.png",
            "img/osu/left.png",
            "img/osu/right.png",
            "img/osu/wave.png",
            "img/osu/smoke.png",
            "img/taiko/bg.png",
            "img/taiko/leftup.png",
            "img/taiko/leftrim.png",
            "img/taiko/leftcentre.png",
            "img/taiko/rightup.png",
            "img/taiko/rightrim.png",
            "img/taiko/rightcentre.png",
            "img/catch/bg.png",
            "img/catch/mid.png",
            "img/catch/left.png",
            "img/catch/right.png",
            "img/catch/dash.png",
            "img/catch/up.png",
            "img/mania/leftup.png",
            "img/mania/rightup.png",
            "img/mania/left0.png",
            "img/mania/left1.png",
            "img/mania/left2.png",
            "img/mania/right0.png",
            "img/mania/right1.png",
            "img/mania/right2.png",
            "img/mania/4K/bg.png",
            "img/mania/4K/0.png",
            "img/mania/4K/1.png",
            "img/mania/4K/2.png",
            "img/mania/4K/3.png",
            "img/mania/7K/bg.png",
            "img/mania/7K/0.png",
            "img/mania/7K/1.png",
            "img/mania/7K/2.png",
            "img/mania/7K/3.png",
            "img/mania/7K/4.png",
            "img/mania/7K/5.png",
            "img/mania/7K/6.png",
        ];

        for rel in core_paths {
            self.load_sprite(ctx, rel, false);
        }
        for acc in CATALOG {
            let rel = format!("img/accessories/{}.png", acc.id);
            self.load_sprite(ctx, &rel, true);
        }
    }

    fn load_sprite(&mut self, ctx: &egui::Context, rel: &str, compute_crop: bool) {
        let full = self.base_dir.join(rel);
        if let Ok(img) = image::open(&full) {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();

            let uv_bounds = if compute_crop && w > 0 && h > 0 {
                let mut min_x = w;
                let mut min_y = h;
                let mut max_x = 0u32;
                let mut max_y = 0u32;
                let raw = rgba.as_raw();
                // Stride-2 scan for instant non-transparent bounding box computation
                let mut y = 0;
                while y < h {
                    let mut x = 0;
                    while x < w {
                        let a = raw[((y * w + x) * 4 + 3) as usize];
                        if a > 16 {
                            if x < min_x { min_x = x; }
                            if y < min_y { min_y = y; }
                            if x > max_x { max_x = x; }
                            if y > max_y { max_y = y; }
                        }
                        x += 2;
                    }
                    y += 2;
                }
                if min_x <= max_x && min_y <= max_y {
                    // Make square-ish padded UV crop so accessory thumbnail previews look crisp & centered!
                    let bw = (max_x - min_x + 1) as f32;
                    let bh = (max_y - min_y + 1) as f32;
                    let side = bw.max(bh) * 1.18;
                    let cx = (min_x + max_x) as f32 * 0.5;
                    let cy = (min_y + max_y) as f32 * 0.5;
                    let u0 = ((cx - side * 0.5) / w as f32).clamp(0.0, 1.0);
                    let v0 = ((cy - side * 0.5) / h as f32).clamp(0.0, 1.0);
                    let u1 = ((cx + side * 0.5) / w as f32).clamp(0.0, 1.0);
                    let v1 = ((cy + side * 0.5) / h as f32).clamp(0.0, 1.0);
                    Rect::from_min_max(Pos2::new(u0, v0), Pos2::new(u1, v1))
                } else {
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
                }
            } else {
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
            };

            let color_img = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
            let tex = ctx.load_texture(rel.to_string(), color_img, TextureOptions::LINEAR);
            // Detect whether sprite is 2x HD (e.g. 1224x708 or 208x136) vs legacy 1x
            let scale_div = if w >= 900 || (rel == "img/osu/mouse.png" && w > 150) || (rel == "img/osu/tablet.png" && w > 180) {
                ASSET_SCALE
            } else {
                1.0
            };
            self.sprites.insert(
                rel.to_string(),
                LoadedSprite {
                    tex,
                    logical_size: Vec2::new(w as f32 / scale_div, h as f32 / scale_div),
                    uv_bounds,
                },
            );
        }
    }

    fn save_cfg(&mut self) {
        if let Err(e) = self.cfg.save(&self.config_path) {
            self.toast(format!("Gagal menyimpan konfigurasi: {}", e));
        }
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), Instant::now()));
    }

    fn background_color(&self) -> Color32 {
        match self.cfg.wardrobe.chroma_mode {
            1 => Color32::from_rgb(0, 0, 0),
            2 => Color32::from_rgb(0, 255, 0),
            3 => Color32::from_rgb(255, 0, 255),
            _ => {
                let rgb = &self.cfg.decoration.rgb;
                Color32::from_rgb(
                    rgb.first().copied().unwrap_or(tokens::BG_SCENIC[0]),
                    rgb.get(1).copied().unwrap_or(tokens::BG_SCENIC[1]),
                    rgb.get(2).copied().unwrap_or(tokens::BG_SCENIC[2]),
                )
            }
        }
    }

    fn to_screen(origin: Pos2, scale: f32, x: f32, y: f32) -> Pos2 {
        Pos2::new(origin.x + x * scale, origin.y + y * scale)
    }

    fn draw_sprite(
        &self,
        painter: &egui::Painter,
        origin: Pos2,
        scale: f32,
        rel: &str,
        pos: [f32; 2],
        sprite_scale: f32,
    ) {
        if let Some(sp) = self.sprites.get(rel) {
            let min = Self::to_screen(origin, scale, pos[0], pos[1]);
            let size = sp.logical_size * (scale * sprite_scale);
            let rect = Rect::from_min_size(min, size);
            painter.image(
                sp.tex.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }

    fn is_accessory_equipped(&self, id: &str) -> bool {
        let w = &self.cfg.wardrobe;
        w.hat.as_deref() == Some(id)
            || w.glasses.as_deref() == Some(id)
            || w.neck.as_deref() == Some(id)
            || w.face.contains(id)
            || w.props.contains(id)
    }

    fn toggle_accessory(&mut self, id: &str, cat: AccessoryCategory) {
        let w = &mut self.cfg.wardrobe;
        match cat {
            AccessoryCategory::Hat => {
                w.hat = if w.hat.as_deref() == Some(id) { None } else { Some(id.to_string()) };
            }
            AccessoryCategory::Glasses => {
                w.glasses = if w.glasses.as_deref() == Some(id) { None } else { Some(id.to_string()) };
            }
            AccessoryCategory::Neck => {
                w.neck = if w.neck.as_deref() == Some(id) { None } else { Some(id.to_string()) };
            }
            AccessoryCategory::Face => {
                if !w.face.remove(id) {
                    w.face.insert(id.to_string());
                }
            }
            AccessoryCategory::Props => {
                if !w.props.remove(id) {
                    w.props.insert(id.to_string());
                }
            }
        }
        self.save_cfg();
    }

    fn draw_equipped_accessories(
        &self,
        painter: &egui::Painter,
        origin: Pos2,
        scale: f32,
        behind_cat_filter: bool,
        under_paws_filter: Option<bool>,
    ) {
        let w = &self.cfg.wardrobe;
        let acc_scale = w.scale.clamp(0.6, 1.5);
        let pivot_x = 330.0;
        let pivot_y = 130.0;
        let draw_x = pivot_x * (1.0 - acc_scale) + w.offset_x;
        let draw_y = pivot_y * (1.0 - acc_scale) + w.offset_y;

        for item in CATALOG {
            if item.behind_cat != behind_cat_filter {
                continue;
            }
            if let Some(up) = under_paws_filter {
                if item.under_paws != up {
                    continue;
                }
            }
            if self.is_accessory_equipped(item.id) {
                let rel = format!("img/accessories/{}.png", item.id);
                if item.id == "prop_coffee" || item.id == "prop_bongo_mini" {
                    self.draw_sprite(painter, origin, scale, &rel, [0.0, 0.0], 1.0);
                } else {
                    self.draw_sprite(painter, origin, scale, &rel, [draw_x, draw_y], acc_scale);
                }
            }
        }
    }

    fn draw_osu_mode(&mut self, painter: &egui::Painter, origin: Pos2, scale: f32) {
        let is_mouse = self.cfg.osu.mouse;
        let bg_rel = if is_mouse { "img/osu/mousebg.png" } else { "img/osu/tabletbg.png" };
        let dev_rel = if is_mouse { "img/osu/mouse.png" } else { "img/osu/tablet.png" };

        self.draw_equipped_accessories(painter, origin, scale, true, None);
        self.draw_sprite(painter, origin, scale, bg_rel, [0.0, 0.0], 1.0);
        self.draw_equipped_accessories(painter, origin, scale, false, Some(true));

        let idx = if is_mouse { 0 } else { 1 };
        let off_x = self.cfg.decoration.offset_x.get(idx).copied().unwrap_or(0) as f64;
        let off_y = self.cfg.decoration.offset_y.get(idx).copied().unwrap_or(0) as f64;
        let dev_scalar = self.cfg.decoration.scalar.get(idx).copied().unwrap_or(1.0);

        let (x, y) = input::get_osu_xy(&self.cfg);
        let p_start = self.cfg.mouse_paw.paw_starting_point;
        let p_end = self.cfg.mouse_paw.paw_ending_point;
        let (pts, dev_pos) = input::compute_osu_paw_curve(
            p_start[0], p_start[1], p_end[0], p_end[1], x, y, off_x, off_y,
        );

        if is_mouse {
            self.draw_sprite(painter, origin, scale, dev_rel, dev_pos, dev_scalar);
        }

        let paw_col = {
            let p = &self.cfg.osu.paw;
            Color32::from_rgba_unmultiplied(
                p.first().copied().unwrap_or(5),
                p.get(1).copied().unwrap_or(5),
                p.get(2).copied().unwrap_or(7),
                p.get(3).copied().unwrap_or(255),
            )
        };
        let edge_r = self.cfg.osu.paw_edge.first().copied().unwrap_or(228);
        let edge_g = self.cfg.osu.paw_edge.get(1).copied().unwrap_or(230);
        let edge_b = self.cfg.osu.paw_edge.get(2).copied().unwrap_or(238);
        let edge_a = self.cfg.osu.paw_edge.get(3).copied().unwrap_or(255);
        let edge_col = Color32::from_rgba_unmultiplied(edge_r, edge_g, edge_b, edge_a);
        // Subtle dark outer halo so silver-white arm border also stays crisp over the white desk!
        let outer_shadow = Color32::from_rgba_unmultiplied(8, 9, 13, 190);

        if pts.len() == 26 {
            // Outer dark contour pass for contrast against white desk
            let mut w_out = 7.8_f32;
            for i in 0..25 {
                let p0 = Self::to_screen(origin, scale, pts[i][0], pts[i][1]);
                let p1 = Self::to_screen(origin, scale, pts[i + 1][0], pts[i + 1][1]);
                painter.line_segment([p0, p1], Stroke::new((w_out * scale).max(1.2), outer_shadow));
                painter.circle_filled(p0, (w_out * 0.5 * scale).max(0.6), outer_shadow);
                w_out -= 0.08;
            }

            let mut mesh = Mesh::default();
            for pt in &pts {
                let sp = Self::to_screen(origin, scale, pt[0], pt[1]);
                mesh.colored_vertex(sp, paw_col);
            }
            for i in 0..12u32 {
                let left_a = i;
                let right_a = 25 - i;
                let left_b = i + 1;
                let right_b = 25 - (i + 1);
                mesh.add_triangle(left_a, right_a, left_b);
                if left_b != right_b {
                    mesh.add_triangle(right_a, right_b, left_b);
                }
            }
            painter.add(Shape::mesh(mesh));

            let mut w = 5.4_f32;
            for i in 0..25 {
                let p0 = Self::to_screen(origin, scale, pts[i][0], pts[i][1]);
                let p1 = Self::to_screen(origin, scale, pts[i + 1][0], pts[i + 1][1]);
                painter.line_segment([p0, p1], Stroke::new((w * scale).max(1.0), edge_col));
                painter.circle_filled(p0, (w * 0.5 * scale).max(0.5), edge_col);
                w -= 0.08;
            }
            let p_last = Self::to_screen(origin, scale, pts[25][0], pts[25][1]);
            painter.circle_filled(p_last, (w * 0.5 * scale).max(0.5), edge_col);
        }

        let left_pressed = input::any_pressed(&self.cfg.osu.key1);
        if left_pressed {
            if !self.osu_left_down {
                self.osu_key_state = 1;
                self.osu_left_down = true;
            }
        } else {
            self.osu_left_down = false;
        }

        let right_pressed = input::any_pressed(&self.cfg.osu.key2);
        if right_pressed {
            if !self.osu_right_down {
                self.osu_key_state = 2;
                self.osu_right_down = true;
            }
        } else {
            self.osu_right_down = false;
        }

        let wave_pressed = input::any_pressed(&self.cfg.osu.wave);
        if wave_pressed {
            if !self.osu_wave_down {
                self.osu_key_state = 3;
                self.osu_wave_down = true;
            }
        } else {
            self.osu_wave_down = false;
        }

        if self.osu_key_state == 1 && !self.osu_left_down {
            self.osu_key_state = if self.osu_right_down { 2 } else if self.osu_wave_down { 3 } else { 0 };
        } else if self.osu_key_state == 2 && !self.osu_right_down {
            self.osu_key_state = if self.osu_left_down { 1 } else if self.osu_wave_down { 3 } else { 0 };
        } else if self.osu_key_state == 3 && !self.osu_wave_down {
            self.osu_key_state = if self.osu_left_down { 1 } else if self.osu_right_down { 2 } else { 0 };
        }

        let is_lh = self.cfg.decoration.left_handed;
        let paw_sprite = match self.osu_key_state {
            1 => if !is_lh { "img/osu/left.png" } else { "img/osu/right.png" },
            2 => if !is_lh { "img/osu/right.png" } else { "img/osu/left.png" },
            3 => "img/osu/wave.png",
            _ => "img/osu/up.png",
        };
        self.draw_sprite(painter, origin, scale, paw_sprite, [0.0, 0.0], 1.0);

        if !is_mouse {
            self.draw_sprite(painter, origin, scale, dev_rel, dev_pos, dev_scalar);
        }

        self.draw_equipped_accessories(painter, origin, scale, false, Some(false));

        let smoke_pressed = input::any_pressed(self.cfg.osu.effective_smoke_keys());
        if self.cfg.osu.toggle_smoke_bool {
            if smoke_pressed && !self.osu_prev_smoke_down {
                self.osu_smoke_toggled = !self.osu_smoke_toggled;
            }
            self.osu_prev_smoke_down = smoke_pressed;
        } else {
            self.osu_smoke_toggled = smoke_pressed;
        }
        if self.osu_smoke_toggled {
            self.draw_sprite(painter, origin, scale, "img/osu/smoke.png", [0.0, 0.0], 1.0);
        }
    }

    fn draw_taiko_mode(&mut self, painter: &egui::Painter, origin: Pos2, scale: f32) {
        self.draw_equipped_accessories(painter, origin, scale, true, None);
        self.draw_sprite(painter, origin, scale, "img/taiko/bg.png", [0.0, 0.0], 1.0);
        self.draw_equipped_accessories(painter, origin, scale, false, Some(true));

        let rim_sets = [&self.cfg.taiko.left_rim, &self.cfg.taiko.right_rim];
        let centre_sets = [&self.cfg.taiko.left_centre, &self.cfg.taiko.right_centre];
        let up_sprites = ["img/taiko/leftup.png", "img/taiko/rightup.png"];
        let rim_sprites = ["img/taiko/leftrim.png", "img/taiko/rightrim.png"];
        let centre_sprites = ["img/taiko/leftcentre.png", "img/taiko/rightcentre.png"];

        for i in 0..2 {
            let rim_p = input::any_pressed(rim_sets[i]);
            if rim_p {
                if !self.taiko_rim_down[i] {
                    self.taiko_key_state[i] = 1;
                    self.taiko_rim_down[i] = true;
                }
            } else {
                self.taiko_rim_down[i] = false;
            }

            let cen_p = input::any_pressed(centre_sets[i]);
            if cen_p {
                if !self.taiko_centre_down[i] {
                    self.taiko_key_state[i] = 2;
                    self.taiko_centre_down[i] = true;
                }
            } else {
                self.taiko_centre_down[i] = false;
            }

            if self.taiko_key_state[i] == 1 && !self.taiko_rim_down[i] {
                self.taiko_key_state[i] = if self.taiko_centre_down[i] { 2 } else { 0 };
            } else if self.taiko_key_state[i] == 2 && !self.taiko_centre_down[i] {
                self.taiko_key_state[i] = if self.taiko_rim_down[i] { 1 } else { 0 };
            }

            let sp = match self.taiko_key_state[i] {
                1 => rim_sprites[i],
                2 => centre_sprites[i],
                _ => up_sprites[i],
            };
            self.draw_sprite(painter, origin, scale, sp, [0.0, 0.0], 1.0);
        }

        self.draw_equipped_accessories(painter, origin, scale, false, Some(false));
    }

    fn draw_catch_mode(&mut self, painter: &egui::Painter, origin: Pos2, scale: f32) {
        self.draw_equipped_accessories(painter, origin, scale, true, None);
        self.draw_sprite(painter, origin, scale, "img/catch/bg.png", [0.0, 0.0], 1.0);
        self.draw_equipped_accessories(painter, origin, scale, false, Some(true));

        let l_p = input::any_pressed(&self.cfg.catch.left);
        if l_p {
            if !self.catch_left_down {
                self.catch_key_state = 1;
                self.catch_left_down = true;
            }
        } else {
            self.catch_left_down = false;
        }

        let r_p = input::any_pressed(&self.cfg.catch.right);
        if r_p {
            if !self.catch_right_down {
                self.catch_key_state = 2;
                self.catch_right_down = true;
            }
        } else {
            self.catch_right_down = false;
        }

        if self.catch_key_state == 1 && !self.catch_left_down {
            self.catch_key_state = if self.catch_right_down { 2 } else { 0 };
        } else if self.catch_key_state == 2 && !self.catch_right_down {
            self.catch_key_state = if self.catch_left_down { 1 } else { 0 };
        }

        let move_sp = match self.catch_key_state {
            1 => "img/catch/left.png",
            2 => "img/catch/right.png",
            _ => "img/catch/mid.png",
        };
        self.draw_sprite(painter, origin, scale, move_sp, [0.0, 0.0], 1.0);

        let dash_sp = if input::any_pressed(&self.cfg.catch.dash) {
            "img/catch/dash.png"
        } else {
            "img/catch/up.png"
        };
        self.draw_sprite(painter, origin, scale, dash_sp, [0.0, 0.0], 1.0);

        self.draw_equipped_accessories(painter, origin, scale, false, Some(false));
    }

    fn draw_mania_mode(&mut self, painter: &egui::Painter, origin: Pos2, scale: f32) {
        self.draw_equipped_accessories(painter, origin, scale, true, None);

        if self.cfg.mania.is_4k {
            self.draw_sprite(painter, origin, scale, "img/mania/4K/bg.png", [0.0, 0.0], 1.0);
            self.draw_equipped_accessories(painter, origin, scale, false, Some(true));

            let mut left_cnt = 0;
            let mut left_sum = 0;
            let mut right_cnt = 0;
            let mut right_sum = 0;

            for i in 0..2 {
                let lk = self.cfg.mania.key_4k.get(i).copied().unwrap_or(0);
                if input::is_key_pressed(lk) {
                    self.draw_sprite(painter, origin, scale, &format!("img/mania/4K/{}.png", i), [0.0, 0.0], 1.0);
                    left_cnt += 1;
                    left_sum += i;
                }
                let rk = self.cfg.mania.key_4k.get(i + 2).copied().unwrap_or(0);
                if input::is_key_pressed(rk) {
                    self.draw_sprite(painter, origin, scale, &format!("img/mania/4K/{}.png", i + 2), [0.0, 0.0], 1.0);
                    right_cnt += 1;
                    right_sum += i;
                }
            }

            let left_sp = if left_cnt == 0 {
                "img/mania/leftup.png"
            } else {
                let avg = left_sum as f64 / left_cnt as f64;
                if avg == 0.0 { "img/mania/left0.png" } else if (avg - 0.5).abs() < 1e-5 { "img/mania/left1.png" } else { "img/mania/left2.png" }
            };
            self.draw_sprite(painter, origin, scale, left_sp, [0.0, 0.0], 1.0);

            let right_sp = if right_cnt == 0 {
                "img/mania/rightup.png"
            } else {
                let avg = right_sum as f64 / right_cnt as f64;
                if avg == 0.0 { "img/mania/right0.png" } else if (avg - 0.5).abs() < 1e-5 { "img/mania/right1.png" } else { "img/mania/right2.png" }
            };
            self.draw_sprite(painter, origin, scale, right_sp, [0.0, 0.0], 1.0);
        } else {
            self.draw_sprite(painter, origin, scale, "img/mania/7K/bg.png", [0.0, 0.0], 1.0);
            self.draw_equipped_accessories(painter, origin, scale, false, Some(true));

            let mut left_cnt = 0;
            let mut left_sum = 0;
            let mut right_cnt = 0;
            let mut right_sum = 0;

            for i in 0..4 {
                let lk = self.cfg.mania.key_7k.get(i).copied().unwrap_or(0);
                if input::is_key_pressed(lk) {
                    self.draw_sprite(painter, origin, scale, &format!("img/mania/7K/{}.png", i), [0.0, 0.0], 1.0);
                    left_cnt += 1;
                    left_sum += i;
                }
                let rk = self.cfg.mania.key_7k.get(i + 3).copied().unwrap_or(0);
                if input::is_key_pressed(rk) {
                    if i > 0 {
                        self.draw_sprite(painter, origin, scale, &format!("img/mania/7K/{}.png", i + 3), [0.0, 0.0], 1.0);
                    }
                    right_cnt += 1;
                    right_sum += i;
                }
            }

            let left_sp = if left_cnt == 0 {
                "img/mania/leftup.png"
            } else {
                let avg = left_sum as f64 / left_cnt as f64;
                if avg < 1.0 { "img/mania/left0.png" } else if avg <= 2.0 { "img/mania/left1.png" } else { "img/mania/left2.png" }
            };
            self.draw_sprite(painter, origin, scale, left_sp, [0.0, 0.0], 1.0);

            let right_sp = if right_cnt == 0 {
                "img/mania/rightup.png"
            } else {
                let avg = right_sum as f64 / right_cnt as f64;
                if avg < 1.0 { "img/mania/right0.png" } else if avg <= 2.0 { "img/mania/right1.png" } else { "img/mania/right2.png" }
            };
            self.draw_sprite(painter, origin, scale, right_sp, [0.0, 0.0], 1.0);
        }

        self.draw_equipped_accessories(painter, origin, scale, false, Some(false));
    }

    fn apply_preset(&mut self, idx: usize) {
        if let Some(p) = PRESETS.get(idx) {
            self.cfg.wardrobe.hat = p.hat.map(|s| s.to_string());
            self.cfg.wardrobe.glasses = p.glasses.map(|s| s.to_string());
            self.cfg.wardrobe.face = p.face.iter().map(|s| s.to_string()).collect();
            self.cfg.wardrobe.neck = p.neck.map(|s| s.to_string());
            self.cfg.wardrobe.props = p.props.iter().map(|s| s.to_string()).collect();
            self.save_cfg();
            self.toast(format!("Preset diterapkan: {}", p.name));
        }
    }

    fn randomize_outfit(&mut self, ctx: &egui::Context) {
        let seed = (ctx.input(|i| i.time) * 1_000_000.0) as usize
            ^ Instant::now().elapsed().subsec_nanos() as usize
            ^ self.preset_counter.wrapping_mul(2654435761);
        self.preset_counter = self.preset_counter.wrapping_add(1);

        let by_cat = |c: AccessoryCategory| -> Vec<&str> {
            CATALOG.iter().filter(|a| a.category == c).map(|a| a.id).collect()
        };
        let hats = by_cat(AccessoryCategory::Hat);
        let glasses = by_cat(AccessoryCategory::Glasses);
        let faces = by_cat(AccessoryCategory::Face);
        let necks = by_cat(AccessoryCategory::Neck);
        let props = by_cat(AccessoryCategory::Props);

        self.cfg.wardrobe.hat = if seed % (hats.len() + 1) == 0 {
            None
        } else {
            Some(hats[seed % hats.len()].to_string())
        };
        self.cfg.wardrobe.glasses = if (seed / 7) % (glasses.len() + 2) < 2 {
            None
        } else {
            Some(glasses[(seed / 7) % glasses.len()].to_string())
        };
        self.cfg.wardrobe.neck = if (seed / 19) % (necks.len() + 1) == 0 {
            None
        } else {
            Some(necks[(seed / 19) % necks.len()].to_string())
        };

        self.cfg.wardrobe.face.clear();
        self.cfg.wardrobe.face.insert("face_whiskers".to_string());
        if (seed / 31) % 2 == 0 {
            self.cfg.wardrobe.face.insert(faces[(seed / 31) % faces.len()].to_string());
        }

        self.cfg.wardrobe.props.clear();
        let prop_pick = (seed / 47) % (props.len() + 1);
        if prop_pick < props.len() {
            self.cfg.wardrobe.props.insert(props[prop_pick].to_string());
        }

        self.save_cfg();
        self.toast("Kombinasi aksesoris diacak");
    }

    fn handle_keybind_capture(&mut self) {
        if let (Some(target), Some(started)) = (&self.listening_bind, self.bind_started_at) {
            if started.elapsed() < Duration::from_millis(180) {
                return;
            }
            if let Some(vk) = input::poll_any_pressed_vk() {
                if vk == 27 {
                    self.listening_bind = None;
                    self.bind_started_at = None;
                    self.toast("Perekaman tombol dibatalkan");
                    return;
                }
                match target.clone() {
                    KeyBindTarget::OsuKey1 => self.cfg.osu.key1 = vec![vk],
                    KeyBindTarget::OsuKey2 => self.cfg.osu.key2 = vec![vk],
                    KeyBindTarget::OsuWave => self.cfg.osu.wave = vec![vk],
                    KeyBindTarget::OsuSmoke => self.cfg.osu.smoke = vec![vk],
                    KeyBindTarget::TaikoLeftRim => self.cfg.taiko.left_rim = vec![vk],
                    KeyBindTarget::TaikoLeftCentre => self.cfg.taiko.left_centre = vec![vk],
                    KeyBindTarget::TaikoRightCentre => self.cfg.taiko.right_centre = vec![vk],
                    KeyBindTarget::TaikoRightRim => self.cfg.taiko.right_rim = vec![vk],
                    KeyBindTarget::CatchLeft => self.cfg.catch.left = vec![vk],
                    KeyBindTarget::CatchRight => self.cfg.catch.right = vec![vk],
                    KeyBindTarget::CatchDash => self.cfg.catch.dash = vec![vk],
                    KeyBindTarget::Mania4K(i) => {
                        if self.cfg.mania.key_4k.len() < 4 {
                            self.cfg.mania.key_4k.resize(4, 68);
                        }
                        self.cfg.mania.key_4k[i] = vk;
                    }
                    KeyBindTarget::Mania7K(i) => {
                        if self.cfg.mania.key_7k.len() < 7 {
                            self.cfg.mania.key_7k.resize(7, 32);
                        }
                        self.cfg.mania.key_7k[i] = vk;
                    }
                }
                self.listening_bind = None;
                self.bind_started_at = None;
                self.save_cfg();
                self.toast(format!("Keybind diperbarui ke [{}]", input::vk_name(vk)));
            }
        }
    }

    fn render_keybind_row(&mut self, ui: &mut egui::Ui, label: &str, keys: &[i32], target: KeyBindTarget) {
        egui::Frame::none()
            .fill(tokens::SURFACE_CARD)
            .stroke(Stroke::new(1.0_f32, tokens::BORDER_SUBTLE))
            .rounding(Rounding::same(tokens::RADIUS_SM))
            .inner_margin(egui::Margin::symmetric(10.0, 6.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).size(12.5).color(tokens::TEXT_PRIMARY));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let is_waiting = format!("{:?}", self.listening_bind) == format!("{:?}", Some(&target));
                        let btn_text = if is_waiting {
                            "Tekan tombol... (Esc)".to_string()
                        } else if keys.is_empty() {
                            "Belum diatur".to_string()
                        } else {
                            keys.iter().map(|&k| input::vk_name(k)).collect::<Vec<_>>().join(" / ")
                        };

                        let btn = egui::Button::new(
                            RichText::new(btn_text)
                                .monospace()
                                .size(12.0)
                                .color(tokens::TEXT_PRIMARY),
                        )
                        .fill(if is_waiting {
                            tokens::ACCENT_PRIMARY
                        } else {
                            tokens::SURFACE_PREVIEW
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if is_waiting { tokens::ACCENT_SOFT } else { tokens::BORDER_STRONG },
                        ))
                        .min_size(Vec2::new(124.0, 26.0));

                        if ui.add(btn).clicked() {
                            self.listening_bind = Some(target);
                            self.bind_started_at = Some(Instant::now());
                        }
                    });
                });
            });
    }

    fn draw_studio_hud_and_drawer(&mut self, ctx: &egui::Context, screen_rect: Rect) {
        let pointer_in_window = ctx.input(|i| i.pointer.hover_pos().is_some());

        // Floating Studio Command Pill (Top-Right, auto-reveal on hover)
        if pointer_in_window || self.show_panel {
            egui::Area::new(egui::Id::new("studio_hud_pill"))
                .anchor(egui::Align2::RIGHT_TOP, Vec2::new(-12.0, 12.0))
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(tokens::surface_hud())
                        .stroke(Stroke::new(1.0_f32, tokens::BORDER_STRONG))
                        .rounding(Rounding::same(tokens::RADIUS_MD))
                        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let menu_lbl = if self.show_panel { "Tutup Studio" } else { "Studio Aksesoris" };
                                let menu_icon = if self.show_panel { VectorIcon::Close } else { VectorIcon::Wardrobe };
                                if icon_button(ui, menu_icon, menu_lbl, self.show_panel, 28.0)
                                    .on_hover_text("Buka/tutup panel kostumisasi (Klik Kanan / Tab)")
                                    .clicked()
                                {
                                    self.show_panel = !self.show_panel;
                                }

                                if icon_button(ui, VectorIcon::Shuffle, "Acak", false, 28.0)
                                    .on_hover_text("Acak kombinasi aksesoris")
                                    .clicked()
                                {
                                    self.randomize_outfit(ctx);
                                }

                                let mode_lbl = match self.cfg.mode {
                                    1 => if self.cfg.osu.mouse { "osu! Mouse" } else { "osu! Tablet" },
                                    2 => "Taiko",
                                    3 => "Catch",
                                    4 => if self.cfg.mania.is_4k { "Mania 4K" } else { "Mania 7K" },
                                    _ => "osu!",
                                };
                                if icon_button(ui, VectorIcon::Controller, mode_lbl, false, 28.0)
                                    .on_hover_text("Ganti mode permainan secara cepat")
                                    .clicked()
                                {
                                    match (self.cfg.mode, self.cfg.osu.mouse, self.cfg.mania.is_4k) {
                                        (1, false, _) => { self.cfg.osu.mouse = true; }
                                        (1, true, _) => { self.cfg.mode = 2; }
                                        (2, _, _) => { self.cfg.mode = 3; }
                                        (3, _, _) => { self.cfg.mode = 4; self.cfg.mania.is_4k = true; }
                                        (4, _, true) => { self.cfg.mania.is_4k = false; }
                                        _ => { self.cfg.mode = 1; self.cfg.osu.mouse = false; }
                                    }
                                    self.save_cfg();
                                }
                            });
                        });
                });
        }

        // Clean Toast Notification (Bottom-Right)
        if let Some((msg, ts)) = &self.status_toast {
            if ts.elapsed() < Duration::from_secs(4) {
                egui::Area::new(egui::Id::new("studio_toast"))
                    .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-12.0, -12.0))
                    .interactable(false)
                    .show(ctx, |ui| {
                        egui::Frame::none()
                            .fill(tokens::surface_hud())
                            .stroke(Stroke::new(1.0_f32, tokens::BORDER_ACCENT))
                            .rounding(Rounding::same(tokens::RADIUS_SM))
                            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(msg).size(12.0).color(tokens::TEXT_PRIMARY));
                            });
                    });
            }
        }

        if !self.show_panel {
            return;
        }

        // Left Docked Floating Studio Drawer (leaves right cat & peripherals visible for live preview!)
        let drawer_w = (screen_rect.width() * 0.48).clamp(328.0, 392.0);
        let drawer_h = (screen_rect.height() - 24.0).max(240.0);

        egui::Window::new("Bongo Noir Studio")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .fixed_pos(Pos2::new(12.0, 12.0))
            .fixed_size(Vec2::new(drawer_w, drawer_h))
            .show(ctx, |ui| {
                // Studio Header Bar
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(RichText::new("BONGO NOIR STUDIO").strong().size(13.5).color(tokens::TEXT_PRIMARY));
                        ui.label(RichText::new("Kostumisasi langsung tanpa edit config").size(11.0).color(tokens::TEXT_MUTED));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, VectorIcon::Close, "", false, 28.0)
                            .on_hover_text("Tutup panel (Esc / Tab)")
                            .clicked()
                        {
                            self.show_panel = false;
                        }
                    });
                });

                ui.add_space(tokens::SPACE_XS);

                // Segmented Vector Icon Tab Bar
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if icon_button(ui, VectorIcon::Wardrobe, "Aksesoris", self.active_tab == UiTab::Wardrobe, 30.0).clicked() {
                        self.active_tab = UiTab::Wardrobe;
                    }
                    if icon_button(ui, VectorIcon::Controller, "Mode", self.active_tab == UiTab::ModeAndDevice, 30.0).clicked() {
                        self.active_tab = UiTab::ModeAndDevice;
                    }
                    if icon_button(ui, VectorIcon::Keyboard, "Tombol", self.active_tab == UiTab::Keybinds, 30.0).clicked() {
                        self.active_tab = UiTab::Keybinds;
                    }
                    if icon_button(ui, VectorIcon::Sliders, "Layar", self.active_tab == UiTab::StudioDisplay, 30.0).clicked() {
                        self.active_tab = UiTab::StudioDisplay;
                    }
                });

                ui.separator();

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.active_tab {
                        UiTab::Wardrobe => self.ui_wardrobe_tab(ctx, ui),
                        UiTab::ModeAndDevice => self.ui_mode_tab(ui),
                        UiTab::Keybinds => self.ui_keybinds_tab(ui),
                        UiTab::StudioDisplay => self.ui_display_tab(ctx, ui),
                    });
            });
    }

    fn draw_accessory_card(&self, ui: &mut egui::Ui, item: &wardrobe::AccessoryMeta, width: f32) -> bool {
        let equipped = self.is_accessory_equipped(item.id);
        let card_h = 46.0_f32;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, card_h), egui::Sense::click());

        if ui.is_rect_visible(rect) {
            let bg = if equipped {
                tokens::SURFACE_CARD_ACTIVE
            } else if resp.hovered() {
                tokens::SURFACE_CARD_HOVER
            } else {
                tokens::SURFACE_CARD
            };
            let border = if equipped {
                tokens::BORDER_ACCENT
            } else if resp.hovered() {
                tokens::BORDER_STRONG
            } else {
                tokens::BORDER_SUBTLE
            };

            let painter = ui.painter();
            painter.rect(
                rect,
                Rounding::same(tokens::RADIUS_MD),
                bg,
                Stroke::new(if equipped { 1.5_f32 } else { 1.0_f32 }, border),
            );

            // Live Cropped Thumbnail Preview Box (34x34)
            let thumb_rect = Rect::from_min_size(
                Pos2::new(rect.left() + 6.0, rect.center().y - 17.0),
                Vec2::splat(34.0),
            );
            painter.rect_filled(thumb_rect, Rounding::same(tokens::RADIUS_SM), tokens::SURFACE_PREVIEW);

            let rel = format!("img/accessories/{}.png", item.id);
            if let Some(sp) = self.sprites.get(&rel) {
                painter.image(
                    sp.tex.id(),
                    thumb_rect.shrink(3.0),
                    sp.uv_bounds,
                    Color32::WHITE,
                );
            }

            // Item Title
            let text_x = thumb_rect.right() + 8.0;
            let max_text_w = (rect.right() - text_x - if equipped { 22.0 } else { 6.0 }).max(40.0);
            let galley = painter.layout(
                item.name.to_string(),
                egui::FontId::proportional(12.0),
                if equipped { tokens::TEXT_PRIMARY } else { tokens::TEXT_SECONDARY },
                max_text_w,
            );
            painter.galley(
                Pos2::new(text_x, rect.center().y - galley.size().y * 0.5),
                galley,
                tokens::TEXT_PRIMARY,
            );

            // Equipped Vector Check Badge
            if equipped {
                let badge_rect = Rect::from_min_size(
                    Pos2::new(rect.right() - 20.0, rect.center().y - 7.0),
                    Vec2::splat(14.0),
                );
                paint_icon(painter, badge_rect, VectorIcon::Check, tokens::ACCENT_SOFT);
            }
        }

        resp.clicked()
    }

    fn ui_wardrobe_tab(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        // Preset Selector + Action Buttons
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("studio_preset_combo")
                .selected_text("Pilih Preset Outfit...")
                .width((ui.available_width() - 134.0).max(110.0))
                .show_ui(ui, |ui| {
                    for (idx, p) in PRESETS.iter().enumerate() {
                        if ui.selectable_label(false, p.name).clicked() {
                            self.apply_preset(idx);
                        }
                    }
                });

            if icon_button(ui, VectorIcon::Shuffle, "Acak", false, 28.0).clicked() {
                self.randomize_outfit(ctx);
            }
            if icon_button(ui, VectorIcon::Reset, "", false, 28.0)
                .on_hover_text("Lepas semua aksesoris")
                .clicked()
            {
                self.cfg.wardrobe.hat = None;
                self.cfg.wardrobe.glasses = None;
                self.cfg.wardrobe.face.clear();
                self.cfg.wardrobe.neck = None;
                self.cfg.wardrobe.props.clear();
                self.save_cfg();
                self.toast("Semua aksesoris dilepas");
            }
        });

        ui.add_space(tokens::SPACE_XS);

        // Category Filter Pills
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for cat in [
                AccessoryCategory::Hat,
                AccessoryCategory::Glasses,
                AccessoryCategory::Face,
                AccessoryCategory::Neck,
                AccessoryCategory::Props,
            ] {
                let count = CATALOG
                    .iter()
                    .filter(|a| a.category == cat && self.is_accessory_equipped(a.id))
                    .count();
                let title = if count > 0 {
                    format!("{} ({})", cat.label(), count)
                } else {
                    cat.label().to_string()
                };
                let selected = self.active_acc_cat == cat;
                let pill = egui::Button::new(
                    RichText::new(title).size(11.5).color(if selected {
                        tokens::TEXT_PRIMARY
                    } else {
                        tokens::TEXT_SECONDARY
                    }),
                )
                .fill(if selected { tokens::ACCENT_PRIMARY } else { tokens::SURFACE_CARD })
                .rounding(Rounding::same(14.0));
                if ui.add(pill).clicked() {
                    self.active_acc_cat = cat;
                }
            }
        });

        let hint = match self.active_acc_cat {
            AccessoryCategory::Face | AccessoryCategory::Props => "Multi-pilih aktif: kombinasikan beberapa item sekaligus",
            _ => "Pilih satu item dalam kategori ini (klik ulang untuk melepas)",
        };
        ui.label(RichText::new(hint).size(11.0).color(tokens::TEXT_MUTED));

        // 2-Column Visual Thumbnail Cards Grid
        let items: Vec<_> = CATALOG
            .iter()
            .copied()
            .filter(|a| a.category == self.active_acc_cat)
            .collect();

        let col_w = ((ui.available_width() - 8.0) * 0.5).max(130.0);
        let mut clicked_item: Option<wardrobe::AccessoryMeta> = None;

        egui::Grid::new("studio_acc_cards")
            .num_columns(2)
            .spacing([8.0, 8.0])
            .show(ui, |ui| {
                for (i, item) in items.iter().enumerate() {
                    if self.draw_accessory_card(ui, item, col_w) {
                        clicked_item = Some(*item);
                    }
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });

        if let Some(item) = clicked_item {
            self.toggle_accessory(item.id, item.category);
        }

        ui.add_space(tokens::SPACE_SM);
        ui.collapsing(RichText::new("Penyesuaian Posisi & Skala Aksesoris").size(12.0).color(tokens::TEXT_SECONDARY), |ui| {
            let mut changed = false;
            changed |= ui.add(egui::Slider::new(&mut self.cfg.wardrobe.offset_x, -60.0..=60.0).text("Offset X")).changed();
            changed |= ui.add(egui::Slider::new(&mut self.cfg.wardrobe.offset_y, -60.0..=60.0).text("Offset Y")).changed();
            changed |= ui.add(egui::Slider::new(&mut self.cfg.wardrobe.scale, 0.70..=1.35).text("Skala")).changed();
            if ui.button("Reset Transformasi").clicked() {
                self.cfg.wardrobe.offset_x = 0.0;
                self.cfg.wardrobe.offset_y = 0.0;
                self.cfg.wardrobe.scale = 1.0;
                changed = true;
            }
            if changed {
                self.save_cfg();
            }
        });
    }

    fn ui_mode_tab(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        ui.label(RichText::new("Mode Permainan").strong().size(12.5).color(tokens::TEXT_PRIMARY));
        ui.horizontal_wrapped(|ui| {
            changed |= ui.selectable_value(&mut self.cfg.mode, 1, "osu! Standard").changed();
            changed |= ui.selectable_value(&mut self.cfg.mode, 2, "osu!taiko").changed();
            changed |= ui.selectable_value(&mut self.cfg.mode, 3, "osu!catch").changed();
            changed |= ui.selectable_value(&mut self.cfg.mode, 4, "osu!mania").changed();
        });

        ui.separator();

        match self.cfg.mode {
            1 => {
                ui.label(RichText::new("Perangkat Input").strong().size(12.5).color(tokens::TEXT_PRIMARY));
                ui.horizontal(|ui| {
                    changed |= ui.selectable_value(&mut self.cfg.osu.mouse, false, "Tablet + Stylus").changed();
                    changed |= ui.selectable_value(&mut self.cfg.osu.mouse, true, "Gaming Mouse").changed();
                });
                ui.add_space(4.0);
                changed |= ui.checkbox(&mut self.cfg.decoration.left_handed, "Mode Tangan Kidal (Left-Handed)").changed();
                changed |= ui.checkbox(&mut self.cfg.osu.toggle_smoke_bool, "Efek Asap Mode Toggle").changed();

                let idx = if self.cfg.osu.mouse { 0 } else { 1 };
                if self.cfg.decoration.offset_x.len() < 2 { self.cfg.decoration.offset_x.resize(2, 0); }
                if self.cfg.decoration.offset_y.len() < 2 { self.cfg.decoration.offset_y.resize(2, 0); }
                if self.cfg.decoration.scalar.len() < 2 { self.cfg.decoration.scalar.resize(2, 1.0); }

                ui.separator();
                ui.label(RichText::new("Kalibrasi Perangkat").strong().size(12.5).color(tokens::TEXT_PRIMARY));
                changed |= ui.add(egui::Slider::new(&mut self.cfg.decoration.offset_x[idx], -120..=120).text("Geser X")).changed();
                changed |= ui.add(egui::Slider::new(&mut self.cfg.decoration.offset_y[idx], -120..=120).text("Geser Y")).changed();
                changed |= ui.add(egui::Slider::new(&mut self.cfg.decoration.scalar[idx], 0.5..=2.0).text("Skala")).changed();
            }
            4 => {
                ui.label(RichText::new("Konfigurasi Lajur Mania").strong().size(12.5).color(tokens::TEXT_PRIMARY));
                ui.horizontal(|ui| {
                    changed |= ui.selectable_value(&mut self.cfg.mania.is_4k, true, "4K (4 Lajur)").changed();
                    changed |= ui.selectable_value(&mut self.cfg.mania.is_4k, false, "7K (7 Lajur)").changed();
                });
            }
            _ => {
                ui.label(RichText::new("Gunakan tab Tombol untuk menyesuaikan keybind mode ini.").color(tokens::TEXT_SECONDARY));
            }
        }

        ui.separator();
        ui.collapsing(RichText::new("Resolusi Area Layar / Tablet").size(12.0).color(tokens::TEXT_SECONDARY), |ui| {
            changed |= ui.checkbox(&mut self.cfg.resolution.letterboxing, "Aktifkan Letterboxing osu!").changed();
            ui.horizontal(|ui| {
                changed |= ui.add(egui::DragValue::new(&mut self.cfg.resolution.width).prefix("W: ").range(640..=7680)).changed();
                changed |= ui.add(egui::DragValue::new(&mut self.cfg.resolution.height).prefix("H: ").range(480..=4320)).changed();
            });
        });

        if changed {
            self.save_cfg();
        }
    }

    fn ui_keybinds_tab(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Klik kotak tombol untuk merekam input baru secara langsung.")
                .size(11.5)
                .color(tokens::TEXT_MUTED),
        );
        ui.add_space(4.0);

        match self.cfg.mode {
            1 => {
                let k1 = self.cfg.osu.key1.clone();
                let k2 = self.cfg.osu.key2.clone();
                let kw = self.cfg.osu.wave.clone();
                let ks = self.cfg.osu.effective_smoke_keys().to_vec();
                self.render_keybind_row(ui, "Ketukan Kiri (Key 1)", &k1, KeyBindTarget::OsuKey1);
                self.render_keybind_row(ui, "Ketukan Kanan (Key 2)", &k2, KeyBindTarget::OsuKey2);
                self.render_keybind_row(ui, "Lambaian Tangan (Wave)", &kw, KeyBindTarget::OsuWave);
                self.render_keybind_row(ui, "Efek Asap (Smoke)", &ks, KeyBindTarget::OsuSmoke);
            }
            2 => {
                let lr = self.cfg.taiko.left_rim.clone();
                let lc = self.cfg.taiko.left_centre.clone();
                let rc = self.cfg.taiko.right_centre.clone();
                let rr = self.cfg.taiko.right_rim.clone();
                self.render_keybind_row(ui, "Ka Kiri (Left Rim)", &lr, KeyBindTarget::TaikoLeftRim);
                self.render_keybind_row(ui, "Don Kiri (Left Centre)", &lc, KeyBindTarget::TaikoLeftCentre);
                self.render_keybind_row(ui, "Don Kanan (Right Centre)", &rc, KeyBindTarget::TaikoRightCentre);
                self.render_keybind_row(ui, "Ka Kanan (Right Rim)", &rr, KeyBindTarget::TaikoRightRim);
            }
            3 => {
                let cl = self.cfg.catch.left.clone();
                let cr = self.cfg.catch.right.clone();
                let cd = self.cfg.catch.dash.clone();
                self.render_keybind_row(ui, "Gerak Kiri", &cl, KeyBindTarget::CatchLeft);
                self.render_keybind_row(ui, "Gerak Kanan", &cr, KeyBindTarget::CatchRight);
                self.render_keybind_row(ui, "Dash", &cd, KeyBindTarget::CatchDash);
            }
            4 => {
                if self.cfg.mania.is_4k {
                    let k4 = self.cfg.mania.key_4k.clone();
                    for i in 0..4 {
                        let k = k4.get(i).copied().unwrap_or(0);
                        self.render_keybind_row(ui, &format!("Tombol Lajur {}", i + 1), &[k], KeyBindTarget::Mania4K(i));
                    }
                } else {
                    let k7 = self.cfg.mania.key_7k.clone();
                    for i in 0..7 {
                        let k = k7.get(i).copied().unwrap_or(0);
                        self.render_keybind_row(ui, &format!("Tombol Lajur {}", i + 1), &[k], KeyBindTarget::Mania7K(i));
                    }
                }
            }
            _ => {}
        }
    }

    fn ui_display_tab(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let mut changed = false;

        if ui.checkbox(&mut self.cfg.wardrobe.always_on_top, "Selalu di Atas Jendela Lain (Always on Top)").changed() {
            changed = true;
            self.apply_topmost(ctx);
        }

        ui.separator();
        ui.label(RichText::new("Latar Belakang OBS / Chroma Key").strong().size(12.5).color(tokens::TEXT_PRIMARY));
        ui.horizontal_wrapped(|ui| {
            changed |= ui.selectable_value(&mut self.cfg.wardrobe.chroma_mode, 0, "Studio Gelap").changed();
            changed |= ui.selectable_value(&mut self.cfg.wardrobe.chroma_mode, 1, "Hitam Murni").changed();
            changed |= ui.selectable_value(&mut self.cfg.wardrobe.chroma_mode, 2, "Chroma Hijau").changed();
            changed |= ui.selectable_value(&mut self.cfg.wardrobe.chroma_mode, 3, "Chroma Magenta").changed();
        });

        if self.cfg.wardrobe.chroma_mode == 0 {
            if self.cfg.decoration.rgb.len() < 3 {
                self.cfg.decoration.rgb = tokens::BG_SCENIC.to_vec();
            }
            let mut bg_arr = [self.cfg.decoration.rgb[0], self.cfg.decoration.rgb[1], self.cfg.decoration.rgb[2]];
            ui.horizontal(|ui| {
                ui.label("Warna Latar:");
                if ui.color_edit_button_srgb(&mut bg_arr).changed() {
                    self.cfg.decoration.rgb = bg_arr.to_vec();
                    changed = true;
                }
            });
        }

        ui.separator();
        ui.label(RichText::new("Warna Lengan Prosedural (osu!)").strong().size(12.5).color(tokens::TEXT_PRIMARY));
        if self.cfg.osu.paw.len() < 3 { self.cfg.osu.paw = vec![5, 5, 7]; }
        if self.cfg.osu.paw_edge.len() < 3 { self.cfg.osu.paw_edge = vec![228, 230, 238]; }
        let mut paw_rgb = [self.cfg.osu.paw[0], self.cfg.osu.paw[1], self.cfg.osu.paw[2]];
        let mut edge_rgb = [self.cfg.osu.paw_edge[0], self.cfg.osu.paw_edge[1], self.cfg.osu.paw_edge[2]];
        ui.horizontal(|ui| {
            ui.label("Isi Lengan:");
            if ui.color_edit_button_srgb(&mut paw_rgb).changed() {
                self.cfg.osu.paw = paw_rgb.to_vec();
                changed = true;
            }
            ui.label("Garis Tepi:");
            if ui.color_edit_button_srgb(&mut edge_rgb).changed() {
                self.cfg.osu.paw_edge = edge_rgb.to_vec();
                changed = true;
            }
        });

        ui.add_space(4.0);
        if icon_button(ui, VectorIcon::Reset, "Kembalikan Warna Default Hitam Pekat", false, 28.0).clicked() {
            self.cfg.decoration.rgb = tokens::BG_SCENIC.to_vec();
            self.cfg.osu.paw = vec![5, 5, 7];
            self.cfg.osu.paw_edge = vec![228, 230, 238];
            self.cfg.wardrobe.chroma_mode = 0;
            changed = true;
        }

        if changed {
            self.save_cfg();
        }
    }

    fn apply_topmost(&mut self, ctx: &egui::Context) {
        let level = if self.cfg.wardrobe.always_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
        self.last_topmost_applied = self.cfg.wardrobe.always_on_top;
    }
}

impl eframe::App for BongoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(16));

        if self.last_topmost_applied != self.cfg.wardrobe.always_on_top {
            self.apply_topmost(ctx);
        }

        self.handle_keybind_capture();

        let mut toggle_ui = false;
        let mut close_ui = false;
        let mut reload_all = false;
        ctx.input(|i| {
            if self.listening_bind.is_none() {
                if i.key_pressed(egui::Key::Tab) || i.key_pressed(egui::Key::F1) {
                    toggle_ui = true;
                }
                if i.key_pressed(egui::Key::Escape) && self.show_panel {
                    close_ui = true;
                }
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::R) {
                reload_all = true;
            }
        });
        if toggle_ui {
            self.show_panel = !self.show_panel;
        }
        if close_ui {
            self.show_panel = false;
        }
        if reload_all {
            self.cfg = BongoConfig::load_or_create(&self.config_path);
            self.preload_all_textures(ctx);
            self.toast("Konfigurasi & aset HD dimuat ulang");
        }

        let bg_col = self.background_color();
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(bg_col))
            .show(ctx, |ui| {
                let avail = ui.max_rect();
                let resp = ui.interact(avail, egui::Id::new("bongo_stage_bg"), egui::Sense::click());
                if resp.secondary_clicked() {
                    self.show_panel = !self.show_panel;
                }

                let scale = (avail.width() / LOGICAL_W).min(avail.height() / LOGICAL_H).max(0.1);
                let draw_w = LOGICAL_W * scale;
                let draw_h = LOGICAL_H * scale;
                let origin = Pos2::new(
                    avail.left() + (avail.width() - draw_w) * 0.5,
                    avail.top() + (avail.height() - draw_h) * 0.5,
                );

                let painter = ui.painter_at(avail);
                match self.cfg.mode {
                    2 => self.draw_taiko_mode(&painter, origin, scale),
                    3 => self.draw_catch_mode(&painter, origin, scale),
                    4 => self.draw_mania_mode(&painter, origin, scale),
                    _ => self.draw_osu_mode(&painter, origin, scale),
                }

                self.draw_studio_hud_and_drawer(ctx, avail);
            });
    }
}

fn resolve_base_dir() -> PathBuf {
    if Path::new("img").is_dir() {
        return std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("img").is_dir() {
                return dir.to_path_buf();
            }
            if let Some(parent) = dir.parent() {
                if parent.join("img").is_dir() {
                    return parent.to_path_buf();
                }
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn load_app_icon(base_dir: &Path) -> Option<egui::IconData> {
    let icon_src = base_dir.join("img/accessories/hat_crown.png");
    let img = image::open(icon_src).ok()?.resize(64, 64, image::imageops::FilterType::Lanczos3).into_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

fn main() -> eframe::Result<()> {
    let base_dir = resolve_base_dir();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Bongo Noir Studio")
        .with_inner_size([DEFAULT_WIN_W, DEFAULT_WIN_H])
        .with_min_inner_size([612.0, 354.0]);

    if let Some(icon) = load_app_icon(&base_dir) {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    let base_clone = base_dir.clone();
    if eframe::run_native(
        "Bongo Noir Studio",
        options,
        Box::new(move |cc| Ok(Box::new(BongoApp::new(cc, base_clone)))),
    )
    .is_err()
    {
        let mut fallback_vp = egui::ViewportBuilder::default()
            .with_title("Bongo Noir Studio")
            .with_inner_size([DEFAULT_WIN_W, DEFAULT_WIN_H])
            .with_min_inner_size([612.0, 354.0]);
        if let Some(icon) = load_app_icon(&base_dir) {
            fallback_vp = fallback_vp.with_icon(icon);
        }
        let glow_opts = eframe::NativeOptions {
            viewport: fallback_vp,
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        };
        return eframe::run_native(
            "Bongo Noir Studio",
            glow_opts,
            Box::new(move |cc| Ok(Box::new(BongoApp::new(cc, base_dir)))),
        );
    }

    Ok(())
}
