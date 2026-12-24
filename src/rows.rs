use eframe::egui::{
    self, Color32, CursorIcon, Id, Key, Pos2, Rect, Sense, TextEdit, Ui, pos2,
    text::{CCursor, CCursorRange},
    vec2,
};

use crate::{
    details,
    model::Task,
    skin::{Dress, readable},
    styling::{Words, note_cursor, pen},
    when,
    widgets::{Icon, icon_for, icon_size, on, one_line, small_px},
    world::{Carrying, Edited, Page, Win, World, now},
};

pub struct Ink {
    pub text: Color32,
    pub faint: Color32,
    pub back: Color32,
}

pub fn task_row(
    ui: &mut Ui,
    world: &mut World,
    win: Win,
    dress: &Dress,
    note: u64,
    task: u64,
    ink: &Ink,
) -> Option<Rect> {
    let item = world.data.task(task)?.clone();
    let time = ui.input(|i| i.time);
    let px = small_px(dress, ui);
    let tick = dress.tick_size(px);
    let font = dress.font(1.0);
    let row_top = ui.cursor().top();
    let line = ui.fonts_mut(|f| f.row_height(&font));
    let first = line.max(tick.y);
    let left = ui.max_rect().left();
    let right = ui.max_rect().right();
    let text_left = if item.plain {
        left
    } else {
        left + tick.x + 9.0
    };

    let mut text = item.text.clone();
    let was_empty = text.is_empty();
    let id = Id::unique(("task", win, task));
    let done = item.done.is_some();
    let color = if done { ink.faint } else { ink.text };
    let text_right = right - icon_size(ui, dress);
    let area = Rect::from_min_max(
        pos2(text_left, row_top + (first - line) / 2.0),
        pos2(text_right, f32::INFINITY),
    );
    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area));
    let words = Words {
        dress,
        color,
        struck: done,
        wide: text_right - text_left,
    };
    let held = pen(world, win, id);
    let mut layout = |ui: &Ui, buffer: &dyn egui::TextBuffer, _: f32| {
        let new = buffer.as_str();
        let marks = if new == item.text {
            item.marks.clone()
        } else {
            item.marks.after_edit(&item.text, new, None, held)
        };
        words.lay_out(ui, new, &marks)
    };
    let output = TextEdit::multiline(&mut text)
        .id(id)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .desired_rows(1)
        .desired_width(text_right - text_left)
        .layouter(&mut layout)
        .show(&mut inside);
    let cursor = output.cursor_range.map(|range| range.primary.index.0);
    let marks = if text == item.text {
        item.marks.clone()
    } else {
        item.marks.after_edit(&item.text, &text, cursor, held)
    };
    words.thicken(
        &inside,
        &text,
        &marks,
        output.galley_pos,
        output.text_clip_rect,
    );
    let text_rect = inside.min_rect();
    let mut bottom = text_rect.bottom().max(row_top + first);
    if !item.plain {
        let at = pos2(text_left, bottom);
        bottom += meta(ui, world, win, dress, note, &item, ink, at, text_right);
    }
    let row = Rect::from_min_max(pos2(left, row_top), pos2(right, bottom));
    ui.allocate_rect(row, Sense::hover());

    if let Some((_, spot)) = world.live(win).focus.take_if(|(wanted, _)| *wanted == task) {
        let spot = spot.min(text.chars().count());
        write_at(ui, id, spot);
        ui.scroll_to_rect(row, None);
    }

    let mut focused = ui.memory(|m| m.has_focus(id));
    let listed = !matches!(win, Win::Note(_)) && !item.plain;
    if listed && text.replacen('\n', "", 1) == item.text && text != item.text {
        text = item.text.clone();
        ui.memory_mut(|m| m.surrender_focus(id));
        focused = false;
    }
    if text != item.text
        && let Some(new) = world.data.write_task(note, task, &text, &marks, now())
    {
        let typed = text.chars().take(cursor.unwrap_or(0)).collect::<String>();
        let after_break = typed
            .rsplit('\n')
            .next()
            .map_or(0, |line| line.chars().count());
        write_at(ui, Id::unique(("task", win, new)), after_break);
        ui.ctx().request_repaint();
    }
    if !item.plain {
        reread(ui, world, win, dress, ink, &item, focused, text_left);
    }
    if focused {
        note_cursor(world, win, id, Some(task), output.cursor_range);
    }
    if focused && was_empty && ui.input(|i| i.key_pressed(Key::Backspace)) {
        if let Some(before) = neighbour(world, note, task) {
            world.live(win).focus = Some((before, usize::MAX));
        }
        world.delete_task(win, task, time);
        return Some(row);
    }
    if focused {
        world.live(win).editing = Some(task);
    } else if world.live(win).editing.take_if(|t| *t == task).is_some() && text.is_empty() {
        world.delete_task(win, task, time);
        return Some(row);
    }

    if item.plain {
        if ui.rect_contains_pointer(row) && !text.is_empty() {
            let spot = pos2(right - icon_size(ui, dress) / 2.0, row_top + first / 2.0);
            if icon_for(ui, dress, task, Icon::Bin, spot, ink.text, "Delete").clicked() {
                world.delete_task(win, task, time);
            }
        }
        return Some(row);
    }

    let at = Pos2::new(left, row_top + (first - tick.y) / 2.0);
    let box_rect = Rect::from_min_size(at, tick);
    let click = ui
        .interact(
            box_rect.expand(4.0),
            id.with("tick"),
            Sense::click_and_drag(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    click.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, done, &item.text));
    let last = dress.tick_frames() - 1;
    let frame = match (item.done, world.live(win).ticked.get(&task)) {
        (None, _) => 0,
        (_, Some(start)) if dress.moves() => (((time - start) / 0.07) as u32 + 1).min(last),
        _ => last,
    };
    if click.dragged() {
        dress.block(
            ui.painter(),
            row.expand(3.0),
            px,
            ink.text.gamma_multiply(0.12),
        );
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
    dress.paint_tick(ui.painter(), frame, at, px, ink.text, 255);
    if click.clicked() {
        world.tick(win, task, box_rect.center(), dress, time);
    }
    if click.dragged()
        && let Some(pointer) = ui.input(|i| i.pointer.interact_pos())
    {
        let outside = !ui.ctx().viewport_rect().contains(pointer);
        let onto = if outside {
            world.note_under(win, pointer)
        } else {
            let held = world.carrying.filter(|held| !held.outside);
            held.and_then(|held| held.onto)
        };
        world.carrying = Some(Carrying {
            task,
            from: win,
            onto: onto.filter(|id| *id != note),
            outside,
        });
        if matches!(win, Win::Note(_)) && !outside {
            ui.data_mut(|d| d.insert_temp(Id::unique(("carrying", win)), (task, pointer.y)));
        }
    }
    if click.drag_stopped()
        && let Some(to) = world.carrying.take().and_then(|held| held.onto)
    {
        world.move_task(win, task, to, time);
        ui.ctx().request_repaint();
    }

    let step = icon_size(ui, dress);
    let y = row_top + first / 2.0;
    let hovered = ui.rect_contains_pointer(row) && !ui.ctx().is_being_dragged(click.id);
    if text.is_empty() || (done && !hovered) {
        return Some(row);
    }
    let spot = |ui: &Ui, slot: f32, icon, color, tip: &str| {
        let at = pos2(right - step * (slot + 0.5), y);
        icon_for(ui, dress, task, icon, at, color, tip).clicked()
    };
    if hovered {
        let count = if done { 1.0 } else { 3.0 };
        let back = Rect::from_min_max(
            pos2(right - step * count - 4.0, y - step / 2.0),
            pos2(right, y + step / 2.0),
        );
        dress.block(ui.painter(), back, px, ink.back);
        let slot = if done { 0.0 } else { 2.0 };
        if spot(ui, slot, Icon::Bin, ink.text, "Delete") {
            world.delete_task(win, task, time);
        }
        let tip = "Start the timer on this";
        if !done && spot(ui, 1.0, Icon::Play, ink.text, tip) {
            world.focus_on(task);
        }
    }
    let shade = if hovered { ink.text } else { ink.faint };
    let tip = "Date, reminder, repeat, steps, move";
    if !done && spot(ui, 0.0, Icon::Menu, shade, tip) {
        world.live(win).look_into(Some(task));
    }
    Some(row)
}

