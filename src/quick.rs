use eframe::egui::{self, Id, Key, Modifiers, Rect, TextEdit, Ui, pos2, vec2};

use crate::{
    details,
    marks::Marks,
    rows::Ink,
    smooth, when,
    widgets::{Icon, drag_window, icon_at, icon_size, label, wear},
    world::{INBOX, Win, World, now},
};

pub fn show(ui: &mut Ui, world: &mut World) {
    let win = Win::Quick;
    let look = world.data.board_look.clone();
    let dress = world.skins.dress(ui.ctx(), &look);
    let palette = dress.palette;
    let ink = Ink {
        text: palette.panel_ink,
        faint: palette.panel.lerp_to_gamma(palette.panel_ink, 0.6),
        back: palette.panel,
    };
    let area = ui.max_rect();
    drag_window(ui, area, "drag");
    dress.block(ui.painter(), area, dress.px, palette.panel);
    if dress.smooth {
        smooth::outline(ui.painter(), area, smooth::SOFT, palette.line);
    } else {
        let line = Rect::from_min_size(
            area.min + vec2(dress.px, 0.0),
            vec2(area.width() - 2.0 * dress.px, dress.px),
        );
        ui.painter().rect_filled(line, 0.0, palette.accent);
    }
    let step = icon_size(ui, &dress);
    let close = pos2(
        area.right() - 10.0 - step / 2.0,
        area.top() + 12.0 + step / 2.0,
    );
    let mut leave = icon_at(ui, &dress, Icon::Close, close, ink.text, "Close (Esc)").clicked();
    if leave || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        world.live(win).draft.clear();
        leave = true;
    }
    if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
        world.quick_note = next_note(world);
    }

    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area.shrink2(vec2(18.0, 14.0))));
    wear(&mut inside, &dress, ink.text, ink.back);
    let ui = &mut inside;
    let live = world.live(win);
    let field = ui.add(
        TextEdit::singleline(&mut live.draft)
            .id(Id::unique("quick"))
            .lock_focus(true)
            .font(dress.font(1.25))
            .hint_text(
                egui::RichText::new("What needs doing?")
                    .font(dress.font(1.25))
                    .color(ink.faint),
            )
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .desired_width(area.width() - 36.0 - step - 8.0),
    );
    if std::mem::take(&mut live.focus_draft) {
        field.request_focus();
    }
    let text = live.draft.clone();
    let (_, plan) = when::read(&text, when::local(now()));
    ui.add_space(4.0);
    if plan.is_empty() || live.literal {
        let hint = "Try: send invoice friday 3pm";
        label(ui, &dress, hint, 0.85, ink.faint);
    } else if details::heard(ui, &dress, &plan, &ink, area.width() - 36.0) {
        live.literal = true;
        field.request_focus();
    }
    let place = world
        .quick_note
        .and_then(|id| world.data.note(id))
        .map_or(INBOX.to_owned(), |note| note.name());
    let words = format!("Enter adds it to {place}. Tab picks another note.");
    let galley =
        crate::widgets::one_line(ui, &words, dress.font(0.8), ink.faint, area.width() - 36.0);
    let at = pos2(area.left() + 18.0, area.bottom() - 10.0 - galley.size().y);
    ui.painter().galley(at, galley, ink.faint);

    if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        let live = world.live(win);
        let text = std::mem::take(&mut live.draft);
        let more = ui.input(|i| i.modifiers.shift);
        let note = world.quick_note;
        world.add_lines(win, note, &text, &Marks::default());
        if more {
            field.request_focus();
        } else {
            leave = true;
        }
    }
    if leave {
        world.close(win);
    }
}

fn next_note(world: &World) -> Option<u64> {
    let choices: Vec<u64> = world
        .data
        .notes
        .iter()
        .filter(|n| n.title.trim() != INBOX)
        .map(|n| n.id)
        .collect();
    match world.quick_note {
        None => choices.first().copied(),
        Some(now) => {
            let at = choices.iter().position(|id| *id == now)?;
            choices.get(at + 1).copied()
        }
    }
}
