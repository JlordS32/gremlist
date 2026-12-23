use eframe::egui::{
    self, Color32, CursorIcon, FontId, Galley, Id, Key, Modifiers, Pos2, Rect, Sense, Stroke, Ui,
    pos2,
    text::{LayoutJob, TextFormat},
    vec2,
};
use std::sync::Arc;

use crate::{
    marks::{BOLD, ITALIC, Marks, STRIKE, UNDER},
    skin::Dress,
    widgets::{icon_size, small_px},
    world::{Win, World, Writing, now},
};

const STYLES: [(u8, &str, &str, Key); 4] = [
    (BOLD, "B", "Bold (Ctrl+B)", Key::B),
    (ITALIC, "I", "Italic (Ctrl+I)", Key::I),
    (UNDER, "U", "Underline (Ctrl+U)", Key::U),
    (STRIKE, "S", "Strikethrough (Ctrl+T)", Key::T),
];

fn format(dress: &Dress, style: u8, scale: f32, color: Color32) -> TextFormat {
    let font: FontId = Some(style & BOLD)
        .filter(|bold| *bold != 0)
        .and_then(|_| dress.bold_font(scale))
        .unwrap_or_else(|| dress.font(scale));
    let line = Stroke::new(if dress.smooth { 1.0 } else { 2.0 }, color);
    let when = |on: u8| if style & on != 0 { line } else { Stroke::NONE };
    TextFormat {
        font_id: font,
        color,
        italics: style & ITALIC != 0,
        underline: when(UNDER),
        strikethrough: when(STRIKE),
        ..TextFormat::default()
    }
}

pub struct Words<'a> {
    pub dress: &'a Dress,
    pub color: Color32,
    pub struck: bool,
    pub wide: f32,
}

impl Words<'_> {
    pub fn lay_out(&self, ui: &Ui, text: &str, marks: &Marks) -> Arc<Galley> {
        self.galley(ui, text, marks, |_| self.color)
    }

    fn galley(
        &self,
        ui: &Ui,
        text: &str,
        marks: &Marks,
        color: impl Fn(u8) -> Color32,
    ) -> Arc<Galley> {
        let extra = if self.struck { STRIKE } else { 0 };
        let look = |style| format(self.dress, style | extra, 1.0, color(style));
        let mut job = if text.is_empty() {
            LayoutJob::single_section(String::new(), look(0))
        } else {
            let mut job = LayoutJob::default();
            for (range, style) in marks.runs(text) {
                job.append(&text[range], 0.0, look(style));
            }
            job
        };
        job.wrap.max_width = self.wide;
        ui.fonts_mut(|f| f.layout_job(job))
    }

    pub fn thicken(&self, ui: &Ui, text: &str, marks: &Marks, at: Pos2, clip: Rect) {
        if marks.is_empty() || self.dress.bold_font(1.0).is_some() {
            return;
        }
        let only_bold = |style| {
            if style & BOLD != 0 {
                self.color
            } else {
                Color32::TRANSPARENT
            }
        };
        let galley = self.galley(ui, text, marks, only_bold);
        ui.painter()
            .with_clip_rect(clip.intersect(ui.clip_rect()))
            .galley(at + vec2(1.0, 0.0), galley, self.color);
    }
}

pub fn note_cursor(
    world: &mut World,
    win: Win,
    id: Id,
    task: Option<u64>,
    range: Option<egui::text::CCursorRange>,
) {
    let Some(range) = range else {
        return;
    };
    let chosen = range.as_sorted_char_range();
    let live = world.live(win);
    live.pen
        .take_if(|(at, spot, _)| *at != id || *spot != chosen.start.0 || !range.is_empty());
    live.writing = Some(Writing {
        id,
        task,
        from: chosen.start.0,
        to: chosen.end.0,
    });
}

pub fn pen(world: &World, win: Win, id: Id) -> Option<u8> {
    let (at, _, style) = world.live.get(&win)?.pen?;
    (at == id).then_some(style)
}

fn current(world: &World, win: Win, writing: &Writing) -> u8 {
    let Some(live) = world.live.get(&win) else {
        return 0;
    };
    let marks = match writing.task {
        Some(task) => world.data.task(task).map(|t| &t.marks),
        None => Some(&live.draft_marks),
    };
    let Some(marks) = marks else {
        return 0;
    };
    if writing.from == writing.to {
        pen(world, win, writing.id).unwrap_or_else(|| marks.at_cursor(writing.from))
    } else {
        marks.shared(writing.from..writing.to)
    }
}

fn toggle(world: &mut World, win: Win, writing: &Writing, style: u8) {
    if writing.from == writing.to {
        let next = current(world, win, writing) ^ style;
        world.live(win).pen = Some((writing.id, writing.from, next));
        return;
    }
    let change = |text: &str, marks: &mut Marks| {
        let len = text.chars().count();
        let range = writing.from.min(len)..writing.to.min(len);
        *marks = marks.toggle(len, range, style);
    };
    match writing.task {
        Some(task) => {
            if let Some(task) = world.data.task_mut(task) {
                change(&task.text, &mut task.marks);
            }
        }
        None => {
            let live = world.live(win);
            change(&live.draft, &mut live.draft_marks);
        }
    }
}

