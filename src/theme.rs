use std::{collections::HashMap, fs, path::Path};

use eframe::egui::Color32;
use image::RgbaImage;
use serde::Deserialize;

include!(concat!(env!("OUT_DIR"), "/built_in.rs"));

#[derive(Clone, Deserialize)]
pub struct FrameSpec {
    pub frames: u32,
    pub fps: f32,
    pub slice: [u32; 4],
    pub bar: [u32; 4],
    pub body: [u32; 4],
}

#[derive(Clone, Deserialize)]
pub struct CritterSpec {
    pub frames: u32,
    pub idle: [u32; 2],
    pub walk: [u32; 2],
    pub cheer: [u32; 2],
    pub fps: f32,
    #[serde(default)]
    pub sink: u32,
    #[serde(default)]
    pub floats: bool,
}

#[derive(Clone, Deserialize)]
pub struct StripSpec {
    pub frames: u32,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motion {
    Rise,
    Fall,
    Drift,
    Twinkle,
    Swim,
}

#[derive(Clone, Deserialize)]
pub struct DriftSpec {
    pub frames: u32,
    pub motion: Motion,
    pub count: u32,
}

#[derive(Clone, Deserialize)]
pub struct Colors {
    pub paper: String,
    pub ink: String,
    pub faint: String,
    pub accent: String,
    pub bar_ink: String,
    pub sky: String,
    pub sky_ink: String,
    pub panel: String,
    pub panel_ink: String,
}

#[derive(Clone, Deserialize)]
pub struct Words {
    pub title: String,
    pub task: String,
    pub empty: String,
    pub done: String,
    pub cheers: Vec<String>,
    pub focus: String,
    pub rest: String,
}

#[derive(Clone, Deserialize)]
pub struct Spec {
    pub name: String,
    pub font: String,
    pub frame: FrameSpec,
    pub critter: CritterSpec,
    pub tick: StripSpec,
    pub burst: StripSpec,
    pub timer: StripSpec,
    pub drift: DriftSpec,
    pub colors: Colors,
    pub words: Words,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Frame,
    Critter,
    Tick,
    Burst,
    Timer,
    Drift,
    Sky,
    Horizon,
}

const PARTS: [(Part, &str); 8] = [
    (Part::Frame, "frame.png"),
    (Part::Critter, "critter.png"),
    (Part::Tick, "tick.png"),
    (Part::Burst, "burst.png"),
    (Part::Timer, "timer.png"),
    (Part::Drift, "drift.png"),
    (Part::Sky, "sky.png"),
    (Part::Horizon, "horizon.png"),
];

pub struct Theme {
    pub id: String,
    pub spec: Spec,
    pub art: HashMap<Part, RgbaImage>,
}

impl Theme {
    fn build<'a>(
        id: &str,
        file: impl Fn(&str) -> Option<std::borrow::Cow<'a, [u8]>>,
    ) -> Result<Self, String> {
        let text = file("theme.json").ok_or("theme.json is missing")?;
        let spec: Spec = serde_json::from_slice(&text).map_err(|e| e.to_string())?;
        let mut art = HashMap::new();
        for (part, name) in PARTS {
            let bytes = file(name).ok_or_else(|| format!("{name} is missing"))?;
            let picture = image::load_from_memory(&bytes)
                .map_err(|e| format!("{name}: {e}"))?
                .to_rgba8();
            art.insert(part, picture);
        }
        let theme = Self {
            id: id.to_owned(),
            spec,
            art,
        };
        theme.check()?;
        Ok(theme)
    }

    pub fn frames(&self, part: Part) -> u32 {
        match part {
            Part::Frame => self.spec.frame.frames,
            Part::Critter => self.spec.critter.frames,
            Part::Tick => self.spec.tick.frames,
            Part::Burst => self.spec.burst.frames,
            Part::Timer => self.spec.timer.frames,
            Part::Drift => self.spec.drift.frames,
            Part::Sky | Part::Horizon => 1,
        }
    }

    fn check(&self) -> Result<(), String> {
        for (part, name) in PARTS {
            let (width, height) = self.art[&part].dimensions();
            let frames = self.frames(part);
            if frames == 0 || width % frames != 0 {
                return Err(format!(
                    "{name} is {width} wide, which does not split into {frames}"
                ));
            }
            if width > 4096 || height > 1024 {
                return Err(format!("{name} is too big"));
            }
        }
        let frame = &self.spec.frame;
        let picture = &self.art[&Part::Frame];
        let wide = picture.width() / frame.frames;
        let [l, t, r, b] = frame.slice;
        if l + r >= wide || t + b >= picture.height() {
            return Err("slice leaves no middle in frame.png".into());
        }
        let critter = &self.spec.critter;
        for [first, count] in [critter.idle, critter.walk, critter.cheer] {
            if count == 0 || first + count > critter.frames {
                return Err("critter frames do not fit critter.png".into());
            }
        }
        if critter.sink > self.art[&Part::Critter].height() {
            return Err("critter sinks deeper than it is tall".into());
        }
        let colors = &self.spec.colors;
        for color in [
            &colors.paper,
            &colors.ink,
            &colors.faint,
            &colors.accent,
            &colors.bar_ink,
            &colors.sky,
            &colors.sky_ink,
            &colors.panel,
            &colors.panel_ink,
        ] {
            Color32::from_hex(color).map_err(|_| format!("{color} is not a colour"))?;
        }
        if self.spec.words.cheers.is_empty() {
            return Err("cheers is empty".into());
        }
        Ok(())
    }
}

pub fn load_all(extra: &Path) -> Vec<Theme> {
    let mut themes: Vec<Theme> = BUILT_IN
        .iter()
        .map(|(id, files)| {
            Theme::build(id, |name| {
                files
                    .iter()
                    .find(|(file, _)| *file == name)
                    .map(|(_, bytes)| (*bytes).into())
            })
            .unwrap_or_else(|why| panic!("built-in look {id}: {why}"))
        })
        .collect();
    themes.sort_by_key(|t| (t.id != "plain", t.id.clone()));

    let Ok(folders) = fs::read_dir(extra) else {
        return themes;
    };
    let mut problems = String::new();
    for folder in folders.flatten().map(|f| f.path()).filter(|p| p.is_dir()) {
        let id = folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        match Theme::build(&id, |name| fs::read(folder.join(name)).ok().map(Into::into)) {
            Ok(theme) => {
                themes.retain(|t| t.id != id);
                themes.push(theme);
            }
            Err(why) => problems.push_str(&format!("{id}: {why}\n")),
        }
    }
    let report = extra.join("problems.txt");
    if problems.is_empty() {
        let _ = fs::remove_file(report);
    } else {
        let _ = fs::write(report, problems);
    }
    themes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_look_loads() {
        assert_eq!(load_all(Path::new("/nowhere")).len(), BUILT_IN.len());
        assert!(BUILT_IN.len() >= 10);
    }

    #[test]
    fn a_broken_home_made_look_is_reported_not_fatal() {
        let folder = std::env::temp_dir().join(format!("gremlist-looks-{}", std::process::id()));
        fs::create_dir_all(folder.join("mine")).unwrap();
        fs::write(folder.join("mine/theme.json"), "{}").unwrap();
        assert_eq!(load_all(&folder).len(), BUILT_IN.len());
        let report = fs::read_to_string(folder.join("problems.txt")).unwrap();
        assert!(report.starts_with("mine: "));
    }
}
