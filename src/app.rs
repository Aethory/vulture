//! App shell — ink sidebar with the Vulture logo and tab routing.

use crate::anim::{ease_in_out, ease_out, lerp_color, PointerFx};
use crate::config::Config;
use crate::theme;
use crate::ui;
use egui::{FontId, Key, RichText, Stroke};
use sysinfo::System;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Dashboard,
    Cleaner,
    Startup,
    Memory,
    Disk,
    Duplicates,
    Uninstaller,
    Privacy,
    Scheduler,
    Settings,
}

/// Every tab, in sidebar order: icon, label, keyboard shortcut.
const NAV: &[(Tab, &str, &str, &str)] = &[
    (Tab::Dashboard, "📊", "Dashboard", "Ctrl+1"),
    (Tab::Cleaner, "🧹", "Smart Clean", "Ctrl+2"),
    (Tab::Startup, "🚀", "Startup", "Ctrl+3"),
    (Tab::Memory, "⚡", "RAM Booster", "Ctrl+4"),
    (Tab::Disk, "💽", "Disk Analyzer", "Ctrl+5"),
    (Tab::Duplicates, "🧬", "Duplicates", "Ctrl+6"),
    (Tab::Uninstaller, "🗑️", "Uninstaller", "Ctrl+7"),
    (Tab::Privacy, "🍪", "Privacy", "Ctrl+8"),
    (Tab::Scheduler, "⏰", "Auto Clean", "Ctrl+9"),
    (Tab::Settings, "⚙️", "Settings", "Ctrl+0"),
];

/// Seconds a tab takes to ease into view.
const TRANSITION: f64 = 0.22;

impl Tab {
    fn from_index(index: usize) -> Option<Tab> {
        NAV.get(index).map(|(tab, _, _, _)| *tab)
    }
}

pub struct VultureApp {
    tab: Tab,
    /// When the current tab was selected — drives the page transition.
    tab_changed_at: f64,
    sys: System,
    config: Config,
    fx: PointerFx,
    dashboard: ui::dashboard::DashboardTab,
    cleaner: ui::cleaner::CleanerTab,
    startup: ui::startup::StartupTab,
    memory: ui::memory::MemoryTab,
    disk: ui::disk::DiskTab,
    duplicates: ui::duplicates::DuplicatesTab,
    uninstaller: ui::uninstaller::UninstallerTab,
    privacy: ui::privacy::PrivacyTab,
    scheduler: ui::scheduler::SchedulerTab,
    settings: ui::settings::SettingsTab,
}