pub fn switch_kind(world: &mut World, note: u64, writing: &Writing) {
    let win = Win::Note(note);
    let spot = writing.from;
    let focus = match writing.task {
        Some(task) if world.data.task(task).is_some_and(|t| t.plain) => {
            world
                .data
                .into_tasks(note, task, spot..writing.to.max(spot), now())
        }
        Some(task) => world.data.into_text(note, task, spot),
        None => {
            let live = world.live(win);
            let text = std::mem::take(&mut live.draft);
            let marks = std::mem::take(&mut live.draft_marks);
            let line = crate::model::Line {
                text,
                marks,
                plain: false,
            };
            world
                .data
                .add_line(note, None, line, now())
                .and_then(|task| world.data.into_text(note, task, spot))
        }
    };
    let live = world.live(win);
    live.focus = focus;
    live.writing = None;
    live.pen = None;
}

pub fn start_writing(world: &mut World, note: u64) {
    let start = Writing {
        id: Id::NULL,
        task: None,
        from: 0,
        to: 0,
    };
    switch_kind(world, note, &start);
}

pub fn let_go(ui: &Ui) {
    ui.options_mut(|o| {
        o.input_options.surrender_focus_on = egui::SurrenderFocusOn::default();
    });
}

fn active(ui: &Ui, world: &World, win: Win) -> Option<Writing> {
    let writing = world.live.get(&win)?.writing.clone()?;
    ui.memory(|m| m.has_focus(writing.id)).then_some(writing)
}

pub fn keys(ui: &Ui, world: &mut World, win: Win) {
    let Some(writing) = active(ui, world, win) else {
        world.live(win).writing = None;
        return;
    };
    if let Win::Note(note) = win
        && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::L))
    {
        switch_kind(world, note, &writing);
        return;
    }
    for (style, _, _, key) in STYLES {
        if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, key)) {
            toggle(world, win, &writing, style);
        }
    }
}

pub fn hold_focus(ui: &Ui, world: &World, win: Win) {
    let bar = world.live.get(&win).and_then(|live| live.bar);
    let over = ui
        .input(|i| i.pointer.interact_pos())
        .is_some_and(|spot| bar.is_some_and(|bar| bar.contains(spot)));
    if over {
        ui.options_mut(|o| {
            o.input_options.surrender_focus_on = egui::SurrenderFocusOn::Never;
        });
    }
}

pub fn bar_height(ui: &Ui, world: &mut World, win: Win, dress: &Dress) -> f32 {
    let shown = active(ui, world, win).is_some() && ui.input(|i| i.focused);
    if shown {
        icon_size(ui, dress) + 8.0
    } else {
        world.live(win).bar = None;
        0.0
    }
}

pub fn bar(ui: &Ui, world: &mut World, note: u64, dress: &Dress, area: Rect) {
    let win = Win::Note(note);
    world.live(win).bar = Some(area);
    let Some(writing) = active(ui, world, win) else {
        return;
    };
    let ink = dress.palette.ink;
    let px = small_px(dress, ui);
    let step = icon_size(ui, dress);
    ui.painter().rect_filled(
        Rect::from_min_size(area.min, vec2(area.width(), 1.0)),
        0.0,
        ink.gamma_multiply(0.2),
    );
    let style_now = current(world, win, &writing);
    let press = |slot: usize, name: &str, tip: &str, lit: bool| {
        let left = area.left() + slot as f32 * (step + 4.0);
        let rect = Rect::from_min_size(
            pos2(left, area.bottom() - step - 1.0),
            egui::Vec2::splat(step),
        );
        let response = ui
            .interact(rect, Id::unique(("style", note, slot)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, true, lit, name.to_owned())
        });
        let shade = match (lit, response.hovered()) {
            (true, _) => 0.24,
            (_, true) => 0.12,
            _ => 0.0,
        };
        if shade > 0.0 {
            dress.block(ui.painter(), rect, px, ink.gamma_multiply(shade));
        }
        (rect, response.on_hover_text(tip).clicked())
    };
    for (slot, (style, letter, tip, _)) in STYLES.into_iter().enumerate() {
        let (rect, clicked) = press(slot, tip, tip, style_now & style != 0);
        let marks = Marks::default().toggle(1, 0..1, style);
        let words = Words {
            dress,
            color: ink,
            struck: false,
            wide: f32::INFINITY,
        };
        let galley = words.lay_out(ui, letter, &marks);
        let at = rect.center() - galley.size() / 2.0;
        ui.painter().galley(at, galley, ink);
        words.thicken(ui, letter, &marks, at, rect);
        if clicked {
            toggle(world, win, &writing, style);
        }
    }
    let ticked = writing
        .task
        .is_none_or(|t| world.data.task(t).is_some_and(|t| !t.plain));
    let tip = "Tick box or plain text (Ctrl+Shift+L)";
    let (rect, clicked) = press(STYLES.len(), tip, tip, ticked);
    let tick = dress.tick_size(px);
    dress.paint_tick(ui.painter(), 0, rect.center() - tick / 2.0, px, ink, 255);
    if clicked {
        switch_kind(world, note, &writing);
    }
}
