use eframe::egui::{self, Align2, Color32, Rect, Ui, pos2, vec2};

use crate::{
    model::Phase,
    note::{finish, inside, paper},
    skin::{Dress, Sheet},
    smooth,
    widgets::{Button, Icon, button, icon_at, icon_size, label, one_line, paint_icon, small_px},
    world::{Page, Target, Win, World, now},
};

pub fn show(ui: &mut Ui, world: &mut World) {
    let win = Win::Pomodoro;
    let look = world.data.pomodoro.look.clone();
    let dress = world.skins.dress(ui.ctx(), &look);
    let sheet = paper(ui, world, win, &dress);

    let step = icon_size(ui, &dress);
    let y = sheet.bar.center().y;
    let ink = dress.palette.bar_ink;
    let on_top = world.data.pomodoro.place.on_top;
    let pin_ink = if on_top {
        ink
    } else {
        ink.gamma_multiply(0.45)
    };
    let tip = if on_top {
        "Stop staying on top"
    } else {
        "Stay on top"
    };
    if icon_at(
        ui,
        &dress,
        Icon::Pin,
        pos2(sheet.bar.left() + step / 2.0, y),
        pin_ink,
        tip,
    )
    .clicked()
    {
        world.data.pomodoro.place.on_top = !on_top;
    }
    let at = |n: f32| pos2(sheet.bar.right() - step * (n + 0.5), y);
    if icon_at(ui, &dress, Icon::Close, at(0.0), ink, "Hide the timer").clicked() {
        world.close(win);
    }
    let live = world.live(win);
    if live.menu && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        live.menu = false;
    }
    let menu = live.menu;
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
        world.live(win).menu = !menu;
    }

    let mut body = inside(ui, &dress, sheet.body);
    if menu {
        settings(&mut body, world, &dress);
    } else {
        face(&mut body, world, &dress, sheet.body);
    }
    if world.data.pomodoro.ends.is_some() {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(250));
    }
    finish(ui, world, win, &dress, &sheet);
}

pub fn clock(left: i64) -> String {
    let seconds = (left + 999) / 1000;
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn face(ui: &mut Ui, world: &mut World, dress: &Dress, area: Rect) {
    let pomo = &world.data.pomodoro;
    let stamp = now();
    let left = pomo.left_at(stamp);
    let progress = pomo.progress(stamp);
    let running = pomo.ends.is_some();
    let ink = dress.palette.ink;
    let faint = dress.palette.faint;
    let task = pomo
        .task
        .and_then(|id| world.data.task(id))
        .map(|t| t.text.clone());

    let step = icon_size(ui, dress);
    let digits_size = dress.digits().size * 0.85;
    let line = dress.font(1.0).size * 1.2;
    let controls_y = area.bottom() - step * 0.7;
    let task_y = controls_y - step * 0.7 - line * 0.6;
    let digits_y = task_y - line * 0.5 - digits_size * 0.55;
    let words_y = area.top() + line * 0.5;
    let words = match pomo.phase {
        Phase::Focus => &dress.spec.words.focus,
        _ => &dress.spec.words.rest,
    };
    let galley = one_line(ui, words, dress.font(0.95), faint, area.width());
    ui.painter().galley(
        pos2(
            area.center().x - galley.size().x / 2.0,
            words_y - galley.size().y / 2.0,
        ),
        galley,
        faint,
    );

    match &dress.timer {
        Some(sheet) => {
            let room = Rect::from_min_max(
                pos2(area.left(), words_y + line * 0.6),
                pos2(area.right(), digits_y - digits_size * 0.55),
            );
            prop(ui, world, sheet, room, progress);
            ui.painter().text(
                pos2(area.center().x, digits_y),
                Align2::CENTER_CENTER,
                clock(left),
                dress.digits(),
                ink,
            );
        }
        None => {
            let room = Rect::from_min_max(
                pos2(area.left(), words_y + line),
                pos2(area.right(), task_y - line),
            );
            dial(ui, world, dress, room, progress, &clock(left));
        }
    }

    let rounds = world.data.pomodoro.rounds.max(1);
    let finished = world.data.pomodoro.finished;
    let caption = match &task {
        Some(text) => text.clone(),
        None if world.data.pomodoro.phase == Phase::Focus => {
            format!("Round {} of {rounds}", finished % rounds + 1)
        }
        None if finished == 0 => format!("0 of {rounds} done"),
        None => format!("{} of {rounds} done", (finished + rounds - 1) % rounds + 1),
    };
    let galley = one_line(ui, &caption, dress.font(0.9), faint, area.width());
    ui.painter().galley(
        pos2(
            area.center().x - galley.size().x / 2.0,
            task_y - galley.size().y / 2.0,
        ),
        galley,
        faint,
    );

    let play = Rect::from_center_size(
        pos2(area.center().x, controls_y),
        vec2(step * 1.9, step * 1.15),
    );
    let response = ui
        .interact(play, ui.scope_id().with("play"), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        let name = if running { "Pause" } else { "Start" };
        egui::WidgetInfo::labeled(egui::Role::Button, true, name)
    });
    let accent = dress.palette.accent;
    let fill = if response.hovered() {
        accent.lerp_to_gamma(ink, 0.2)
    } else {
        accent
    };
    dress.block(ui.painter(), play, small_px(dress, ui), fill);
    let icon = if running { Icon::Pause } else { Icon::Play };
    paint_icon(ui, dress, icon, play.center(), crate::widgets::on(fill));
    if response.clicked() {
        world.data.pomodoro.toggle(now());
    }
    let side = step * 1.7;
    if icon_at(
        ui,
        dress,
        Icon::Restart,
        pos2(play.center().x - side, controls_y),
        ink,
        "Start over",
    )
    .clicked()
    {
        world.data.pomodoro.restart();
    }
    if icon_at(
        ui,
        dress,
        Icon::Skip,
        pos2(play.center().x + side, controls_y),
        ink,
        "Skip",
    )
    .clicked()
    {
        world.data.pomodoro.skip();
    }
}

