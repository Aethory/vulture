//! RAM Booster tab — working-set trim + process triage.

use crate::core::memory::{self, MemoryStats, ProcInfo};
use crate::theme;
use crate::ui::{fmt_bytes, fmt_gb, fmt_uptime};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::System;

/// How often the worker publishes a fresh snapshot.
const REFRESH: Duration = Duration::from_millis(2_500);
/// How often the worker checks for commands.
const TICK: Duration = Duration::from_millis(120);

enum Command {
    Boost,
    Refresh,
    Kill(ProcInfo),
}

enum Action {
    Boosted(usize),
    Ended(String, Result<(), String>),
}

pub struct MemoryTab {
    stats: Option<MemoryStats>,
    stats_rx: Option<Receiver<MemoryStats>>,
    action_rx: Option<Receiver<Action>>,
    cmd_tx: Option<Sender<Command>>,
    boosting: bool,
    boost_note: Option<String>,
    kill_error: Option<String>,
    confirm_kill: Option<(u32, Instant)>,
}

impl Default for MemoryTab {
    fn default() -> Self {
        Self {
            stats: None,
            stats_rx: None,
            action_rx: None,
            cmd_tx: None,
            boosting: false,
            boost_note: None,
            kill_error: None,
            confirm_kill: None,
        }
    }
}

impl MemoryTab {
    /// Start the background sampler. It owns its own `System` so the UI
    /// thread never has to walk the process table.
    fn start_worker(&mut self) {
        let (stats_tx, stats_rx) = mpsc::channel::<MemoryStats>();
        let (cmd_tx, cmd_rx) = mpsc::channel::<Command>();
        let (act_tx, act_rx) = mpsc::channel::<Action>();
        self.stats_rx = Some(stats_rx);
        self.cmd_tx = Some(cmd_tx);
        self.action_rx = Some(act_rx);

        thread::spawn(move || {
            let mut sys = match System::new() {
                Ok(sys) => sys,
                Err(_) => return,
            };
            // Prime the CPU sampler so the very first reading is not a lie.
            sys.refresh_cpu_usage();
            let mut ticker = Instant::now();

            loop {
                while let Ok(cmd) = cmd_rx.try_recv() {
                    match cmd {
                        Command::Boost => {
                            let trimmed = memory::boost(&sys);
                            let _ = act_tx.send(Action::Boosted(trimmed));
                            let stats = memory::collect(&mut sys);
                            if stats_tx.send(stats).is_err() {
                                return;
                            }
                        }
                        Command::Kill(proc) => {
                            let name = proc.name.clone();
                            let result = memory::kill(&proc);
                            let _ = act_tx.send(Action::Ended(name, result));
                            let stats = memory::collect(&mut sys);
                            if stats_tx.send(stats).is_err() {
                                return;
                            }
                        }
                        Command::Refresh => {
                            let stats = memory::collect(&mut sys);
                            if stats_tx.send(stats).is_err() {
                                return;
                            }
                        }
                    }
                }

                if ticker.elapsed() >= REFRESH {
                    let stats = memory::collect(&mut sys);
                    if stats_tx.send(stats).is_err() {
                        return;
                    }
                    ticker = Instant::now();
                }

                thread::sleep(TICK);
            }
        });
    }

    fn request_boost(&mut self) {
        if let Some(tx) = &self.cmd_tx {
            if tx.send(Command::Boost).is_ok() {
                self.boosting = true;
                self.kill_error = None;
            }
        }
    }

    fn request_kill(&mut self, proc: ProcInfo) {
        if let Some(tx) = &self.cmd_tx {
            if tx.send(Command::Kill(proc)).is_ok() {
                self.kill_error = None;
            }
        }
    }

    fn request_refresh(&mut self) {
        if let Some(tx) = &self.cmd_tx {
            let _ = tx.send(Command::Refresh);
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, accent: egui::Color32) {
        if self.cmd_tx.is_none() {
            self.start_worker();
        }

        // Pull the latest snapshot.
        if let Some(rx) = &self.stats_rx {
            if let Ok(stats) = rx.try_recv() {
                self.stats = Some(stats);
            }
        }

        // Handle worker replies.
        if let Some(rx) = &self.action_rx {
            while let Ok(action) = rx.try_recv() {
                match action {
                    Action::Boosted(trimmed) => {
                        self.boosting = false;
                        self.boost_note = Some(format!("Working sets trimmed on {trimmed} processes."));
                    }
                    Action::Ended(name, Ok(())) => {
                        self.boost_note = Some(format!("Ended '{name}'."));
                    }
                    Action::Ended(_, Err(e)) => {
                        self.kill_error = Some(e);
                    }
                }
            }
        }

        // Clear a stale confirm after 3 seconds.
        if let Some((_, at)) = self.confirm_kill {
            if at.elapsed() > Duration::from_secs(3) {
                self.confirm_kill = None;
            }
        }

        theme::heading(ui, "RAM Booster");
        theme::subtitle(ui, "Flush what's cached for speed — ending tasks is on you.");
        ui.add_space(14.0);

        let Some(stats) = self.stats.clone() else {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(egui::RichText::new("Reading the process table…").strong().color(theme::INK));
            });
            return;
        };

