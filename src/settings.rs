use eframe::egui::{self, Ui};

use crate::{
    platform,
    rows::Ink,
    skin::Dress,
    widgets::{label, pill},
    world::World,
};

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
            label(ui, dress, "Settings", 1.2, ink.text);
            ui.add_space(8.0);

            label(ui, dress, "Add a task from anywhere", 1.0, ink.text);
            ui.horizontal_wrapped(|ui| {
                for (name, ..) in platform::SHORTCUTS {
                    let lit = world.data.settings.shortcut == name;
                    if pill(ui, dress, &ink, None, name, lit) {
                        world.data.settings.shortcut = name.into();
                    }
                }
            });
            let words = if world.shortcut_taken {
                "Another program already uses this shortcut. Pick a different one."
            } else {
                "Press it in any program, type the task, press Enter."
            };
            small(ui, words);

            let settings = &mut world.data.settings;
            let toggle = |ui: &mut Ui, on: &mut bool, name: &str| {
                ui.checkbox(on, egui::RichText::new(name).font(dress.font(1.0)));
            };
            toggle(ui, &mut settings.stay, "Stay awake when every window is closed");
            small(ui, "Needed for reminders and the shortcut. Gremlist waits by the clock, bottom right. Quit stops it.");
            toggle(ui, &mut settings.sound, "Reminders make a sound");
            small(ui, "The pomodoro has its own sound switch, in its menu.");
            toggle(ui, &mut settings.morning, "Open the Today note each morning");
            small(ui, "Once you have used it. It shows what was left over and lets you pick.");
            toggle(ui, &mut settings.wild, "Neglected notes go feral");
            small(ui, "After 3 days untouched, and worse after 5 and 8. Ordinary looks only fade.");

            let mut on = world.starts_with_pc;
            toggle(ui, &mut on, "Start with Windows");
            if on != world.starts_with_pc {
                platform::start_with_pc(on);
                world.starts_with_pc = platform::starts_with_pc();
            }
            small(ui, "Opens your notes without the dashboard when you sign in.");
            ui.add_space(30.0);
        });
}
