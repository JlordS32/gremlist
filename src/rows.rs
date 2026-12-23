use eframe::egui::{
    self, Color32, CursorIcon, Id, Key, Pos2, Rect, Sense, TextEdit, Ui, pos2,
    text::{CCursor, CCursorRange},
    vec2,
};

use crate::{
    skin::Dress,
    styling::{Words, note_cursor, pen},
    widgets::{Icon, icon_for, icon_size, small_px},
    world::{Win, World, now},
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
    let row = Rect::from_min_max(
        pos2(left, row_top),
        pos2(right, text_rect.bottom().max(row_top + first)),
    );
    ui.allocate_rect(row, Sense::hover());

    if let Some((_, spot)) = world.live(win).focus.take_if(|(wanted, _)| *wanted == task) {
        let spot = spot.min(text.chars().count());
        write_at(ui, id, spot);
        ui.scroll_to_rect(row, None);
    }

    let focused = ui.memory(|m| m.has_focus(id));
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
    let sense = if win == Win::Board {
        Sense::click()
    } else {
        Sense::click_and_drag()
    };
    let click = ui
        .interact(box_rect.expand(4.0), id.with("tick"), sense)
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
        ui.data_mut(|d| d.insert_temp(Id::unique(("carrying", win)), (task, pointer.y)));
    }

    if ui.rect_contains_pointer(row) && !ui.ctx().is_being_dragged(click.id) && !text.is_empty() {
        let step = icon_size(ui, dress);
        let count = if done { 1.0 } else { 2.0 };
        let y = row_top + first / 2.0;
        let back = Rect::from_min_max(
            pos2(right - step * count - 4.0, y - step / 2.0),
            pos2(right, y + step / 2.0),
        );
        dress.block(ui.painter(), back, px, ink.back);
        if icon_for(
            ui,
            dress,
            task,
            Icon::Bin,
            pos2(right - step / 2.0, y),
            ink.text,
            "Delete",
        )
        .clicked()
        {
            world.delete_task(win, task, time);
        }
        if !done
            && icon_for(
                ui,
                dress,
                task,
                Icon::Clock,
                pos2(right - step * 1.5, y),
                ink.text,
                "Focus on this",
            )
            .clicked()
        {
            world.focus_on(task);
        }
    }
    Some(row)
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

pub fn draft_row(
    ui: &mut Ui,
    world: &mut World,
    win: Win,
    dress: &Dress,
    note: Option<u64>,
    ink: &Ink,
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
    let hint = egui::RichText::new(&dress.spec.words.task)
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
        world.add_lines(note, &whole, &marks);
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
    world.live(win).draft = draft;
    world.live(win).draft_marks = marks;
}

pub fn undo_bar(ui: &Ui, world: &mut World, win: Win, dress: &Dress, area: Rect) {
    let time = ui.input(|i| i.time);
    let Some((lost, place, born)) = &world.lost else {
        return;
    };
    if *place != win {
        return;
    }
    if time - born > 8.0 {
        world.lost = None;
        return;
    }
    let words = match lost {
        crate::world::Lost::Task(..) => "Task deleted",
        crate::world::Lost::Note(..) => "Note deleted",
        crate::world::Lost::Tidied(_) => "Finished tasks cleared",
        crate::world::Lost::Looks(_) => "Everything matches now",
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
    if response.clicked() {
        world.undo();
    }
}