#[expect(clippy::too_many_arguments)]
fn reread(
    ui: &mut Ui,
    world: &mut World,
    win: Win,
    dress: &Dress,
    ink: &Ink,
    old: &Task,
    focused: bool,
    left: f32,
) {
    let Some(text) = world.data.task(old.id).map(|t| t.text.clone()) else {
        return;
    };
    let live = world.live(win);
    if focused && text != old.text && live.edited.as_ref().is_none_or(|e| e.task != old.id) {
        live.edited = Some(Edited {
            task: old.id,
            before: old.text.clone(),
            literal: false,
            chip: None,
        });
    }
    let Some(edited) = live.edited.take_if(|e| e.task == old.id) else {
        return;
    };
    let mut edited = edited;
    let stamp = now();
    let (end, plan) = when::read(&text, when::local(stamp));
    let known = when::read(&edited.before, when::local(stamp)).1;
    let heard = !edited.literal && !plan.is_empty() && plan != known;
    if focused {
        edited.chip = None;
        if heard {
            let chip = ui.horizontal(|ui| {
                ui.add_space(left - ui.max_rect().left() - 6.0);
                let room = ui.max_rect().right() - left;
                details::heard(ui, dress, &plan, ink, room)
            });
            edited.chip = Some(chip.response.rect);
        }
        world.live(win).edited = Some(edited);
        return;
    }
    let spot = ui.input(|i| i.pointer.interact_pos());
    let kept = edited
        .chip
        .zip(spot)
        .is_some_and(|(chip, at)| chip.contains(at));
    if heard
        && !kept
        && let Some(item) = world.data.task_mut(old.id)
    {
        item.text.truncate(end);
        item.marks = item.marks.cut(0..item.text.chars().count());
        item.follow(&plan, stamp);
    }
}

