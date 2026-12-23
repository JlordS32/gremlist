use std::cmp::Reverse;

use eframe::egui::{self, Rect, Ui, pos2, vec2};

use crate::{
    board::add_box,
    details,
    note::{bar, blank, finish, inside, note_menu, paper},
    rows::{Ink, draft_row, task_row},
    skin::Dress,
    stats, styling, when,
    widgets::{Icon, icon_for, icon_size, label, one_line, pill},
    world::{INBOX, Win, World, now},
};

pub fn show(ui: &mut Ui, world: &mut World) {
    let win = Win::Today;
    let look = world.data.today_look.clone();
    let dress = world.skins.dress(ui.ctx(), &look);
    let sheet = paper(ui, world, win, &dress);
    let menu = bar(ui, world, win, &dress, &sheet);
    let mut body = inside(ui, &dress, sheet.body);
    let ink = Ink {
        text: dress.palette.ink,
        faint: dress.palette.faint,
        back: dress.palette.paper,
    };
    if menu {
        note_menu(&mut body, world, win, &dress);
    } else if let Some(task) = world.live(win).details {
        details::show(&mut body, world, win, &dress, task, &ink);
    } else {
        plan(&mut body, world, win, &dress, &ink);
    }
    finish(ui, world, win, &dress, &sheet);
}

pub fn plan(ui: &mut Ui, world: &mut World, win: Win, dress: &Dress, ink: &Ink) {
    let sheet = win == Win::Today;
    styling::keys(ui, world, win);
    let stamp = now();
    let today = when::day_of(stamp);
    let area = ui.available_rect_before_wrap();
    let foot = (dress.font(0.85).size * 1.4).round() + 4.0;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .max_height((area.height() - foot).max(20.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 4.0);
            let inbox = world.data.notes.iter().find(|n| n.title.trim() == INBOX);
            let inbox = inbox.map(|n| n.id);
            if sheet {
                label(ui, dress, "Today", 1.25, ink.text);
                let long = when::date(today).format("%A %-d %B").to_string();
                label(ui, dress, &long, 0.85, ink.faint);
                ui.add_space(2.0);
            } else {
                add_box(ui, world, dress, ink, inbox);
            }
            leftovers(ui, world, dress, ink, today);

            let mut mine: Vec<_> = tasks(world, |t| t.for_today(today))
                .into_iter()
                .filter_map(|(note, task)| {
                    let item = world.data.task(task)?;
                    let minute = item.due.filter(|d| d.day == today).and_then(|d| d.minute);
                    Some((minute.unwrap_or(u16::MAX), Reverse(item.urgent), note, task))
                })
                .collect();
            mine.sort_by_key(|(minute, urgent, ..)| (*minute, *urgent));
            for (.., note, task) in &mine {
                task_row(ui, world, win, dress, *note, *task, ink);
            }
            if sheet {
                draft_row(ui, world, win, dress, inbox, ink, None);
            } else if mine.is_empty() {
                label(ui, dress, "Nothing planned for today yet.", 1.0, ink.faint);
            }
            let open = tasks(world, |t| t.open() && t.for_today(today)).len();
            if open == 0 && !mine.is_empty() {
                ui.add_space(4.0);
                label(ui, dress, &dress.spec.words.done, 0.95, ink.faint);
            }
            ui.add_space(6.0);
            pick(ui, world, win, dress, ink, today);
            if sheet {
                blank(ui, world, win);
            }
        });
    let done = world.data.done_days();
    let totals = stats::add_up(&done, when::date(today));
    let streak = match totals.streak {
        0 | 1 => String::new(),
        days => format!(", {days} days in a row"),
    };
    let words = format!("{} done today{streak}", totals.today);
    let galley = one_line(ui, &words, dress.font(0.85), ink.faint, area.width());
    let at = pos2(area.left(), area.bottom() - galley.size().y);
    ui.painter().galley(at, galley, ink.faint);
}

