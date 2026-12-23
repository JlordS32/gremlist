use chrono::{Days, NaiveDate};
use eframe::egui::{self, Ui};

use crate::{
    details::length,
    rows::Ink,
    skin::Dress,
    stats::{day, meter, tiles},
    when,
    widgets::{Icon, label, pill},
    world::{World, now},
};

struct Week {
    from: NaiveDate,
}

impl Week {
    fn holds(&self, date: NaiveDate) -> bool {
        date >= self.from && date < self.from + Days::new(7)
    }

    fn done(&self, days: &[NaiveDate]) -> usize {
        days.iter().filter(|date| self.holds(**date)).count()
    }

    fn focus(&self, world: &World) -> i64 {
        let days = world.data.focus_days.iter();
        days.filter(|(day, _)| self.holds(when::date(*day)))
            .map(|(_, spent)| spent)
            .sum()
    }
}

fn weeks(today: i32, back: u32) -> (Week, Week) {
    let monday = today - i32::from(when::day_in_week(today)) - 7 * back as i32;
    let week = |day| Week {
        from: when::date(day),
    };
    (week(monday), week(monday - 7))
}

fn against(now: usize, before: usize) -> String {
    match now.abs_diff(before) {
        0 => "Same as the week before".into(),
        gap if now > before => format!("{gap} more than the week before"),
        gap => format!("{gap} fewer than the week before"),
    }
}

pub fn show(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let palette = &dress.palette;
    let ink = Ink {
        text: palette.panel_ink,
        faint: palette.panel.lerp_to_gamma(palette.panel_ink, 0.7),
        back: palette.panel,
    };
    let today = when::day_of(now());
    let (week, before) = weeks(today, world.weeks_back);
    let last = week.from + Days::new(6);
    ui.horizontal_wrapped(|ui| {
        if pill(ui, dress, &ink, Some(Icon::Back), "Earlier", false) {
            world.weeks_back = (world.weeks_back + 1).min(110);
        }
        if world.weeks_back > 0 && pill(ui, dress, &ink, Some(Icon::Next), "Later", false) {
            world.weeks_back -= 1;
        }
        let words = format!(
            "{} to {}",
            week.from.format("%-d %b"),
            last.format("%-d %b")
        );
        ui.add_space(4.0);
        label(ui, dress, &words, 1.05, ink.text);
    });
    ui.add_space(6.0);

    let days = world.data.done_days();
    let done = week.done(&days);
    let active = (0..7)
        .filter(|i| days.contains(&(week.from + Days::new(*i))))
        .count();
    let focus = length(week.focus(world)).unwrap_or("0 min".into());
    tiles(
        ui,
        dress,
        &[
            (done.to_string(), "Finished"),
            (focus, "Of focus"),
            (format!("{active} of 7"), "Days with a win"),
        ],
    );
    ui.add_space(4.0);
    label(
        ui,
        dress,
        &against(done, before.done(&days)),
        0.9,
        ink.faint,
    );
    ui.add_space(10.0);

    let mut notes: Vec<(String, usize)> = world
        .data
        .notes
        .iter()
        .map(|n| {
            let stamps = n.tasks.iter().filter_map(|t| t.done);
            (n.name(), stamps.filter(|at| week.holds(day(*at))).count())
        })
        .filter(|(_, count)| *count > 0)
        .collect();
    notes.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    if !notes.is_empty() {
        label(ui, dress, "Where it went", 0.95, ink.text);
        ui.add_space(4.0);
        for (name, count) in notes.iter().take(6) {
            meter(ui, dress, name, *count, done.max(1));
        }
        ui.add_space(8.0);
    }
    timed(ui, world, dress, &ink);
    if world.weeks_back == 0 {
        waiting(ui, world, dress, &ink, today);
    }
}

fn row(ui: &mut Ui, dress: &Dress, text: &str, meta: &str, ink: &Ink) -> egui::Response {
    let wide = ui.available_width();
    let end = crate::widgets::one_line(ui, meta, dress.font(0.85), ink.faint, wide * 0.45);
    let room = wide - end.size().x - 12.0;
    let words = crate::widgets::one_line(ui, text, dress.font(1.0), ink.text, room);
    let size = egui::vec2(wide, words.size().y + 4.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let y = |tall: f32| rect.center().y - tall / 2.0;
    let left = egui::pos2(rect.left(), y(words.size().y));
    let right = egui::pos2(rect.right() - end.size().x, y(end.size().y));
    ui.painter().galley(left, words, ink.text);
    ui.painter().galley(right, end, ink.faint);
    response
}

fn timed(ui: &mut Ui, world: &World, dress: &Dress, ink: &Ink) {
    let mut long: Vec<_> = world
        .data
        .notes
        .iter()
        .flat_map(|n| &n.tasks)
        .filter_map(|t| Some((t.spent, t.text.clone(), length(t.spent)?)))
        .collect();
    long.sort_by_key(|(spent, ..)| std::cmp::Reverse(*spent));
    if long.is_empty() {
        return;
    }
    label(ui, dress, "Most time spent, all weeks", 0.95, ink.text);
    ui.add_space(2.0);
    for (_, text, spent) in long.into_iter().take(5) {
        row(ui, dress, &text, &spent, ink);
    }
    ui.add_space(10.0);
}

fn waiting(ui: &mut Ui, world: &mut World, dress: &Dress, ink: &Ink, today: i32) {
    let mut old: Vec<_> = world
        .data
        .notes
        .iter()
        .flat_map(|n| &n.tasks)
        .filter(|t| t.open() && !t.sleeping(today))
        .map(|t| {
            let late = t.due.map_or(0, |due| today - due.day).max(0);
            let age = today - when::day_of(t.made);
            (late, age, t.id, t.text.clone())
        })
        .filter(|(late, age, ..)| *late > 0 || *age >= 7)
        .collect();
    old.sort_by_key(|(late, age, ..)| std::cmp::Reverse((*late, *age)));
    if old.is_empty() {
        return;
    }
    label(
        ui,
        dress,
        "Late, or waiting for a week or more. Click one to change it",
        0.95,
        ink.text,
    );
    ui.add_space(2.0);
    for (late, age, task, text) in old.into_iter().take(8) {
        let days = |count: i32| match count {
            1 => "1 day".to_owned(),
            n => format!("{n} days"),
        };
        let meta = if late > 0 {
            format!("{} late", days(late))
        } else {
            format!("{} old", days(age))
        };
        let open = row(ui, dress, &text, &meta, ink)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Open this task");
        if open.clicked() {
            world.go(crate::world::Page::Todo, None);
            world.live(crate::world::Win::Board).look_into(Some(task));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_runs_from_monday_to_sunday() {
        let date = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        let (week, before) = weeks(when::number(date(23)), 0);
        assert_eq!((week.from, before.from), (date(21), date(14)));
        assert!(week.holds(date(27)) && !week.holds(date(28)) && !week.holds(date(20)));
        assert_eq!(weeks(when::number(date(23)), 1).0.from, date(14));
    }

    #[test]
    fn the_comparison_is_plain_english() {
        assert_eq!(against(5, 3), "2 more than the week before");
        assert_eq!(against(1, 3), "2 fewer than the week before");
        assert_eq!(against(3, 3), "Same as the week before");
    }
}
