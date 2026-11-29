//! Startup window placement.
//!
//! Vulture is a dense app and a 1180×760 window does not fit on a
//! 1366×768 laptop at 125 % scaling — the UI spills off the screen.
//! So before the window opens we ask Windows how much room we really have
//! (work area minus taskbar), convert that to the logical points egui
//! works in, and fit ourselves inside it.
//!
//! The catch is DPI. `SPI_GETWORKAREA` answers in *physical* pixels, but
//! egui lays the window out in *logical* points (physical ÷ scale). Ask
//! Windows for the system DPI and you get 96 on a 125 % monitor — the
//! window then ends up a quarter too big and its bottom half hangs off
//! the screen. So we ask the monitor itself how big it is.

use egui::{Pos2, Vec2};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::UI::HiDpi::{
    GetDpiForMonitor, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    MDT_EFFECTIVE_DPI,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

/// The size we would like to open at, when the screen has room for it.
const PREFERRED: Vec2 = Vec2::new(1180.0, 760.0);
/// The smallest window we allow the user to shrink to.
const MINIMUM: Vec2 = Vec2::new(900.0, 600.0);

/// Where the window should open and how big it should be.
#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub inner_size: Vec2,
    pub min_inner_size: Vec2,
    pub position: Option<Pos2>,
}

/// Make the process per-monitor DPI aware *before* we ask Windows about
/// the work area.
///
/// Without this the work area comes back in the system DPI's virtualised
/// pixels while egui lays the window out in the monitor's real points —
/// and the window ends up taller than the screen. winit would set this
/// too, but only once it creates the window; we need it a little earlier.
pub fn become_dpi_aware() {
    unsafe {
        // Best effort: if an awareness context is already set this call
        // simply fails and we keep whatever is in place.
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// Logical points per physical pixel of the primary monitor.
fn monitor_scale() -> f32 {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut dpi_x: u32 = 96;
        let mut dpi_y: u32 = 96;
        let ok = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok();
        if ok && dpi_x > 0 {
            96.0 / dpi_x as f32
        } else {
            1.0
        }
    }
}

/// Work area of the primary monitor in physical pixels, plus the DPI
/// scale of that monitor (physical pixels per logical point).
fn work_area() -> Option<(i32, i32, i32, i32, f32)> {
    unsafe {
        let mut rect = RECT::default();
        let ok = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut RECT as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok();

        if !ok || rect.right <= rect.left || rect.bottom <= rect.top {
            return None;
        }
        Some((
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            monitor_scale(),
        ))
    }
}

/// Work out a window size and position that fits the screen.
pub fn placement() -> Placement {
    let Some((left, top, right, bottom, scale)) = work_area() else {
        return Placement {
            inner_size: PREFERRED,
            min_inner_size: MINIMUM,
            position: None,
        };
    };

    // Physical pixels → logical points.
    let work_w = (right - left) as f32 * scale;
    let work_h = (bottom - top) as f32 * scale;

    // The title bar and window borders live outside the inner size.
    const FRAME_W: f32 = 16.0;
    const FRAME_H: f32 = 40.0;
    const MARGIN: f32 = 12.0;

    let max_w = (work_w - FRAME_W - MARGIN).max(320.0);
    let max_h = (work_h - FRAME_H - MARGIN).max(240.0);

    let inner_size = Vec2::new(PREFERRED.x.min(max_w), PREFERRED.y.min(max_h));
    // Never ask for more than the screen can give.
    let min_inner_size = Vec2::new(MINIMUM.x.min(inner_size.x), MINIMUM.y.min(inner_size.y));

    // Centre it on the work area.
    let origin_x = left as f32 * scale;
    let origin_y = top as f32 * scale;
    let position = Some(Pos2::new(
        origin_x + (work_w - inner_size.x - FRAME_W) * 0.5,
        origin_y + (work_h - inner_size.y - FRAME_H) * 0.5,
    ));

    Placement {
        inner_size,
        min_inner_size,
        position,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_fits_the_screen() {
        become_dpi_aware();
        let p = placement();
        let (left, top, right, bottom, scale) = work_area().expect("a work area");
        let work_w = (right - left) as f32 * scale;
        let work_h = (bottom - top) as f32 * scale;

        println!(
            "work area {work_w:.0} x {work_h:.0} points, window {:?}",
            p.inner_size
        );

        assert!(p.inner_size.x <= work_w, "window is wider than the screen");
        assert!(p.inner_size.y <= work_h, "window is taller than the screen");
        assert!(p.min_inner_size.x <= p.inner_size.x);
        assert!(p.min_inner_size.y <= p.inner_size.y);
    }
}