pub fn being_edited(ui: &Ui, world: &World, win: Win, task: u64) -> bool {
    ui.memory(|m| m.has_focus(Id::unique(("task", win, task))))
        || world
            .live
            .get(&win)
            .is_some_and(|live| live.editing == Some(task))
}

fn write_at(ui: &Ui, id: Id, spot: usize) {
    let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
    state
        .cursor
        .set_char_range(Some(CCursorRange::one(CCursor::new(spot))));
    state.store(ui.ctx(), id);
    ui.memory_mut(|m| m.request_focus(id));
}

fn neighbour(world: &World, note: u64, task: u64) -> Option<u64> {
    let tasks = &world.data.note(note)?.tasks;
    let at = tasks.iter().position(|t| t.id == task)?;
    tasks[..at].iter().rev().find(|t| !t.tidied).map(|t| t.id)
}

pub fn carry(ui: &Ui, world: &mut World, win: Win, note: u64, rows: &[(u64, Rect)]) {
    let key = Id::unique(("carrying", win));
    let Some((task, y)) = ui.data_mut(|d| d.remove_temp::<(u64, f32)>(key)) else {
        return;
    };
    let Some(at) = rows.iter().position(|(id, _)| *id == task) else {
        return;
    };
    let other = if at > 0 && y < rows[at - 1].1.center().y {
        rows[at - 1].0
    } else if at + 1 < rows.len() && y > rows[at + 1].1.center().y {
        rows[at + 1].0
    } else {
        return;
    };
    if let Some(note) = world.data.note_mut(note) {
        let find = |id: u64| note.tasks.iter().position(|t| t.id == id);
        if let (Some(from), Some(to)) = (find(task), find(other)) {
            let item = note.tasks.remove(from);
            note.tasks.insert(to, item);
        }
    }
    ui.ctx().request_repaint();
}

