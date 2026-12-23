use eframe::egui::{self, Color32, FontSelection, Id, Rect, TextEdit, Ui, pos2};

use crate::{
    alive::{Walker, drift, effects, keep_moving, sway},
    rows::{Ink, carry, draft_row, task_row, undo_bar},
    skin::Dress,
    styling,
    widgets::{
        Button, Icon, button, drag_window, icon_at, icon_size, label, on, resize_window, wear,
    },
    world::{Page, Target, Win, World, dice},
};

pub struct Paper {
    pub bar: Rect,
    pub body: Rect,
    pub time: f64,
    pub bubble: Rect,
}

pub fn paper(ui: &mut Ui, world: &mut World, win: Win, dress: &Dress) -> Paper {
    let time = ui.input(|i| i.time);
    let screen = ui.max_rect();
    let nudge = sway(dress, win.seed(), time);
    let area = Rect::from_min_max(screen.min + egui::vec2(0.0, dress.headroom()), screen.max);
    let paper = dress.snapped(area).translate(nudge);
    let (bar, body) = (dress.bar(paper), dress.body(paper));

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

    let cheering = world.live(win).cheer.is_some();
    let mut bubble = Rect::NOTHING;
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
            speed: dress.speed(),
            cheering,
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

pub fn show(ui: &mut Ui, world: &mut World, id: u64) {
    let win = Win::Note(id);
    let Some(note) = world.data.note(id) else {
        return;
    };
    let (on_top, look, has_done) = (
        note.place.on_top,
        note.look.clone(),
        note.tasks.iter().any(|t| t.done.is_some() && !t.tidied),
    );
    let dress = world.skins.dress(ui.ctx(), &look);
    let sheet = paper(ui, world, win, &dress);

    let step = icon_size(ui, &dress);
    let y = sheet.bar.center().y;
    let ink = dress.palette.bar_ink;
    let at = |n: f32| pos2(sheet.bar.right() - step * (n + 0.5), y);
    if icon_at(
        ui,
        &dress,
        Icon::Plus,
        pos2(sheet.bar.left() + step / 2.0, y),
        ink,
        "New note",
    )
    .clicked()
        || ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N))
    {
        world.new_note(win);
    }
    if icon_at(ui, &dress, Icon::Close, at(0.0), ink, "Put away").clicked() {
        world.close(win);
    }
    let menu = world.live(win).menu;
    let icon = if menu { Icon::Back } else { Icon::Menu };
    if icon_at(
        ui,
        &dress,
        icon,
        at(1.0),
        ink,
        if menu { "Back" } else { "Menu" },
    )
    .clicked()
    {
        let live = world.live(win);
        live.menu = !menu;
        live.sure = false;
    }
    if on_top
        && icon_at(ui, &dress, Icon::Pin, at(2.0), ink, "Stop staying on top").clicked()
        && let Some(note) = world.data.note_mut(id)
    {
        note.place.on_top = false;
    }

    let mut body = inside(ui, &dress, sheet.body);
    if menu {
        note_menu(&mut body, world, id, &dress, on_top, has_done);
    } else {
        writing(&mut body, world, id, &dress);
    }
    finish(ui, world, win, &dress, &sheet);
}

fn writing(ui: &mut Ui, world: &mut World, id: u64, dress: &Dress) {
    let win = Win::Note(id);
    let ink = Ink {
        text: dress.palette.ink,
        faint: dress.palette.faint,
        back: dress.palette.paper,
    };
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
            if title.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                world.live(win).focus_draft = true;
            }
            ui.add_space(4.0);
            let shown: Vec<u64> = world
                .data
                .note(id)
                .iter()
                .flat_map(|n| &n.tasks)
                .filter(|t| !t.tidied)
                .map(|t| t.id)
                .collect();
            let rows: Vec<_> = shown
                .iter()
                .filter_map(|task| Some((*task, task_row(ui, world, win, dress, id, *task, &ink)?)))
                .collect();
            carry(ui, world, win, id, &rows);
            draft_row(ui, world, win, dress, Some(id), &ink);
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
        });
    if bar > 0.0 {
        let strip = Rect::from_min_max(pos2(area.left(), area.bottom() - bar), area.max);
        styling::bar(ui, world, id, dress, strip);
    }
    styling::let_go(ui);
}

fn note_menu(ui: &mut Ui, world: &mut World, id: u64, dress: &Dress, on_top: bool, has_done: bool) {
    let win = Win::Note(id);
    let time = ui.input(|i| i.time);
    let ink = dress.palette.ink;
    let fill = dress.palette.paper.lerp_to_gamma(ink, 0.14);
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
            let pin = if on_top {
                "Stop staying on top"
            } else {
                "Stay on top"
            };
            if choice(ui, Icon::Pin, pin, fill, ink)
                && let Some(note) = world.data.note_mut(id)
            {
                note.place.on_top = !on_top;
            }
            if choice(ui, Icon::Brush, "Dress up", fill, ink) {
                world.page = Page::DressUp;
                world.target = Target::Note(id);
                world.open(Win::Board);
                world.live(win).menu = false;
            }
            if choice(ui, Icon::Clock, "Pomodoro", fill, ink) {
                world.open(Win::Pomodoro);
                world.live(win).menu = false;
            }
            if choice(ui, Icon::Board, "All my tasks", fill, ink) {
                world.page = Page::Todo;
                world.filter = None;
                world.open(Win::Board);
                world.live(win).menu = false;
            }
            if has_done && choice(ui, Icon::Minus, "Clear finished", fill, ink) {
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
        });
}
