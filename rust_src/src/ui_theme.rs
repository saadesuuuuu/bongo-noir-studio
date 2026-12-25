//! UI/UX Pro Max Design System Tokens & Vector Icon Primitives
//! Zero emojis as structural UI icons — all icons are crisp procedural vector paths
//! with uniform 1.75px stroke weight, semantic tokens, 8dp spacing rhythm, and WCAG AA contrast.

use eframe::egui::{self, Color32, Pos2, Rect, Rounding, Stroke, Vec2};

pub mod tokens {
    use super::Color32;

    // Surface Hierarchy (Dark Studio Glass)
    pub const BG_SCENIC: [u8; 3] = [18, 20, 28];
    pub fn surface_drawer() -> Color32 { Color32::from_rgba_unmultiplied(15, 17, 24, 246) }
    pub fn surface_hud() -> Color32 { Color32::from_rgba_unmultiplied(15, 17, 24, 232) }
    pub const SURFACE_CARD: Color32 = Color32::from_rgb(24, 27, 38);
    pub const SURFACE_CARD_HOVER: Color32 = Color32::from_rgb(33, 37, 52);
    pub const SURFACE_CARD_ACTIVE: Color32 = Color32::from_rgb(36, 46, 78);
    pub const SURFACE_PREVIEW: Color32 = Color32::from_rgb(18, 20, 29);

    // Borders & Dividers (>=3:1 non-text contrast where interactive)
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(44, 49, 68);
    pub const BORDER_STRONG: Color32 = Color32::from_rgb(68, 76, 104);
    pub const BORDER_ACCENT: Color32 = Color32::from_rgb(99, 140, 255);

    // Brand Accent (Crisp Studio Indigo-Blue)
    pub const ACCENT_PRIMARY: Color32 = Color32::from_rgb(79, 122, 255);
    pub const ACCENT_SOFT: Color32 = Color32::from_rgb(142, 172, 255);

    // Typography (WCAG AA >=4.5:1 against SURFACE_DRAWER & SURFACE_CARD)
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(244, 246, 252);   // ~16.5:1
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(176, 184, 206); // ~8.2:1
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(138, 146, 170);     // ~5.1:1

    // 4/8dp Spacing Scale
    pub const SPACE_XS: f32 = 4.0;
    pub const SPACE_SM: f32 = 8.0;
    pub const SPACE_MD: f32 = 12.0;
    pub const SPACE_LG: f32 = 16.0;
    pub const RADIUS_SM: f32 = 6.0;
    pub const RADIUS_MD: f32 = 8.0;
    pub const RADIUS_LG: f32 = 12.0;
}

#[derive(Debug, Clone, Copy)]
pub enum VectorIcon {
    Wardrobe,
    Controller,
    Keyboard,
    Sliders,
    Shuffle,
    Close,
    Check,
    Reset,
}

