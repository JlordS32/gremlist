use eframe::egui::{self, Color32, Painter, Rect, Ui, vec2};

use crate::{
    alive::Walker,
    model::Look,
    skin::{Dress, FONTS, Sheet, shift},
    smooth,
    theme::Part,
    widgets::{Button, Icon, button, icon_at, icon_size, label, on, one_line, text_in},
    world::{Target, World},
};

pub fn show(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let ink = dress.palette.panel_ink;
    let soft = dress.palette.panel.lerp_to_gamma(ink, 0.12);
    let target = world.target;
    let Some(mut look) = world.target_look(target).cloned() else {
        world.target = Target::Board;
        return;
    };
    let before = look.clone();
    if world.tuning {
        ui.horizontal(|ui| {
            if chip(ui, dress, Some(Icon::Back), "Back", soft) {
                world.tuning = false;
            }
            let name = format!("Fine-tune: {}", target_name(world, target));
            label(ui, dress, &name, 1.2, ink);
        });
        ui.add_space(4.0);
        beside(ui, world, dress, target, &mut look);
        ui.add_space(8.0);
    }
    egui::ScrollArea::vertical()
        .id_salt(("looks", world.looks_opened, world.tuning))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 10.0);
            if world.tuning {
                let mixed = [&look.critter, &look.tick, &look.drift, &look.scene]
                    .iter()
                    .any(|part| part.is_some());
                let pixels = mixed || !world.skins.theme(&look.theme).spec.smooth;
                let fresh = Look::of(&look.theme);
                let accent = world.skins.dress(ui.ctx(), &fresh).palette.accent;
                sliders(ui, dress, &mut look, pixels, accent);
                mixing(ui, world, dress, &mut look, target);
            } else {
                label(ui, dress, "Looks", 1.4, ink);
                label(ui, dress, "What do you want to change?", 0.95, ink);
                who(ui, world, dress);
                ui.add_space(8.0);
                beside(ui, world, dress, target, &mut look);
                ui.add_space(8.0);
                gallery(ui, world, dress, &mut look);
                wardrobe(ui, world, dress, &mut look);
            }
            ui.add_space(44.0);
        });
    if look != before
        && let Some(slot) = world.target_look(target)
    {
        *slot = look;
    }
}

fn beside(ui: &mut Ui, world: &mut World, dress: &Dress, target: Target, look: &mut Look) {
    let shown = look.clone();
    if ui.available_width() < 280.0 + 13.0 * dress.font(1.0).size {
        preview(ui, world, target, &shown);
        ui.horizontal_wrapped(|ui| choices(ui, world, dress, target, look));
    } else {
        ui.horizontal_top(|ui| {
            preview(ui, world, target, &shown);
            ui.vertical(|ui| choices(ui, world, dress, target, look));
        });
    }
}

fn choices(ui: &mut Ui, world: &mut World, dress: &Dress, target: Target, look: &mut Look) {
    let ink = dress.palette.panel_ink;
    let soft = dress.palette.panel.lerp_to_gamma(ink, 0.12);
    if world.tuning {
        if tuned(look) && chip(ui, dress, Some(Icon::Back), "Reset fine-tuning", soft) {
            *look = Look::of(&look.theme);
        }
        return;
    }
    let accent = dress.palette.accent;
    if chip(ui, dress, Some(Icon::Dice), "Surprise me", accent) {
        *look = world.surprise();
    }
    if chip(ui, dress, Some(Icon::Brush), "Fine-tune it", soft) {
        world.tuning = true;
    }
    if chip(ui, dress, Some(Icon::Note), "Use on everything", soft) {
        world.dress_everything(look, ui.input(|i| i.time));
    }
    if target == Target::NewNotes {
        ui.checkbox(&mut world.data.surprise_new, "Surprise me every time");
    }
}

