use eframe::egui::{self, Color32, FontSelection, Id, Rect, TextEdit, Ui, pos2};

use crate::{
    alive::{Walker, drift, effects, keep_moving, sway},
    details, feral,
    rows::{Ink, carry, draft_row, task_row, undo_bar},
    skin::Dress,
    styling,
    when::{self, Due},
    widgets::{
        Button, Icon, button, drag_window, icon_at, icon_for, icon_size, label, on, one_line, pill,
        resize_window, wear,
    },
    world::{Page, Target, Win, World, dice, now},
};

pub struct Paper {
    pub bar: Rect,
    pub body: Rect,
    pub time: f64,
    pub bubble: Rect,
}

pub fn paper(ui: &mut Ui, world: &mut World, win: Win, dress: &Dress) -> Paper {
    let wild = world.wild(win);
    let angry = world.ringing(win).is_some() || wild > 2;
    let time = ui.input(|i| i.time);
    let screen = ui.max_rect();
    let nudge = sway(dress, win.seed(), time);
    let area = Rect::from_min_max(screen.min + egui::vec2(0.0, dress.headroom()), screen.max);
    let paper = dress.snapped(area).translate(nudge);
    let (bar, mut body) = (dress.bar(paper), dress.body(paper));

    let top = Rect::from_min_max(screen.min, pos2(paper.right(), bar.bottom()));
    let grabbed = drag_window(ui, top, "drag");
    if grabbed.clicked() {
        world.cheer(
            win,
            grabbed.interact_pointer_pos().unwrap_or(top.center()),
            dress,
            time,
        );
    }
    resize_window(ui, paper, 6.0);

    dress.paint_note(ui.painter(), paper, time);
    drift(ui.painter(), dress, body, win.seed(), time);
    if wild > 0 {
        let art = world.skins.wild(ui.ctx());
        body = feral::grow(ui.painter(), dress, &art, paper, body, wild, time);
    }

    if let (Win::Note(id), Some(held)) = (win, world.carrying)
        && held.onto == Some(id)
        && held.outside
    {
        let ink = dress.palette.accent;
        dress.block(
            ui.painter(),
            body.expand(2.0),
            dress.px,
            ink.gamma_multiply(0.35),
        );
    }

    let cheering = world.live(win).cheer.is_some();
    let mut bubble = Rect::from_min_size(bar.left_top() + egui::vec2(40.0, 2.0), egui::Vec2::ZERO);
    let guests = if dress.look.weird == 3 { 3 } else { 1 };
    for i in 0..guests {
        let Some(own) = &dress.critter else {
            break;
        };
        let visitor = if i == 0 {
            Some((own.clone(), dress.critter_spec.clone()))
        } else {
            world
                .skins
                .guest(ui.ctx(), &dress.look, dice(win.seed() * 7 + i))
        };
        let Some((sheet, spec)) = visitor else {
            break;
        };
        let walker = Walker {
            sheet: &sheet,
            spec: &spec,
            seed: win.seed() * 13 + i,
            px: dress.px,
            speed: dress.speed() * if angry { 2.0 } else { 1.0 },
            cheering,
            tint: if angry {
                Color32::from_rgb(255, 110, 100)
            } else {
                Color32::WHITE
            },
        };
        let edge = 6.0 * dress.px;
        let at = walker.paint(
            ui.painter(),
            paper.top(),
            paper.left() + edge,
            paper.right() - edge,
            time,
        );
        if i == 0 {
            bubble = at;
        }
    }
    Paper {
        bar,
        body,
        time,
        bubble,
    }
}

pub fn finish(ui: &Ui, world: &mut World, win: Win, dress: &Dress, sheet: &Paper) {
    undo_bar(ui, world, win, dress, sheet.body);
    let live = world.live(win);
    effects(ui, dress, live, sheet.bubble, sheet.time);
    keep_moving(ui, dress, live, sheet.time);
}

