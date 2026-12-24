use chrono::{Local, NaiveDate};
use eframe::egui::{self, Align2, Color32, Id, Rect, Ui, ViewportCommand, pos2, vec2};

use crate::{
    alive::{Walker, effects, keep_moving},
    details, dressup, review,
    rows::{Ink, being_edited, draft_row, task_row, undo_bar},
    settings,
    skin::Dress,
    smooth,
    stats::{self, day},
    styling,
    timer::clock,
    today, when,
    widgets::{
        Button, Icon, button, drag_window, icon_at, icon_for, icon_size, label, on, one_line, pill,
        resize_window, text_in, wear,
    },
    world::{INBOX, Page, Target, Win, World, now},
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
        Page::Looks => dressup::show(&mut right, world, &dress),
        Page::Settings => settings::show(&mut right, world, &dress),
        page => tasks(&mut right, world, &dress, page),
    }

    undo_bar(ui, world, win, &dress, main.shrink(10.0));
    let bubble = Rect::from_min_size(
        pos2(main.right() - 160.0, main.top() + 10.0),
        vec2(0.0, 0.0),
    );
    held_task(ui, world, &dress);
    let live = world.live(win);
    effects(ui, &dress, live, bubble, time);
    keep_moving(ui, &dress, live, time);
}

fn held_task(ui: &Ui, world: &World, dress: &Dress) {
    let Some(held) = world.carrying.filter(|held| held.from == Win::Board) else {
        return;
    };
    let (Some(item), Some(at)) = (
        world.data.task(held.task),
        ui.input(|i| i.pointer.interact_pos()),
    ) else {
        return;
    };
    let accent = dress.palette.accent;
    let words = one_line(ui, &item.text, dress.font(0.95), on(accent), 220.0);
    let room = Rect::from_min_size(at + vec2(14.0, 6.0), words.size() + vec2(16.0, 8.0));
    dress.block(ui.painter(), room, 2.0, accent);
    ui.painter()
        .galley(room.min + vec2(8.0, 4.0), words, on(accent));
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
        warning(
            ui,
            &format!("{trouble}. To leave anyway, press Quit twice in Settings."),
        );
    }
    if let Some((id, names)) = world.news.clone() {
        let looks = if names.contains(" and ") {
            "new looks"
        } else {
            "a new look"
        };
        warning(ui, &format!("You won {looks}: {names}"));
        let ink = Ink {
            text: dress.palette.panel_ink,
            faint: dress.palette.panel_ink,
            back: dress.palette.panel,
        };
        ui.horizontal_wrapped(|ui| {
            if pill(ui, dress, &ink, Some(Icon::Brush), "Try it on", false) {
                let target = world.target;
                if let Some(slot) = world.target_look(target) {
                    *slot = crate::model::Look::of(&id);
                }
                world.go(Page::Looks, None);
                world.news = None;
            }
            if pill(ui, dress, &ink, None, "Later", false) {
                world.news = None;
            }
        });
        ui.add_space(6.0);
    }
    if world.page == Page::Todo
        && let Some(version) = world.newer.clone()
    {
        warning(ui, &format!("Gremlist {version} is out."));
        let ink = Ink {
            text: dress.palette.panel_ink,
            faint: dress.palette.panel_ink,
            back: dress.palette.panel,
        };
        ui.horizontal_wrapped(|ui| {
            let get = pill(ui, dress, &ink, None, "Open the download page", false);
            if get {
                crate::platform::browse(crate::newer::PAGE);
            }
            if pill(ui, dress, &ink, None, "Skip this version", false) || get {
                world.data.settings.skipped = version;
                world.newer = None;
            }
        });
        ui.add_space(6.0);
    }
    if world.page == Page::Todo
        && let Some(notice) = world.notice.clone()
    {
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
        ui.add_space(6.0);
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
            tint: Color32::WHITE,
        }
        .paint(painter, floor, screen.left(), screen.right(), time);
    }
}

