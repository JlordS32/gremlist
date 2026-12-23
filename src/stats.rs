use chrono::{DateTime, Datelike, Days, Local, NaiveDate};
use eframe::egui::{self, Id, Rect, Sense, Ui, pos2, vec2};

use crate::{
    skin::{Dress, readable},
    smooth,
    widgets::{label, one_line},
    world::World,
};

const DAYS: u64 = 14;

pub fn day(stamp: i64) -> NaiveDate {
    DateTime::from_timestamp_millis(stamp)
        .unwrap_or_default()
        .with_timezone(&Local)
        .date_naive()
}

#[derive(Debug, PartialEq)]
pub struct Totals {
    pub today: usize,
    week: usize,
    all: usize,
    pub streak: usize,
    days: Vec<(NaiveDate, usize)>,
}

pub fn add_up(done: &[NaiveDate], today: NaiveDate) -> Totals {
    let on = |date: NaiveDate| done.iter().filter(|d| **d == date).count();
    let ago = |days: u64| today - Days::new(days);
    let monday = ago(u64::from(today.weekday().num_days_from_monday()));
    let rested = u64::from(on(today) == 0);
    Totals {
        today: on(today),
        week: done
            .iter()
            .filter(|d| **d >= monday && **d <= today)
            .count(),
        all: done.len(),
        streak: (rested..)
            .take_while(|days| *days < 36_500 && on(ago(*days)) > 0)
            .count(),
        days: (0..DAYS).rev().map(|i| (ago(i), on(ago(i)))).collect(),
    }
}

pub fn show(ui: &mut Ui, world: &World, dress: &Dress) {
    let ink = dress.palette.panel_ink;
    let faint = dress.palette.panel.lerp_to_gamma(ink, 0.7);
    let chosen: Vec<_> = world
        .data
        .notes
        .iter()
        .filter(|n| world.filter.is_none_or(|f| f == n.id))
        .collect();
    let deleted = world
        .data
        .finished_and_deleted
        .iter()
        .filter(|_| world.filter.is_none());
    let done: Vec<NaiveDate> = chosen
        .iter()
        .flat_map(|n| n.tasks.iter().filter_map(|t| t.done.as_ref()))
        .chain(deleted)
        .map(|stamp| day(*stamp))
        .collect();
    let totals = add_up(&done, Local::now().date_naive());

    let streak = if totals.streak == 1 {
        "Day in a row"
    } else {
        "Days in a row"
    };
    tiles(
        ui,
        dress,
        &[
            (totals.today.to_string(), "Today"),
            (totals.week.to_string(), "This week"),
            (totals.all.to_string(), "All time"),
            (totals.streak.to_string(), streak),
        ],
    );
    ui.add_space(12.0);
    label(ui, dress, "Finished each day, last 14 days", 0.95, ink);
    ui.add_space(4.0);
    chart(ui, dress, &totals.days);
    ui.add_space(14.0);

    label(ui, dress, "Finished in each note", 0.95, ink);
    ui.add_space(4.0);
    let mut any = false;
    for note in chosen {
        let tasks = note.tasks.iter().filter(|t| !t.plain);
        let (all, done) = tasks.fold((0, 0), |(all, done), t| {
            (all + 1, done + usize::from(t.done.is_some()))
        });
        if all > 0 {
            any = true;
            meter(ui, dress, &note.name(), done, all);
        }
    }
    if !any {
        label(
            ui,
            dress,
            "Tasks show up here once you add some.",
            1.0,
            faint,
        );
    }
}

pub fn tiles(ui: &mut Ui, dress: &Dress, list: &[(String, &str)]) {
    let ink = dress.palette.panel_ink;
    let faint = dress.palette.panel.lerp_to_gamma(ink, 0.7);
    let gap = 8.0;
    let columns = if ui.available_width() < 420.0 {
        2
    } else {
        list.len()
    };
    let wide = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
    let (big, small) = (dress.font(1.9), dress.font(0.85));
    let tall = (big.size * 1.3 + small.size * 1.3 + 18.0).round();
    ui.spacing_mut().item_spacing.y = gap;
    for row in list.chunks(columns) {
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), tall), Sense::hover());
        for (i, (value, name)) in row.iter().enumerate() {
            let left = area.left() + i as f32 * (wide + gap);
            let rect = Rect::from_min_size(pos2(left, area.top()), vec2(wide, tall));
            dress.block(ui.painter(), rect, 2.0, ink.gamma_multiply(0.08));
            let number = one_line(ui, value, big.clone(), ink, wide - 20.0);
            let words = one_line(ui, name, small.clone(), faint, wide - 20.0);
            let at = rect.min + vec2(10.0, 8.0);
            let under = pos2(at.x, rect.bottom() - 8.0 - words.size().y);
            ui.painter().galley(at, number, ink);
            ui.painter().galley(under, words, faint);
        }
    }
}

