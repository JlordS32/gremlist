use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use eframe::egui::{
    self, Context, IconData, Pos2, UserAttentionType, ViewportBuilder, ViewportCommand,
    WindowLevel, vec2,
};

use crate::{
    board,
    model::Place,
    note, platform, timer,
    world::{Win, World},
};

pub struct App {
    world: Arc<Mutex<World>>,
    icon: Arc<IconData>,
    last_save: f64,
}

fn lock(world: &Mutex<World>) -> MutexGuard<'_, World> {
    world
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl App {
    pub fn new(world: World, icon: Arc<IconData>) -> Self {
        Self {
            world: Arc::new(Mutex::new(world)),
            icon,
            last_save: 0.0,
        }
    }

    fn builder(&self, world: &mut World, win: Win, ctx: &Context) -> ViewportBuilder {
        let place = world.place(win).copied().unwrap_or_default();
        let look = world.look(win).clone();
        let title = match win {
            Win::Board => "Gremlist".into(),
            Win::Pomodoro => "Gremlist pomodoro".into(),
            Win::Note(id) => world.data.note(id).map_or(String::new(), |n| n.name()),
        };
        let smallest = if win == Win::Board {
            vec2(640.0, 440.0)
        } else {
            world.skins.dress(ctx, &look).smallest()
        };
        let live = world.live(win);
        if !live.shown {
            live.shown = true;
            live.start = on_screen(place);
        }
        let start = live.start;
        let mut builder = ViewportBuilder::default()
            .with_title(title)
            .with_icon(self.icon.clone())
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true)
            .with_taskbar(win == Win::Board)
            .with_inner_size(start.size)
            .with_min_inner_size(smallest)
            .with_window_level(if place.on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            });
        if let Some([x, y]) = start.pos {
            builder = builder.with_position(Pos2::new(x, y));
        }
        builder
    }
}

fn on_screen(mut place: Place) -> Place {
    if let (Some(pos), Some(scale)) = (&mut place.pos, platform::scale())
        && place.scale > 0.0
    {
        *pos = pos.map(|v| v * place.scale / scale);
    }
    if let (Some([x, y]), Some([left, top, wide, tall])) = (place.pos, platform::screen()) {
        place.pos = Some([
            x.clamp(left - place.size[0] + 80.0, (left + wide - 80.0).max(left)),
            y.clamp(top, (top + tall - 80.0).max(top)),
        ]);
    }
    place
}

fn show(ui: &mut egui::Ui, world: &Mutex<World>, win: Win) {
    let mut world = lock(world);
    let ctx = ui.ctx().clone();
    if !std::mem::replace(&mut world.live(win).frameless, true) {
        platform::remove_frames();
    }
    let before = world.windows();
    let looks = (world.data.board_look.clone(), world.lost.is_some());
    let (rect, minimized, close) = ctx.input(|i| {
        let info = i.viewport();
        (
            info.outer_rect,
            info.minimized == Some(true),
            info.close_requested(),
        )
    });
    if let (Some(rect), false, Some(place)) = (rect, minimized, world.place(win)) {
        place.pos = Some([rect.min.x, rect.min.y]);
        place.size = [rect.width(), rect.height()];
        place.scale = ctx.pixels_per_point();
    }
    match win {
        Win::Board => board::show(ui, &mut world),
        Win::Pomodoro => timer::show(ui, &mut world),
        Win::Note(id) => note::show(ui, &mut world, id),
    }
    if close {
        world.close(win);
    }
    let changed = before != world.windows()
        || world.raise.is_some()
        || world.quit
        || looks != (world.data.board_look.clone(), world.lost.is_some());
    if changed {
        ctx.request_repaint_of(egui::ViewportId::ROOT);
        for other in world.windows() {
            ctx.request_repaint_of(other.viewport());
        }
    } else if ctx
        .input(|i| i.pointer.any_down() || i.pointer.any_released() || !i.events.is_empty())
    {
        for other in world.windows() {
            if other != win {
                ctx.request_repaint_after_for(Duration::from_millis(30), other.viewport());
            }
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        ctx.send_viewport_cmd_to(
            egui::ViewportId::ROOT,
            ViewportCommand::RequestPaintWhileHidden,
        );
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let shared = self.world.clone();
        if ctx.input(|i| i.viewport().visible()) != Some(false) {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        let mut world = lock(&shared);
        if world.store.asked_to_show() {
            world.open(Win::Board);
        }
        if world.run_pomodoro() {
            world.live(Win::Pomodoro).cheer = Some((ctx.input(|i| i.time) + 6.0, "Ding!".into()));
            world.raise = Some(Win::Pomodoro);
        }
        let open = world.windows();
        let away: Vec<_> = world
            .live
            .keys()
            .filter(|win| !open.contains(win))
            .copied()
            .collect();
        for win in away {
            world.keep_draft(win);
            world.live.remove(&win);
        }
        let nothing_left = open.is_empty() && world.data.pomodoro.ends.is_none();
        if world.quit || nothing_left {
            for win in &open {
                world.keep_draft(*win);
            }
            if world.save_if_changed() || world.quit_failed {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else {
                world.quit = false;
                world.quit_failed = true;
                world.open(Win::Board);
                ctx.request_repaint();
            }
            return;
        }
        for win in open {
            let builder = self.builder(&mut world, win, &ctx);
            let shared = self.world.clone();
            ctx.show_viewport_deferred(win.viewport(), builder, move |ui, _| {
                show(ui, &shared, win);
            });
        }
        if let Some(win) = world.raise.take() {
            let id = win.viewport();
            ctx.send_viewport_cmd_to(id, ViewportCommand::Minimized(false));
            if win == Win::Pomodoro {
                let please =
                    ViewportCommand::RequestUserAttention(UserAttentionType::Informational);
                ctx.send_viewport_cmd_to(id, please);
            } else {
                ctx.send_viewport_cmd_to(id, ViewportCommand::Focus);
            }
            ctx.request_repaint_of(id);
        }
        let time = ctx.input(|i| i.time);
        if time - self.last_save > 1.0 {
            self.last_save = time;
            world.save_if_changed();
        }
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        lock(&self.world).save_if_changed();
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }
}