impl VultureApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let config = Config::load();
        let mut fx = PointerFx::default();
        fx.enabled = config.cursor_fx;
        Self {
            tab: Tab::Dashboard,
            tab_changed_at: 0.0,
            sys: System::new()
                .expect("Vulture needs sysinfo to talk to Windows — it failed to start"),
            config,
            fx,
            dashboard: ui::dashboard::DashboardTab::default(),
            cleaner: ui::cleaner::CleanerTab::default(),
            startup: ui::startup::StartupTab::default(),
            memory: ui::memory::MemoryTab::default(),
            disk: ui::disk::DiskTab::default(),
            duplicates: ui::duplicates::DuplicatesTab::default(),
            uninstaller: ui::uninstaller::UninstallerTab::default(),
            privacy: ui::privacy::PrivacyTab::default(),
            scheduler: ui::scheduler::SchedulerTab::default(),
            settings: ui::settings::SettingsTab::default(),
        }
    }

    fn select(&mut self, tab: Tab, now: f64) {
        if self.tab != tab {
            self.tab = tab;
            self.tab_changed_at = now;
        }
    }

    fn paint_logo(ui: &mut egui::Ui, accent: egui::Color32) {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(46.0, 46.0), egui::Sense::hover());
        let id = response.id;
        let hover = ui.ctx().animate_bool_with_time_and_easing(
            id.with("hover"),
            response.hovered(),
            0.25,
            ease_out,
        );

        let painter = ui.painter();
        let lift = hover * 2.0;
        let c = rect.center() - egui::vec2(0.0, lift);

        // Hard shadow behind the badge.
        painter.circle_filled(
            c + egui::vec2(2.5, 2.5),
            23.0,
            lerp_color(theme::INK, accent, 0.35),
        );
        painter.circle_filled(c, 23.0, accent);
        painter.circle_stroke(c, 23.0, egui::Stroke::new(2.5, theme::INK));

        // Bold V beak.
        let left = c + egui::vec2(-11.0, -8.0);
        let right = c + egui::vec2(11.0, -8.0);
        let tip = c + egui::vec2(0.0, 10.0);
        painter.line_segment([left, tip], egui::Stroke::new(6.5, theme::INK));
        painter.line_segment([right, tip], egui::Stroke::new(6.5, theme::INK));

        // A watchful eye.
        painter.circle_filled(c + egui::vec2(-4.5, -9.0), 2.6, theme::PAPER);
        painter.circle_filled(c + egui::vec2(-4.5, -9.0), 1.4, theme::INK);
    }

    /// One sidebar row: a chunky plate that lights up when selected and
    /// slides a touch to the right on hover.
    fn nav_item(
        ui: &mut egui::Ui,
        icon: &str,
        label: &str,
        shortcut: &str,
        selected: bool,
        accent: egui::Color32,
    ) -> egui::Response {
        let height = 38.0;
        let width = ui.available_width();
        let galley = ui.painter().layout_no_wrap(
            format!("{icon}  {label}"),
            FontId::proportional(14.0),
            egui::Color32::PLACEHOLDER,
        );
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
        let id = response.id;

        let ctx = ui.ctx().clone();
        let hover = ctx.animate_bool_with_time_and_easing(
            id.with("hover"),
            response.hovered(),
            0.16,
            ease_out,
        );
        let press = ctx.animate_bool_with_time_and_easing(
            id.with("press"),
            response.is_pointer_button_down_on(),
            0.07,
            ease_out,
        );

        let slide = hover * 4.0 - press * 2.0;
        let fill = if selected {
            accent
        } else {
            lerp_color(theme::SIDEBAR, egui::Color32::from_rgb(48, 42, 35), hover)
        };
        let ink = if selected {
            theme::INK
        } else {
            lerp_color(theme::SIDEBAR_TEXT, egui::Color32::WHITE, hover)
        };

        let body = egui::Rect::from_min_size(rect.min + egui::vec2(slide, 0.0), rect.size());
        let painter = ui.painter();
        painter.rect_filled(body, egui::CornerRadius::same(6), fill);
        if selected {
            painter.rect_stroke(
                body,
                egui::CornerRadius::same(6),
                Stroke::new(2.0, accent),
                egui::StrokeKind::Middle,
            );
        }
        painter.galley(
            body.left_top() + egui::vec2(12.0, (height - galley.size().y) * 0.5),
            galley,
            ink,
        );

        // Faint shortcut hint on the right of the row.
        if !selected {
            let hint = ui.painter().layout_no_wrap(
                shortcut.to_uppercase(),
                FontId::proportional(9.0),
                egui::Color32::PLACEHOLDER,
            );
            painter.galley(
                body.right_top()
                    + egui::vec2(-12.0 - hint.size().x, (height - hint.size().y) * 0.5),
                hint,
                theme::SIDEBAR_MUTED.gamma_multiply(0.35 + hover * 0.65),
            );
        }

        response
    }
}

