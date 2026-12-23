use chrono::{Local, NaiveDate};
use eframe::egui::{self, Align2, Color32, Id, Rect, Ui, ViewportCommand, pos2, vec2};

use crate::{
    alive::{Walker, effects, keep_moving},
    dressup,
    rows::{Ink, being_edited, draft_row, task_row, undo_bar},
    skin::Dress,
    smooth,
    stats::{self, day},
    styling,
    timer::clock,
    widgets::{
        Button, Icon, button, drag_window, icon_at, icon_for, icon_size, label, on, one_line,
        resize_window, text_in, wear,
    },
    world::{INBOX, Page, Win, World, now},
};

pub fn show(ui: &mut Ui, world: &mut World) {
    let win = Win::Board;
    let time = ui.input(|i| i.time);
    let look = world.data.board_look.clone();
    let dress = world.skins.dress(ui.ctx(), &look);
    let screen = ui.max_rect();
    let palette = dress.palette;

    scenery(ui, world, &dress, screen, time);
    let step = icon_size(ui, &dress);
    let top = Rect::from_min_size(screen.min, vec2(screen.width(), step + 16.0));
    drag_window(ui, top, "drag");
    resize_window(ui, screen, 5.0);
    text_in(
        ui,
        &dress,
        pos2(top.left() + 18.0, top.center().y + 2.0),
        Align2::LEFT_CENTER,
        "Gremlist",
        1.3,
        palette.sky_ink,
    );
    let at = |n: f32| pos2(top.right() - 10.0 - step * (n + 0.5), top.center().y);
    if icon_at(
        ui,
        &dress,
        Icon::Close,
        at(0.0),
        palette.sky_ink,
        "Close the dashboard",
    )
    .clicked()
    {
        world.close(win);
    }
    if icon_at(
        ui,
        &dress,
        Icon::Minus,
        at(1.0),
        palette.sky_ink,
        "Minimise",
    )
    .clicked()
    {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }

    let area = Rect::from_min_max(
        pos2(screen.left() + 14.0, top.bottom() + 2.0),
        screen.max - vec2(14.0, floor_room(&dress)),
    );
    let side = Rect::from_min_size(
        area.min,
        vec2((area.width() * 0.28).clamp(210.0, 250.0), area.height()),
    );
    let main = Rect::from_min_max(pos2(side.right() + 12.0, area.top()), area.max);
    panels(ui, &dress, side, main);
    let inner = |ui: &mut Ui, rect: Rect, salt: &str| {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink(14.0))
                .id_salt(salt),
        );
        child.set_clip_rect(rect.shrink(8.0));
        wear(&mut child, &dress, palette.panel_ink, palette.panel);
        child
    };
    let mut left = inner(ui, side, "side");
    egui::ScrollArea::vertical()
        .id_salt("sidebar")
        .show(&mut left, |ui| sidebar(ui, world, &dress));
    let mut right = inner(ui, main, "main");
    warnings(&mut right, world, &dress);
    match world.page {
        Page::DressUp => dressup::show(&mut right, world, &dress),
        page => tasks(&mut right, world, &dress, page),
    }

    undo_bar(ui, world, win, &dress, main.shrink(10.0));
    let bubble = Rect::from_min_size(
        pos2(main.right() - 160.0, main.top() + 10.0),
        vec2(0.0, 0.0),
    );
    let live = world.live(win);
    effects(ui, &dress, live, bubble, time);
    keep_moving(ui, &dress, live, time);
}

fn floor_room(dress: &Dress) -> f32 {
    dress.horizon.as_ref().map_or(14.0, |horizon| {
        (horizon.size.y * dress.px * 0.45).clamp(40.0, 84.0)
    })
}

fn panels(ui: &Ui, dress: &Dress, side: Rect, main: Rect) {
    let palette = &dress.palette;
    if !dress.smooth || dress.sky.is_some() {
        let gap = Rect::from_min_max(side.right_top(), main.left_bottom());
        ui.painter()
            .rect_filled(gap, 0.0, palette.sky.gamma_multiply(0.9));
    }
    if dress.smooth {
        for rect in [side, main] {
            ui.painter().rect_filled(rect, smooth::ROUND, palette.panel);
            smooth::outline(ui.painter(), rect, smooth::ROUND, palette.line);
        }
        return;
    }
    for rect in [side, main] {
        dress.block(
            ui.painter(),
            rect,
            dress.px,
            palette.panel.gamma_multiply(0.9),
        );
    }
}