#[expect(clippy::too_many_arguments)]
pub fn draft_row(
    ui: &mut Ui,
    world: &mut World,
    win: Win,
    dress: &Dress,
    note: Option<u64>,
    ink: &Ink,
    hint: Option<&str>,
) {
    let px = small_px(dress, ui);
    let tick = dress.tick_size(px);
    let font = dress.font(1.0);
    let line = ui.fonts_mut(|f| f.row_height(&font));
    let first = line.max(tick.y);
    let (left, right, top) = (
        ui.max_rect().left(),
        ui.max_rect().right(),
        ui.cursor().top(),
    );
    let mut draft = std::mem::take(&mut world.live(win).draft);
    let mut marks = std::mem::take(&mut world.live(win).draft_marks);
    let meant_for = std::mem::replace(&mut world.live(win).draft_note, note);
    if meant_for != note && !draft.trim().is_empty() {
        world.add_lines(
            win,
            meant_for,
            &std::mem::take(&mut draft),
            &std::mem::take(&mut marks),
        );
    }
    let id = Id::unique(("draft", win));
    let area = Rect::from_min_max(
        pos2(left + tick.x + 9.0, top + (first - line) / 2.0),
        pos2(right, f32::INFINITY),
    );
    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area));
    let hint = egui::RichText::new(hint.unwrap_or(&dress.spec.words.task))
        .font(font.clone())
        .color(ink.faint);
    let words = Words {
        dress,
        color: ink.text,
        struck: false,
        wide: area.width(),
    };
    let before = draft.clone();
    let held = pen(world, win, id);
    let mut layout = |ui: &Ui, buffer: &dyn egui::TextBuffer, _: f32| {
        let new = buffer.as_str();
        let marks = if new == before {
            marks.clone()
        } else {
            marks.after_edit(&before, new, None, held)
        };
        words.lay_out(ui, new, &marks)
    };
    let output = TextEdit::multiline(&mut draft)
        .id(id)
        .font(font)
        .hint_text(hint)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .desired_rows(1)
        .desired_width(area.width())
        .layouter(&mut layout)
        .show(&mut inside);
    let response = &output.response.response;
    if draft != before {
        let cursor = output.cursor_range.map(|range| range.primary.index.0);
        marks = marks.after_edit(&before, &draft, cursor, held);
    }
    words.thicken(
        &inside,
        &draft,
        &marks,
        output.galley_pos,
        output.text_clip_rect,
    );
    if response.has_focus() {
        note_cursor(world, win, id, None, output.cursor_range);
    }
    let row = Rect::from_min_max(
        pos2(left, top),
        pos2(right, inside.min_rect().bottom().max(top + first)),
    );
    ui.allocate_rect(row, Sense::hover());
    let spot = pos2(left, top + (first - tick.y) / 2.0);
    dress.paint_tick(ui.painter(), 0, spot, px, ink.text, 110);
    if std::mem::take(&mut world.live(win).focus_draft) {
        response.request_focus();
    }
    let leaving = response.lost_focus() && !draft.trim().is_empty();
    if draft.contains('\n') || leaving {
        let rest = if leaving {
            String::new()
        } else {
            draft.split_off(draft.rfind('\n').map_or(0, |i| i + 1))
        };
        let whole = std::mem::replace(&mut draft, rest);
        let (all, kept) = (whole.chars().count(), draft.chars().count());
        let kept_marks = marks.cut(all..all + kept);
        world.add_lines(win, note, &whole, &marks);
        marks = kept_marks;
        if !leaving {
            write_at(ui, id, draft.chars().count());
        }
        ui.scroll_to_rect(row.translate(vec2(0.0, first)), None);
        ui.ctx().request_repaint();
    }
    if response.has_focus()
        && draft.is_empty()
        && ui.input(|i| i.key_pressed(Key::Backspace))
        && !response.changed()
    {
        let last = world
            .data
            .note(note.unwrap_or_default())
            .and_then(|n| n.tasks.iter().rev().find(|t| !t.tidied))
            .map(|t| t.id);
        world.live(win).focus = last.map(|id| (id, usize::MAX));
    }
    let fresh = draft != before;
    let (_, plan) = when::read(&draft, when::local(now()));
    let live = world.live(win);
    live.literal &= !draft.is_empty();
    if !plan.is_empty() && !live.literal && !draft.contains('\n') {
        let heard = ui.horizontal(|ui| {
            ui.add_space(tick.x + 3.0);
            let room = right - left - tick.x - 9.0;
            details::heard(ui, dress, &plan, ink, room)
        });
        if fresh {
            ui.scroll_to_rect(heard.response.rect.expand(4.0), None);
        }
        if heard.inner {
            live.literal = true;
            live.focus_draft = true;
        }
    }
    live.draft = draft;
    live.draft_marks = marks;
}

pub fn facts(item: &Task, stamp: i64) -> String {
    let today = when::day_of(stamp);
    let mut parts = Vec::new();
    if item.open() {
        parts.extend(item.due.map(|due| {
            let said = due.say(today);
            if due.is_late(stamp) {
                format!(
                    "Late, {}",
                    said.replace("Today", "today")
                        .replace("Yesterday", "yesterday")
                )
            } else {
                said
            }
        }));
        parts.extend(item.repeat.map(when::Repeat::say));
        if item.snooze.is_some() {
            parts.push("snoozed".into());
        }
        if !item.steps.is_empty() {
            let done = item.steps.iter().filter(|step| step.done).count();
            parts.push(format!("{done} of {} steps", item.steps.len()));
        }
    }
    parts.extend(details::length(item.spent));
    parts.join(", ")
}