pub fn inside(ui: &mut Ui, dress: &Dress, area: Rect) -> Ui {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area).id_salt("body"));
    child.set_clip_rect(area.expand(3.0));
    wear(&mut child, dress, dress.palette.ink, dress.palette.paper);
    child
}

pub fn bar(ui: &Ui, world: &mut World, win: Win, dress: &Dress, sheet: &Paper) -> bool {
    let step = icon_size(ui, dress);
    let y = sheet.bar.center().y;
    let ink = dress.palette.bar_ink;
    let at = |n: f32| pos2(sheet.bar.right() - step * (n + 0.5), y);
    let left = pos2(sheet.bar.left() + step / 2.0, y);
    let plus = icon_at(ui, dress, Icon::Plus, left, ink, "New note").clicked();
    if plus || ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
        world.new_note(win);
    }
    let tip = "Hide this note. The dashboard keeps it";
    if icon_at(ui, dress, Icon::Close, at(0.0), ink, tip).clicked() {
        world.close(win);
    }
    let live = world.live(win);
    if (live.menu || live.details.is_some())
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
    {
        (live.menu, live.details) = (false, None);
    }
    let menu = live.menu;
    let (icon, tip) = if menu {
        (Icon::Back, "Back")
    } else {
        (Icon::Menu, "Menu")
    };
    if icon_at(ui, dress, icon, at(1.0), ink, tip).clicked() {
        let live = world.live(win);
        live.menu = !menu;
        live.sure = false;
        live.look_into(None);
    }
    if world.place(win).is_some_and(|place| place.on_top)
        && icon_at(ui, dress, Icon::Pin, at(2.0), ink, "Stop staying on top").clicked()
        && let Some(place) = world.place(win)
    {
        place.on_top = false;
    }
    menu
}

pub fn show(ui: &mut Ui, world: &mut World, id: u64) {
    let win = Win::Note(id);
    let Some(note) = world.data.note(id) else {
        return;
    };
    let look = note.look.clone();
    let mut dress = world.skins.dress(ui.ctx(), &look);
    feral::fade(&mut dress, world.wild(win));
    let sheet = paper(ui, world, win, &dress);

    let menu = bar(ui, world, win, &dress, &sheet);

    let mut body = inside(ui, &dress, sheet.body);
    if menu {
        note_menu(&mut body, world, win, &dress);
    } else if let Some(task) = world.live(win).details {
        let ink = Ink {
            text: dress.palette.ink,
            faint: dress.palette.faint,
            back: dress.palette.paper,
        };
        details::show(&mut body, world, win, &dress, task, &ink);
    } else {
        alarm(&mut body, world, win, &dress);
        writing(&mut body, world, id, &dress);
    }
    finish(ui, world, win, &dress, &sheet);
}

pub fn blank(ui: &mut Ui, world: &mut World, win: Win) {
    let from = ui.cursor().min;
    let room = Rect::from_min_max(from, pos2(ui.max_rect().right(), ui.clip_rect().bottom()));
    if room.height() < 4.0 {
        return;
    }
    let click = ui
        .interact(room, Id::unique(("blank", win)), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::Text);
    if click.clicked() {
        let last = match win {
            Win::Note(id) => world.data.note(id).and_then(|n| n.tasks.last()),
            _ => None,
        };
        match last.filter(|t| t.plain).map(|t| t.id) {
            Some(task) => world.live(win).focus = Some((task, usize::MAX)),
            None => world.live(win).focus_draft = true,
        }
    }
}