fn warnings(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let accent = dress.palette.accent;
    let warning = |ui: &mut Ui, text: &str| {
        egui::Frame::new()
            .corner_radius(if dress.smooth { smooth::SOFT } else { 0 })
            .fill(accent)
            .inner_margin(8)
            .show(ui, |ui| label(ui, dress, text, 0.9, on(accent)));
    };
    if let Some(trouble) = &world.trouble {
        warning(ui, &format!("{trouble}. Press Quit twice to leave anyway."));
    }
    if let Some(notice) = world.notice.clone() {
        warning(ui, &notice);
        let ink = dress.palette.panel_ink;
        let fill = dress.palette.panel.lerp_to_gamma(ink, 0.12);
        if button(
            ui,
            dress,
            Button {
                text: "Got it",
                icon: None,
                fill,
                ink,
                wide: false,
            },
        )
        .clicked()
        {
            world.notice = None;
        }
    }
}

fn scenery(ui: &Ui, world: &mut World, dress: &Dress, screen: Rect, time: f64) {
    let painter = ui.painter();
    let flat = dress.smooth && dress.sky.is_none();
    let round = if flat { smooth::ROUND } else { 0 };
    painter.rect_filled(screen, round, dress.palette.sky);
    if flat {
        smooth::outline(painter, screen, round, dress.palette.line);
    }
    if let Some(sky) = &dress.sky {
        sky.tile(painter, screen, dress.px, true);
    }
    let Some(horizon) = &dress.horizon else {
        return;
    };
    let tall = horizon.size.y * dress.px;
    let ground = Rect::from_min_max(pos2(screen.left(), screen.bottom() - tall), screen.max);
    horizon.tile(painter, ground, dress.px, false);
    let looks: Vec<_> = world
        .data
        .notes
        .iter()
        .filter(|n| n.place.open)
        .take(6)
        .map(|n| (n.id, n.look.clone()))
        .collect();
    for (id, look) in looks {
        let theirs = world.skins.dress(ui.ctx(), &look);
        let Some(sheet) = &theirs.critter else {
            continue;
        };
        let floor = screen.bottom() - dress.px * (1.0 + theirs.critter_spec.sink as f32);
        Walker {
            sheet,
            spec: &theirs.critter_spec,
            seed: id * 31,
            px: dress.px,
            speed: dress.speed(),
            cheering: false,
        }
        .paint(painter, floor, screen.left(), screen.right(), time);
    }
}

fn sidebar(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let ink = dress.palette.panel_ink;
    let panel = dress.palette.panel;
    let accent = dress.palette.accent;
    let soft = panel.lerp_to_gamma(ink, 0.12);
    let foot = 3.0 * (dress.font(0.95).size + 14.0 + 5.0) + 26.0;

    let total: usize = world.data.notes.iter().map(crate::model::Note::left).sum();
    let everything = world.filter.is_none() && world.page != Page::DressUp;
    if side_row(ui, dress, 0, "Everything", total, everything, None).0 {
        world.filter = None;
        if world.page == Page::DressUp {
            world.page = Page::Todo;
        }
    }
    let list: Vec<_> = world
        .data
        .notes
        .iter()
        .map(|n| (n.id, n.name(), n.left(), n.place.open))
        .collect();
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .id_salt("notes")
        .max_height((ui.available_height() - foot).max(60.0))
        .show(ui, |ui| {
            for (id, name, left, open) in list {
                let chosen = world.filter == Some(id) && world.page != Page::DressUp;
                let (picked, toggled) = side_row(ui, dress, id, &name, left, chosen, Some(open));
                if toggled {
                    if open {
                        world.close(Win::Note(id));
                    } else {
                        world.open(Win::Note(id));
                    }
                }
                if picked {
                    world.filter = Some(id);
                    if world.page == Page::DressUp {
                        world.page = Page::Todo;
                    }
                }
            }
        });
    let choice = |ui: &mut Ui, icon, text: &str, fill: Color32, ink: Color32| {
        button(
            ui,
            dress,
            Button {
                text,
                icon: Some(icon),
                fill,
                ink,
                wide: true,
            },
        )
        .clicked()
    };
    if choice(ui, Icon::Plus, "New note", accent, on(accent)) {
        world.new_note(Win::Board);
    }
    let pomo = &world.data.pomodoro;
    let text = match pomo.ends {
        Some(_) => clock(pomo.left_at(now())),
        None => "Pomodoro".into(),
    };
    if choice(ui, Icon::Clock, &text, soft, ink) {
        world.open(Win::Pomodoro);
    }
    let dressing = world.page == Page::DressUp;
    if choice(
        ui,
        Icon::Brush,
        "Dress up",
        if dressing {
            soft.lerp_to_gamma(ink, if dress.smooth { 0.1 } else { 0.25 })
        } else {
            soft
        },
        ink,
    ) {
        world.page = if dressing { Page::Todo } else { Page::DressUp };
    }
    ui.horizontal(|ui| {
        let mut on = world.starts_with_pc;
        let words = egui::RichText::new("Start with Windows").font(dress.font(0.8));
        if ui.checkbox(&mut on, words).changed() {
            crate::platform::start_with_pc(on);
            world.starts_with_pc = crate::platform::starts_with_pc();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let quit = egui::Label::new(
                egui::RichText::new("Quit")
                    .font(dress.font(0.8))
                    .underline(),
            )
            .sense(egui::Sense::click());
            if ui
                .add(quit)
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                world.quit = true;
            }
        });
    });
}