impl eframe::App for VultureApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let accent = theme::accent(&self.config.accent);
        theme::apply(&ctx, accent);

        let now = ctx.input(|i| i.time);

        // Keyboard shortcuts: Ctrl+1 … Ctrl+0 jump straight to a tab.
        if ctx.input(|i| i.modifiers.ctrl) {
            let keys = [
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
                Key::Num9,
            ];
            for (index, key) in keys.into_iter().enumerate() {
                if ctx.input(|i| i.key_pressed(key)) {
                    if let Some(tab) = Tab::from_index(index) {
                        self.select(tab, now);
                    }
                }
            }
            if ctx.input(|i| i.key_pressed(Key::Num0)) {
                if let Some(tab) = Tab::from_index(9) {
                    self.select(tab, now);
                }
            }
        }

        // Page transition: the incoming tab eases up into place.
        let raw = ((now - self.tab_changed_at) / TRANSITION).clamp(0.0, 1.0) as f32;
        let eased = ease_out(raw);
        let slide = ease_in_out(raw);
        if raw < 1.0 {
            ctx.request_repaint();
        }

        egui::Panel::left("nav")
            .resizable(false)
            .exact_size(238.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::SIDEBAR)
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ui, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    Self::paint_logo(ui, accent);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("VULTURE")
                                .font(FontId::proportional(25.0))
                                .strong()
                                .color(theme::SIDEBAR_TEXT),
                        );
                        ui.label(
                            RichText::new("PC CARE ENGINE")
                                .font(FontId::proportional(9.0))
                                .strong()
                                .color(theme::SIDEBAR_MUTED),
                        );
                    });
                });
                ui.add_space(18.0);

                let mut active_rect: Option<egui::Rect> = None;
                for (tab, icon, label, shortcut) in NAV {
                    let selected = self.tab == *tab;
                    let response = Self::nav_item(ui, icon, label, shortcut, selected, accent);
                    if selected {
                        active_rect = Some(response.rect);
                    }
                    if response.clicked() {
                        self.select(*tab, now);
                    }
                    ui.add_space(4.0);
                }

                // The accent rail slides from tab to tab.
                if let Some(active) = active_rect {
                    let id = ui.make_persistent_id("nav-rail");
                    let target_y = active.center().y;
                    let y = ui
                        .ctx()
                        .animate_value_with_time(id.with("y"), target_y, 0.24);
                    let x = active.min.x - 13.0;
                    let rail =
                        egui::Rect::from_min_size(egui::pos2(x, y - 15.0), egui::vec2(5.0, 30.0));
                    ui.painter()
                        .rect_filled(rail, egui::CornerRadius::same(3), accent);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        ui.hyperlink_to(
                            RichText::new("github.com/aethory/vulture")
                                .small()
                                .color(theme::SIDEBAR_MUTED),
                            "https://github.com/aethory/vulture",
                        );
                    });
                    ui.label(
                        RichText::new("v1.0.0 · MIT · 100% Rust")
                            .small()
                            .color(theme::SIDEBAR_MUTED),
                    );
                    ui.add_space(6.0);
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::PAPER)
                    .inner_margin(egui::Margin::same(22)),
            )
            .show(ui, |ui| {
                // The incoming page fades and slides in.
                ui.set_opacity(0.35 + 0.65 * eased);
                ui.add_space((1.0 - slide) * 16.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| match self.tab {
                        Tab::Dashboard => {
                            self.dashboard
                                .show(ui, &mut self.sys, &mut self.config, accent)
                        }
                        Tab::Cleaner => self.cleaner.show(ui, &mut self.config, accent),
                        Tab::Startup => self.startup.show(ui, accent),
                        Tab::Memory => self.memory.show(ui, accent),
                        Tab::Disk => self.disk.show(ui, accent),
                        Tab::Duplicates => self.duplicates.show(ui, accent),
                        Tab::Uninstaller => self.uninstaller.show(ui, accent),
                        Tab::Privacy => self.privacy.show(ui, accent),
                        Tab::Scheduler => self.scheduler.show(ui, accent),
                        Tab::Settings => self.settings.show(ui, &mut self.config),
                    });
            });

        // The trailing cursor ring and click ripples float above everything.
        self.fx.enabled = self.config.cursor_fx;
        self.fx.paint(&ctx, accent);

        ctx.request_repaint_after(std::time::Duration::from_secs(2));
    }
}