fn tuned(look: &Look) -> bool {
    let mut plain = look.clone();
    for part in [
        &mut plain.critter,
        &mut plain.tick,
        &mut plain.drift,
        &mut plain.scene,
    ] {
        part.take_if(|id| *id == look.theme);
    }
    plain != Look::of(&look.theme)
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
    let targets = targets(world);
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

fn targets(world: &World) -> Vec<(Target, String)> {
    let mut targets = vec![
        (Target::Board, "Dashboard".to_owned()),
        (Target::Pomodoro, "Pomodoro timer".to_owned()),
        (Target::Today, "Today note".to_owned()),
        (Target::NewNotes, "Every new note".to_owned()),
    ];
    targets.extend(world.data.notes.iter().map(|n| {
        let name = n.name();
        let short: String = name.chars().take(18).collect();
        let cut = if short.len() < name.len() { "..." } else { "" };
        (Target::Note(n.id), format!("{short}{cut}"))
    }));
    targets
}

fn target_name(world: &World, target: Target) -> String {
    targets(world)
        .into_iter()
        .find(|(this, _)| *this == target)
        .map_or(String::new(), |(_, name)| name)
}

fn preview(ui: &mut Ui, world: &mut World, target: Target, look: &Look) {
    let time = ui.input(|i| i.time);
    let theirs = world.skins.dress(ui.ctx(), look);
    let tall = if target == Target::Pomodoro {
        270.0
    } else {
        190.0
    };
    let (rect, _) = ui.allocate_exact_size(vec2(270.0, tall), egui::Sense::hover());
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    if target == Target::Board {
        preview_board(ui, &painter, &theirs, rect, time);
        return;
    }
    let area = Rect::from_min_max(rect.min + vec2(0.0, theirs.headroom()), rect.max);
    let paper = theirs.snapped(area);
    theirs.paint_note(&painter, paper, time);
    let body = theirs.body(paper);
    crate::alive::drift(&painter, &theirs, body, 3, time);
    if let Some(sheet) = &theirs.critter {
        walker(&theirs, sheet, false).paint(
            &painter,
            paper.top(),
            paper.left() + 18.0,
            paper.right() - 18.0,
            time,
        );
    }
    if target == Target::Pomodoro {
        preview_timer(&painter, &theirs, body, time);
    } else {
        preview_tasks(ui, &painter, &theirs, body);
    }
}

fn preview_board(ui: &Ui, painter: &Painter, theirs: &Dress, rect: Rect, time: f64) {
    let round = if theirs.smooth { smooth::ROUND } else { 0 };
    painter.rect_filled(rect, round, theirs.palette.sky);
    if theirs.smooth && theirs.sky.is_none() {
        smooth::outline(painter, rect, round, theirs.palette.line);
        for (left, wide) in [(12.0, 68.0), (88.0, 170.0)] {
            let panel = Rect::from_min_size(
                rect.min + vec2(left, 46.0),
                vec2(wide, rect.height() - 58.0),
            );
            painter.rect_filled(panel, smooth::SOFT, theirs.palette.panel);
            smooth::outline(painter, panel, smooth::SOFT, theirs.palette.line);
        }
        preview_lines(painter, theirs, rect);
    }
    if let Some(sky) = &theirs.sky {
        sky.tile(painter, rect, theirs.px, true);
    }
    if let Some(horizon) = &theirs.horizon {
        let tall = horizon.size.y * theirs.px;
        let ground = Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - tall), rect.max);
        horizon.tile(painter, ground, theirs.px, false);
    }
    text_in(
        ui,
        theirs,
        rect.min + vec2(14.0, 14.0),
        egui::Align2::LEFT_TOP,
        "Gremlist",
        1.3,
        theirs.palette.sky_ink,
    );
    if let (Some(sheet), Some(_)) = (&theirs.critter, &theirs.horizon) {
        let floor = rect.bottom() - 4.0;
        walker(theirs, sheet, true).paint(painter, floor, rect.left(), rect.right(), time);
    }
}