/// Draws crisp 1.75px-stroke Phosphor-style vector icons inside `rect`
pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: VectorIcon, color: Color32) {
    let s = Stroke::new(1.75_f32, color);
    let c = rect.center();
    let r = (rect.width().min(rect.height()) * 0.42).max(4.0);

    match icon {
        VectorIcon::Wardrobe => {
            // Hanger / Wardrobe vector icon
            painter.circle_stroke(Pos2::new(c.x, c.y - r * 0.55), r * 0.22, s);
            let top = Pos2::new(c.x, c.y - r * 0.30);
            let left = Pos2::new(c.x - r * 0.95, c.y + r * 0.55);
            let right = Pos2::new(c.x + r * 0.95, c.y + r * 0.55);
            painter.line_segment([top, left], s);
            painter.line_segment([top, right], s);
            painter.line_segment([left, right], s);
        }
        VectorIcon::Controller => {
            // Gamepad / Mode outline
            let body = Rect::from_center_size(c, Vec2::new(r * 1.85, r * 1.15));
            painter.rect_stroke(body, Rounding::same(r * 0.45), s);
            // D-pad cross
            let lc = Pos2::new(c.x - r * 0.42, c.y);
            painter.line_segment([Pos2::new(lc.x - r * 0.22, lc.y), Pos2::new(lc.x + r * 0.22, lc.y)], s);
            painter.line_segment([Pos2::new(lc.x, lc.y - r * 0.22), Pos2::new(lc.x, lc.y + r * 0.22)], s);
            // Action dots
            painter.circle_filled(Pos2::new(c.x + r * 0.35, c.y + r * 0.12), 1.4, color);
            painter.circle_filled(Pos2::new(c.x + r * 0.56, c.y - r * 0.12), 1.4, color);
        }
        VectorIcon::Keyboard => {
            // Mechanical keyboard outline + key grid
            let body = Rect::from_center_size(c, Vec2::new(r * 1.9, r * 1.25));
            painter.rect_stroke(body, Rounding::same(2.5), s);
            for dx in [-0.48_f32, 0.0, 0.48] {
                painter.circle_filled(Pos2::new(c.x + r * dx, c.y - r * 0.20), 1.3, color);
            }
            painter.line_segment(
                [Pos2::new(c.x - r * 0.48, c.y + r * 0.24), Pos2::new(c.x + r * 0.48, c.y + r * 0.24)],
                s,
            );
        }
        VectorIcon::Sliders => {
            // Studio tuning sliders
            for (i, knob_x) in [(-0.55_f32, -0.25_f32), (0.0, 0.35), (0.55, -0.15)].iter().enumerate() {
                let y = c.y + knob_x.0 * r;
                let _ = i;
                painter.line_segment([Pos2::new(c.x - r * 0.85, y), Pos2::new(c.x + r * 0.85, y)], s);
                painter.circle_filled(Pos2::new(c.x + knob_x.1 * r, y), 2.3, color);
            }
        }
        VectorIcon::Shuffle => {
            // Crisscross shuffle arrows
            let l1 = Pos2::new(c.x - r * 0.80, c.y - r * 0.45);
            let l2 = Pos2::new(c.x - r * 0.80, c.y + r * 0.45);
            let r1 = Pos2::new(c.x + r * 0.75, c.y - r * 0.45);
            let r2 = Pos2::new(c.x + r * 0.75, c.y + r * 0.45);
            painter.line_segment([l1, r2], s);
            painter.line_segment([l2, r1], s);
            // Arrowheads
            painter.line_segment([r1, Pos2::new(r1.x - r * 0.32, r1.y - r * 0.22)], s);
            painter.line_segment([r2, Pos2::new(r2.x - r * 0.32, r2.y + r * 0.22)], s);
        }
        VectorIcon::Close => {
            let d = r * 0.62;
            painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], s);
            painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], s);
        }
        VectorIcon::Check => {
            let p1 = Pos2::new(c.x - r * 0.65, c.y + r * 0.05);
            let p2 = Pos2::new(c.x - r * 0.15, c.y + r * 0.55);
            let p3 = Pos2::new(c.x + r * 0.72, c.y - r * 0.48);
            painter.line_segment([p1, p2], s);
            painter.line_segment([p2, p3], s);
        }
        VectorIcon::Reset => {
            painter.circle_stroke(c, r * 0.68, s);
            painter.line_segment(
                [Pos2::new(c.x, c.y - r * 0.68), Pos2::new(c.x + r * 0.38, c.y - r * 0.95)],
                s,
            );
        }
    }
}

/// Interactive button with leading vector icon, stable bounds (zero layout shift), and accessible hover hint
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: VectorIcon,
    label: &str,
    active: bool,
    min_h: f32,
) -> egui::Response {
    let font_id = egui::FontId::proportional(12.5);
    let text_col = if active {
        tokens::TEXT_PRIMARY
    } else {
        tokens::TEXT_SECONDARY
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font_id, text_col);
    let icon_sz = 14.0_f32;
    let pad_x = 10.0_f32;
    let gap = if label.is_empty() { 0.0 } else { 6.0 };
    let desired = Vec2::new(
        pad_x * 2.0 + icon_sz + gap + galley.size().x,
        min_h.max(28.0),
    );

    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if active {
            tokens::ACCENT_PRIMARY
        } else if resp.is_pointer_button_down_on() {
            tokens::SURFACE_CARD_ACTIVE
        } else if resp.hovered() {
            tokens::SURFACE_CARD_HOVER
        } else {
            tokens::SURFACE_CARD
        };
        let border = if active {
            tokens::ACCENT_SOFT
        } else if resp.hovered() {
            tokens::BORDER_STRONG
        } else {
            tokens::BORDER_SUBTLE
        };

        ui.painter().rect(
            rect,
            Rounding::same(tokens::RADIUS_SM),
            bg,
            Stroke::new(1.0_f32, border),
        );

        let icon_rect = Rect::from_min_size(
            Pos2::new(rect.left() + pad_x, rect.center().y - icon_sz * 0.5),
            Vec2::splat(icon_sz),
        );
        let fg = if active || resp.hovered() {
            tokens::TEXT_PRIMARY
        } else {
            tokens::TEXT_SECONDARY
        };
        paint_icon(ui.painter(), icon_rect, icon, fg);

        if !label.is_empty() {
            let text_pos = Pos2::new(
                icon_rect.right() + gap,
                rect.center().y - galley.size().y * 0.5,
            );
            ui.painter().galley(text_pos, galley, fg);
        }
    }
    resp
}
