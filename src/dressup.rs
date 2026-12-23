use eframe::egui::{self, Color32, Rect, Ui, vec2};

use crate::{
    alive::Walker,
    model::Look,
    skin::{Dress, FONTS},
    widgets::{Button, Icon, button, chunky, icon_at, icon_size, label, on, one_line, text_in},
    world::{Target, World},
};

pub fn show(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let ink = dress.palette.panel_ink;
    let soft = dress.palette.panel.lerp_to_gamma(ink, 0.12);
    egui::ScrollArea::vertical()
        .id_salt("dress up")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 10.0);
            who(ui, world, dress);
            let target = world.target;
            let Some(mut look) = world.target_look(target).cloned() else {
                world.target = Target::Board;
                return;
            };
            let before = look.clone();
            ui.add_space(8.0);
            ui.horizontal_top(|ui| {
                preview(ui, world, target, &look);
                ui.vertical(|ui| {
                    if chip(
                        ui,
                        dress,
                        Some(Icon::Dice),
                        "Surprise me",
                        dress.palette.accent,
                    ) {
                        look = world.surprise();
                    }
                    if chip(ui, dress, Some(Icon::Note), "Use this everywhere", soft) {
                        world.dress_everything(&look, ui.input(|i| i.time));
                    }
                    if chip(ui, dress, Some(Icon::Back), "Start again", soft) {
                        look = Look::of(&look.theme);
                    }
                    if target == Target::NewNotes {
                        ui.checkbox(&mut world.data.surprise_new, "Surprise me every time");
                    }
                });
            });
            gallery(ui, world, dress, &mut look);
            mixing(ui, world, dress, &mut look, target);
            sliders(ui, dress, &mut look);
            wardrobe(ui, world, dress, &mut look);
            ui.add_space(44.0);
            if look != before
                && let Some(slot) = world.target_look(target)
            {
                *slot = look;
            }
        });
}

fn chip(ui: &mut Ui, dress: &Dress, icon: Option<Icon>, text: &str, fill: Color32) -> bool {
    let ink = if fill == dress.palette.accent {
        on(fill)
    } else {
        dress.palette.panel_ink
    };
    button(
        ui,
        dress,
        Button {
            text,
            icon,
            fill,
            ink,
            wide: false,
        },
    )
    .clicked()
}

fn who(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let soft = dress
        .palette
        .panel
        .lerp_to_gamma(dress.palette.panel_ink, 0.12);
    let mut targets = vec![
        (Target::Board, "Dashboard".to_owned()),
        (Target::Pomodoro, "Pomodoro".to_owned()),
        (Target::NewNotes, "New notes".to_owned()),
    ];
    targets.extend(world.data.notes.iter().map(|n| {
        let name = n.name();
        let short: String = name.chars().take(18).collect();
        let cut = if short.len() < name.len() { "..." } else { "" };
        (Target::Note(n.id), format!("{short}{cut}"))
    }));
    ui.horizontal_wrapped(|ui| {
        for (target, name) in targets {
            let fill = if world.target == target {
                dress.palette.accent
            } else {
                soft
            };
            if chip(ui, dress, None, &name, fill) {
                world.target = target;
            }
        }
    });
}

