//! Neo-brutalist theme: paper background, ink borders, hard offset shadows,
//! bold type. Everything visual routes through here so the app re-themes in one place.
//!
//! Every interactive piece animates: cards lift their hard shadow on hover,
//! buttons sink into their shadow when pressed, meters ease towards their
//! new value. The motion itself lives in [`crate::anim`].

use crate::anim::{ease_out, lerp_color};
use egui::{AsIdSalt, Color32, CornerRadius, FontId, Margin, Stroke, Visuals};
use std::cell::RefCell;

// Ink & paper
pub const INK: Color32 = Color32::from_rgb(26, 22, 18);
pub const PAPER: Color32 = Color32::from_rgb(243, 237, 226);
pub const CARD: Color32 = Color32::from_rgb(255, 251, 242);
pub const CARD_HI: Color32 = Color32::from_rgb(247, 241, 230);
pub const MUTED: Color32 = Color32::from_rgb(110, 101, 88);
pub const SIDEBAR: Color32 = Color32::from_rgb(26, 22, 18);
pub const SIDEBAR_TEXT: Color32 = Color32::from_rgb(243, 237, 226);
pub const SIDEBAR_MUTED: Color32 = Color32::from_rgb(168, 158, 144);

// Accent palette
pub const AMBER: Color32 = Color32::from_rgb(255, 176, 0);
pub const TEAL: Color32 = Color32::from_rgb(15, 139, 141);
pub const VIOLET: Color32 = Color32::from_rgb(123, 44, 191);
pub const RED: Color32 = Color32::from_rgb(228, 87, 46);
pub const GREEN: Color32 = Color32::from_rgb(42, 157, 143);

/// How far the hard shadow reaches at rest, and how far it grows on hover.
const SHADOW_REST: f32 = 4.0;
const SHADOW_MAX: f32 = 8.0;
/// Room reserved for the shadow so it never overlaps the next widget.
const SHADOW_MARGIN: i8 = 8;
/// The chrome every card carries: the 16pt inner margin on both sides, the
/// 2pt ink border on both sides and the 8pt the hard shadow needs on the
/// right.
const CARD_CHROME: f32 = 32.0 + 4.0 + SHADOW_MARGIN as f32;
/// The narrowest a stat tile may get before a row has to break.
const TILE_MIN_WIDTH: f32 = 148.0;
/// The widest a stat tile gets — beyond that it only looks empty.
const TILE_MAX_WIDTH: f32 = 190.0;
/// Duration of the hover transition, in seconds.
const HOVER_TIME: f32 = 0.18;
/// Duration of the press transition, in seconds.
const PRESS_TIME: f32 = 0.07;

thread_local! {
    static CURRENT_ACCENT: RefCell<Color32> = const { RefCell::new(AMBER) };
}

/// The accent colour currently in use. [`apply`] refreshes it every frame so
/// widgets can tint themselves without having to thread the colour around.
pub fn current_accent() -> Color32 {
    CURRENT_ACCENT.with(|c| *c.borrow())
}

/// Resolve the persisted accent choice to a colour.
pub fn accent(name: &str) -> Color32 {
    match name {
        "teal" => TEAL,
        "violet" => VIOLET,
        _ => AMBER,
    }
}

pub fn apply(ctx: &egui::Context, accent: Color32) {
    CURRENT_ACCENT.with(|c| *c.borrow_mut() = accent);

    let mut visuals = Visuals::light();
    visuals.panel_fill = PAPER;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = Color32::from_rgb(250, 248, 240);
    visuals.faint_bg_color = CARD_HI;
    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.5, INK);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(2.0, INK);
    visuals.widgets.inactive.bg_fill = CARD_HI;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.5, INK);
    visuals.widgets.inactive.bg_stroke = Stroke::new(2.0, INK);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(255, 244, 214);
    visuals.widgets.hovered.fg_stroke = Stroke::new(2.0, INK);
    visuals.widgets.hovered.bg_stroke = Stroke::new(2.0, INK);
    visuals.widgets.active.bg_fill = accent;
    visuals.widgets.active.fg_stroke = Stroke::new(2.0, INK);
    visuals.widgets.active.bg_stroke = Stroke::new(2.0, INK);
    visuals.selection.bg_fill = accent.linear_multiply(0.45);
    visuals.selection.stroke = Stroke::new(2.0, INK);
    visuals.override_text_color = Some(INK);
    visuals.striped = false;
    visuals.window_stroke = Stroke::new(2.5, INK);
    visuals.window_corner_radius = CornerRadius::same(6);
    ctx.set_visuals(visuals);

    ctx.global_style_mut(|style| {
        style.animation_time = HOVER_TIME;
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.scroll.bar_width = 14.0;
        style.spacing.scroll.handle_min_length = 28.0;
        style.spacing.scroll.floating = false;
        style.spacing.slider_width = 14.0;
        style.interaction.selectable_labels = false;
    });
}

