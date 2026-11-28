//! Settings tab — appearance, data folder, stats, about.

use crate::anim::ease_out;
use crate::theme;

pub struct SettingsTab {
    confirm_reset: bool,
    note: Option<String>,
}

impl Default for SettingsTab {
    fn default() -> Self {
        Self {
            confirm_reset: false,
            note: None,
        }
    }
}

const ACCENTS: &[(&str, &str)] = &[("amber", "Amber"), ("teal", "Teal"), ("violet", "Violet")];

impl SettingsTab {
    /// A clickable colour swatch that lifts and glows on hover.
    fn swatch(ui: &mut egui::Ui, swatch: egui::Color32, label: &str, selected: bool) -> bool {
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(84.0, 52.0), egui::Sense::click());
        let id = response.id;
        let hover = ui
            .ctx()
            .animate_bool_with_time_and_easing(id.with("hover"), response.hovered(), 0.18, ease_out);

        let lift = hover * 2.0;
        let body = egui::Rect::from_min_size(rect.min - egui::vec2(0.0, lift), rect.size());
        let painter = ui.painter();

        // Hard shadow.
        painter.rect_filled(
            egui::Rect::from_min_max(body.min, body.max + egui::vec2(3.0, 3.0)),
            egui::CornerRadius::same(6),
            theme::INK,
        );
        painter.rect_filled(body, egui::CornerRadius::same(6), swatch);
        painter.rect_stroke(
            body,
            egui::CornerRadius::same(6),
            egui::Stroke::new(if selected { 3.5 } else { 2.0 }, theme::INK),
            egui::StrokeKind::Middle,
        );

        let galley = ui.painter().layout_no_wrap(
            label.to_uppercase(),
            egui::FontId::proportional(11.0),
            egui::Color32::PLACEHOLDER,
        );
        painter.galley(
            body.center() - galley.size() / 2.0,
            galley,
            theme::INK,
        );

        response.clicked()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, config: &mut crate::config::Config) {
        theme::heading(ui, "Settings");
        theme::subtitle(ui, "Make Vulture yours. Nothing here phones home — there is no home.");
        ui.add_space(14.0);

        ui.columns(2, |cols| {
            // Left column — appearance + data
            theme::card(&mut cols[0], |ui| {
                theme::section_label(ui, "Accent");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    for (key, label) in ACCENTS {
                        let swatch = theme::accent(key);
                        let selected = config.accent == *key;
                        if Self::swatch(ui, swatch, label, selected) {
                            config.accent = key.to_string();
                            config.save();
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Used for buttons, highlights and the V.")
                        .small()
                        .color(theme::MUTED),
                );

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(10.0);

                theme::section_label(ui, "Motion");
                ui.add_space(8.0);
                let mut motion = config.cursor_fx;
                ui.horizontal(|ui| {
                    if theme::toggle_switch(ui, &mut motion, theme::current_accent()).changed() {
                        config.cursor_fx = motion;
                        config.save();
                    }
                    ui.label(
                        egui::RichText::new("Trailing cursor ring and click ripples")
                            .color(theme::INK),
                    );
                });
                ui.label(
                    egui::RichText::new("Turn it off if you prefer the plain Windows pointer.")
                        .small()
                        .color(theme::MUTED),
                );

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(10.0);

                theme::section_label(ui, "Your data");
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(crate::config::data_dir().display().to_string())
                        .font(egui::FontId::monospace(11.0))
                        .color(theme::INK),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if theme::ghost_button(ui, "Open data folder").clicked() {
                        let _ = std::process::Command::new("explorer")
                            .arg(crate::config::data_dir())
                            .spawn();
                    }
                    if !self.confirm_reset {
                        if theme::ghost_button(ui, "Reset stats").clicked() {
                            self.confirm_reset = true;
                        }
                    } else {
                        if theme::danger_button(ui, "Confirm reset").clicked() {
                            config.reset_stats();
                            self.confirm_reset = false;
                            self.note = Some("Lifetime stats wiped. Fresh start.".to_string());
                        }
                        if theme::ghost_button(ui, "Keep").clicked() {
                            self.confirm_reset = false;
                        }
                    }
                });
                if let Some(note) = &self.note {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(note).small().color(theme::GREEN));
                }
            });

            // Right column — about
            theme::card(&mut cols[1], |ui| {
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("VULTURE")
                        .font(egui::FontId::proportional(46.0))
                        .strong()
                        .color(theme::INK),
                );
                ui.label(
                    egui::RichText::new("PC CARE ENGINE")
                        .font(egui::FontId::proportional(13.0))
                        .strong()
                        .color(theme::MUTED),
                );
                ui.add_space(10.0);
                ui.label(egui::RichText::new("v1.0.0 · MIT License").strong().color(theme::INK));
                ui.label(
                    egui::RichText::new("Built 100% in Rust. No telemetry, no accounts, no network calls, no installer upsells.")
                        .small()
                        .color(theme::MUTED),
                );
                ui.add_space(10.0);
                ui.hyperlink_to("github.com/aethory/vulture", "https://github.com/aethory/vulture");
                ui.hyperlink_to("Report a bug", "https://github.com/aethory/vulture/issues");
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
                theme::section_label(ui, "Guarantees");
                ui.add_space(6.0);
                for line in [
                    "Files are moved to the Recycle Bin — never destroyed",
                    "Startup entries are backed up before any change",
                    "Critical Windows processes are never touched",
                    "Free forever — MIT licensed, always",
                ] {
                    ui.label(egui::RichText::new(format!("•  {line}")).small().color(theme::INK));
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
                theme::section_label(ui, "Shortcuts");
                ui.add_space(6.0);
                for (keys, what) in [
                    ("Ctrl+1 … Ctrl+0", "Jump between tabs"),
                    ("Space / Enter", "Activate the focused control"),
                    ("Esc", "Close a dialog"),
                ] {
                    ui.horizontal(|ui| {
                        theme::shortcut_chip(ui, keys);
                        ui.label(egui::RichText::new(what).small().color(theme::MUTED));
                    });
                }
            });
        });
    }
}