fn preview_lines(painter: &Painter, theirs: &Dress, rect: Rect) {
    let palette = &theirs.palette;
    let line = |x: f32, y: f32, wide: f32, color: Color32| {
        let bar = Rect::from_min_size(rect.min + vec2(x, y), vec2(wide, 4.0));
        painter.rect_filled(bar, 2, color);
    };
    let ink = palette.panel_ink.gamma_multiply(0.45);
    for (y, wide) in [(60.0, 44.0), (76.0, 36.0), (92.0, 48.0)] {
        line(22.0, y, wide, ink);
    }
    line(22.0, rect.height() - 32.0, 48.0, palette.accent);
    for (y, wide) in [(64.0, 96.0), (88.0, 128.0), (112.0, 74.0), (136.0, 112.0)] {
        let square = Rect::from_min_size(rect.min + vec2(100.0, y - 3.0), vec2(10.0, 10.0));
        smooth::tick(
            painter,
            square,
            false,
            palette.accent,
            palette.panel_ink,
            1.0,
        );
        line(118.0, y, wide, ink);
    }
}

fn preview_timer(painter: &Painter, theirs: &Dress, body: Rect, time: f64) {
    let Some(timer) = &theirs.timer else {
        let track = theirs.palette.ink.gamma_multiply(0.12);
        smooth::ring(
            painter,
            body.center(),
            70.0,
            0.35,
            track,
            theirs.palette.accent,
        );
        painter.text(
            body.center(),
            egui::Align2::CENTER_CENTER,
            "16:15",
            theirs.font(1.8),
            theirs.palette.ink,
        );
        return;
    };
    let size = timer.size * theirs.px;
    let frame = (time * 1.5) as u32 % timer.frames;
    timer.paint(
        painter,
        frame,
        body.center() - size / 2.0,
        theirs.px,
        false,
        Color32::WHITE,
    );
}