fn side_row(
    ui: &mut Ui,
    dress: &Dress,
    id: u64,
    name: &str,
    left: usize,
    chosen: bool,
    open: Option<bool>,
) -> (bool, bool) {
    let ink = dress.palette.panel_ink;
    let tall = (dress.font(1.0).size + 12.0).round();
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), tall), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    if chosen || response.hovered() {
        let strength = if chosen { 0.2 } else { 0.1 };
        dress.block(ui.painter(), rect, 2.0, ink.gamma_multiply(strength));
    }
    let step = icon_size(ui, dress);
    let mut toggled = false;
    let mut start = rect.left() + 8.0;
    if let Some(open) = open {
        let color = if open { ink } else { ink.gamma_multiply(0.35) };
        let tip = if open {
            "Put this note away"
        } else {
            "Put this note on the desktop"
        };
        let spot = pos2(rect.left() + step / 2.0 + 2.0, rect.center().y);
        toggled = icon_for(ui, dress, id, Icon::Note, spot, color, tip).clicked();
        start = rect.left() + step + 6.0;
    }
    let count = one_line(
        ui,
        &left.to_string(),
        dress.font(0.9),
        ink.gamma_multiply(0.75),
        60.0,
    );
    let end = rect.right() - 8.0 - count.size().x;
    let galley = one_line(ui, name, dress.font(1.0), ink, end - start - 6.0);
    let y = |height: f32| rect.center().y - height / 2.0;
    ui.painter()
        .galley(pos2(end, y(count.size().y)), count, ink);
    ui.painter()
        .galley(pos2(start, y(galley.size().y)), galley, ink);
    (response.clicked() && !toggled, toggled)
}

fn day_name(date: NaiveDate, today: NaiveDate) -> String {
    match (today - date).num_days() {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        2..=6 => date.format("%A").to_string(),
        _ => date.format("%-d %B %Y").to_string(),
    }
}

fn tasks(ui: &mut Ui, world: &mut World, dress: &Dress, page: Page) {
    if world.filter.is_some_and(|id| world.data.note(id).is_none()) {
        world.filter = None;
    }
    let ink = dress.palette.panel_ink;
    let today = Local::now().date_naive();
    let chosen = |world: &World, id: u64| world.filter.is_none_or(|f| f == id);
    let (mut left, mut done_today) = (0, 0);
    for note in world.data.notes.iter().filter(|n| chosen(world, n.id)) {
        left += note.left();
        done_today += note
            .tasks
            .iter()
            .filter(|t| t.done.is_some_and(|d| day(d) == today))
            .count();
    }
    ui.horizontal(|ui| {
        let soft = dress.palette.panel.lerp_to_gamma(ink, 0.12);
        for (this, text) in [
            (Page::Todo, format!("To do {left}")),
            (Page::Done, format!("Done today {done_today}")),
            (Page::Progress, "Progress".into()),
        ] {
            let (fill, color) = if this == page {
                (dress.palette.accent, on(dress.palette.accent))
            } else {
                (soft, ink)
            };
            if button(
                ui,
                dress,
                Button {
                    text: &text,
                    icon: None,
                    fill,
                    ink: color,
                    wide: false,
                },
            )
            .clicked()
            {
                world.page = this;
            }
        }
    });
    ui.add_space(6.0);
    egui::ScrollArea::vertical()
        .id_salt(("tasks", page as u8))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 8.0);
            match page {
                Page::Done => finished(ui, world, dress, today),
                Page::Progress => stats::show(ui, world, dress),
                _ => unfinished(ui, world, dress),
            }
            ui.add_space(40.0);
        });
}