fn sidebar(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let ink = dress.palette.panel_ink;
    let panel = dress.palette.panel;
    let accent = dress.palette.accent;
    let soft = panel.lerp_to_gamma(ink, 0.12);
    let inks = Ink {
        text: ink,
        faint: panel.lerp_to_gamma(ink, 0.6),
        back: panel,
    };
    let choice = |ui: &mut Ui, icon, text: &str, fill: Color32, ink: Color32, tip: &str| {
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
        .on_hover_text(tip)
        .clicked()
    };
    let tip = "Opens a new sticky note on your desktop";
    if choice(ui, Icon::Plus, "New note", accent, on(accent), tip) {
        world.new_note(Win::Board);
    }
    search(ui, world, dress, &inks);
    ui.add_space(4.0);

    let searching = !world.search.trim().is_empty();
    let listing = matches!(world.page, Page::Todo | Page::Done) && !searching;
    let total: usize = world.data.notes.iter().map(crate::model::Note::left).sum();
    let all = Item {
        icon: Icon::Board,
        name: "All tasks",
        count: Some(total),
        chosen: listing && world.filter.is_none(),
        open: None,
    };
    if side_row(ui, dress, 0, all).0 {
        world.go(Page::Todo, None);
    }
    let today = when::day_of(now());
    let tasks = world.data.notes.iter().flat_map(|n| &n.tasks);
    let for_today = tasks.filter(|t| t.open() && t.for_today(today)).count();
    let day = Item {
        icon: Icon::Sun,
        name: "Today",
        count: Some(for_today),
        chosen: world.page == Page::Today && !searching,
        open: Some(world.data.today_place.open),
    };
    let (picked, toggled) = side_row(ui, dress, 1, day);
    if toggled {
        world.toggle(Win::Today);
    } else if picked {
        world.go(Page::Today, None);
    }

    let list: Vec<_> = world
        .data
        .notes
        .iter()
        .map(|n| (n.id, n.name(), n.left(), n.place.open))
        .collect();
    ui.add_space(6.0);
    label(ui, dress, "Notes", 0.85, inks.faint);
    let row = (dress.font(1.0).size + 12.0).round() + 5.0;
    let foot = 3.0 * row + dress.font(0.95).size + 14.0 + 5.0 + 22.0;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .id_salt("notes")
        .max_height((ui.available_height() - foot).max(60.0))
        .show(ui, |ui| {
            let mut under = None;
            for (id, name, left, open) in list {
                let note = Item {
                    icon: Icon::Note,
                    name: &name,
                    count: Some(left),
                    chosen: listing && world.filter == Some(id),
                    open: Some(open),
                };
                let before = ui.cursor().min;
                let (picked, toggled) = side_row(ui, dress, id + 10, note);
                let row =
                    Rect::from_min_max(before, pos2(ui.max_rect().right(), ui.cursor().top()));
                if ui.rect_contains_pointer(row) {
                    under = Some((id, row));
                }
                if toggled {
                    world.toggle(Win::Note(id));
                } else if picked {
                    world.go(Page::Todo, Some(id));
                }
            }
            if let Some(held) = &mut world.carrying
                && held.from == Win::Board
                && !held.outside
            {
                held.onto = under.map(|(id, _)| id);
                if let Some((_, row)) = under {
                    dress.block(ui.painter(), row, 2.0, accent.gamma_multiply(0.35));
                }
            }
        });
    ui.add_space(4.0);
    for (i, (page, icon, name)) in [
        (Page::Progress, Icon::Chart, "Progress"),
        (Page::Looks, Icon::Brush, "Looks"),
        (Page::Settings, Icon::Gear, "Settings"),
    ]
    .into_iter()
    .enumerate()
    {
        let item = Item {
            icon,
            name,
            count: None,
            chosen: world.page == page && !searching,
            open: None,
        };
        if side_row(ui, dress, 2 + i as u64, item).0 {
            world.go(page, None);
        }
    }
    ui.add_space(6.0);
    let pomo = &world.data.pomodoro;
    let text = match pomo.ends {
        Some(_) => clock(pomo.left_at(now())),
        None => "Pomodoro timer".into(),
    };
    if pomo.ends.is_some() {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(500));
    }
    let tip = "Opens the timer on your desktop";
    if choice(ui, Icon::Clock, &text, soft, ink, tip) {
        world.open(Win::Pomodoro);
    }
}

