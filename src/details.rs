use eframe::egui::{self, Id, Key, Sense, TextEdit, Ui, pos2, vec2};

use crate::{
    model::Step,
    rows::Ink,
    skin::Dress,
    when::{self, Due, Repeat},
    widgets::{Icon, icon_for, icon_size, label, one_line, pill, small_px},
    world::{Win, World, now},
};

pub fn length(spent: i64) -> Option<String> {
    let minutes = (spent + 30_000) / 60_000;
    match (minutes / 60, minutes % 60) {
        (0, 0) => None,
        (0, minutes) => Some(format!("{minutes} min")),
        (hours, 0) => Some(format!("{hours} h")),
        (hours, minutes) => Some(format!("{hours} h {minutes} min")),
    }
}

pub fn show(ui: &mut Ui, world: &mut World, win: Win, dress: &Dress, task: u64, ink: &Ink) {
    let time = ui.input(|i| i.time);
    let Some(mut item) = world.data.task(task).filter(|t| t.open()).cloned() else {
        world.live(win).look_into(None);
        return;
    };
    let before = item.clone();
    let stamp = now();
    let today = when::day_of(stamp);
    let mut leave = false;
    let mut delete = false;
    let mut moved = None;
    egui::ScrollArea::vertical()
        .id_salt(("details", task))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 10.0);
            ui.horizontal_wrapped(|ui| {
                leave = pill(ui, dress, ink, Some(Icon::Back), "Back", false);
                let pomo = &mut world.data.pomodoro;
                let timing = pomo.task == Some(task)
                    && pomo.phase == crate::model::Phase::Focus
                    && pomo.ends.is_some();
                if timing {
                    if pill(ui, dress, ink, Some(Icon::Pause), "Pause the timer", false) {
                        pomo.toggle(stamp);
                    }
                } else if pill(ui, dress, ink, Some(Icon::Play), "Start the timer", false) {
                    world.focus_on(task);
                }
            });
            ui.add_space(2.0);
            label(ui, dress, &item.text, 1.15, ink.text);

            section(ui, dress, "Due date and reminder", ink);
            when_row(ui, world, win, dress, &mut item, ink, stamp);
            ui.horizontal_wrapped(|ui| {
                let minute = item.due.and_then(|due| due.minute);
                let monday = today + 7 - i32::from(when::day_in_week(today));
                for (name, day) in [
                    ("Today", Some(today)),
                    ("Tomorrow", Some(today + 1)),
                    ("Next week", Some(monday)),
                    ("No date", None),
                ] {
                    let planned = item.today.filter(|day| *day >= today);
                    let lit = item.due.map(|due| due.day).or(planned) == day;
                    if pill(ui, dress, ink, None, name, lit) {
                        item.today = None;
                        item.set_due(day.map(|day| Due { day, minute }), stamp);
                    }
                }
            });
            if item.due.is_some_and(|due| due.day > today) {
                let picked = item.today == Some(today);
                let words = if picked {
                    "Planned for today"
                } else {
                    "Work on it today"
                };
                if pill(ui, dress, ink, Some(Icon::Sun), words, picked) {
                    item.today = (!picked).then_some(today);
                }
            }

            section(ui, dress, "Repeat", ink);
            ui.horizontal_wrapped(|ui| {
                let day = item.due.map_or(today, |due| due.day);
                for (name, repeat) in [
                    ("Once", None),
                    ("Every day", Some(Repeat::Day)),
                    ("Weekdays", Some(Repeat::Workday)),
                    ("Weekly", Some(Repeat::Week(when::day_in_week(day)))),
                    ("Monthly", Some(Repeat::Month(when::day_in_month(day)))),
                ] {
                    let same = |a: Option<Repeat>, b: Option<Repeat>| match (a, b) {
                        (Some(a), Some(b)) => {
                            std::mem::discriminant(&a) == std::mem::discriminant(&b)
                        }
                        (None, None) => true,
                        _ => false,
                    };
                    if pill(ui, dress, ink, None, name, same(item.repeat, repeat)) {
                        if let Some(repeat) = repeat {
                            let minute = item.due.and_then(|due| due.minute);
                            let day = repeat.first(day);
                            item.set_due(Some(Due { day, minute }), stamp);
                        }
                        item.repeat = repeat;
                    }
                }
            });

            section(ui, dress, "Priority", ink);
            ui.horizontal_wrapped(|ui| {
                for (level, name) in [(0, "Normal"), (1, "Important"), (2, "Urgent")] {
                    if pill(ui, dress, ink, None, name, item.urgent == level) {
                        item.urgent = level;
                    }
                }
            });

            section(ui, dress, "Steps", ink);
            steps(ui, dress, win, &mut item.steps, task, ink);

            section(ui, dress, "Note", ink);
            moved = notes(ui, world, dress, task, ink);

            if let Some(spent) = length(item.spent) {
                section(ui, dress, "Time", ink);
                let rounds = match item.rounds {
                    0 => String::new(),
                    1 => ", 1 pomodoro finished".into(),
                    n => format!(", {n} pomodoros finished"),
                };
                label(
                    ui,
                    dress,
                    &format!("{spent} of focus{rounds}"),
                    0.95,
                    ink.text,
                );
            }
            ui.add_space(8.0);
            delete = pill(ui, dress, ink, Some(Icon::Bin), "Delete this task", false);
            ui.add_space(30.0);
        });
    if item != before
        && let Some(slot) = world.data.task_mut(task)
    {
        *slot = item;
    }
    if delete {
        world.delete_task(win, task, time);
    }
    match moved {
        Some(Some(note)) => world.move_task(win, task, note, time),
        Some(None) => world.move_to_new(win, task, time),
        None => {}
    }
    if leave || delete || moved.is_some() {
        world.live(win).look_into(None);
    }
}