fn alarm(ui: &mut Ui, world: &mut World, win: Win, dress: &Dress) {
    let Some(item) = world.ringing(win) else {
        return;
    };
    let (task, text, due) = (item.id, item.text.clone(), item.due);
    let time = ui.input(|i| i.time);
    let stamp = now();
    let today = when::day_of(stamp);
    let fill = dress.palette.accent;
    let ink = on(fill);
    let room = ui.available_width();
    let words = due.map_or(String::new(), |due| due.say(today));
    let top = ui.cursor().min;
    let cross = icon_size(ui, dress);
    let big = one_line(ui, &text, dress.font(1.05), ink, room - 20.0 - cross);
    let small = one_line(ui, &words, dress.font(0.85), ink, room - 20.0);
    let names = ["Done", "10 min", "1 day"];
    let total = |dress: &Dress| -> f32 {
        let wide = |name| one_line(ui, name, dress.font(0.95), ink, room).size().x + 25.0;
        names.map(wide).iter().sum()
    };
    let tight = total(dress) > room - 14.0;
    let snug = if tight {
        dress.smaller(0.84)
    } else {
        dress.clone()
    };
    let keys = &snug;
    let mut rows = 1.0;
    let mut across = 0.0;
    for name in names {
        let wide = one_line(ui, name, keys.font(0.95), ink, room).size().x + 25.0;
        across += wide;
        if across > room - 14.0 {
            (rows, across) = (rows + 1.0, wide);
        }
    }
    let step = (keys.font(0.95).size + 19.0) * rows - 5.0;
    let inner = big.size().y + small.size().y;
    let block = Rect::from_min_size(top, egui::vec2(room - 4.0, inner + step + 24.0));
    dress.block(ui.painter(), block, dress.px, fill);
    let at = top + egui::vec2(10.0, 7.0);
    let under = at + egui::vec2(0.0, big.size().y);
    ui.painter().galley(at, big, ink);
    ui.painter().galley(under, small, ink);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                pos2(at.x, top.y + inner + 13.0),
                block.max - egui::vec2(6.0, 6.0),
            ))
            .layout(egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true)),
    );
    let colors = Ink {
        text: ink,
        faint: ink,
        back: fill,
    };
    child.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
    let mut press = |name| pill(&mut child, keys, &colors, None, name, false);
    let [done, later, tomorrow] = names.map(&mut press);
    let corner = pos2(block.right() - cross * 0.6, block.top() + cross * 0.6);
    let seen = icon_for(ui, dress, 1, Icon::Close, corner, ink, "Leave it as it is").clicked();
    if done {
        world.tick(win, task, block.center(), dress, time);
    }
    if let Some(item) = world.data.task_mut(task) {
        if later {
            item.ringing = false;
            item.rung = false;
            item.snooze = Some(stamp + 600_000);
        }
        if tomorrow {
            let minute = due.and_then(|due| due.minute);
            let repeat = item.repeat;
            item.set_due(
                Some(Due {
                    day: today + 1,
                    minute,
                }),
                stamp,
            );
            item.repeat = repeat;
        }
        if seen {
            item.ringing = false;
        }
    }
    ui.add_space(block.height() + 6.0);
}