struct Item<'a> {
    icon: Icon,
    name: &'a str,
    count: Option<usize>,
    chosen: bool,
    open: Option<bool>,
}

fn side_row(ui: &mut Ui, dress: &Dress, id: u64, item: Item) -> (bool, bool) {
    let ink = dress.palette.panel_ink;
    let tall = (dress.font(1.0).size + 12.0).round();
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), tall), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, item.name));
    let hovered = ui.rect_contains_pointer(rect);
    if item.chosen || hovered {
        let strength = if item.chosen { 0.2 } else { 0.1 };
        dress.block(ui.painter(), rect, 2.0, ink.gamma_multiply(strength));
    }
    let step = icon_size(ui, dress);
    let spot = pos2(rect.left() + step / 2.0 + 2.0, rect.center().y);
    let hidden = matches!(item.icon, Icon::Note) && item.open == Some(false);
    let shade = if hidden {
        ink.gamma_multiply(0.45)
    } else {
        ink
    };
    crate::widgets::paint_icon(ui, dress, item.icon, spot, shade);
    let start = rect.left() + step + 6.0;
    let mut toggled = false;
    let mut end = rect.right() - 8.0;
    if let (true, Some(open)) = (hovered, item.open) {
        let (icon, tip) = if open {
            (Icon::Minus, "Hide it from the desktop")
        } else {
            (Icon::Note, "Show it on the desktop")
        };
        let spot = pos2(rect.right() - step / 2.0 - 2.0, rect.center().y);
        toggled = icon_for(ui, dress, id, icon, spot, ink, tip).clicked();
        end = rect.right() - step - 4.0;
    } else if let Some(count) = item.count {
        let faint = ink.gamma_multiply(0.75);
        let count = one_line(ui, &count.to_string(), dress.font(0.9), faint, 60.0);
        end -= count.size().x;
        let at = pos2(end, rect.center().y - count.size().y / 2.0);
        ui.painter().galley(at, count, ink);
    }
    let shade = if hidden { ink.gamma_multiply(0.7) } else { ink };
    let galley = one_line(ui, item.name, dress.font(1.0), shade, end - start - 6.0);
    let at = pos2(start, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, shade);
    (response.clicked() && !toggled, toggled)
}

fn search(ui: &mut Ui, world: &mut World, dress: &Dress, ink: &Ink) {
    let tall = dress.font(0.95).size + 14.0;
    let size = vec2(ui.available_width(), tall);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    dress.block(ui.painter(), rect, 2.0, ink.text.gamma_multiply(0.08));
    let step = icon_size(ui, dress);
    let lens = pos2(rect.left() + step / 2.0 + 2.0, rect.center().y);
    crate::widgets::paint_icon(ui, dress, Icon::Search, lens, ink.faint);
    let area = Rect::from_min_max(
        pos2(rect.left() + step + 4.0, rect.top() + 4.0),
        pos2(rect.right() - step - 2.0, rect.bottom() - 4.0),
    );
    let hint = egui::RichText::new("Search")
        .font(dress.font(0.95))
        .color(ink.faint);
    let field = egui::TextEdit::singleline(&mut world.search)
        .id(Id::unique("search"))
        .font(dress.font(0.95))
        .hint_text(hint)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .align(egui::Align2::LEFT_CENTER);
    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area));
    let field = inside.put(area, field);
    field
        .clone()
        .on_hover_text("Looks in every task and note (Ctrl+F)");
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
        field.request_focus();
    }
    if field.changed() && !world.search.trim().is_empty() {
        let typed = world.search.clone();
        if !matches!(world.page, Page::Todo | Page::Done) || world.filter.is_some() {
            world.go(Page::Todo, None);
        }
        world.live(Win::Board).look_into(None);
        world.search = typed;
    }
    if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        world.search.clear();
    }
    if !world.search.is_empty() {
        let end = pos2(rect.right() - step / 2.0, rect.center().y);
        if icon_at(ui, dress, Icon::Close, end, ink.text, "Clear the search").clicked() {
            world.search.clear();
        }
    }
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
    let ink = Ink {
        text: dress.palette.panel_ink,
        faint: dress
            .palette
            .panel
            .lerp_to_gamma(dress.palette.panel_ink, 0.6),
        back: dress.palette.panel,
    };
    let escape = |i: &mut egui::InputState| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
    if world.live(Win::Board).details.is_some() && ui.input_mut(escape) {
        world.live(Win::Board).look_into(None);
    }
    if matches!(page, Page::Todo | Page::Today)
        && let Some(task) = world.live(Win::Board).details
    {
        details::show(ui, world, Win::Board, dress, task, &ink);
        return;
    }
    header(ui, world, dress, &ink, page);
    ui.add_space(6.0);
    if page == Page::Today {
        today::plan(ui, world, Win::Board, dress, &ink);
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt(("tasks", page as u8, world.filter))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 8.0);
            match page {
                Page::Done => finished(ui, world, dress, Local::now().date_naive()),
                Page::Progress if world.by_week => review::show(ui, world, dress),
                Page::Progress => stats::show(ui, world, dress),
                _ => unfinished(ui, world, dress),
            }
            ui.add_space(40.0);
        });
}