fn chart(ui: &mut Ui, dress: &Dress, days: &[(NaiveDate, usize)]) {
    let palette = &dress.palette;
    let ink = palette.panel_ink;
    let faint = palette.panel.lerp_to_gamma(ink, 0.7);
    let fill = readable(palette.accent, palette.panel, 3.0);
    let font = dress.font(0.8);
    let (room, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
    let line = font.size * 1.4;
    let plot = Rect::from_min_max(room.min + vec2(0.0, line), room.max - vec2(0.0, line * 2.0));
    let most = days.iter().map(|(_, count)| *count).max().unwrap_or(0);
    let slot = plot.width() / days.len() as f32;
    let write = |text: &str, x: f32, y: f32, color| {
        let galley = one_line(ui, text, font.clone(), color, slot * 2.0);
        let at = pos2(x - galley.size().x / 2.0, y);
        ui.painter().galley(at, galley, color);
    };
    for (i, (date, count)) in days.iter().enumerate() {
        let x = plot.left() + slot * (i as f32 + 0.5);
        let band = Rect::from_center_size(pos2(x, room.center().y), vec2(slot, room.height()));
        let hover = ui.interact(band, Id::unique(("day", i)), Sense::hover());
        if hover.hovered() {
            ui.painter()
                .rect_filled(band, 0.0, ink.gamma_multiply(0.06));
        }
        let tall = if most == 0 {
            0.0
        } else {
            plot.height() * *count as f32 / most as f32
        };
        let wide = (slot * 0.6).min(24.0);
        let bar = Rect::from_min_max(
            pos2(x - wide / 2.0, plot.bottom() - tall),
            pos2(x + wide / 2.0, plot.bottom()),
        );
        let round = if dress.smooth { smooth::SOFT.min(4) } else { 0 };
        let ends = egui::CornerRadius {
            nw: round,
            ne: round,
            sw: 0,
            se: 0,
        };
        ui.painter().rect_filled(bar, ends, fill);
        let today = i + 1 == days.len();
        let best = *count == most && days[i + 1..].iter().all(|(_, c)| c < count);
        if *count > 0 && (best || today) {
            write(&count.to_string(), x, bar.top() - line, ink);
        }
        let weekday = date.format("%a").to_string();
        let color = if today { ink } else { faint };
        write(&weekday[..1], x, plot.bottom() + 3.0, color);
        write(
            &date.day().to_string(),
            x,
            plot.bottom() + line * 0.9 + 3.0,
            color,
        );
        let tasks = if *count == 1 { "task" } else { "tasks" };
        hover.on_hover_text(format!("{count} {tasks}, {}", date.format("%A %-d %B")));
    }
    ui.painter().rect_filled(
        Rect::from_min_size(plot.left_bottom(), vec2(plot.width(), 1.0)),
        0.0,
        ink.gamma_multiply(0.35),
    );
}

pub fn meter(ui: &mut Ui, dress: &Dress, name: &str, done: usize, all: usize) {
    let palette = &dress.palette;
    let ink = palette.panel_ink;
    let faint = palette.panel.lerp_to_gamma(ink, 0.7);
    let fill = readable(palette.accent, palette.panel, 3.0);
    let font = dress.font(0.95);
    let tall = (font.size * 1.4).round() + 14.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), tall), Sense::hover());
    let count = format!("{done} of {all}");
    let count = one_line(ui, &count, dress.font(0.85), faint, rect.width() * 0.4);
    let end = rect.right() - count.size().x;
    let words = one_line(ui, name, font, ink, end - rect.left() - 10.0);
    ui.painter().galley(rect.min, words, ink);
    ui.painter().galley(pos2(end, rect.top()), count, faint);
    let track = Rect::from_min_max(
        pos2(rect.left(), rect.bottom() - 9.0),
        rect.max - vec2(0.0, 3.0),
    );
    let round = if dress.smooth { 3 } else { 0 };
    ui.painter()
        .rect_filled(track, round, fill.gamma_multiply(0.22));
    let mut part = track;
    part.set_width(track.width() * done as f32 / all as f32);
    ui.painter().rect_filled(part, round, fill);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn finished_tasks_add_up_by_day_and_week() {
        let done = [date(23), date(23), date(22), date(21), date(20), date(1)];
        let totals = add_up(&done, date(23));
        assert_eq!((totals.today, totals.week, totals.all), (2, 4, 6));
        assert_eq!(totals.streak, 4);
        assert_eq!(totals.days.len(), 14);
        assert_eq!(totals.days[13], (date(23), 2));
        assert_eq!(totals.days[0], (date(10), 0));
    }

    #[test]
    fn a_streak_survives_until_the_day_is_over() {
        assert_eq!(add_up(&[date(22), date(21)], date(23)).streak, 2);
        assert_eq!(add_up(&[date(21)], date(23)).streak, 0);
        assert_eq!(add_up(&[], date(23)).streak, 0);
    }
}
