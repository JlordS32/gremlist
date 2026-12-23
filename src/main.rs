#![cfg_attr(windows, windows_subsystem = "windows")]

mod alive;
mod app;
mod board;
mod dressup;
mod marks;
mod model;
mod note;
mod platform;
mod rows;
mod skin;
mod smooth;
mod stats;
mod store;
mod styling;
mod theme;
mod timer;
mod widgets;
mod world;

use std::sync::Arc;

use eframe::egui::{IconData, ViewportBuilder};

use crate::{
    app::App,
    store::{Opened, Store},
    world::World,
};

fn main() {
    if let Err(why) = run() {
        platform::tell(&format!("Gremlist could not start.\n\n{why}"));
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let Opened::Ready(store) = Store::open()? else {
        return Ok(());
    };
    let quiet = std::env::args().any(|arg| arg == "--quiet");
    let world = World::new(store, quiet)?;
    let picture = image::load_from_memory(include_bytes!("../art/icon.png"))?.to_rgba8();
    let icon = Arc::new(IconData {
        width: picture.width(),
        height: picture.height(),
        rgba: picture.into_raw(),
    });
    let mut options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Gremlist")
            .with_visible(false)
            .with_taskbar(false)
            .with_decorations(false)
            .with_transparent(true)
            .with_position([-30_000.0, -30_000.0])
            .with_inner_size([1.0, 1.0]),
        system_font_fallback: true,
        ..Default::default()
    };
    options.glow_options.vsync = false;
    eframe::run_native(
        "Gremlist",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
            skin::install_fonts(&cc.egui_ctx);
            Ok(Box::new(App::new(world, icon)))
        }),
    )?;
    Ok(())
}