fn unfinished(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let win = Win::Board;
    styling::keys(ui, world, win);
    let time = ui.input(|i| i.time);
    let panel = dress.palette.panel;
    let ink = Ink {
        text: dress.palette.panel_ink,
        faint: panel.lerp_to_gamma(dress.palette.panel_ink, 0.6),
        back: panel,
    };
    let fresh: Vec<u64> = world
        .live(win)
        .ticked
        .iter()
        .filter(|(_, at)| time - **at < 1.1)
        .map(|(id, _)| *id)
        .collect();
    let groups: Vec<_> = world
        .data
        .notes
        .iter()
        .filter(|n| world.filter.is_none_or(|f| f == n.id))
        .map(|n| {
            let tasks: Vec<u64> = n
                .tasks
                .iter()
                .filter(|t| !t.plain && (t.done.is_none() || fresh.contains(&t.id)))
                .filter(|t| !t.text.trim().is_empty() || being_edited(ui, world, win, t.id))
                .map(|t| t.id)
                .collect();
            (n.id, n.name(), tasks)
        })
        .collect();
    if groups.iter().all(|(.., tasks)| tasks.is_empty()) {
        label(ui, dress, &dress.spec.words.empty, 1.1, ink.faint);
        ui.add_space(4.0);
    }
    if world.filter.is_none() {
        inbox_row(ui, world, dress, &ink);
        ui.add_space(6.0);
    }
    for (note, name, tasks) in groups {
        if !tasks.is_empty() && world.filter.is_none() {
            heading(ui, world, dress, note, &name, ink.faint);
        }
        for task in tasks {
            task_row(ui, world, win, dress, note, task, &ink);
        }
        if world.filter == Some(note) {
            draft_row(ui, world, win, dress, Some(note), &ink);
        } else {
            ui.add_space(6.0);
        }
    }
}

fn inbox_row(ui: &mut Ui, world: &mut World, dress: &Dress, ink: &Ink) {
    let inbox = world.data.notes.iter().find(|n| n.title.trim() == INBOX);
    draft_row(ui, world, Win::Board, dress, inbox.map(|n| n.id), ink);
}

fn heading(ui: &mut Ui, world: &mut World, dress: &Dress, note: u64, name: &str, color: Color32) {
    let galley = one_line(ui, name, dress.font(0.9), color, ui.available_width());
    let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    let response = ui
        .interact(rect, Id::unique(("heading", note)), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Open this note on the desktop");
    ui.painter().galley(rect.min, galley, color);
    if response.clicked() {
        world.open(Win::Note(note));
    }
}

fn finished(ui: &mut Ui, world: &mut World, dress: &Dress, today: NaiveDate) {
    let ink = dress.palette.panel_ink;
    let faint = dress.palette.panel.lerp_to_gamma(ink, 0.6);
    let mut done: Vec<_> = world
        .data
        .notes
        .iter()
        .filter(|n| world.filter.is_none_or(|f| f == n.id))
        .flat_map(|n| n.tasks.iter().map(move |t| (n.name(), t)))
        .filter_map(|(name, t)| Some((t.done?, name, t.id, t.text.clone(), t.rounds)))
        .collect();
    done.sort_by_key(|(at, ..)| std::cmp::Reverse(*at));
    if done.is_empty() {
        label(ui, dress, "Finished tasks show up here.", 1.0, faint);
    }
    let mut last = None;
    for (at, name, id, text, rounds) in done.into_iter().take(500) {
        let date = day(at);
        if last != Some(date) {
            ui.add_space(4.0);
            label(ui, dress, &day_name(date, today), 0.9, faint);
            last = Some(date);
        }
        let px = crate::widgets::small_px(dress, ui);
        let tick = dress.tick_size(px);
        let mut note = name;
        if rounds > 0 {
            note = format!(
                "{note}, {rounds} pomodoro{}",
                if rounds == 1 { "" } else { "s" }
            );
        }
        let row = vec2(ui.available_width(), tick.y.max(dress.font(1.0).size * 1.3));
        let (rect, _) = ui.allocate_exact_size(row, egui::Sense::hover());
        let spot = pos2(rect.left(), rect.center().y - tick.y / 2.0);
        let undo = ui
            .interact(
                Rect::from_min_size(spot, tick),
                Id::unique(("undone", id)),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Not done after all");
        let last = dress.tick_frames() - 1;
        dress.paint_tick(ui.painter(), last, spot, px, ink, 255);
        if undo.clicked()
            && let Some(task) = world.data.task_mut(id)
        {
            task.done = None;
            task.tidied = false;
        }
        let meta = one_line(ui, &note, dress.font(0.8), faint, rect.width() * 0.4);
        let end = rect.right() - meta.size().x;
        let start = rect.left() + tick.x + 9.0;
        let words = one_line(ui, &text, dress.font(1.0), ink, end - start - 12.0);
        let y = |height: f32| rect.center().y - height / 2.0;
        ui.painter()
            .galley(pos2(end, y(meta.size().y)), meta, faint);
        ui.painter()
            .galley(pos2(start, y(words.size().y)), words, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_read_like_a_person_says_them() {
        let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        assert_eq!(day_name(day(23), day(23)), "Today");
        assert_eq!(day_name(day(22), day(23)), "Yesterday");
        assert_eq!(day_name(day(20), day(23)), "Sunday");
        assert_eq!(day_name(day(1), day(23)), "1 December 2026");
    }
}