fn preview(ui: &mut Ui, world: &mut World, target: Target, look: &Look) {
    let time = ui.input(|i| i.time);
    let theirs = world.skins.dress(ui.ctx(), look);
    let (rect, _) = ui.allocate_exact_size(vec2(270.0, 270.0), egui::Sense::hover());
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let floor = rect.bottom() - 4.0;
    if target == Target::Board {
        painter.rect_filled(rect, 0.0, theirs.palette.sky);
        theirs.sky.tile(&painter, rect, theirs.px, true);
        let tall = theirs.horizon.size.y * theirs.px;
        let ground = Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - tall), rect.max);
        theirs.horizon.tile(&painter, ground, theirs.px, false);
        text_in(
            ui,
            &theirs,
            rect.min + vec2(14.0, 14.0),
            egui::Align2::LEFT_TOP,
            "Gremlist",
            1.3,
            theirs.palette.sky_ink,
        );
        walker(&theirs, true).paint(&painter, floor, rect.left(), rect.right(), time);
        return;
    }
    let area = Rect::from_min_max(rect.min + vec2(0.0, theirs.headroom()), rect.max);
    let paper = theirs.snapped(area);
    theirs.paint_note(&painter, paper, time);
    let body = theirs.body(paper);
    crate::alive::drift(&painter, &theirs, body, 3, time);
    walker(&theirs, false).paint(
        &painter,
        paper.top(),
        paper.left() + 18.0,
        paper.right() - 18.0,
        time,
    );
    if target == Target::Pomodoro {
        let px = theirs.px;
        let size = theirs.timer.size * px;
        let frame = (time * 1.5) as u32 % theirs.timer.frames;
        theirs.timer.paint(
            &painter,
            frame,
            body.center() - size / 2.0,
            px,
            false,
            Color32::WHITE,
        );
        return;
    }
    let px = crate::widgets::small_px(&theirs, ui);
    let tick = theirs.tick.size * px;
    let line = tick.y.max(theirs.font(1.0).size * 1.3) + 5.0;
    for (i, (text, done)) in [("Feed the gremlin", true), ("Do the thing", false)]
        .iter()
        .enumerate()
    {
        let at = body.min + vec2(0.0, i as f32 * line);
        let frame = if *done { theirs.tick.frames - 1 } else { 0 };
        theirs
            .tick
            .paint(&painter, frame, at, px, false, Color32::WHITE);
        let color = if *done {
            theirs.palette.faint
        } else {
            theirs.palette.ink
        };
        let words = one_line(
            ui,
            text,
            theirs.font(1.0),
            color,
            body.width() - tick.x - 8.0,
        );
        let y = at.y + (tick.y - words.size().y) / 2.0;
        painter.galley(egui::pos2(at.x + tick.x + 8.0, y), words, color);
    }
}

fn walker(dress: &Dress, slow: bool) -> Walker<'_> {
    Walker {
        sheet: &dress.critter,
        spec: &dress.critter_spec,
        seed: 5,
        px: dress.px,
        speed: dress.speed() * if slow { 0.8 } else { 1.0 },
        cheering: false,
    }
}