fn header(ui: &mut Ui, world: &mut World, dress: &Dress, ink: &Ink, page: Page) {
    let searching = !world.search.trim().is_empty();
    let note = world.filter.and_then(|id| world.data.note(id));
    let title = match (page, note) {
        (Page::Today, _) => "Today".to_owned(),
        (Page::Progress, _) => "Progress".to_owned(),
        _ if searching => "Search results".to_owned(),
        (_, Some(note)) => note.name(),
        _ => "All tasks".to_owned(),
    };
    let room = ui.available_width();
    let own = world.filter.filter(|_| !searching);
    if let Some(note) = own.and_then(|id| world.data.note_mut(id)) {
        let hint = egui::RichText::new(&title)
            .font(dress.font(1.4))
            .color(ink.faint);
        let field = egui::TextEdit::singleline(&mut note.title)
            .id(Id::unique(("name", note.id)))
            .font(egui::FontSelection::FontId(dress.font(1.4)))
            .text_color(ink.text)
            .hint_text(hint)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .desired_width(room);
        ui.add(field).on_hover_text("Click to rename");
    } else {
        let galley = one_line(ui, &title, dress.font(1.4), ink.text, room);
        let size = vec2(room, galley.size().y);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter().galley(rect.min, galley, ink.text);
    }
    if page == Page::Today {
        let day = Local::now().format("%A %-d %B").to_string();
        label(ui, dress, &day, 0.9, ink.faint);
    }
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| match page {
        Page::Today => on_desktop(ui, world, dress, ink, Win::Today),
        Page::Progress => {
            for (name, by_week) in [("Overview", false), ("Week by week", true)] {
                if pill(ui, dress, ink, None, name, world.by_week == by_week) {
                    world.by_week = by_week;
                }
            }
        }
        _ => {
            let left: usize = world
                .data
                .notes
                .iter()
                .filter(|n| world.filter.is_none_or(|f| f == n.id))
                .map(crate::model::Note::left)
                .sum();
            let to_do = if searching {
                "To do".to_owned()
            } else {
                format!("To do {left}")
            };
            for (this, name) in [(Page::Todo, to_do.as_str()), (Page::Done, "Finished")] {
                if pill(ui, dress, ink, None, name, page == this) {
                    world.page = this;
                }
            }
            if let Some(id) = world.filter {
                ui.end_row();
                if pill(ui, dress, ink, Some(Icon::Brush), "Change look", false) {
                    world.go(Page::Looks, None);
                    world.target = Target::Note(id);
                }
                let sure = world.live(Win::Board).sure;
                let words = if sure { "Delete it?" } else { "Delete" };
                if pill(ui, dress, ink, Some(Icon::Bin), words, sure) {
                    if sure {
                        world.delete_note(id, ui.input(|i| i.time));
                    }
                    world.live(Win::Board).sure = !sure;
                } else if ui.input(|i| i.pointer.any_click()) {
                    world.live(Win::Board).sure = false;
                }
                on_desktop(ui, world, dress, ink, Win::Note(id));
            } else if page == Page::Todo && !searching {
                ui.add_space(10.0);
                label(ui, dress, "Sort by", 0.9, ink.faint);
                for (name, by_date) in [("Note", false), ("Date", true)] {
                    let lit = world.data.settings.by_date == by_date;
                    if pill(ui, dress, ink, None, name, lit) {
                        world.data.settings.by_date = by_date;
                    }
                }
            }
        }
    });
}

