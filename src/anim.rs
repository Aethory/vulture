//! Motion & pointer effects — the "feel" layer of Vulture.
//!
//! Pure presentation helpers: easing curves, colour blending, the trailing
//! cursor ring and the click ripples. No system logic lives here.

use egui::{Color32, Id, LayerId, Order, Pos2, Stroke};

// ---------------------------------------------------------------------------
// Easing
// ---------------------------------------------------------------------------

/// Fast start, gentle settle — Vulture's house curve for hover transitions.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Symmetric ease — used for content that slides into view.
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) * 0.5
    }
}

/// Blend two colours channel by channel (gamma space).
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 {
        (x as f32 + (y as f32 - x as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// Interpolate between two floats.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

// ---------------------------------------------------------------------------
// Pointer effects
// ---------------------------------------------------------------------------

/// How long a click ripple lives, in seconds.
const RIPPLE_LIFE: f64 = 0.50;
/// How far a ripple grows, in points.
const RIPPLE_RADIUS: f32 = 30.0;
/// Fraction of the remaining distance the ring covers each frame.
const FOLLOW: f32 = 0.30;
/// How fast the ring fades in / out.
const FADE: f32 = 0.22;

#[derive(Clone, Copy)]
struct Ripple {
    pos: Pos2,
    born: f64,
}

/// The trailing cursor ring plus click ripples.
///
/// The ring deliberately lags a couple of frames behind the real pointer,
/// which is what gives Vulture its "smooth cursor" feel. Every press spawns
/// a ripple that expands and fades out.
pub struct PointerFx {
    /// Where the trailing ring currently sits.
    ring: Option<Pos2>,
    /// Ripples spawned by clicks.
    ripples: Vec<Ripple>,
    /// 0 = invisible, 1 = fully visible.
    visibility: f32,
    /// Master switch — the Settings tab can turn the whole thing off.
    pub enabled: bool,
}

impl Default for PointerFx {
    fn default() -> Self {
        Self {
            ring: None,
            ripples: Vec::new(),
            visibility: 0.0,
            enabled: true,
        }
    }
}

impl PointerFx {
    /// Advance the simulation and paint the result. Call once per frame,
    /// after every other widget, so the ring floats above the interface.
    pub fn paint(&mut self, ctx: &egui::Context, accent: Color32) {
        let now = ctx.input(|i| i.time);
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let pressed = ctx.input(|i| i.pointer.any_down());
        let clicked = ctx.input(|i| i.pointer.any_pressed());

        // Spawn a ripple on every fresh press.
        if clicked && self.enabled {
            if let Some(p) = pointer {
                self.ripples.push(Ripple { pos: p, born: now });
                if self.ripples.len() > 16 {
                    self.ripples.remove(0);
                }
            }
        }
        self.ripples.retain(|r| now - r.born < RIPPLE_LIFE);

        // The ring trails the real pointer.
        let mut moving = false;
        if self.enabled {
            if let Some(p) = pointer {
                self.ring = Some(match self.ring {
                    Some(r) => {
                        let next = r + (p - r) * FOLLOW;
                        moving = (p - next).length() > 0.35;
                        next
                    }
                    None => p,
                });
                self.visibility = lerp(self.visibility, 1.0, FADE);
            } else {
                self.visibility = lerp(self.visibility, 0.0, FADE);
            }
        } else {
            self.visibility = lerp(self.visibility, 0.0, FADE);
        }

        if self.visibility < 0.01 && self.ripples.is_empty() {
            return;
        }

        // Only keep the frame loop alive while something is actually moving.
        let fading = self.visibility > 0.01 && self.visibility < 0.99;
        if moving || fading || !self.ripples.is_empty() {
            ctx.request_repaint();
        }

        let painter = ctx.layer_painter(LayerId::new(
            Order::Foreground,
            Id::unique("vulture.pointer_fx"),
        ));

        // Ripples first so the ring always sits on top of them.
        for r in &self.ripples {
            let t = ((now - r.born) as f32 / RIPPLE_LIFE as f32).clamp(0.0, 1.0);
            let radius = 3.0 + ease_out(t) * RIPPLE_RADIUS;
            let alpha = (1.0 - t).powf(1.5) * 0.8;
            painter.circle_stroke(
                r.pos,
                radius,
                Stroke::new(2.0, accent.gamma_multiply(alpha)),
            );
        }

        if let Some(ring) = self.ring {
            let punch = if pressed { 2.5 } else { 0.0 };
            let alpha = self.visibility;
            painter.circle_stroke(
                ring,
                7.0 + punch,
                Stroke::new(1.6, accent.gamma_multiply(alpha * 0.5)),
            );
            painter.circle_filled(ring, 1.7, accent.gamma_multiply(alpha * 0.85));
        }
    }
}
