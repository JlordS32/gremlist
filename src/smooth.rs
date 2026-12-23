use std::f32::consts::{FRAC_PI_2, TAU};

use eframe::egui::{
    Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::widgets::{Icon, on};

pub const ROUND: u8 = 8;
pub const SOFT: u8 = 6;
const STRIP: f32 = 36.0;

pub struct Card {
    pub paper: Color32,
    pub strip: Color32,
    pub line: Color32,
}

pub fn bar(paper: Rect) -> Rect {
    Rect::from_min_size(
        paper.min + vec2(5.0, 3.0),
        vec2(paper.width() - 10.0, STRIP - 6.0),
    )
}

pub fn body(paper: Rect) -> Rect {
    Rect::from_min_max(
        paper.min + vec2(14.0, STRIP + 10.0),
        pos2(
            paper.right() - 10.0,
            (paper.bottom() - 10.0).max(paper.top() + STRIP + 10.0),
        ),
    )
}

pub fn margins() -> Vec2 {
    vec2(24.0, STRIP + 20.0)
}

pub fn note(painter: &Painter, rect: Rect, card: &Card, scale: f32) {
    let round = (f32::from(ROUND) * scale.max(0.75)).round() as u8;
    painter.rect_filled(rect, round, card.paper);
    let strip = Rect::from_min_size(rect.min, vec2(rect.width(), (STRIP * scale).round()));
    let top = CornerRadius {
        nw: round,
        ne: round,
        sw: 0,
        se: 0,
    };
    painter.rect_filled(strip, top, card.strip);
    outline(painter, rect, round, card.line);
}

pub fn outline(painter: &Painter, rect: Rect, round: u8, color: Color32) {
    painter.rect_stroke(rect, round, Stroke::new(1.0, color), StrokeKind::Inside);
}

pub fn thumbnail(painter: &Painter, rect: Rect, card: &Card, ink: Color32, accent: Color32) {
    note(painter, rect, card, 0.4);
    for (row, done) in [true, false, false].into_iter().enumerate() {
        let at = rect.min + vec2(8.0, 21.0 + row as f32 * 12.0);
        let square = Rect::from_min_size(at, Vec2::splat(8.0));
        tick(painter, square, done, accent, ink, 1.0);
        let wide = [34.0, 46.0, 26.0][row];
        let line = Rect::from_min_size(at + vec2(13.0, 3.0), vec2(wide, 2.0));
        painter.rect_filled(line, 1, ink.gamma_multiply(if done { 0.3 } else { 0.6 }));
    }
}

pub fn tick(painter: &Painter, rect: Rect, done: bool, accent: Color32, ink: Color32, fade: f32) {
    let round = (rect.width() * 0.25).round() as u8;
    let rect = rect.shrink(rect.width() * 0.03);
    if !done {
        let edge = Stroke::new(1.5, ink.gamma_multiply(0.6 * fade));
        painter.rect_stroke(rect, round, edge, StrokeKind::Inside);
        return;
    }
    painter.rect_filled(rect, round, accent.gamma_multiply(fade));
    let spot = |x: f32, y: f32| rect.min + vec2(x, y) * rect.width();
    let mark = vec![spot(0.23, 0.52), spot(0.42, 0.70), spot(0.77, 0.33)];
    let pen = Stroke::new((rect.width() * 0.11).max(1.0), on(accent));
    painter.add(Shape::line(mark, pen));
}

pub fn ring(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    share: f32,
    track: Color32,
    fill: Color32,
) {
    let wide = (radius * 0.09).clamp(4.0, 10.0);
    painter.circle_stroke(center, radius, Stroke::new(wide, track));
    let share = share.clamp(0.0, 1.0);
    if share <= 0.0 {
        return;
    }
    let steps = (share * 120.0).ceil().max(1.0) as u32;
    let spot = |step: u32| {
        let angle = share * TAU * step as f32 / steps as f32 - FRAC_PI_2;
        center + Vec2::angled(angle) * radius
    };
    let arc: Vec<Pos2> = (0..=steps).map(spot).collect();
    painter.circle_filled(spot(0), wide / 2.0, fill);
    painter.circle_filled(spot(steps), wide / 2.0, fill);
    painter.add(Shape::line(arc, Stroke::new(wide, fill)));
}

struct Pen<'a> {
    painter: &'a Painter,
    center: Pos2,
    unit: f32,
    color: Color32,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.center + vec2(x, y) * self.unit
    }

    fn stroke(&self) -> Stroke {
        Stroke::new((self.unit * 1.4).max(1.2), self.color)
    }

    fn line(&self, points: &[(f32, f32)]) {
        let points = points.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.painter.add(Shape::line(points, self.stroke()));
    }

    fn ring_of(&self, points: &[(f32, f32)]) {
        let points = points.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.painter.add(Shape::closed_line(points, self.stroke()));
    }

    fn solid(&self, points: &[(f32, f32)]) {
        let points = points.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.painter
            .add(Shape::convex_polygon(points, self.color, Stroke::NONE));
    }

    fn dot(&self, x: f32, y: f32, radius: f32) {
        self.painter
            .circle_filled(self.at(x, y), radius * self.unit, self.color);
    }

    fn square(&self, x: f32, y: f32, wide: f32, tall: f32) {
        let rect = Rect::from_min_max(self.at(x, y), self.at(x + wide, y + tall));
        let round = (self.unit * 1.5).round() as u8;
        self.painter
            .rect_stroke(rect, round, self.stroke(), StrokeKind::Middle);
    }

    fn circle(&self, radius: f32) {
        self.painter
            .circle_stroke(self.center, radius * self.unit, self.stroke());
    }
}

