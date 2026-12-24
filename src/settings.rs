use eframe::egui::{self, Ui};

use crate::{
    platform,
    rows::Ink,
    skin::Dress,
    widgets::{label, pill, tick_box},
    world::World,
};
use eframe::egui::{Color32, Rect, Sense, vec2};

pub fn show(ui: &mut Ui, world: &mut World, dress: &Dress) {
    let palette = &dress.palette;
    let ink = Ink {
        text: palette.panel_ink,
        faint: palette.panel.lerp_to_gamma(palette.panel_ink, 0.7),
        back: palette.panel,
    };
    let small = |ui: &mut Ui, text: &str| {
        label(ui, dress, text, 0.85, ink.faint);
        ui.add_space(8.0);
    };
    egui::ScrollArea::vertical()
        .id_salt("settings")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width() - 10.0);
            label(ui, dress, "Settings", 1.4, ink.text);
            let part = |ui: &mut Ui, name: &str| {
                ui.add_space(8.0);
                label(ui, dress, name, 1.1, ink.text);
                ui.add_space(2.0);
            };
            let toggle = |ui: &mut Ui, on: &mut bool, name: &str| {
                tick_box(ui, dress, &ink, on, name);
            };

            part(ui, "Starting and stopping");
            let mut on = world.starts_with_pc;
            toggle(ui, &mut on, "Start with Windows");
            if on != world.starts_with_pc {
                platform::start_with_pc(on);
                world.starts_with_pc = platform::starts_with_pc();
            }
            toggle(
                ui,
                &mut world.data.settings.stay,
                "Keep running when every window is closed",
            );
            small(
                ui,
                "Reminders need this. Gremlist waits by the clock, bottom right.",
            );
            if pill(ui, dress, &ink, None, "Quit Gremlist", false) {
                world.quit = true;
            }

            part(ui, "Add a task from any program");
            let words = if world.shortcut_taken {
                "Another program already uses this shortcut. Pick a different one."
            } else {
                "Press these keys, type the task, press Enter."
            };
            label(ui, dress, words, 0.85, ink.faint);
            ui.horizontal_wrapped(|ui| {
                for (name, ..) in platform::SHORTCUTS {
                    let lit = world.data.settings.shortcut == name;
                    if pill(ui, dress, &ink, None, name, lit) {
                        world.data.settings.shortcut = name.into();
                    }
                }
            });

            part(ui, "Notes and reminders");
            let settings = &mut world.data.settings;
            toggle(ui, &mut settings.sound, "Reminders make a sound");
            toggle(
                ui,
                &mut settings.morning,
                "Open the Today note each morning",
            );
            toggle(
                ui,
                &mut settings.wild,
                "Notes look neglected when you ignore them",
            );
            small(
                ui,
                "After 3 days ordinary looks fade, and pixel looks grow moss and teeth.",
            );

            part(ui, "Windows Sticky Notes");
            label(
                ui,
                dress,
                "Copies them into Gremlist, one note each. The old ones stay as they are.",
                0.85,
                ink.faint,
            );
            ui.horizontal_wrapped(|ui| {
                for (name, as_tasks) in [("Copy as tasks", true), ("Copy as plain text", false)] {
                    if pill(ui, dress, &ink, None, name, false) {
                        let time = ui.input(|i| i.time);
                        world.bring_sticky_notes(as_tasks, time);
                    }
                }
            });
            if let Some(words) = &world.brought {
                label(ui, dress, words, 0.95, ink.text);
            }

            part(ui, "New versions");
            toggle(
                ui,
                &mut world.data.settings.newer,
                "Tell me when a new version is out",
            );
            small(
                ui,
                "Asks GitHub once a day. Nothing about you or your tasks is sent.",
            );

            part(ui, "Phone");
            phone(ui, world, dress, &ink);
            ui.add_space(30.0);
        });
}

fn phone(ui: &mut Ui, world: &mut World, dress: &Dress, ink: &Ink) {
    let on = &mut world.data.settings.phone;
    tick_box(ui, dress, ink, on, "Show my tasks on my phone");
    if !*on {
        label(
            ui,
            dress,
            "Opens a page on your home Wi-Fi where you can see, tick and add tasks. Nothing goes to the internet.",
            0.85,
            ink.faint,
        );
        ui.add_space(8.0);
        return;
    }
    let Some(address) = world.phone.address.clone() else {
        let words = if world.phone.no_network {
            "This PC is not on a network."
        } else {
            "Starting. If no code shows up here in a few seconds, turn it off and on again."
        };
        label(ui, dress, words, 0.85, ink.faint);
        ui.add_space(8.0);
        return;
    };
    ui.add_space(4.0);
    code(ui, &address);
    ui.add_space(4.0);
    label(
        ui,
        dress,
        "Scan this with your phone's camera.",
        1.0,
        ink.text,
    );
    label(
        ui,
        dress,
        "Your phone must be on the same Wi-Fi and this PC must be on. If Windows asks, allow private networks. Anyone with this code who is on your Wi-Fi can see and change your tasks, so keep it to yourself.",
        0.85,
        ink.faint,
    );
    ui.horizontal_wrapped(|ui| {
        if pill(ui, dress, ink, None, "Copy the address", false) {
            ui.ctx().copy_text(address);
        }
        if pill(ui, dress, ink, None, "Make a new code", false) {
            world.data.settings.phone_key.clear();
        }
    });
    label(
        ui,
        dress,
        "A new code locks out every phone that used the old one.",
        0.85,
        ink.faint,
    );
    ui.add_space(8.0);
}

fn code(ui: &mut Ui, address: &str) {
    let Ok(code) = qrcodegen::QrCode::encode_text(address, qrcodegen::QrCodeEcc::Medium) else {
        return;
    };
    let square = 5.0;
    let edge = 4;
    let side = (code.size() + edge * 2) as f32 * square;
    let (rect, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    ui.painter().rect_filled(rect, 6.0, Color32::WHITE);
    for y in 0..code.size() {
        for x in 0..code.size() {
            if code.get_module(x, y) {
                let at = rect.min + vec2((x + edge) as f32, (y + edge) as f32) * square;
                let dot = Rect::from_min_size(at, vec2(square, square));
                ui.painter().rect_filled(dot, 0.0, Color32::BLACK);
            }
        }
    }
}