        let fraction = stats.used_bytes as f32 / stats.total_bytes.max(1) as f32;

        ui.horizontal(|ui| {
            // Left column — big usage card + boost
            ui.allocate_ui(egui::vec2(ui.available_width() * 0.42, ui.available_height()), |ui| {
                theme::card(ui, |ui| {
                    theme::section_label(ui, "Memory in use");
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "{} / {}",
                            fmt_bytes(stats.used_bytes).replace('i', ""),
                            fmt_gb(stats.total_bytes)
                        ))
                        .font(egui::FontId::proportional(30.0))
                        .strong()
                        .color(theme::INK),
                    );
                    ui.add_space(8.0);
                    theme::meter(ui, fraction, accent, "memory");
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        theme::stat_tile(ui, "CPU", &format!("{:.0}%", stats.cpu_percent), "global", theme::INK);
                        theme::stat_tile(ui, "Uptime", &fmt_uptime(stats.uptime_secs), "since boot", theme::INK);
                    });
                });

                ui.add_space(12.0);

                theme::card(ui, |ui| {
                    theme::section_label(ui, "Quick boost");
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(
                            "Trims the working set of every background process. Windows re-pages what's needed on demand — your apps won't crash, they'll just breathe.",
                        )
                        .small()
                        .color(theme::MUTED),
                    );
                    ui.add_space(10.0);
                    if self.boosting {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(egui::RichText::new("Trimming…").strong().color(theme::INK));
                        });
                    } else if theme::primary_button(ui, "⚡ Boost now", accent).clicked() {
                        self.request_boost();
                    }
                    if let Some(note) = &self.boost_note {
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new(format!("✓ {note}")).strong().color(theme::GREEN));
                    }
                    if let Some(err) = &self.kill_error {
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new(format!("! {err}")).strong().color(theme::RED));
                    }
                });
            });

            ui.add_space(6.0);

            // Right column — process table
            theme::card(ui, |ui| {
                ui.horizontal(|ui| {
                    theme::section_label(ui, "Memory hogs — top 40");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::ghost_button(ui, "↻ Refresh").clicked() {
                            self.request_refresh();
                        }
                    });
                });
                ui.add_space(6.0);

                egui::Grid::new("proc-grid")
                    .num_columns(4)
                    .spacing([18.0, 6.0])
                    .striped(false)
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("PROCESS").small().strong().color(theme::MUTED));
                        ui.label(egui::RichText::new("MEMORY").small().strong().color(theme::MUTED));
                        ui.label(egui::RichText::new("CPU").small().strong().color(theme::MUTED));
                        ui.label(egui::RichText::new("").small());
                        ui.end_row();

                        for proc in &stats.processes {
                            ui.horizontal(|ui| {
                                theme::tag(ui, &format!("#{}", proc.pid));
                                ui.label(
                                    egui::RichText::new(truncate(&proc.name, 34))
                                        .font(egui::FontId::monospace(12.0))
                                        .strong()
                                        .color(theme::INK),
                                );
                            });
                            ui.label(
                                egui::RichText::new(fmt_bytes(proc.memory_bytes).replace('i', ""))
                                    .font(egui::FontId::monospace(12.0))
                                    .color(theme::INK),
                            );
                            ui.label(
                                egui::RichText::new(format!("{:.1}%", proc.cpu_percent))
                                    .font(egui::FontId::monospace(12.0))
                                    .color(theme::MUTED),
                            );
                            let waiting =
                                matches!(&self.confirm_kill, Some((pid, _)) if *pid == proc.pid);
                            let label = if waiting { "CONFIRM END?" } else { "END TASK" };
                            let clicked = if waiting {
                                theme::danger_button(ui, label).clicked()
                            } else {
                                ui.add(
                                    egui::Button::new(
                                        egui::RichText::new(label).small().strong().color(theme::RED),
                                    )
                                    .fill(egui::Color32::TRANSPARENT)
                                    .stroke(egui::Stroke::new(1.5, theme::RED))
                                    .corner_radius(egui::CornerRadius::same(4)),
                                )
                                .clicked()
                            };
                            if clicked {
                                if waiting {
                                    self.confirm_kill = None;
                                    self.request_kill(proc.clone());
                                } else {
                                    self.confirm_kill = Some((proc.pid, Instant::now()));
                                    self.kill_error = None;
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
        });
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() > max {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    } else {
        s.to_string()
    }
}