fn gallery(ui: &mut Ui, world: &mut World, dress: &Dress, look: &mut Look) {
    let ink = dress.palette.panel_ink;
    ui.add_space(8.0);
    label(ui, dress, "Looks", 1.1, ink);
    let all: Vec<_> = world
        .skins
        .themes
        .iter()
        .map(|t| (t.id.clone(), t.spec.name.clone()))
        .collect();
    let wide = 104.0;
    let columns = ((ui.available_width() + 6.0) / (wide + 6.0))
        .floor()
        .max(1.0) as usize;
    egui::Grid::new("gallery")
        .spacing(vec2(6.0, 6.0))
        .show(ui, |ui| {
            for (i, (id, name)) in all.iter().enumerate() {
                let small = Look {
                    pixel: 1,
                    ..Look::of(id)
                };
                let theirs = world.skins.dress(ui.ctx(), &small);
                let (rect, response) =
                    ui.allocate_exact_size(vec2(wide, 116.0), egui::Sense::click());
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
                let chosen = look.theme == *id;
                let strength = if chosen {
                    0.35
                } else if response.hovered() {
                    0.2
                } else {
                    0.1
                };
                chunky(ui.painter(), rect, 2.0, ink.gamma_multiply(strength));
                let area =
                    Rect::from_center_size(rect.center_top() + vec2(0.0, 54.0), vec2(72.0, 58.0));
                let paper = theirs.snapped(area);
                let paper =
                    paper.translate(vec2(((area.width() - paper.width()) / 2.0).round(), 0.0));
                theirs.paint_note(ui.painter(), paper, 0.0);
                let still = Walker {
                    speed: 0.0,
                    ..walker(&theirs, false)
                };
                still.paint(
                    ui.painter(),
                    paper.top(),
                    paper.left() + 10.0,
                    paper.right() - 10.0,
                    0.0,
                );
                let words = one_line(ui, name, dress.font(0.85), ink, wide - 8.0);
                let at = egui::pos2(
                    rect.center().x - words.size().x / 2.0,
                    rect.bottom() - words.size().y - 4.0,
                );
                ui.painter().galley(at, words, ink);
                if response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    *look = Look {
                        theme: id.clone(),
                        critter: None,
                        tick: None,
                        drift: None,
                        scene: None,
                        font: None,
                        ink: None,
                        ..look.clone()
                    };
                }
                if (i + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
}

fn mixing(ui: &mut Ui, world: &World, dress: &Dress, look: &mut Look, target: Target) {
    let ink = dress.palette.panel_ink;
    ui.add_space(8.0);
    label(ui, dress, "Mix and match", 1.1, ink);
    let themes: Vec<_> = world
        .skins
        .themes
        .iter()
        .map(|t| (t.id.clone(), t.spec.name.clone()))
        .collect();
    let fonts: Vec<_> = FONTS
        .iter()
        .map(|f| (f.0.to_owned(), f.1.to_owned()))
        .collect();
    let spec = &world.skins.theme(&look.theme).spec;
    let (theme, font) = (look.theme.clone(), spec.font.clone());
    pick(ui, dress, "Creature", &themes, &theme, &mut look.critter);
    pick(ui, dress, "Tick boxes", &themes, &theme, &mut look.tick);
    pick(ui, dress, "Floating bits", &themes, &theme, &mut look.drift);
    if target == Target::Board {
        pick(ui, dress, "Scenery", &themes, &theme, &mut look.scene);
    }
    pick(ui, dress, "Lettering", &fonts, &font, &mut look.font);
}

fn pick(
    ui: &mut Ui,
    dress: &Dress,
    name: &str,
    all: &[(String, String)],
    usual: &str,
    choice: &mut Option<String>,
) {
    let ink = dress.palette.panel_ink;
    let step = icon_size(ui, dress);
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width().min(460.0), step + 4.0),
        egui::Sense::hover(),
    );
    let y = rect.center().y;
    text_in(
        ui,
        dress,
        egui::pos2(rect.left(), y),
        egui::Align2::LEFT_CENTER,
        name,
        0.95,
        ink,
    );
    let now = choice.as_deref().unwrap_or(usual);
    let at = all.iter().position(|(id, _)| id == now).unwrap_or(0);
    let left = rect.left() + rect.width() * 0.38;
    let mut go = 0;
    ui.push_id(name, |ui| {
        if icon_at(
            ui,
            dress,
            Icon::Back,
            egui::pos2(left + step / 2.0, y),
            ink,
            "Previous",
        )
        .clicked()
        {
            go = all.len() - 1;
        }
        if icon_at(
            ui,
            dress,
            Icon::Play,
            egui::pos2(rect.right() - step / 2.0, y),
            ink,
            "Next",
        )
        .clicked()
        {
            go = 1;
        }
    });
    let middle = (left + rect.right()) / 2.0;
    let words = one_line(
        ui,
        &all[at].1,
        dress.font(0.95),
        ink,
        rect.right() - left - step * 2.0,
    );
    ui.painter().galley(
        egui::pos2(middle - words.size().x / 2.0, y - words.size().y / 2.0),
        words,
        ink,
    );
    if go > 0 {
        let next = &all[(at + go) % all.len()].0;
        *choice = (next != usual).then(|| next.clone());
    }
}

fn sliders(ui: &mut Ui, dress: &Dress, look: &mut Look) {
    let ink = dress.palette.panel_ink;
    ui.add_space(8.0);
    label(ui, dress, "Go further", 1.1, ink);
    ui.spacing_mut().slider_width = 200.0;
    egui::Grid::new("sliders")
        .num_columns(2)
        .spacing(vec2(16.0, 7.0))
        .show(ui, |ui| {
            let row = |ui: &mut Ui, name: &str, slider: egui::Slider| {
                label(ui, dress, name, 0.95, ink);
                ui.add(slider);
                ui.end_row();
            };
            let share = |v: f64, _: std::ops::RangeInclusive<usize>| {
                format!("{}%", (v * 100.0).round() as i32)
            };
            row(
                ui,
                "Weirdness",
                egui::Slider::new(&mut look.weird, 0..=3).custom_formatter(|v, _| {
                    ["Still", "Calm", "Lively", "Unhinged"][v.clamp(0.0, 3.0) as usize].into()
                }),
            );
            row(
                ui,
                "Colour shift",
                egui::Slider::new(&mut look.hue, 0..=350).step_by(10.0),
            );
            row(
                ui,
                "Colour strength",
                egui::Slider::new(&mut look.strength, 0.0..=2.0)
                    .step_by(0.1)
                    .custom_formatter(share),
            );
            row(
                ui,
                "Brightness",
                egui::Slider::new(&mut look.light, -0.6..=0.6)
                    .step_by(0.05)
                    .custom_formatter(share),
            );
            row(ui, "Pixel size", egui::Slider::new(&mut look.pixel, 2..=5));
            row(
                ui,
                "Text size",
                egui::Slider::new(&mut look.text, 0.7..=1.8)
                    .step_by(0.1)
                    .custom_formatter(share),
            );
            row(
                ui,
                "See-through",
                egui::Slider::new(&mut look.solid, 1.0..=0.55)
                    .step_by(0.05)
                    .custom_formatter(|v, _| format!("{:.0}%", (1.0 - v) * 100.0)),
            );
            label(ui, dress, "Text colour", 0.95, ink);
            ui.horizontal(|ui| {
                let mut own = look.ink.is_some();
                if ui.checkbox(&mut own, "My own").changed() {
                    look.ink = own.then_some([120, 40, 200]);
                }
                if let Some(color) = &mut look.ink {
                    ui.color_edit_button_srgb(color);
                }
            });
            ui.end_row();
        });
}

fn wardrobe(ui: &mut Ui, world: &mut World, dress: &Dress, look: &mut Look) {
    let ink = dress.palette.panel_ink;
    let soft = dress.palette.panel.lerp_to_gamma(ink, 0.12);
    ui.add_space(8.0);
    label(ui, dress, "Wardrobe", 1.1, ink);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut world.look_name)
                .hint_text("Name this look")
                .desired_width(200.0),
        );
        let name = world.look_name.trim().to_owned();
        if chip(ui, dress, Some(Icon::Plus), "Keep it", soft) && !name.is_empty() {
            world.data.wardrobe.retain(|(n, _)| *n != name);
            world.data.wardrobe.push((name, look.clone()));
            world.look_name.clear();
        }
    });
    let mut gone = None;
    let step = icon_size(ui, dress);
    for (i, (name, saved)) in world.data.wardrobe.iter().enumerate() {
        ui.horizontal(|ui| {
            if chip(ui, dress, Some(Icon::Brush), name, soft) {
                *look = saved.clone();
            }
            let (rect, _) = ui.allocate_exact_size(vec2(step, step), egui::Sense::hover());
            ui.push_id(i, |ui| {
                if icon_at(
                    ui,
                    dress,
                    Icon::Bin,
                    rect.center(),
                    ink,
                    "Throw this look away",
                )
                .clicked()
                {
                    gone = Some(i);
                }
            });
        });
    }
    if let Some(i) = gone {
        world.data.wardrobe.remove(i);
    }
}