// ---------------------------------------------------------------------------
// Building blocks
// ---------------------------------------------------------------------------

/// The signature brutalist card: ink-bordered cream panel with a hard
/// offset shadow (a solid black slab peeking out bottom-right).
///
/// The slab grows and the border warms toward the accent as the pointer
/// moves over the card.
pub fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    card_inner(ui, None, add)
}

/// A card with a pinned outer width.
///
/// The content is squeezed into the space that is left after the margins,
/// so long captions wrap instead of pushing the card over the edge of the
/// window.
pub fn card_width(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    card_inner(ui, Some(width), add)
}

fn card_inner(ui: &mut egui::Ui, width: Option<f32>, add: impl FnOnce(&mut egui::Ui)) {
    let accent = current_accent();

    // Reserve a slot *behind* the card so the hard shadow can be drawn once
    // we finally know how big the card turned out to be.
    let shadow_idx = ui.painter().add(egui::Shape::Noop);

    let mut prepared = egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(2.0, INK))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(16))
        .outer_margin(Margin {
            left: 0,
            top: 0,
            right: SHADOW_MARGIN,
            bottom: SHADOW_MARGIN,
        })
        .begin(ui);

    if let Some(width) = width {
        // Pin the content to an exact width so the card is exactly as wide
        // as we promised and its text wraps inside it.
        let inner = (width - CARD_CHROME).max(48.0);
        prepared.content_ui.set_max_width(inner);
        prepared.content_ui.set_min_width(inner);
    }

    // Cards always stack their content vertically — even when the card
    // itself sits inside a horizontal row. Without this the card would
    // inherit the row's layout and lay its contents out side by side.
    prepared.content_ui.vertical(|ui| add(ui));

    // A pure hover target — it never swallows clicks from the widgets inside.
    let response = prepared.allocate_space(ui);
    let rect = response.rect;
    let anim_id =
        ui.make_persistent_id(("card", rect.min.x.round() as i32, rect.min.y.round() as i32));
    let hover = ui.ctx().animate_bool_with_time_and_easing(
        anim_id.with("hover"),
        response.hovered(),
        HOVER_TIME,
        ease_out,
    );

    // The hard shadow: an ink slab peeking out of the bottom-right corner.
    let card_rect = prepared.frame.widget_rect(prepared.content_ui.min_rect());
    let push = SHADOW_REST + hover * (SHADOW_MAX - SHADOW_REST);
    let shadow_rect =
        egui::Rect::from_min_max(card_rect.min, card_rect.max + egui::vec2(push, push));
    ui.painter().set(
        shadow_idx,
        egui::Shape::rect_filled(shadow_rect, CornerRadius::same(6), INK),
    );

    // Hover feedback: warmer paper, accent-tinted border.
    prepared.frame.fill = lerp_color(CARD, lerp_color(CARD, accent, 0.14), hover);
    prepared.frame.stroke = Stroke::new(2.0, lerp_color(INK, accent, hover * 0.8));
    prepared.paint(ui);
}

/// A chunky neo-brutalist button: hard offset shadow, ink border and a press
/// that collapses the shadow underneath the body.
pub fn brutal_button(
    ui: &mut egui::Ui,
    text: &str,
    fill: Color32,
    text_color: Color32,
    font: FontId,
    min_size: egui::Vec2,
) -> egui::Response {
    let enabled = ui.is_enabled();
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font, Color32::PLACEHOLDER);
    let pad = egui::vec2(24.0, 14.0);
    let body_size = egui::vec2(
        (galley.size().x + pad.x).max(min_size.x),
        (galley.size().y + pad.y).max(min_size.y),
    );
    let (rect, response) = ui.allocate_exact_size(
        body_size + egui::vec2(SHADOW_MAX, SHADOW_MAX),
        egui::Sense::click(),
    );
    let id = response.id;

    let ctx = ui.ctx().clone();
    let hover = if enabled {
        ctx.animate_bool_with_time_and_easing(
            id.with("hover"),
            response.hovered(),
            HOVER_TIME,
            ease_out,
        )
    } else {
        0.0
    };
    let press = if enabled {
        ctx.animate_bool_with_time_and_easing(
            id.with("press"),
            response.is_pointer_button_down_on(),
            PRESS_TIME,
            ease_out,
        )
    } else {
        0.0
    };

    // Pressing pushes the body down-right and pulls the shadow in behind it.
    let sink = press * 1.8;
    let push = (SHADOW_REST + hover * 1.5) * (1.0 - press);
    let body = egui::Rect::from_min_size(rect.min + egui::vec2(sink, sink), body_size);
    let shadow = egui::Rect::from_min_max(body.min, body.max + egui::vec2(push, push));

    let painter = ui.painter();
    let body_fill = if enabled {
        lerp_color(fill, Color32::WHITE, hover * 0.16)
    } else {
        lerp_color(fill, CARD_HI, 0.75)
    };
    let ink = if enabled { INK } else { MUTED };
    painter.add(egui::Shape::rect_filled(
        shadow,
        CornerRadius::same(6),
        if enabled { INK } else { MUTED },
    ));
    painter.add(egui::Shape::rect_filled(
        body,
        CornerRadius::same(6),
        body_fill,
    ));
    painter.add(egui::Shape::rect_stroke(
        body,
        CornerRadius::same(6),
        Stroke::new(2.5, ink),
        egui::StrokeKind::Middle,
    ));
    painter.galley(
        body.center() - galley.size() / 2.0,
        galley,
        if enabled { text_color } else { MUTED },
    );

    response
}