fn preview_tasks(ui: &Ui, painter: &Painter, theirs: &Dress, body: Rect) {
    let px = crate::widgets::small_px(theirs, ui);
    let tick = theirs.tick_size(px);
    let line = tick.y.max(theirs.font(1.0).size * 1.3) + 5.0;
    let texts = if theirs.smooth {
        ["Reply to Sam", "Book tickets"]
    } else {
        ["Feed the gremlin", "Do the thing"]
    };
    for (i, (text, done)) in texts.into_iter().zip([true, false]).enumerate() {
        let at = body.min + vec2(0.0, i as f32 * line);
        let frame = if done { theirs.tick_frames() - 1 } else { 0 };
        theirs.paint_tick(painter, frame, at, px, theirs.palette.ink, 255);
        let color = if done {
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

fn walker<'a>(dress: &'a Dress, sheet: &'a Sheet, slow: bool) -> Walker<'a> {
    Walker {
        sheet,
        spec: &dress.critter_spec,
        seed: 5,
        px: dress.px,
        speed: dress.speed() * if slow { 0.8 } else { 1.0 },
        cheering: false,
        tint: Color32::WHITE,
    }
}

fn gallery(ui: &mut Ui, world: &mut World, dress: &Dress, look: &mut Look) {
    let ink = dress.palette.panel_ink;
    ui.add_space(4.0);
    let mut all: Vec<_> = world
        .skins
        .themes
        .iter()
        .map(|t| (t.id.clone(), t.spec.name.clone(), t.spec.unlock))
        .collect();
    all.sort_by_key(|(_, _, unlock)| *unlock);
    let wide = 104.0;
    let columns = ((ui.available_width() + 6.0) / (wide + 6.0))
        .floor()
        .max(1.0) as usize;
    egui::Grid::new("gallery")
        .spacing(vec2(6.0, 6.0))
        .show(ui, |ui| {
            for (i, (id, name, unlock)) in all.iter().enumerate() {
                let open = *unlock <= world.data.best;
                let missing = unlock.saturating_sub(world.data.finished());
                let small = Look {
                    pixel: 1,
                    strength: if open { 1.0 } else { 0.0 },
                    light: if open { 0.0 } else { -0.78 },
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
                gallery_card(ui.painter(), dress, rect, strength, chosen);
                thumbnail(ui.painter(), &theirs, rect);
                let caption = if open {
                    name.clone()
                } else {
                    format!("Finish {missing} more")
                };
                let words = one_line(ui, &caption, dress.font(0.85), ink, wide - 8.0);
                let at = egui::pos2(
                    rect.center().x - words.size().x / 2.0,
                    rect.bottom() - words.size().y - 4.0,
                );
                ui.painter().galley(at, words, ink);
                if !open {
                    let tip = format!("Finish {missing} more tasks to win this look");
                    response.on_hover_text(tip);
                } else if response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    let weird = weird_for(world, &look.theme, id, look.weird);
                    *look = Look {
                        theme: id.clone(),
                        weird,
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

fn weird_for(world: &World, from: &str, to: &str, weird: u8) -> u8 {
    let smooth = |id: &str| world.skins.theme(id).spec.smooth;
    match (smooth(from), smooth(to)) {
        (_, true) => Look::of(to).weird.min(weird),
        (true, false) if weird == 0 => Look::of(to).weird,
        _ => weird,
    }
}

fn gallery_card(painter: &Painter, dress: &Dress, rect: Rect, strength: f32, chosen: bool) {
    let ink = dress.palette.panel_ink;
    if !dress.smooth {
        dress.block(painter, rect, 2.0, ink.gamma_multiply(strength));
        return;
    }
    painter.rect_filled(rect, smooth::SOFT, ink.gamma_multiply(strength * 0.5));
    if chosen {
        let edge = egui::Stroke::new(2.0, dress.palette.accent);
        painter.rect_stroke(rect, smooth::SOFT, edge, egui::StrokeKind::Inside);
    }
}

fn thumbnail(painter: &Painter, theirs: &Dress, card: Rect) {
    let area = Rect::from_center_size(card.center_top() + vec2(0.0, 54.0), vec2(72.0, 58.0));
    let paper = theirs.snapped(area);
    let paper = paper.translate(vec2(((area.width() - paper.width()) / 2.0).round(), 0.0));
    if theirs.frame.is_none() {
        let palette = &theirs.palette;
        smooth::thumbnail(painter, paper, &theirs.card(), palette.ink, palette.accent);
        return;
    }
    theirs.paint_note(painter, paper, 0.0);
    if let Some(sheet) = &theirs.critter {
        let still = Walker {
            speed: 0.0,
            ..walker(theirs, sheet, false)
        };
        let (from, to) = (paper.left() + 10.0, paper.right() - 10.0);
        still.paint(painter, paper.top(), from, to, 0.0);
    }
}

fn mixing(ui: &mut Ui, world: &World, dress: &Dress, look: &mut Look, target: Target) {
    let ink = dress.palette.panel_ink;
    ui.add_space(8.0);
    label(ui, dress, "Mix parts from other looks", 1.1, ink);
    let themes: Vec<_> = world
        .skins
        .open_themes()
        .map(|t| (t.id.clone(), t.spec.name.clone()))
        .collect();
    let fonts: Vec<_> = FONTS
        .iter()
        .map(|f| (f.0.to_owned(), f.1.to_owned()))
        .collect();
    let spec = &world.skins.theme(&look.theme).spec;
    let (theme, font) = (look.theme.clone(), spec.font.clone());
    let before = (look.critter.clone(), look.drift.clone());
    let creatures = offering(
        world,
        &themes,
        Part::Critter,
        "None",
        &theme,
        &mut look.critter,
    );
    pick(ui, dress, "Creature", &creatures, &theme, &mut look.critter);
    let ticks = offering(
        world,
        &themes,
        Part::Tick,
        "Ordinary",
        &theme,
        &mut look.tick,
    );
    pick(ui, dress, "Tick boxes", &ticks, &theme, &mut look.tick);
    let bits = offering(world, &themes, Part::Drift, "None", &theme, &mut look.drift);
    pick(
        ui,
        dress,
        "Things floating by",
        &bits,
        &theme,
        &mut look.drift,
    );
    if target == Target::Board {
        let scenes = offering(world, &themes, Part::Sky, "None", &theme, &mut look.scene);
        pick(ui, dress, "Scenery", &scenes, &theme, &mut look.scene);
    }
    pick(ui, dress, "Lettering", &fonts, &font, &mut look.font);
    let has = |id: &Option<String>, part: Part| {
        id.as_ref()
            .is_some_and(|id| world.skins.theme(id).art.contains_key(&part))
    };
    let came_alive = (look.critter != before.0 && has(&look.critter, Part::Critter))
        || (look.drift != before.1 && has(&look.drift, Part::Drift));
    if came_alive && spec_is_smooth(world, &theme) && look.weird == 0 {
        look.weird = Look::of("plain").weird;
    }
}

fn offering(
    world: &World,
    all: &[(String, String)],
    part: Part,
    bare_name: &str,
    usual: &str,
    choice: &mut Option<String>,
) -> Vec<(String, String)> {
    let has = |id: &str| world.skins.theme(id).art.contains_key(&part);
    let bare = all.iter().map(|(id, _)| id.as_str()).find(|id| !has(id));
    let none = if has(usual) { bare } else { Some(usual) };
    if choice.as_deref().is_some_and(|id| !has(id)) {
        *choice = none.filter(|id| *id != usual).map(str::to_owned);
    }
    none.map(|id| (id.to_owned(), bare_name.to_owned()))
        .into_iter()
        .chain(all.iter().filter(|(id, _)| has(id)).cloned())
        .collect()
}

fn spec_is_smooth(world: &World, theme: &str) -> bool {
    world.skins.theme(theme).spec.smooth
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
            Icon::Next,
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

fn sliders(ui: &mut Ui, dress: &Dress, look: &mut Look, pixels: bool, accent: Color32) {
    let ink = dress.palette.panel_ink;
    ui.add_space(8.0);
    label(ui, dress, "Size, movement and colour", 1.1, ink);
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
                "Text size",
                egui::Slider::new(&mut look.text, 0.7..=1.8)
                    .step_by(0.1)
                    .custom_formatter(share),
            );
            row(
                ui,
                "Movement",
                egui::Slider::new(&mut look.weird, 0..=3).custom_formatter(|v, _| {
                    ["Still", "Calm", "Lively", "Unhinged"][v.clamp(0.0, 3.0) as usize].into()
                }),
            );
            label(ui, dress, "Change colours", 0.95, ink);
            rainbow(ui, look, accent, ink);
            ui.end_row();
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
            if pixels {
                label(ui, dress, "Pixel size", 0.95, ink);
                ui.add(egui::Slider::new(&mut look.pixel, 2..=5));
                ui.end_row();
            }
        });
}

fn rainbow(ui: &mut Ui, look: &mut Look, accent: Color32, ink: Color32) {
    let (rect, response) = ui.allocate_exact_size(vec2(200.0, 20.0), egui::Sense::click_and_drag());
    let wide = rect.width() / 36.0;
    if let Some(at) = response.interact_pointer_pos() {
        look.hue = ((at.x - rect.left()) / wide).clamp(0.0, 35.0) as i32 * 10;
    }
    for i in 0..36 {
        let hue = i * 10;
        let color = shift(
            accent,
            &Look {
                hue,
                ..look.clone()
            },
        );
        let left = rect.left() + i as f32 * wide;
        let chosen = look.hue / 10 == i;
        let part =
            Rect::from_x_y_ranges(left..=left + wide, rect.shrink2(vec2(0.0, 5.0)).y_range());
        ui.painter().rect_filled(part, 0, color);
        if chosen {
            let edge = egui::Stroke::new(2.0, ink);
            let mark = part.expand2(vec2(2.0, 4.0));
            ui.painter()
                .rect(mark, 2, color, edge, egui::StrokeKind::Inside);
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
}

fn wardrobe(ui: &mut Ui, world: &mut World, dress: &Dress, look: &mut Look) {
    let ink = dress.palette.panel_ink;
    let soft = dress.palette.panel.lerp_to_gamma(ink, 0.12);
    ui.add_space(8.0);
    label(ui, dress, "Your saved looks", 1.1, ink);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut world.look_name)
                .hint_text("Name this look")
                .desired_width(200.0),
        );
        let name = world.look_name.trim().to_owned();
        if chip(ui, dress, Some(Icon::Plus), "Save", soft) && !name.is_empty() {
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
                    "Delete this saved look",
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