fn tasks(world: &World, wanted: impl Fn(&crate::model::Task) -> bool) -> Vec<(u64, u64)> {
    world
        .data
        .notes
        .iter()
        .flat_map(|n| n.tasks.iter().map(move |t| (n.id, t)))
        .filter(|(_, t)| wanted(t))
        .map(|(note, t)| (note, t.id))
        .collect()
}

fn leftovers(ui: &mut Ui, world: &mut World, dress: &Dress, ink: &Ink, today: i32) {
    let old = tasks(world, |t| t.left_over(today));
    if old.is_empty() {
        return;
    }
    label(ui, dress, "Not finished last time. Today?", 0.95, ink.text);
    for (_, task) in &old {
        let Some(item) = world.data.task_mut(*task) else {
            continue;
        };
        ui.push_id(task, |ui| {
            line(ui, dress, &item.text, ink);
            ui.horizontal(|ui| {
                if pill(ui, dress, ink, None, "Today", true) {
                    item.today = Some(today);
                }
                if pill(ui, dress, ink, None, "Tomorrow", false) {
                    item.today = Some(today + 1);
                }
                if pill(ui, dress, ink, None, "Let go", false) {
                    item.today = None;
                }
            });
        });
    }
    if old.len() > 1 && pill(ui, dress, ink, Some(Icon::Sun), "All of them today", false) {
        for (_, task) in old {
            if let Some(item) = world.data.task_mut(task) {
                item.today = Some(today);
            }
        }
    }
    ui.add_space(8.0);
}

fn line(ui: &mut Ui, dress: &Dress, text: &str, ink: &Ink) -> Rect {
    let galley = one_line(ui, text, dress.font(1.0), ink.text, ui.available_width());
    let size = vec2(ui.available_width(), galley.size().y);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().galley(rect.min, galley, ink.text);
    rect
}

fn pick(ui: &mut Ui, world: &mut World, win: Win, dress: &Dress, ink: &Ink, today: i32) {
    let picking = world.live(win).picking;
    let others = tasks(world, |t| {
        t.open() && !t.sleeping(today) && !t.for_today(today) && !t.left_over(today)
    });
    let movable = tasks(world, |t| t.open() && t.today == Some(today));
    ui.horizontal_wrapped(|ui| {
        if !others.is_empty() {
            let words = if picking {
                "Done choosing"
            } else {
                "Choose from my tasks"
            };
            if pill(ui, dress, ink, None, words, picking) {
                world.live(win).picking = !picking;
            }
        }
        if !movable.is_empty()
            && !picking
            && pill(ui, dress, ink, None, "Move the rest to tomorrow", false)
        {
            for (_, task) in &movable {
                if let Some(item) = world.data.task_mut(*task) {
                    item.today = Some(today + 1);
                }
            }
        }
    });
    if !picking {
        return;
    }
    let mut others: Vec<_> = others
        .into_iter()
        .filter_map(|(_, task)| {
            let item = world.data.task(task)?;
            let day = item.due.map_or(i32::MAX, |due| due.day);
            Some((
                Reverse(item.urgent),
                day,
                task,
                item.text.clone(),
                item.today,
            ))
        })
        .collect();
    others.sort_by_key(|(urgent, day, ..)| (*urgent, *day));
    let step = icon_size(ui, dress);
    for (.., task, text, planned) in others.into_iter().take(60) {
        let galley = one_line(
            ui,
            &text,
            dress.font(0.95),
            ink.text,
            ui.available_width() - step - 8.0,
        );
        let tall = step.max(galley.size().y);
        let size = vec2(ui.available_width(), tall);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let spot = pos2(rect.left() + step / 2.0, rect.center().y);
        let shade = if planned.is_some() {
            ink.faint
        } else {
            ink.text
        };
        let plus = icon_for(ui, dress, task, Icon::Plus, spot, shade, "Do this today");
        let at = pos2(
            rect.left() + step + 6.0,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(at, galley, ink.text);
        if (plus.clicked() || response.clicked())
            && let Some(item) = world.data.task_mut(task)
        {
            item.today = Some(today);
        }
    }
}
