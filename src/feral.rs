use eframe::egui::{Color32, Painter, Rect, pos2, vec2};

use crate::skin::{Dress, Wild};

const GREY: Color32 = Color32::from_rgb(128, 126, 120);

pub fn fade(dress: &mut Dress, level: u8) {
    if level == 0 || dress.frame.is_some() {
        return;
    }
    let much = 0.07 * f32::from(level);
    let palette = &mut dress.palette;
    palette.paper = palette.paper.lerp_to_gamma(GREY, much * 0.5);
    palette.bar = palette.bar.lerp_to_gamma(GREY, much * 2.0);
    palette.accent = palette.accent.lerp_to_gamma(GREY, much * 2.0);
}

pub fn grow(
    painter: &Painter,
    dress: &Dress,
    wild: &Wild,
    paper: Rect,
    body: Rect,
    level: u8,
    time: f64,
) -> Rect {
    if level == 0 || dress.frame.is_none() {
        return body;
    }
    let px = (dress.px * 0.7).round().max(1.0);
    let edge = 3.0 * dress.px;
    let top = body.top() - 2.0 * dress.px;
    let across = |y: f32, tall: f32| {
        Rect::from_min_max(
            pos2(body.left().min(paper.left() + edge * 2.0), y),
            pos2(body.right().max(paper.right() - edge * 2.0), y + tall),
        )
    };
    let hanging = across(top - 5.0 * px, wild.moss.size.y * px);
    wild.moss.tile(painter, hanging, px, false);
    let mut body = body;
    body.min.y += 4.0 * px;
    if level > 1 {
        let at = pos2(body.right() - wild.web.size.x * px + edge, top);
        wild.web.paint(painter, 0, at, px, false, Color32::WHITE);
    }
    if level > 2 {
        let beat = if dress.moves() {
            (time * 3.0) as u32 % 4
        } else {
            0
        };
        let tall = wild.teeth.size.y * px;
        let jaw = across(body.bottom() - tall + 2.0 * dress.px, tall);
        wild.teeth.tile_frame(painter, jaw, px, false, beat);
        let blink = if dress.moves() {
            [0, 0, 1, 1, 0, 2, 3, 2][(time * 1.6) as usize % 8]
        } else {
            0
        };
        let eyes = wild.eyes.size * px;
        let at = pos2(body.center().x - eyes.x / 2.0, jaw.top() - eyes.y - px);
        wild.eyes
            .paint(painter, blink, at, px, false, Color32::WHITE);
        body.max.y = at.y - vec2(0.0, 2.0).y;
    }
    body
}