fn prop(ui: &Ui, world: &World, sheet: &Sheet, room: Rect, progress: f32) {
    let pomo = &world.data.pomodoro;
    let ppp = ui.ctx().pixels_per_point();
    let fit = (room.width() / sheet.size.x).min(room.height() / sheet.size.y);
    let px = (fit * ppp).floor() / ppp;
    if px * ppp < 1.0 {
        return;
    }
    let last = sheet.frames - 1;
    let steps = last.max(1);
    let through = ((progress * steps as f32) as u32).min(steps - 1);
    let frame = match (pomo.payoff, pomo.phase) {
        (true, Phase::Focus) => 0,
        (true, _) => last,
        (_, Phase::Focus) => through,
        _ => steps - 1 - through,
    };
    let size = sheet.size * px;
    let at = room.center() - size / 2.0;
    let at = pos2((at.x * ppp).round() / ppp, (at.y * ppp).round() / ppp);
    sheet.paint(ui.painter(), frame, at, px, false, Color32::WHITE);
}

fn dial(ui: &Ui, world: &World, dress: &Dress, room: Rect, progress: f32, time: &str) {
    let radius = (room.width().min(room.height()) / 2.0 - 18.0).clamp(30.0, 110.0);
    let pomo = &world.data.pomodoro;
    let share = match (pomo.payoff, pomo.phase) {
        (true, Phase::Focus) => 0.0,
        (true, _) => 1.0,
        _ => progress,
    };
    let ink = dress.palette.ink;
    smooth::ring(
        ui.painter(),
        room.center(),
        radius,
        share,
        ink.gamma_multiply(0.12),
        dress.palette.accent,
    );
    let mut font = dress.digits();
    font.size = font.size.min((radius * 0.55).round());
    ui.painter()
        .text(room.center(), Align2::CENTER_CENTER, time, font, ink);
}

fn settings(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let ink = dress.palette.ink;
    let fill = dress.palette.paper.lerp_to_gamma(ink, 0.14);
    let before = world.data.pomodoro.length(world.data.pomodoro.phase);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 4.0);
            let pomo = &mut world.data.pomodoro;
            for (name, value, range, unit) in [
                ("Focus", &mut pomo.focus, 1..=180, " min"),
                ("Break", &mut pomo.short, 1..=60, " min"),
                ("Long break", &mut pomo.long, 1..=120, " min"),
                ("Rounds", &mut pomo.rounds, 1..=12, ""),
            ] {
                ui.horizontal(|ui| {
                    label(ui, dress, name, 0.95, ink);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::DragValue::new(value)
                                .range(range)
                                .suffix(unit)
                                .update_while_editing(false),
                        );
                    });
                });
            }
            let choice = |ui: &mut Ui, icon, text: &str| {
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
            let sound = if pomo.sound {
                "Sound is on"
            } else {
                "Sound is off"
            };
            if choice(ui, Icon::Clock, sound) {
                pomo.sound = !pomo.sound;
            }
            if pomo.task.is_some() && choice(ui, Icon::Minus, "Remove task") {
                pomo.task = None;
            }
            if choice(ui, Icon::Brush, "Change look") {
                world.go(Page::Looks, None);
                world.target = Target::Pomodoro;
                world.open(Win::Board);
                world.live(Win::Pomodoro).menu = false;
            }
        });
    world.data.pomodoro.length_changed(before, now());
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_clock_starts_full_and_ends_at_zero() {
        assert_eq!(super::clock(25 * 60_000), "25:00");
        assert_eq!(super::clock(24 * 60_000 + 59_500), "25:00");
        assert_eq!(super::clock(1), "00:01");
        assert_eq!(super::clock(0), "00:00");
    }
}
