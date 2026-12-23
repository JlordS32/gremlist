use std::time::Duration;

use eframe::egui::{Align2, Color32, Painter, Rect, Ui, Vec2, pos2, vec2};

use crate::{
    skin::{Dress, Sheet},
    theme::{CritterSpec, Motion},
    widgets::on,
    world::{Live, dice, unit},
};

pub struct Walker<'a> {
    pub sheet: &'a Sheet,
    pub spec: &'a CritterSpec,
    pub seed: u64,
    pub px: f32,
    pub speed: f32,
    pub cheering: bool,
    pub tint: Color32,
}

impl Walker<'_> {
    pub fn paint(&self, painter: &Painter, floor: f32, from: f32, to: f32, time: f64) -> Rect {
        let size = self.sheet.size * self.px;
        let room = (to - from - size.x).max(0.0);
        let time = time * f64::from(self.speed) + unit(self.seed) as f64 * 40.0;
        let turn = 8.0 + f64::from(room) / 45.0;
        let step = (time / turn) as u64;
        let spot = |n: u64| unit(dice(self.seed) ^ n) * room;
        let (start, end) = (spot(step), spot(step + 1));
        let gone = (time % turn) as f32 * 45.0;
        let walking = gone < (end - start).abs() && self.speed > 0.0;
        let x = if walking {
            start + gone * (end - start).signum()
        } else {
            end
        };
        let [first, count] = if self.cheering {
            self.spec.cheer
        } else if walking {
            self.spec.walk
        } else {
            self.spec.idle
        };
        let frame = first + (time * f64::from(self.spec.fps)) as u32 % count;
        let bob = if self.spec.floats && self.speed > 0.0 {
            ((time * 2.4).sin().round() as f32) * self.px
        } else {
            0.0
        };
        let hop = if self.cheering && self.speed > 0.0 && (time * 5.0) as u32 % 2 == 0 {
            self.px
        } else {
            0.0
        };
        let x = from + (x / self.px).round() * self.px;
        let y = floor - size.y + self.spec.sink as f32 * self.px + bob - hop;
        let flip = end < start;
        self.sheet
            .paint(painter, frame, pos2(x, y), self.px, flip, self.tint)
    }
}

pub fn drift(painter: &Painter, dress: &Dress, area: Rect, seed: u64, time: f64) {
    if !dress.moves() || area.width() < 20.0 || area.height() < 20.0 {
        return;
    }
    let Some(sheet) = &dress.drift else {
        return;
    };
    let painter = painter.with_clip_rect(area.intersect(painter.clip_rect()));
    let extra = if dress.look.weird == 3 { 3 } else { 1 };
    let size = sheet.size * dress.px;
    let time = time as f32 * dress.speed();
    for i in 0..u64::from(dress.drift_spec.count.min(40)) * extra {
        let luck = |n: u64| unit(seed * 977 + i * 31 + n);
        let pace = 0.03 + 0.05 * luck(0);
        let way = (time * pace + luck(1)).fract();
        let sway = (time * 0.7 + luck(2) * 6.0).sin();
        let span = area.size() + size * 2.0;
        let mut at = area.min - size;
        let mut alpha = 0.38;
        match dress.drift_spec.motion {
            Motion::Rise => at += vec2(luck(3) * span.x + sway * 8.0, (1.0 - way) * span.y),
            Motion::Fall => at += vec2(luck(3) * span.x + sway * 8.0, way * span.y),
            Motion::Drift => at += vec2(way * span.x, luck(3) * span.y + sway * 5.0),
            Motion::Swim => at += vec2(way * span.x, luck(3) * span.y + sway * 9.0),
            Motion::Twinkle => {
                at += vec2(luck(3) * span.x, luck(4) * span.y);
                alpha *= ((time * (0.4 + luck(5)) + luck(6) * 6.0).sin() * 0.5 + 0.5).powi(2);
            }
        }
        let at = pos2(
            (at.x / dress.px).round() * dress.px,
            (at.y / dress.px).round() * dress.px,
        );
        let tint = Color32::from_white_alpha((alpha * 255.0) as u8);
        sheet.paint(&painter, dice(i) as u32, at, dress.px, false, tint);
    }
}

pub fn effects(ui: &Ui, dress: &Dress, live: &mut Live, bubble: Rect, time: f64) {
    let painter = ui.ctx().layer_painter(eframe::egui::LayerId::new(
        eframe::egui::Order::Foreground,
        ui.scope_id().with("effects"),
    ));
    live.sparks.retain(|s| time - s.born < 0.9);
    for (spark, burst) in live.sparks.iter().zip(std::iter::repeat(&dress.burst)) {
        let Some(burst) = burst else {
            break;
        };
        let age = (time - spark.born) as f32;
        let at = spark.from + spark.speed * age + vec2(0.0, 320.0 * age * age);
        let fade = Color32::from_white_alpha(((1.0 - age / 0.9) * 2.0 * 255.0).min(255.0) as u8);
        burst.paint(
            &painter,
            spark.frame,
            at - burst.size * dress.px / 2.0,
            dress.px,
            false,
            fade,
        );
    }
    if live.cheer.as_ref().is_some_and(|(until, _)| *until < time) {
        live.cheer = None;
    }
    if let Some((_, word)) = live.cheer.as_ref().filter(|(_, word)| !word.is_empty()) {
        let ink = on(dress.palette.accent);
        let galley = painter.layout_no_wrap(word.clone(), dress.font(0.85), ink);
        let size = galley.size() + vec2(14.0, 6.0);
        let screen = ui.ctx().content_rect();
        let x = if bubble.right() + size.x + 4.0 < screen.right() {
            bubble.right() + 4.0
        } else {
            (bubble.left() - size.x - 4.0).max(screen.left())
        };
        let rect = Rect::from_min_size(pos2(x, (bubble.top() - 2.0).max(screen.top())), size);
        dress.block(&painter, rect, 2.0, dress.palette.accent);
        painter.galley(
            Align2::CENTER_CENTER
                .anchor_size(rect.center(), galley.size())
                .min,
            galley,
            ink,
        );
    }
}

pub fn keep_moving(ui: &Ui, dress: &Dress, live: &Live, time: f64) {
    let busy = !live.sparks.is_empty() || live.ticked.values().any(|t| time - t < 1.2);
    let weird = if dress.animated() {
        dress.look.weird
    } else {
        0
    };
    let wait = if busy && weird > 0 {
        33
    } else {
        match weird {
            0 if live.cheer.is_some() || busy => 200,
            0 => return,
            1 => 170,
            2 => 110,
            _ => 60,
        }
    };
    ui.ctx().request_repaint_after(Duration::from_millis(wait));
}

pub fn sway(dress: &Dress, seed: u64, time: f64) -> Vec2 {
    if dress.look.weird < 3 || dress.frame.is_none() {
        return Vec2::ZERO;
    }
    let t = time as f32 * 1.7 + unit(seed) * 6.0;
    vec2(t.sin().round().max(0.0), (t * 1.3).cos().round().max(0.0)) * dress.px
}