pub fn icon(painter: &Painter, icon: Icon, center: Pos2, size: f32, color: Color32) {
    let pen = Pen {
        painter,
        center,
        unit: size / 14.0,
        color,
    };
    match icon {
        Icon::Plus => {
            pen.line(&[(-5.5, 0.0), (5.5, 0.0)]);
            pen.line(&[(0.0, -5.5), (0.0, 5.5)]);
        }
        Icon::Menu => {
            for x in [-5.0, 0.0, 5.0] {
                pen.dot(x, 0.0, 1.35);
            }
        }
        Icon::Close => {
            pen.line(&[(-4.5, -4.5), (4.5, 4.5)]);
            pen.line(&[(4.5, -4.5), (-4.5, 4.5)]);
        }
        Icon::Bin => {
            pen.line(&[(-5.5, -4.0), (5.5, -4.0)]);
            pen.line(&[(-2.0, -4.0), (-2.0, -6.0), (2.0, -6.0), (2.0, -4.0)]);
            pen.line(&[(-4.0, -4.0), (-3.2, 6.0), (3.2, 6.0), (4.0, -4.0)]);
        }
        Icon::Brush => {
            pen.ring_of(&[(3.5, -6.5), (6.5, -3.5), (0.0, 3.0), (-3.0, 0.0)]);
            pen.line(&[
                (-3.0, 0.0),
                (-5.0, 2.0),
                (-6.0, 6.0),
                (-2.0, 5.0),
                (0.0, 3.0),
            ]);
        }
        Icon::Board => {
            for (x, y) in [(-6.0, -6.0), (1.0, -6.0), (-6.0, 1.0), (1.0, 1.0)] {
                pen.square(x, y, 5.0, 5.0);
            }
        }
        Icon::Back => {
            pen.line(&[(6.0, 0.0), (-6.0, 0.0)]);
            pen.line(&[(-1.0, -5.0), (-6.0, 0.0), (-1.0, 5.0)]);
        }
        Icon::Dice => {
            pen.square(-6.0, -6.0, 12.0, 12.0);
            for at in [-2.8, 0.0, 2.8] {
                pen.dot(at, at, 1.2);
            }
        }
        Icon::Pin => {
            pen.ring_of(&[(-3.0, -6.0), (3.0, -6.0), (2.2, -1.0), (-2.2, -1.0)]);
            pen.line(&[
                (-4.5, 1.0),
                (-2.2, -1.0),
                (2.2, -1.0),
                (4.5, 1.0),
                (-4.5, 1.0),
            ]);
            pen.line(&[(0.0, 1.0), (0.0, 6.5)]);
        }
        Icon::Note => {
            pen.ring_of(&[
                (-5.5, -5.5),
                (5.5, -5.5),
                (5.5, 1.5),
                (1.5, 5.5),
                (-5.5, 5.5),
            ]);
            pen.line(&[(5.5, 1.5), (1.5, 1.5), (1.5, 5.5)]);
        }
        Icon::Clock => {
            pen.circle(6.2);
            pen.line(&[(0.0, -3.5), (0.0, 0.0), (2.8, 1.6)]);
        }
        Icon::Next => {
            pen.line(&[(-6.0, 0.0), (6.0, 0.0)]);
            pen.line(&[(1.0, -5.0), (6.0, 0.0), (1.0, 5.0)]);
        }
        Icon::Play => pen.solid(&[(-3.5, -5.5), (5.5, 0.0), (-3.5, 5.5)]),
        Icon::Pause => {
            pen.solid(&[(-4.0, -5.0), (-1.5, -5.0), (-1.5, 5.0), (-4.0, 5.0)]);
            pen.solid(&[(1.5, -5.0), (4.0, -5.0), (4.0, 5.0), (1.5, 5.0)]);
        }
        Icon::Skip => {
            pen.solid(&[(-5.0, -5.0), (2.5, 0.0), (-5.0, 5.0)]);
            pen.solid(&[(3.0, -5.0), (5.0, -5.0), (5.0, 5.0), (3.0, 5.0)]);
        }
        Icon::Sun => {
            pen.circle(2.8);
            for turn in 0..8 {
                let (y, x) = (turn as f32 * TAU / 8.0).sin_cos();
                pen.line(&[(x * 4.8, y * 4.8), (x * 6.5, y * 6.5)]);
            }
        }
        Icon::Gear => {
            pen.circle(2.0);
            let rim = (0..24).map(|turn| {
                let (y, x) = ((turn as f32 + 0.5) * TAU / 24.0).sin_cos();
                let far = if turn % 3 == 0 { 6.6 } else { 4.6 };
                (x * far, y * far)
            });
            pen.ring_of(&rim.collect::<Vec<_>>());
        }
        Icon::Search => {
            let lens = pen.at(-1.2, -1.2);
            painter.circle_stroke(lens, 4.2 * pen.unit, pen.stroke());
            pen.line(&[(1.9, 1.9), (6.0, 6.0)]);
        }
        Icon::Minus => pen.line(&[(-5.5, 0.0), (5.5, 0.0)]),
        Icon::Chart => {
            pen.line(&[(-6.0, 5.5), (6.0, 5.5)]);
            for (x, top) in [(-4.0, 1.0), (0.0, -2.0), (4.0, -5.5)] {
                pen.line(&[(x, 5.5), (x, top)]);
            }
        }
        Icon::Restart => {
            let arc = (0..=30).map(|step| {
                let (y, x) = (15.0 + step as f32 * 10.0).to_radians().sin_cos();
                (x * 5.6, y * 5.6)
            });
            pen.line(&arc.collect::<Vec<_>>());
            pen.line(&[(1.0, -4.0), (4.0, -4.0), (4.0, -7.0)]);
        }
    }
}