fn writing(ui: &mut Ui, world: &mut World, id: u64, dress: &Dress) {
    let win = Win::Note(id);
    let ink = Ink {
        text: dress.palette.ink,
        faint: dress.palette.faint,
        back: dress.palette.paper,
    };
    let today = when::day_of(now());
    styling::keys(ui, world, win);
    styling::hold_focus(ui, world, win);
    let area = ui.available_rect_before_wrap();
    let bar = styling::bar_height(ui, world, win, dress);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .max_height((area.height() - bar).max(20.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 4.0);
            let Some(note) = world.data.note_mut(id) else {
                return;
            };
            let title = ui.add(
                TextEdit::singleline(&mut note.title)
                    .id(Id::unique(("title", id)))
                    .font(FontSelection::FontId(dress.font(1.25)))
                    .text_color(ink.text)
                    .hint_text(
                        egui::RichText::new(&dress.spec.words.title)
                            .font(dress.font(1.25))
                            .color(ink.faint),
                    )
                    .frame(egui::Frame::NONE)
                    .margin(egui::Margin::ZERO)
                    .desired_width(f32::INFINITY),
            );
            if std::mem::take(&mut world.live(win).focus_title) {
                title.request_focus();
            }
            if title.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                world.live(win).focus_draft = true;
            }
            ui.add_space(4.0);
            let shown: Vec<u64> = world
                .data
                .note(id)
                .iter()
                .flat_map(|n| &n.tasks)
                .filter(|t| !t.tidied && !t.sleeping(today))
                .map(|t| t.id)
                .collect();
            let rows: Vec<_> = shown
                .iter()
                .filter_map(|task| Some((*task, task_row(ui, world, win, dress, id, *task, &ink)?)))
                .collect();
            carry(ui, world, win, id, &rows);
            draft_row(ui, world, win, dress, Some(id), &ink, None);
            if shown.is_empty() && world.live(win).draft.is_empty() {
                let words = label(ui, dress, "Or just write", 0.95, ink.faint);
                let link = ui
                    .interact(words.rect, Id::unique(("write", id)), egui::Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Plain text without tick boxes (Ctrl+Shift+L)");
                if link.clicked() {
                    styling::start_writing(world, id);
                }
            }
            let all_done = world
                .data
                .note(id)
                .is_some_and(|n| n.tasks.iter().any(|t| !t.tidied && !t.plain) && n.left() == 0);
            if all_done {
                ui.add_space(6.0);
                label(ui, dress, &dress.spec.words.done, 0.95, ink.faint);
            }
            blank(ui, world, win);
        });
    if bar > 0.0 {
        let strip = Rect::from_min_max(pos2(area.left(), area.bottom() - bar), area.max);
        styling::bar(ui, world, id, dress, strip);
    }
    styling::let_go(ui);
}

pub fn note_menu(ui: &mut Ui, world: &mut World, win: Win, dress: &Dress) {
    let time = ui.input(|i| i.time);
    let ink = dress.palette.ink;
    let fill = dress.palette.paper.lerp_to_gamma(ink, 0.14);
    let note = match win {
        Win::Note(id) => Some(id),
        _ => None,
    };
    let has_done = note
        .and_then(|id| world.data.note(id))
        .is_some_and(|n| n.tasks.iter().any(|t| t.done.is_some() && !t.tidied));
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
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 4.0);
            label(ui, dress, "This note", 0.85, dress.palette.faint);
            let on_top = world.place(win).is_some_and(|place| place.on_top);
            let pin = if on_top {
                "Stop staying on top"
            } else {
                "Stay on top"
            };
            if choice(ui, Icon::Pin, pin, fill, ink)
                && let Some(place) = world.place(win)
            {
                place.on_top = !on_top;
            }
            if choice(ui, Icon::Brush, "Change look", fill, ink) {
                world.go(Page::Looks, None);
                world.target = note.map_or(Target::Today, Target::Note);
                world.open(Win::Board);
                world.live(win).menu = false;
            }
            if let Some(id) = note {
                if has_done && choice(ui, Icon::Minus, "Hide finished tasks", fill, ink) {
                    world.tidy(win, id, time);
                    world.live(win).menu = false;
                }
                let sure = world.live(win).sure;
                let (text, fill, ink) = if sure {
                    (
                        "Click again to delete",
                        dress.palette.accent,
                        on(dress.palette.accent),
                    )
                } else {
                    ("Delete this note", fill, ink)
                };
                if choice(ui, Icon::Bin, text, fill, ink) {
                    if sure {
                        world.delete_note(id, time);
                    } else {
                        world.live(win).sure = true;
                    }
                }
            }
            ui.add_space(6.0);
            label(ui, dress, "Open", 0.85, dress.palette.faint);
            if choice(ui, Icon::Board, "Dashboard", fill, ink) {
                match note {
                    Some(_) => world.go(Page::Todo, None),
                    None => world.go(Page::Today, None),
                }
                world.open(Win::Board);
                world.live(win).menu = false;
            }
            if note.is_some() && choice(ui, Icon::Sun, "Today", fill, ink) {
                world.open(Win::Today);
                world.live(win).menu = false;
            }
            if choice(ui, Icon::Clock, "Pomodoro timer", fill, ink) {
                world.open(Win::Pomodoro);
                world.live(win).menu = false;
            }
        });
}
