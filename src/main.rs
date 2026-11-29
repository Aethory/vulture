#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod anim;
mod app;
mod config;
mod core;
mod icon;
mod theme;
mod ui;
mod window;

fn main() -> eframe::Result<()> {
    // Headless mode used by the Windows scheduled task.
    if std::env::args().any(|a| a == "--auto-clean") {
        let report = core::auto_clean::run();
        println!("vulture --auto-clean: {}", report.summary());
        if !report.failures.is_empty() {
            eprintln!("{} item(s) locked or failed", report.failures.len());
        }
        std::process::exit(if report.failures.is_empty() { 0 } else { 1 });
    }

    // Fit the window to the screen so nothing spills off the edges.
    window::become_dpi_aware();
    let placement = window::placement();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Vulture — PC Care")
        .with_inner_size(placement.inner_size)
        .with_min_inner_size(placement.min_inner_size)
        .with_icon(icon::app_icon());
    if let Some(pos) = placement.position {
        viewport = viewport.with_position(pos);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Vulture",
        options,
        Box::new(|cc| Ok(Box::new(app::VultureApp::new(cc)))),
    )
}