fn notes(ui: &mut Ui, world: &World, dress: &Dress, task: u64, ink: &Ink) -> Option<Option<u64>> {
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        for note in &world.data.notes {
            let own = note.tasks.iter().any(|t| t.id == task);
            if pill(ui, dress, ink, None, &short(&note.name()), own) && !own {
                chosen = Some(Some(note.id));
            }
        }
        if pill(ui, dress, ink, Some(Icon::Plus), "New note", false) {
            chosen = Some(None);
        }
    });
    chosen
}

fn short(name: &str) -> String {
    if name.chars().count() <= 24 {
        return name.to_owned();
    }
    let start: String = name.chars().take(23).collect();
    format!("{}\u{2026}", start.trim_end())
}

fn section(ui: &mut Ui, dress: &Dress, name: &str, ink: &Ink) {
    ui.add_space(6.0);
    label(ui, dress, name, 0.85, ink.faint);
}

fn when_row(
    ui: &mut Ui,
    world: &mut World,
    win: Win,
    dress: &Dress,
    item: &mut crate::model::Task,
    ink: &Ink,
    stamp: i64,
) {
    if let Some(due) = item.due {
        let mut words = due.say(when::day_of(stamp));
        if let Some(repeat) = item.repeat {
            words = format!("{words}, {}", repeat.say());
        }
        label(ui, dress, &words, 1.0, ink.text);
    }
    let live = world.live(win);
    let field = ui.add(
        TextEdit::singleline(&mut live.typed)
            .id(Id::unique(("when", win, item.id)))
            .hint_text(
                egui::RichText::new("friday 3pm, in 2 hours, every monday")
                    .font(dress.font(0.9))
                    .color(ink.faint),
            )
            .font(dress.font(0.95))
            .desired_width(f32::INFINITY),
    );
    if field.changed() {
        live.misheard = false;
    }
    if field.lost_focus() && !live.typed.trim().is_empty() {
        match when::read_alone(&live.typed, when::local(stamp)) {
            Some(plan) => {
                item.follow(&plan, stamp);
                live.typed.clear();
            }
            None => live.misheard = true,
        }
    }
    if live.misheard {
        let words = "Try something like friday 3pm or 24 dec";
        label(ui, dress, words, 0.85, ink.text);
    }
}

