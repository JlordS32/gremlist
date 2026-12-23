use eframe::egui::{
    self, Color32, CursorIcon, Id, Key, Pos2, Rect, Sense, Stroke, TextEdit, Ui, pos2,
    text::{CCursor, CCursorRange, LayoutJob, TextFormat},
    vec2,
};

use crate::{
    skin::Dress,
    widgets::{Icon, chunky, icon_for, icon_size, small_px},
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
    let tick = dress.tick.size * px;
    let font = dress.font(1.0);
    let row_top = ui.cursor().top();
    let line = ui.fonts_mut(|f| f.row_height(&font));
    let first = line.max(tick.y);
    let left = ui.max_rect().left();
    let right = ui.max_rect().right();
    let text_left = left + tick.x + 9.0;

    let mut text = item.text.clone();
    let was_empty = text.is_empty();
    let id = Id::unique(("task", win, task));
    let done = item.done.is_some();
    let color = if done { ink.faint } else { ink.text };
    let mut layout = |ui: &Ui, buffer: &dyn egui::TextBuffer, wide: f32| {
        let format = TextFormat {
            font_id: font.clone(),
            color,
            strikethrough: if done {
                Stroke::new(2.0, ink.faint)
            } else {
                Stroke::NONE
            },
            ..TextFormat::default()
        };
        let mut job = LayoutJob::single_section(buffer.as_str().to_owned(), format);
        job.wrap.max_width = wide;
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let text_right = right - icon_size(ui, dress);
    let area = Rect::from_min_max(
        pos2(text_left, row_top + (first - line) / 2.0),
        pos2(text_right, f32::INFINITY),
    );
    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area));
    let output = TextEdit::multiline(&mut text)
        .id(id)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .desired_rows(1)
        .desired_width(text_right - text_left)
        .layouter(&mut layout)
        .show(&mut inside);
    let text_rect = inside.min_rect();
    let row = Rect::from_min_max(
        pos2(left, row_top),
        pos2(right, text_rect.bottom().max(row_top + first)),
    );
    ui.allocate_rect(row, Sense::hover());

    if let Some((_, at_end)) = world.live(win).focus.take_if(|(wanted, _)| *wanted == task) {
        let spot = if at_end { text.chars().count() } else { 0 };
        write_at(ui, id, spot);
        ui.scroll_to_rect(row, None);
    }

    let focused = ui.memory(|m| m.has_focus(id));
    if text != item.text
        && let Some(new) = world.data.write_task(note, task, &text, now())
    {
        let cursor = output.cursor_range.map_or(0, |range| range.primary.index.0);
        let typed = text.chars().take(cursor).collect::<String>();
        let after_break = typed
            .rsplit('\n')
            .next()
            .map_or(0, |line| line.chars().count());
        write_at(ui, Id::unique(("task", win, new)), after_break);
        ui.ctx().request_repaint();
    }
    if focused && was_empty && ui.input(|i| i.key_pressed(Key::Backspace)) {
        if let Some(before) = neighbour(world, note, task) {
            world.live(win).focus = Some((before, true));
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
    let last = dress.tick.frames - 1;
    let frame = match (item.done, world.live(win).ticked.get(&task)) {
        (None, _) => 0,
        (_, Some(start)) if dress.moves() => (((time - start) / 0.07) as u32 + 1).min(last),
        _ => last,
    };
    if click.dragged() {
        chunky(
            ui.painter(),
            row.expand(3.0),
            px,
            ink.text.gamma_multiply(0.12),
        );
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
    dress
        .tick
        .paint(ui.painter(), frame, at, px, false, Color32::WHITE);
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
        chunky(ui.painter(), back, px, ink.back);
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
    let tick = dress.tick.size * px;
    let font = dress.font(1.0);
    let line = ui.fonts_mut(|f| f.row_height(&font));
    let first = line.max(tick.y);
    let (left, right, top) = (
        ui.max_rect().left(),
        ui.max_rect().right(),
        ui.cursor().top(),
    );
    let mut draft = std::mem::take(&mut world.live(win).draft);
    let meant_for = std::mem::replace(&mut world.live(win).draft_note, note);
    if meant_for != note && !draft.trim().is_empty() {
        world.add_lines(meant_for, &std::mem::take(&mut draft));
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
    let response = inside.add(
        TextEdit::multiline(&mut draft)
            .id(id)
            .font(font)
            .text_color(ink.text)
            .hint_text(hint)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .desired_rows(1)
            .desired_width(area.width()),
    );
    let row = Rect::from_min_max(
        pos2(left, top),
        pos2(right, inside.min_rect().bottom().max(top + first)),
    );
    ui.allocate_rect(row, Sense::hover());
    dress.tick.paint(
        ui.painter(),
        0,
        pos2(left, top + (first - tick.y) / 2.0),
        px,
        false,
        Color32::from_white_alpha(110),
    );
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
        world.add_lines(note, &std::mem::replace(&mut draft, rest));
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
        world.live(win).focus = last.map(|id| (id, true));
    }
    world.live(win).draft = draft;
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
    chunky(ui.painter(), rect, 2.0, accent);
    ui.painter().galley(rect.min + vec2(9.0, 5.0), galley, ink);
    if response.clicked() {
        world.undo();
    }
}