fn on_desktop(ui: &mut Ui, world: &mut World, dress: &Dress, ink: &Ink, win: Win) {
    let open = world.place(win).is_some_and(|place| place.open);
    let (icon, words) = if open {
        (Icon::Minus, "Hide from desktop")
    } else {
        (Icon::Note, "Show on desktop")
    };
    if pill(ui, dress, ink, Some(icon), words, false) {
        world.toggle(win);
    }
    if open && pill(ui, dress, ink, Some(Icon::Note), "Bring to front", false) {
        world.open(win);
    }
}

pub fn add_box(ui: &mut Ui, world: &mut World, dress: &Dress, ink: &Ink, note: Option<u64>) {
    let place = note
        .and_then(|id| world.data.note(id))
        .map_or(INBOX.to_owned(), |note| note.name());
    let round = if dress.smooth { smooth::SOFT } else { 0 };
    egui::Frame::new()
        .corner_radius(round)
        .fill(ink.back.lerp_to_gamma(ink.text, 0.07))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            let for_today = world.page == Page::Today;
            let hint = if for_today {
                "Add a task for today, like: call Sam".to_owned()
            } else if world.filter.is_some() {
                "Add a task, like: call Sam friday 3pm".to_owned()
            } else {
                format!("Add a task to {place}, like: call Sam friday 3pm")
            };
            draft_row(ui, world, Win::Board, dress, note, ink, Some(&hint));
            if !world.live(Win::Board).draft.trim().is_empty() {
                let words = if for_today {
                    "Press Enter to add it".to_owned()
                } else {
                    format!("Press Enter to add it to {place}")
                };
                label(ui, dress, &words, 0.85, ink.faint);
            }
        });
    ui.add_space(6.0);
}

struct Group {
    note: Option<u64>,
    name: String,
    tasks: Vec<(u64, u64)>,
}