fn steps(ui: &mut Ui, dress: &Dress, win: Win, steps: &mut Vec<Step>, task: u64, ink: &Ink) {
    let px = small_px(dress, ui);
    let tick = dress.tick_size(px);
    let step = icon_size(ui, dress);
    let font = dress.font(0.95);
    let tall = tick.y.max(font.size * 1.4) + 2.0;
    let mut gone = None;
    let line = |ui: &mut Ui, slot: usize, text: &mut String, done: bool, hint: &str| {
        let wide = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(wide, tall), Sense::hover());
        let at = pos2(rect.left(), rect.center().y - tick.y / 2.0);
        let frame = if done { dress.tick_frames() - 1 } else { 0 };
        let alpha = if hint.is_empty() { 255 } else { 110 };
        dress.paint_tick(ui.painter(), frame, at, px, ink.text, alpha);
        let mut area = rect;
        area.min.x += tick.x + 8.0;
        area.max.x -= step;
        area.min.y += 1.0;
        let edit = TextEdit::singleline(text)
            .id(Id::unique(("step", win, task, slot)))
            .font(font.clone())
            .text_color(if done { ink.faint } else { ink.text })
            .hint_text(
                egui::RichText::new(hint)
                    .font(font.clone())
                    .color(ink.faint),
            )
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .desired_width(area.width());
        let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area));
        let response = inside.put(area, edit);
        let box_rect = egui::Rect::from_min_size(at, tick).expand(3.0);
        let click = ui.interact(
            box_rect,
            Id::unique(("step tick", win, task, slot)),
            Sense::click(),
        );
        (rect, response, click.clicked())
    };
    for (slot, item) in steps.iter_mut().enumerate() {
        let (rect, response, ticked) = line(ui, slot, &mut item.text, item.done, "");
        if ticked {
            item.done = !item.done;
        }
        let spot = pos2(rect.right() - step / 2.0, rect.center().y);
        let bin = icon_for(ui, dress, slot as u64, Icon::Bin, spot, ink.faint, "Remove");
        if bin.clicked() || (response.lost_focus() && item.text.trim().is_empty()) {
            gone = Some(slot);
        }
    }
    if let Some(slot) = gone {
        steps.remove(slot);
    }
    let key = Id::unique(("new step", task));
    let mut fresh = ui
        .data_mut(|d| d.get_temp::<String>(key))
        .unwrap_or_default();
    let (_, response, _) = line(ui, usize::MAX, &mut fresh, false, "Add a step");
    if response.lost_focus() && !fresh.trim().is_empty() {
        steps.push(Step {
            text: fresh.trim().to_owned(),
            done: false,
        });
        fresh.clear();
        if ui.input(|i| i.key_pressed(Key::Enter)) {
            response.request_focus();
        }
    }
    ui.data_mut(|d| d.insert_temp(key, fresh));
}

pub fn heard(ui: &mut Ui, dress: &Dress, plan: &when::Plan, ink: &Ink, room: f32) -> bool {
    let words = say(plan);
    let step = icon_size(ui, dress);
    let galley = one_line(ui, &words, dress.font(0.85), ink.text, room - step - 14.0);
    let size = vec2(
        galley.size().x + step + 12.0,
        step.max(galley.size().y + 4.0),
    );
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let shade = ink.text.gamma_multiply(0.1);
    dress.block(ui.painter(), rect, small_px(dress, ui), shade);
    let at = pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, ink.text);
    let spot = pos2(rect.right() - step / 2.0, rect.center().y);
    let tip = "Keep the words as I typed them";
    icon_for(ui, dress, 9, Icon::Close, spot, ink.text, tip).clicked()
}

pub fn say(plan: &when::Plan) -> String {
    let today = when::day_of(now());
    let mut parts = Vec::new();
    parts.extend(plan.due.map(|due| due.say(today)));
    parts.extend(plan.repeat.map(Repeat::say));
    match plan.urgent {
        0 => {}
        1 => parts.push("important".into()),
        _ => parts.push("urgent".into()),
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    #[test]
    fn time_spent_reads_well() {
        let minute = 60_000;
        assert_eq!(super::length(10_000), None);
        assert_eq!(super::length(25 * minute).unwrap(), "25 min");
        assert_eq!(super::length(120 * minute).unwrap(), "2 h");
        assert_eq!(super::length(135 * minute).unwrap(), "2 h 15 min");
    }
}
