use std::cmp::Reverse;

use eframe::egui::{self, Rect, Ui, pos2, vec2};

use crate::{
    board::add_box,
    details,
    note::{bar, blank, finish, inside, note_menu, paper},
    rows::{Ink, draft_row, task_row},
    skin::Dress,
    stats, styling, when,
    widgets::{Icon, label, one_line, pill, tick_box},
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
            }
            let some = !tasks(world, |t| t.may_be_picked(today)).is_empty();
            if some && world.live(win).picking {
                leftovers(ui, world, dress, ink, today);
                choose(ui, world, win, dress, ink, today);
                return;
            }
            if !sheet {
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
            after(ui, world, win, dress, ink, today);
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

fn after(ui: &mut Ui, world: &mut World, win: Win, dress: &Dress, ink: &Ink, today: i32) {
    let any = world.data.notes.iter().flat_map(|n| &n.tasks);
    let others = any
        .filter(|t| t.may_be_picked(today) && !t.for_today(today))
        .count();
    let movable = tasks(world, |t| t.open() && t.today == Some(today));
    ui.horizontal_wrapped(|ui| {
        if others > 0 && pill(ui, dress, ink, None, "Choose from my tasks", false) {
            world.live(win).picking = true;
        }
        if !movable.is_empty() && pill(ui, dress, ink, None, "Move unfinished to tomorrow", false) {
            let time = ui.input(|i| i.time);
            let tasks: Vec<_> = movable.iter().map(|(_, task)| *task).collect();
            world.plan_for(win, &tasks, today + 1, time);
        }
    });
}

fn choose(ui: &mut Ui, world: &mut World, win: Win, dress: &Dress, ink: &Ink, today: i32) {
    label(ui, dress, "What do you want to do today?", 1.0, ink.text);
    ui.add_space(2.0);
    let mut all: Vec<_> = tasks(world, |t| t.may_be_picked(today))
        .into_iter()
        .filter_map(|(_, task)| {
            let item = world.data.task(task)?;
            let day = item.due.map_or(i32::MAX, |due| due.day);
            let picked = item.today == Some(today);
            Some((Reverse(item.urgent), day, task, item.text.clone(), picked))
        })
        .collect();
    all.sort_by_key(|(urgent, day, ..)| (*urgent, *day));
    for (.., task, text, picked) in all.into_iter().take(60) {
        let mut on = picked;
        ui.push_id(task, |ui| tick_box(ui, dress, ink, &mut on, &text));
        if on != picked
            && let Some(item) = world.data.task_mut(task)
        {
            item.today = on.then_some(today);
        }
    }
    ui.add_space(4.0);
    if pill(ui, dress, ink, None, "Done choosing", true) {
        world.live(win).picking = false;
    }
}