pub fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text.to_uppercase())
            .font(FontId::proportional(30.0))
            .strong()
            .color(INK),
    );
    // A short accent rule anchors the heading.
    let (_, rect) = ui.allocate_space(egui::vec2(52.0, 5.0));
    ui.painter()
        .rect_filled(rect, CornerRadius::same(3), current_accent());
}

pub fn subtitle(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .font(FontId::proportional(13.0))
            .color(MUTED),
    );
}

pub fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text.to_uppercase())
            .font(FontId::proportional(11.0))
            .strong()
            .color(MUTED),
    );
}

pub fn primary_button(ui: &mut egui::Ui, text: &str, accent: Color32) -> egui::Response {
    brutal_button(
        ui,
        &text.to_uppercase(),
        accent,
        INK,
        FontId::proportional(15.0),
        egui::vec2(0.0, 42.0),
    )
}

pub fn danger_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    brutal_button(
        ui,
        &text.to_uppercase(),
        RED,
        Color32::from_rgb(255, 251, 242),
        FontId::proportional(13.0),
        egui::vec2(0.0, 34.0),
    )
}

pub fn ghost_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    brutal_button(
        ui,
        &text.to_uppercase(),
        CARD_HI,
        INK,
        FontId::proportional(13.0),
        egui::vec2(0.0, 34.0),
    )
}

/// A chunky ON/OFF pill — very neo-brutalism. The knob slides smoothly
/// between the two ends.
pub fn toggle_switch(ui: &mut egui::Ui, on: &mut bool, accent: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(58.0, 28.0), egui::Sense::click());
    let id = response.id;

    let ctx = ui.ctx().clone();
    let t = ctx.animate_bool_with_time_and_easing(id.with("state"), *on, 0.20, ease_out);
    let press = ctx.animate_bool_with_time_and_easing(
        id.with("press"),
        response.is_pointer_button_down_on(),
        PRESS_TIME,
        ease_out,
    );

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(14), lerp_color(CARD_HI, accent, t));
    painter.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(2.0, INK),
        egui::StrokeKind::Middle,
    );

    let knob_r = 9.0;
    let travel = rect.width() - knob_r * 2.0 - 9.0;
    let cx = rect.left() + 4.0 + knob_r + t * travel;
    let cy = rect.center().y - press;
    painter.circle_filled(egui::pos2(cx, cy), knob_r + 1.5, INK);
    painter.circle_filled(
        egui::pos2(cx, cy),
        knob_r,
        lerp_color(PAPER, Color32::WHITE, t),
    );

    if response.clicked() {
        *on = !*on;
    }
    response
}

/// A little number card: a caption, a big value and a quiet sub-line.
pub struct StatTile {
    pub label: &'static str,
    pub value: String,
    pub sub: String,
    pub color: Color32,
}

/// Lays out stat tiles so they always fit the width they are given: the row
/// breaks into more lines when the window gets narrow, and every tile is
/// given exactly the width it needs — nothing spills over the edge.
pub fn stat_row(ui: &mut egui::Ui, tiles: &[StatTile]) {
    if tiles.is_empty() {
        return;
    }

    let spacing = ui.spacing().item_spacing.x;
    let avail = ui.available_width();
    let cols =
        (((avail + spacing) / (TILE_MIN_WIDTH + spacing)).floor() as usize).clamp(1, tiles.len());
    // egui rounds widget positions to whole points, so leave a sliver of
    // slack — otherwise a row can end up a fraction of a point too wide.
    let per_col = (avail - spacing * (cols as f32 - 1.0)) / cols as f32;
    let tile_w = (per_col.floor() - 0.5).clamp(0.0, TILE_MAX_WIDTH);

    for chunk in tiles.chunks(cols) {
        ui.horizontal(|ui| {
            for tile in chunk {
                stat_tile(ui, tile_w, tile);
            }
        });
    }
}