fn by_date(world: &World, groups: Vec<Group>, today: i32) -> Vec<Group> {
    let names = [
        "Late",
        "Today",
        "Tomorrow",
        "In the next 7 days",
        "Later",
        "No date",
    ];
    let mut piles: [Vec<(i32, u16, u8, u64, u64)>; 6] = Default::default();
    for (note, task) in groups.into_iter().flat_map(|group| group.tasks) {
        let Some(item) = world.data.task(task) else {
            continue;
        };
        let planned = item.today.filter(|day| *day >= today);
        let day = item.due.map(|due| due.day).into_iter().chain(planned).min();
        let pile = match day.map(|day| day - today) {
            Some(..0) => 0,
            Some(0) => 1,
            Some(1) => 2,
            Some(2..=7) => 3,
            Some(_) => 4,
            None => 5,
        };
        let day = item.due.map_or(0, |due| due.day);
        let minute = item.due.and_then(|due| due.minute).unwrap_or(u16::MAX);
        piles[pile].push((day, minute, 2 - item.urgent.min(2), note, task));
    }
    names
        .into_iter()
        .zip(piles)
        .map(|(name, mut pile)| {
            pile.sort_by_key(|(day, minute, urgent, ..)| (*day, *minute, *urgent));
            Group {
                note: None,
                name: name.into(),
                tasks: pile
                    .into_iter()
                    .map(|(.., note, task)| (note, task))
                    .collect(),
            }
        })
        .collect()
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
    let today = when::day_of(now());
    let search = world.search.trim().to_lowercase();
    let sorted = world.data.settings.by_date && world.filter.is_none();
    let mut groups: Vec<_> = world
        .data
        .notes
        .iter()
        .filter(|n| world.filter.is_none_or(|f| f == n.id))
        .map(|n| {
            let named = !search.is_empty() && n.name().to_lowercase().contains(&search);
            let tasks = n
                .tasks
                .iter()
                .filter(|t| !t.plain || world.filter.is_some() || !search.is_empty())
                .filter(|t| t.done.is_none() || fresh.contains(&t.id))
                .filter(|t| !t.text.trim().is_empty() || being_edited(ui, world, win, t.id))
                .filter(|t| sorted || !search.is_empty() || !t.sleeping(today))
                .filter(|t| {
                    search.is_empty()
                        || named
                        || t.holds(&search)
                        || being_edited(ui, world, win, t.id)
                })
                .map(|t| (n.id, t.id))
                .collect();
            Group {
                note: Some(n.id),
                name: n.name(),
                tasks,
            }
        })
        .collect();
    if sorted {
        groups = by_date(world, groups, today);
    }
    if search.is_empty() {
        let inbox = world.data.notes.iter().find(|n| n.title.trim() == INBOX);
        let note = world.filter.or(inbox.map(|n| n.id));
        add_box(ui, world, dress, &ink, note);
    }
    let done_too = !search.is_empty()
        && world.data.notes.iter().any(|note| {
            let named = note.name().to_lowercase().contains(&search);
            let mut done = note.tasks.iter().filter(|t| t.done.is_some());
            done.any(|t| (named || t.holds(&search)) && !fresh.contains(&t.id))
        });
    if !done_too && groups.iter().all(|group| group.tasks.is_empty()) {
        let words = if search.is_empty() {
            &dress.spec.words.empty
        } else {
            "Nothing found."
        };
        label(ui, dress, words, 1.1, ink.faint);
        ui.add_space(4.0);
    }
    for Group { note, name, tasks } in groups {
        if tasks.is_empty() {
            continue;
        }
        if world.filter.is_none() || sorted {
            heading(ui, world, dress, note, &name, ink.faint);
        }
        for (note, task) in tasks {
            task_row(ui, world, win, dress, note, task, &ink);
        }
        ui.add_space(6.0);
    }
    if done_too {
        label(ui, dress, "Finished", 1.1, ink.text);
        finished(ui, world, dress, Local::now().date_naive());
    }
}

fn heading(
    ui: &mut Ui,
    world: &mut World,
    dress: &Dress,
    note: Option<u64>,
    name: &str,
    color: Color32,
) {
    let galley = one_line(ui, name, dress.font(0.9), color, ui.available_width());
    let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    let Some(note) = note else {
        ui.painter().galley(rect.min, galley, color);
        return;
    };
    let response = ui
        .interact(rect, Id::unique(("heading", note)), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Show only this note");
    ui.painter().galley(rect.min, galley, color);
    if response.clicked() {
        world.go(Page::Todo, Some(note));
    }
}

fn finished(ui: &mut Ui, world: &mut World, dress: &Dress, today: NaiveDate) {
    let ink = dress.palette.panel_ink;
    let faint = dress.palette.panel.lerp_to_gamma(ink, 0.6);
    let search = world.search.trim().to_lowercase();
    let mut done: Vec<_> = world
        .data
        .notes
        .iter()
        .filter(|n| world.filter.is_none_or(|f| f == n.id))
        .flat_map(|n| n.tasks.iter().map(move |t| (n.name(), t)))
        .filter(|(name, t)| {
            search.is_empty() || t.holds(&search) || name.to_lowercase().contains(&search)
        })
        .filter_map(|(name, t)| Some((t.done?, name, t.id, t.text.clone(), t.rounds, t.spent)))
        .collect();
    done.sort_by_key(|(at, ..)| std::cmp::Reverse(*at));
    if done.is_empty() {
        label(ui, dress, "Finished tasks show up here.", 1.0, faint);
    }
    let mut last = None;
    for (at, name, id, text, rounds, spent) in done.into_iter().take(500) {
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
        if let Some(spent) = details::length(spent) {
            note = format!("{note}, {spent}");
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
        if undo.clicked() {
            world.data.unfinish(id);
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