#[expect(clippy::too_many_arguments)]
fn meta(
    ui: &Ui,
    world: &mut World,
    win: Win,
    dress: &Dress,
    note: u64,
    item: &Task,
    ink: &Ink,
    at: Pos2,
    right: f32,
) -> f32 {
    let stamp = now();
    let mut words = facts(item, stamp);
    let on_today = win == Win::Today || (win == Win::Board && world.page == Page::Today);
    let today = when::day_of(stamp);
    let planned = item
        .today
        .filter(|day| item.open() && *day >= today && item.due.is_none_or(|due| due.day > *day));
    if let Some(day) = planned {
        let said = when::Due { day, minute: None }.say(today);
        let hidden = on_today && day == today;
        if item.due.is_some() {
            let due = words.replacen("Tomorrow", "tomorrow", 1);
            words = if hidden {
                format!("Due {due}")
            } else {
                format!("Planned for {}, due {due}", said.to_lowercase())
            };
        } else if !hidden {
            let gap = if words.is_empty() { "" } else { ", " };
            words = format!("{said}{gap}{words}");
        }
    }
    let by_date = world.data.settings.by_date && world.filter.is_none();
    let mixed = win == Win::Today || (win == Win::Board && (by_date || world.page == Page::Today));
    if mixed && let Some(note) = world.data.note(note) {
        let gap = if words.is_empty() { "" } else { ", " };
        words = format!("{words}{gap}{}", note.name());
    }
    let urgent = if item.open() { item.urgent } else { 0 };
    if words.is_empty() && urgent == 0 {
        return 0.0;
    }
    let font = dress.font(0.8);
    let accent = dress.palette.accent;
    let late = item.open() && item.due.is_some_and(|due| due.is_late(stamp));
    let color = if late {
        readable(accent, ink.back, 4.5)
    } else {
        ink.faint
    };
    let mut x = at.x;
    let mut tall = 0.0_f32;
    if urgent > 0 {
        let level = if urgent == 1 { "Important" } else { "Urgent" };
        let galley = one_line(ui, level, font.clone(), on(accent), right - x);
        let chip = Rect::from_min_size(at, galley.size() + vec2(10.0, 0.0));
        dress.block(ui.painter(), chip, small_px(dress, ui), accent);
        ui.painter().galley(at + vec2(5.0, 0.0), galley, on(accent));
        x = chip.right() + 6.0;
        tall = chip.height();
    }
    let galley = one_line(ui, &words, font, color, right - x);
    tall = tall.max(galley.size().y);
    let spot = Rect::from_min_size(at, vec2(x - at.x + galley.size().x, tall));
    ui.painter().galley(pos2(x, at.y), galley, color);
    if item.open() {
        let id = Id::unique(("facts", win, item.id));
        let press = ui
            .interact(spot, id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if press.clicked() {
            world.live(win).look_into(Some(item.id));
        }
    }
    tall + 2.0
}

pub fn undo_bar(ui: &Ui, world: &mut World, win: Win, dress: &Dress, area: Rect) {
    let time = ui.input(|i| i.time);
    let Some((lost, place, born)) = &world.lost else {
        return;
    };
    if *place != win {
        return;
    }
    if time - born > 20.0 {
        world.lost = None;
        return;
    }
    let moved;
    let words = match lost {
        crate::world::Lost::Moved { name, .. } => {
            moved = format!("Moved to {name}");
            &moved
        }
        crate::world::Lost::Brought(_) => "Notes copied",
        crate::world::Lost::Task(..) => "Task deleted",
        crate::world::Lost::Note(..) => "Note deleted",
        crate::world::Lost::Tidied(_) => "Finished tasks hidden",
        crate::world::Lost::Looks(_) => "Everything matches now",
        crate::world::Lost::Plans(_) => "Moved to tomorrow",
    };
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(500));
    let accent = dress.palette.accent;
    let ink = crate::widgets::on(accent);
    let galley = crate::widgets::one_line(
        ui,
        &format!("{words}. Undo"),
        dress.font(0.9),
        ink,
        area.width() - 16.0,
    );
    let size = galley.size() + vec2(18.0, 10.0);
    let rect = Rect::from_center_size(
        pos2(area.center().x, area.bottom() - size.y / 2.0 - 2.0),
        size,
    );
    let response = ui
        .interact(rect, Id::unique(("undo", win)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    dress.block(ui.painter(), rect, 2.0, accent);
    ui.painter().galley(rect.min + vec2(9.0, 5.0), galley, ink);
    let writing = ui.ctx().memory(|m| m.focused().is_some());
    let asked = !writing
        && ui
            .ctx()
            .input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Z));
    if response.clicked() || asked {
        world.undo();
    }
}