/// A stat tile of a fixed width. Long captions wrap inside the tile rather
/// than stretching it.
pub fn stat_tile(ui: &mut egui::Ui, width: f32, tile: &StatTile) {
    let inner = (width - CARD_CHROME).max(48.0);
    card_width(ui, width, |ui| {
        // Keep it compact enough that two tiles still fit in a narrow column.
        ui.set_min_size(egui::vec2(inner, 88.0));
        ui.label(
            egui::RichText::new(tile.label.to_uppercase())
                .font(FontId::proportional(10.0))
                .strong()
                .color(MUTED),
        );
        ui.label(
            egui::RichText::new(&tile.value)
                .font(FontId::proportional(22.0))
                .strong()
                .color(tile.color),
        );
        ui.label(
            egui::RichText::new(&tile.sub)
                .font(FontId::proportional(10.5))
                .color(MUTED),
        );
    });
}

/// A chunky ink-bordered meter that eases towards its new value.
pub fn meter(ui: &mut egui::Ui, fraction: f32, accent: Color32, id_salt: impl AsIdSalt) {
    let id = ui.make_persistent_id(("meter", id_salt));
    let value = ui
        .ctx()
        .animate_value_with_time(id, fraction.clamp(0.0, 1.0), 0.45);

    let width = ui.available_width();
    let (_, rect) = ui.allocate_space(egui::vec2(width, 22.0));
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(4), CARD_HI);
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(2.0, INK),
        egui::StrokeKind::Middle,
    );
    let inner_w = (rect.width() - 4.0) * value;
    if inner_w > 2.0 {
        let fill = egui::Rect::from_min_size(
            rect.min + egui::vec2(2.0, 2.0),
            egui::vec2(inner_w, rect.height() - 4.0),
        );
        painter.rect_filled(fill, CornerRadius::same(2), accent);
    }
}

// ---------------------------------------------------------------------------
// Banners & tags
// ---------------------------------------------------------------------------

fn banner(
    ui: &mut egui::Ui,
    text: &str,
    fill: Color32,
    stroke: Color32,
    label: &str,
    ink: Color32,
) {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(2.0, stroke))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("{label} — {text}"))
                        .strong()
                        .color(ink),
                );
            });
        });
}

pub fn success_banner(ui: &mut egui::Ui, text: &str) {
    banner(
        ui,
        text,
        Color32::from_rgb(226, 245, 234),
        GREEN,
        "DONE",
        Color32::from_rgb(23, 71, 46),
    );
}

pub fn error_banner(ui: &mut egui::Ui, text: &str) {
    banner(
        ui,
        text,
        Color32::from_rgb(252, 228, 220),
        RED,
        "ERROR",
        Color32::from_rgb(95, 31, 15),
    );
}

pub fn info_banner(ui: &mut egui::Ui, text: &str) {
    banner(ui, text, Color32::from_rgb(236, 230, 216), INK, "NOTE", INK);
}

/// Small bordered tag, e.g. for "ADMIN" or counts.
pub fn tag(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(INK)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text.to_uppercase())
                    .font(FontId::proportional(9.0))
                    .strong()
                    .color(PAPER),
            );
        });
}

/// A little keyboard-shortcut chip, e.g. "CTRL+1".
pub fn shortcut_chip(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(CARD_HI)
        .stroke(Stroke::new(1.5, INK))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text.to_uppercase())
                    .font(FontId::proportional(9.0))
                    .strong()
                    .color(MUTED),
            );
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render a row of stat tiles at a given content width and report how
    /// wide the row ended up. Used to keep the layout from spilling.
    fn row_width(width: f32, count: usize) -> f32 {
        let ctx = egui::Context::default();
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(width, 800.0),
            )),
            ..Default::default()
        };
        let mut used = 0.0;
        let mut output = ctx.run_ui(raw, |ui| {
            let tiles: Vec<StatTile> = (0..count)
                .map(|i| StatTile {
                    label: "CPU",
                    value: format!("{i}%"),
                    sub: "of 121 GB on C:".to_string(),
                    color: INK,
                })
                .collect();
            stat_row(ui, &tiles);
            used = ui.min_rect().width();
        });
        output.textures_delta.clear();
        used
    }

    #[test]
    fn stat_tiles_fit_their_row() {
        for width in [900.0_f32, 700.0, 500.0, 320.0] {
            let used = row_width(width, 4);
            println!("width {width} -> row {used}");
            assert!(
                used <= width,
                "tiles overflow at width {width}: used {used}"
            );
        }
    }
}
