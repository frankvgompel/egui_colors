//! The sun and the moon of the light/dark toggle in black and white, drawn instead of taken
//! from a font: where egui finds a colour emoji font, the emoji are in colour. They follow
//! the icons egui used to bundle: the sun of `emoji-icon-font` and the moon of `NotoEmoji`.
#![allow(clippy::suboptimal_flops)] // plain geometry reads better than `mul_add`

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, emath::Rot2};
use std::f32::consts::{FRAC_PI_4, TAU};

/// A sun in `color` that fills `rect`: a disc with eight rounded rays.
pub fn sun(painter: &Painter, rect: Rect, color: Color32) {
    let (centre, r) = (rect.center(), rect.width().min(rect.height()) / 2.0);
    painter.circle_filled(centre, 0.545 * r, color);
    let (half_width, from, to) = (0.09 * r, 0.725 * r, 0.91 * r);
    for k in 0..8 {
        let ray = Vec2::angled(k as f32 * FRAC_PI_4);
        let ends = [centre + from * ray, centre + to * ray];
        painter.line_segment(ends, Stroke::new(2.0 * half_width, color));
        for end in ends {
            painter.circle_filled(end, half_width, color); // round ends
        }
    }
}

/// The outline of a crescent moon in `color` that fills `rect`: a disc with a bite taken out
/// at the upper left, with round tips.
pub fn moon(painter: &Painter, rect: Rect, color: Color32) {
    const N: usize = 24;
    let half = rect.width().min(rect.height()) / 2.0;
    // the disc sticks out of `rect` only where the bite is, so the crescent itself fills it
    let (centre, r) = (rect.center() - Vec2::splat(0.06 * half), 1.06 * half);
    let stroke = Stroke::new(r / 8.0, color);
    // in a frame with the bite to the right: the disc around the origin, the bite around (d, 0)
    let (disc, d, bite) = (r - stroke.width / 2.0, 0.45 * r, 0.85 * r);
    let a = (disc * disc - bite * bite + d * d) / (2.0 * d); // where the two circles cross
    let h = (disc * disc - a * a).max(0.0).sqrt();
    let (outer, inner) = (h.atan2(a), h.atan2(a - d));
    let turn = Rot2::from_angle(-3.0 * FRAC_PI_4); // the bite to the upper left
    let arc = |middle: Vec2, radius: f32, from: f32, to: f32| -> Vec<Pos2> {
        (0..=N)
            .map(|k| from + (to - from) * k as f32 / N as f32)
            .map(|angle| centre + turn * (middle + radius * Vec2::angled(angle)))
            .collect()
    };
    let disc_arc = arc(Vec2::ZERO, disc, outer, TAU - outer);
    let bite_arc = arc(Vec2::new(d, 0.0), bite, TAU - inner, inner);
    let tips = [disc_arc[0], disc_arc[N]];
    // two open lines, not one closed line: epaint would join them at the tips with long spikes
    painter.add(Shape::line(disc_arc, stroke));
    painter.add(Shape::line(bite_arc, stroke));
    for tip in tips {
        painter.circle_filled(tip, stroke.width / 2.0, color); // round tips
    }
}
