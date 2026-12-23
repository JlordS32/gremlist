use std::{collections::HashMap, sync::Arc};

use eframe::egui::{
    self, Color32, ColorImage, FontFamily, FontId, Mesh, Painter, Pos2, Rect, TextureHandle,
    TextureOptions, Vec2, pos2, vec2,
};
use image::RgbaImage;

use crate::{
    model::Look,
    smooth,
    theme::{Part, Spec, Theme},
    widgets::chunky,
};

pub const FONTS: [(&str, &str, f32, &[u8]); 8] = [
    (
        "atkinson",
        "Atkinson",
        16.0,
        include_bytes!("../assets/fonts/atkinsonhyperlegible.ttf"),
    ),
    (
        "patrick",
        "Patrick Hand",
        19.0,
        include_bytes!("../assets/fonts/patrickhand.ttf"),
    ),
    (
        "pixelify",
        "Pixelify Sans",
        18.0,
        include_bytes!("../assets/fonts/pixelifysans.ttf"),
    ),
    (
        "jersey",
        "Jersey 10",
        22.0,
        include_bytes!("../assets/fonts/jersey10.ttf"),
    ),
    (
        "vt323",
        "VT323",
        21.0,
        include_bytes!("../assets/fonts/vt323.ttf"),
    ),
    (
        "silkscreen",
        "Silkscreen",
        15.0,
        include_bytes!("../assets/fonts/silkscreen.ttf"),
    ),
    (
        "pressstart",
        "Press Start 2P",
        11.0,
        include_bytes!("../assets/fonts/pressstart2p.ttf"),
    ),
    (
        "creepster",
        "Creepster",
        19.0,
        include_bytes!("../assets/fonts/creepster.ttf"),
    ),
];

const BOLD_FONT: &str = "atkinson-bold";

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let spare = fonts.families[&FontFamily::Proportional].clone();
    for (id, _, _, bytes) in FONTS {
        fonts
            .font_data
            .insert(id.into(), Arc::new(egui::FontData::from_static(bytes)));
        let mut order = vec![id.to_owned()];
        order.extend(spare.clone());
        fonts.families.insert(FontFamily::Name(id.into()), order);
    }
    let mut order = vec![BOLD_FONT.to_owned()];
    order.extend(spare);
    fonts
        .families
        .insert(FontFamily::Name(BOLD_FONT.into()), order);
    let bold = include_bytes!("../assets/fonts/atkinsonhyperlegible-bold.ttf");
    fonts.font_data.insert(
        BOLD_FONT.into(),
        Arc::new(egui::FontData::from_static(bold)),
    );
    ctx.set_fonts(fonts);
}

#[derive(Clone)]
pub struct Sheet {
    pub texture: TextureHandle,
    pub size: Vec2,
    pub frames: u32,
}

impl Sheet {
    fn uv(&self, frame: u32, cell: Rect) -> Rect {
        let wide = self.size.x * self.frames as f32;
        let left = (frame % self.frames) as f32 * self.size.x;
        Rect::from_min_max(
            pos2((left + cell.min.x) / wide, cell.min.y / self.size.y),
            pos2((left + cell.max.x) / wide, cell.max.y / self.size.y),
        )
    }

    pub fn paint(
        &self,
        painter: &Painter,
        frame: u32,
        at: Pos2,
        px: f32,
        flip: bool,
        tint: Color32,
    ) -> Rect {
        let rect = Rect::from_min_size(at, self.size * px);
        let mut uv = self.uv(frame, Rect::from_min_size(Pos2::ZERO, self.size));
        if flip {
            std::mem::swap(&mut uv.min.x, &mut uv.max.x);
        }
        painter.image(self.texture.id(), rect, uv, tint);
        rect
    }

    pub fn tile(&self, painter: &Painter, area: Rect, px: f32, down: bool) {
        self.tile_frame(painter, area, px, down, 0);
    }

    pub fn tile_frame(&self, painter: &Painter, area: Rect, px: f32, down: bool, frame: u32) {
        let step = self.size * px;
        let mut mesh = Mesh::with_texture(self.texture.id());
        let uv = self.uv(frame, Rect::from_min_size(Pos2::ZERO, self.size));
        let mut y = area.top();
        while y < area.bottom() {
            let mut x = area.left();
            while x < area.right() {
                mesh.add_rect_with_uv(Rect::from_min_size(pos2(x, y), step), uv, Color32::WHITE);
                x += step.x;
            }
            y += step.y;
            if !down {
                break;
            }
        }
        painter
            .with_clip_rect(area.intersect(painter.clip_rect()))
            .add(mesh);
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub paper: Color32,
    pub ink: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub bar_ink: Color32,
    pub sky: Color32,
    pub sky_ink: Color32,
    pub panel: Color32,
    pub panel_ink: Color32,
    pub bar: Color32,
    pub line: Color32,
}

#[derive(Clone)]
pub struct Dress {
    pub look: Look,
    pub spec: Arc<Spec>,
    pub critter_spec: crate::theme::CritterSpec,
    pub drift_spec: crate::theme::DriftSpec,
    pub frame: Option<Sheet>,
    pub critter: Option<Sheet>,
    pub tick: Option<Sheet>,
    pub burst: Option<Sheet>,
    pub timer: Option<Sheet>,
    pub drift: Option<Sheet>,
    pub sky: Option<Sheet>,
    pub horizon: Option<Sheet>,
    pub icons: Sheet,
    pub palette: Palette,
    pub px: f32,
    pub smooth: bool,
    font: FontFamily,
    font_size: f32,
}

impl Dress {
    pub fn smaller(&self, scale: f32) -> Self {
        Self {
            font_size: self.font_size * scale,
            ..self.clone()
        }
    }

    pub fn font(&self, scale: f32) -> FontId {
        FontId::new(
            (self.font_size * self.look.text * scale).round(),
            self.font.clone(),
        )
    }

    pub fn bold_font(&self, scale: f32) -> Option<FontId> {
        (self.font == FontFamily::Name("atkinson".into())).then(|| FontId {
            family: FontFamily::Name(BOLD_FONT.into()),
            ..self.font(scale)
        })
    }

    pub fn digits(&self) -> FontId {
        let family = if self.font == FontFamily::Name("pixelify".into()) {
            FontFamily::Name("jersey".into())
        } else {
            self.font.clone()
        };
        FontId::new((self.font_size * self.look.text * 2.0).round(), family)
    }

    pub fn speed(&self) -> f32 {
        [0.0, 0.6, 1.0, 1.9][self.look.weird.min(3) as usize]
    }

    pub fn moves(&self) -> bool {
        self.look.weird > 0
    }

    pub fn frame_index(&self, time: f64) -> u32 {
        let spec = &self.spec.frame;
        (time * f64::from(spec.fps * self.speed())) as u32 % spec.frames.max(1)
    }

    pub fn animated(&self) -> bool {
        let lively_frame = self.frame.as_ref().is_some_and(|f| f.frames > 1);
        self.moves() && (self.critter.is_some() || self.drift.is_some() || lively_frame)
    }

    pub fn headroom(&self) -> f32 {
        let spec = &self.critter_spec;
        let bob = if spec.floats { 2.0 } else { 1.0 };
        self.critter.as_ref().map_or(0.0, |critter| {
            (critter.size.y - spec.sink as f32 + bob) * self.px
        })
    }

    pub fn snapped(&self, area: Rect) -> Rect {
        let Some(frame) = &self.frame else {
            return area;
        };
        let [l, t, r, b] = self.spec.frame.slice.map(|v| v as f32);
        let middle = frame.size - vec2(l + r, t + b);
        let across = ((area.width() / self.px - l - r) / middle.x)
            .floor()
            .max(1.0);
        let down = ((area.height() / self.px - t - b) / middle.y)
            .floor()
            .max(1.0);
        let size = vec2(l + r + across * middle.x, t + b + down * middle.y) * self.px;
        Rect::from_min_size(area.min, size)
    }

    pub fn card(&self) -> smooth::Card {
        let solid = self.look.solid.clamp(0.55, 1.0);
        smooth::Card {
            paper: self.palette.paper.gamma_multiply(solid),
            strip: self.palette.bar.gamma_multiply(solid),
            line: self.palette.line.gamma_multiply(solid),
        }
    }

    pub fn paint_note(&self, painter: &Painter, paper: Rect, time: f64) {
        let Some(frame) = &self.frame else {
            smooth::note(painter, paper, &self.card(), 1.0);
            return;
        };
        let [l, t, r, b] = self.spec.frame.slice.map(|v| v as f32);
        let size = frame.size;
        let index = self.frame_index(time);
        let tint = Color32::from_white_alpha((self.look.solid.clamp(0.55, 1.0) * 255.0) as u8);
        let columns = runs(paper.width() / self.px, l, r, size.x);
        let rows = runs(paper.height() / self.px, t, b, size.y);
        let mut mesh = Mesh::with_texture(frame.texture.id());
        for &(y, from_y, tall) in &rows {
            for &(x, from_x, wide) in &columns {
                let cell = Rect::from_min_size(pos2(from_x, from_y), vec2(wide, tall));
                let place = Rect::from_min_size(
                    paper.min + vec2(x, y) * self.px,
                    vec2(wide, tall) * self.px,
                );
                mesh.add_rect_with_uv(place, frame.uv(index, cell), tint);
            }
        }
        painter.add(mesh);
    }

    pub fn bar(&self, paper: Rect) -> Rect {
        if self.frame.is_none() {
            return smooth::bar(paper);
        }
        let [left, y, right, tall] = self.spec.frame.bar.map(|v| v as f32 * self.px);
        Rect::from_min_max(
            pos2(paper.left() + left, paper.top() + y),
            pos2(paper.right() - right, paper.top() + y + tall),
        )
    }

    pub fn body(&self, paper: Rect) -> Rect {
        if self.frame.is_none() {
            return smooth::body(paper);
        }
        let [l, t, r, b] = self.spec.frame.body.map(|v| v as f32 * self.px);
        Rect::from_min_max(
            paper.min + vec2(l, t),
            pos2(paper.right() - r, (paper.bottom() - b).max(paper.top() + t)),
        )
    }

    pub fn smallest(&self) -> Vec2 {
        let [l, t, r, b] = self.spec.frame.body.map(|v| v as f32);
        let margins = match self.frame {
            Some(_) => vec2(l + r, t + b) * self.px,
            None => smooth::margins(),
        };
        margins + vec2(150.0, 70.0 + self.headroom())
    }

    pub fn block(&self, painter: &Painter, rect: Rect, px: f32, fill: Color32) {
        if self.smooth {
            painter.rect_filled(rect, smooth::SOFT, fill);
        } else {
            chunky(painter, rect, px, fill);
        }
    }

    pub fn tick_size(&self, px: f32) -> Vec2 {
        match &self.tick {
            Some(tick) => tick.size * px,
            None => Vec2::splat((18.0 * self.look.text).round()),
        }
    }

    pub fn tick_frames(&self) -> u32 {
        self.tick.as_ref().map_or(2, |tick| tick.frames)
    }

    pub fn paint_tick(
        &self,
        painter: &Painter,
        frame: u32,
        at: Pos2,
        px: f32,
        ink: Color32,
        alpha: u8,
    ) {
        match &self.tick {
            Some(tick) => {
                let tint = Color32::from_white_alpha(alpha);
                tick.paint(painter, frame, at, px, false, tint);
            }
            None => {
                let rect = Rect::from_min_size(at, self.tick_size(px));
                let fade = f32::from(alpha) / 255.0;
                smooth::tick(painter, rect, frame > 0, self.palette.accent, ink, fade);
            }
        }
    }
}

fn runs(total: f32, before: f32, after: f32, whole: f32) -> Vec<(f32, f32, f32)> {
    let middle = whole - before - after;
    let count = ((total - before - after) / middle).round().max(1.0) as u32;
    let mut runs = vec![(0.0, 0.0, before)];
    for i in 0..count {
        runs.push((before + i as f32 * middle, before, middle));
    }
    runs.push((before + count as f32 * middle, whole - after, after));
    runs
}

type Key = (String, Part, i32, i32, i32);

pub struct Skins {
    pub themes: Vec<Theme>,
    specs: HashMap<String, Arc<Spec>>,
    sheets: HashMap<Key, (Sheet, f64)>,
    icons: Option<Sheet>,
    wild: Option<Wild>,
    pub earned: usize,
}

#[derive(Clone)]
pub struct Wild {
    pub moss: Sheet,
    pub web: Sheet,
    pub teeth: Sheet,
    pub eyes: Sheet,
}

impl Skins {
    pub fn new(themes: Vec<Theme>) -> Self {
        let specs = themes
            .iter()
            .map(|t| (t.id.clone(), Arc::new(t.spec.clone())))
            .collect();
        Self {
            themes,
            specs,
            sheets: HashMap::new(),
            icons: None,
            wild: None,
            earned: 0,
        }
    }

    pub fn open_themes(&self) -> impl Iterator<Item = &Theme> {
        let earned = self.earned;
        self.themes.iter().filter(move |t| t.spec.unlock <= earned)
    }

    pub fn theme(&self, id: &str) -> &Theme {
        self.themes
            .iter()
            .find(|t| t.id == id)
            .unwrap_or(&self.themes[0])
    }

    pub fn palette(&self, look: &Look) -> Palette {
        let theme = self.theme(&look.theme);
        let spec = &theme.spec;
        let scene = &self
            .theme(look.scene.as_ref().unwrap_or(&theme.id))
            .spec
            .colors;
        let shade = |hex: &str| shift(Color32::from_hex(hex).unwrap_or(Color32::GRAY), look);
        let paper = shade(&spec.colors.paper);
        let ink = match look.ink {
            Some([r, g, b]) => Color32::from_rgb(r, g, b),
            None => readable(shade(&spec.colors.ink), paper, 4.5),
        };
        let sky = shade(&scene.sky);
        let panel = shade(&scene.panel);
        let bar = if let Some(art) = theme.art.get(&Part::Frame) {
            let [_, y, _, tall] = spec.frame.bar;
            let across = art.width() / spec.frame.frames / 2;
            let [r, g, b, _] = art
                .get_pixel(across, (y + tall / 2).min(art.height() - 1))
                .0;
            shift(Color32::from_rgb(r, g, b), look)
        } else {
            shade(spec.colors.strip.as_ref().unwrap_or(&spec.colors.accent))
        };
        let line = match &spec.colors.line {
            Some(line) => shade(line),
            None => paper.lerp_to_gamma(ink, 0.15),
        };
        Palette {
            bar,
            line,
            paper,
            ink,
            faint: readable(shade(&spec.colors.faint), paper, 3.0),
            accent: shade(&spec.colors.accent),
            bar_ink: readable(shade(&spec.colors.bar_ink), bar, 4.5),
            sky,
            sky_ink: readable(shade(&scene.sky_ink), sky, 4.5),
            panel,
            panel_ink: readable(shade(&scene.panel_ink), panel, 4.5),
        }
    }

    pub fn dress(&mut self, ctx: &egui::Context, look: &Look) -> Dress {
        let id = self.theme(&look.theme).id.clone();
        let spec = self.specs[&id].clone();
        let pick = |choice: &Option<String>| choice.clone().unwrap_or_else(|| id.clone());
        let critter_id = pick(&look.critter);
        let drift_id = pick(&look.drift);
        let tick_id = pick(&look.tick);
        let scene_id = pick(&look.scene);
        let font_id = look.font.as_deref().unwrap_or(&spec.font);
        let font = FONTS.iter().find(|f| f.0 == font_id).unwrap_or(&FONTS[0]);
        let ppp = ctx.pixels_per_point();
        let palette = self.palette(look);
        Dress {
            critter_spec: self.theme(&critter_id).spec.critter.clone(),
            drift_spec: self.theme(&drift_id).spec.drift.clone(),
            frame: self.sheet(ctx, &id, Part::Frame, look),
            critter: self.sheet(ctx, &critter_id, Part::Critter, look),
            tick: self.sheet(ctx, &tick_id, Part::Tick, look),
            burst: self.sheet(ctx, &tick_id, Part::Burst, look),
            timer: self.sheet(ctx, &id, Part::Timer, look),
            drift: self.sheet(ctx, &drift_id, Part::Drift, look),
            sky: self.sheet(ctx, &scene_id, Part::Sky, look),
            horizon: self.sheet(ctx, &scene_id, Part::Horizon, look),
            icons: self.icons(ctx),
            palette,
            px: (f32::from(look.pixel.clamp(1, 6)) * ppp).round().max(1.0) / ppp,
            smooth: spec.smooth,
            font: FontFamily::Name(font.0.into()),
            font_size: font.2,
            look: look.clone(),
            spec,
        }
    }

    fn sheet(&mut self, ctx: &egui::Context, id: &str, part: Part, look: &Look) -> Option<Sheet> {
        let key = (
            self.theme(id).id.clone(),
            part,
            look.hue,
            (look.strength * 100.0) as i32,
            (look.light * 100.0) as i32,
        );
        let now = ctx.input(|i| i.time);
        if let Some((sheet, used)) = self.sheets.get_mut(&key) {
            *used = now;
            return Some(sheet.clone());
        }
        let theme = self.theme(id);
        let frames = theme.frames(part);
        let sheet = upload(
            ctx,
            &format!("{key:?}"),
            theme.art.get(&part)?,
            frames,
            look,
        );
        self.sheets.retain(|_, (_, used)| now - *used < 20.0);
        self.sheets.insert(key, (sheet.clone(), now));
        Some(sheet)
    }

    pub fn guest(
        &mut self,
        ctx: &egui::Context,
        look: &Look,
        pick: u64,
    ) -> Option<(Sheet, crate::theme::CritterSpec)> {
        let homes: Vec<&Theme> = self
            .open_themes()
            .filter(|t| t.art.contains_key(&Part::Critter))
            .collect();
        let theme = homes.get(pick as usize % homes.len().max(1))?;
        let (id, spec) = (theme.id.clone(), theme.spec.critter.clone());
        Some((self.sheet(ctx, &id, Part::Critter, look)?, spec))
    }

    pub fn wild(&mut self, ctx: &egui::Context) -> Wild {
        self.wild
            .get_or_insert_with(|| {
                let sheet = |name: &str, bytes: &[u8], frames| {
                    let art = image::load_from_memory(bytes)
                        .expect("the wild art is built in")
                        .to_rgba8();
                    upload(ctx, name, &art, frames, &Look::default())
                };
                Wild {
                    moss: sheet("moss", include_bytes!("../art/feral/moss.png"), 1),
                    web: sheet("web", include_bytes!("../art/feral/web.png"), 1),
                    teeth: sheet("teeth", include_bytes!("../art/feral/teeth.png"), 4),
                    eyes: sheet("eyes", include_bytes!("../art/feral/eyes.png"), 4),
                }
            })
            .clone()
    }

    fn icons(&mut self, ctx: &egui::Context) -> Sheet {
        self.icons
            .get_or_insert_with(|| {
                let art = image::load_from_memory(include_bytes!("../art/icons.png"))
                    .expect("icons.png is built in")
                    .to_rgba8();
                let frames = art.width() / art.height();
                upload(ctx, "icons", &art, frames, &Look::default())
            })
            .clone()
    }
}

fn upload(ctx: &egui::Context, name: &str, art: &RgbaImage, frames: u32, look: &Look) -> Sheet {
    let pixels = art
        .pixels()
        .map(|p| {
            let [r, g, b, a] = p.0;
            let shifted = shift(Color32::from_rgb(r, g, b), look);
            Color32::from_rgba_unmultiplied(shifted.r(), shifted.g(), shifted.b(), a)
        })
        .collect();
    let size = [art.width() as usize, art.height() as usize];
    let options = TextureOptions::NEAREST;
    Sheet {
        texture: ctx.load_texture(name, ColorImage::new(size, pixels), options),
        size: vec2((art.width() / frames) as f32, art.height() as f32),
        frames,
    }
}

pub fn shift(color: Color32, look: &Look) -> Color32 {
    if look.hue == 0 && look.strength == 1.0 && look.light == 0.0 {
        return color;
    }
    let [r, g, b] = [color.r(), color.g(), color.b()].map(|v| f32::from(v) / 255.0);
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let spread = high - low;
    let mut l = f32::midpoint(high, low);
    let s = if spread < 1e-5 {
        0.0
    } else {
        spread / (1.0 - (2.0 * l - 1.0).abs())
    };
    let h = if spread < 1e-5 {
        0.0
    } else if high == r {
        ((g - b) / spread).rem_euclid(6.0)
    } else if high == g {
        (b - r) / spread + 2.0
    } else {
        (r - g) / spread + 4.0
    };
    let h = (h * 60.0 + look.hue as f32).rem_euclid(360.0) / 60.0;
    let s = (s * look.strength).clamp(0.0, 1.0);
    l = if look.light >= 0.0 {
        l + (1.0 - l) * look.light
    } else {
        l * (1.0 + look.light)
    };
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let byte = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(byte(r), byte(g), byte(b))
}

fn luminance(color: Color32) -> f32 {
    let [r, g, b] = [color.r(), color.g(), color.b()].map(|v| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub fn readable(ink: Color32, paper: Color32, need: f32) -> Color32 {
    if contrast(ink, paper) >= need {
        return ink;
    }
    let end = if contrast(Color32::BLACK, paper) > contrast(Color32::WHITE, paper) {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    (1..=20)
        .map(|step| ink.lerp_to_gamma(end, step as f32 / 20.0))
        .find(|color| contrast(*color, paper) >= need)
        .unwrap_or(end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn no_shift_changes_nothing_and_a_full_turn_comes_back() {
        let color = Color32::from_rgb(200, 90, 30);
        let mut look = Look::default();
        assert_eq!(shift(color, &look), color);
        look.hue = 360;
        assert_eq!(shift(color, &look), color);
    }

    #[test]
    fn writing_stays_readable_however_wild_the_look() {
        for theme in crate::theme::load_all(Path::new("/nowhere")) {
            for hue in (0..360).step_by(30) {
                for light in [-0.6, -0.3, 0.0, 0.3, 0.6] {
                    for strength in [0.0, 1.0, 2.0] {
                        let look = Look {
                            hue,
                            light,
                            strength,
                            ..Look::default()
                        };
                        let colors = &theme.spec.colors;
                        let get = |hex: &str| shift(Color32::from_hex(hex).unwrap(), &look);
                        for (ink, paper) in [
                            (&colors.ink, &colors.paper),
                            (&colors.sky_ink, &colors.sky),
                            (&colors.panel_ink, &colors.panel),
                        ] {
                            let paper = get(paper);
                            assert!(contrast(readable(get(ink), paper, 4.5), paper) >= 4.4);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn any_part_of_one_look_goes_with_any_other() {
        let ctx = egui::Context::default();
        let mut skins = Skins::new(crate::theme::load_all(Path::new("/nowhere")));
        let looks: Vec<_> = skins
            .themes
            .iter()
            .map(|t| (t.id.clone(), t.spec.smooth))
            .collect();
        let area = Rect::from_min_size(Pos2::ZERO, vec2(300.0, 300.0));
        let painter = Painter::new(ctx.clone(), egui::LayerId::background(), area);
        for (base, base_smooth) in &looks {
            for (other, other_smooth) in &looks {
                let part = Some(other.clone());
                let dress = skins.dress(
                    &ctx,
                    &Look {
                        critter: part.clone(),
                        tick: part.clone(),
                        drift: part.clone(),
                        scene: part,
                        ..Look::of(base)
                    },
                );
                assert_eq!(dress.frame.is_none(), *base_smooth);
                assert_eq!(dress.critter.is_none(), *other_smooth);
                assert_eq!(dress.tick.is_none(), *other_smooth);
                assert_eq!(dress.sky.is_none(), *other_smooth);
                assert_eq!(dress.headroom() == 0.0, *other_smooth);
                let paper = dress.snapped(area);
                dress.paint_note(&painter, paper, 1.0);
                let ink = dress.palette.ink;
                dress.paint_tick(
                    &painter,
                    dress.tick_frames() - 1,
                    paper.min,
                    dress.px,
                    ink,
                    255,
                );
                assert!(dress.body(paper).is_positive());
            }
        }
        for pick in 0..30 {
            assert!(skins.guest(&ctx, &Look::default(), pick).is_some());
        }
    }

    #[test]
    fn the_middle_repeats_whole() {
        assert_eq!(
            runs(40.0, 10.0, 6.0, 24.0),
            [
                (0.0, 0.0, 10.0),
                (10.0, 10.0, 8.0),
                (18.0, 10.0, 8.0),
                (26.0, 10.0, 8.0),
                (34.0, 18.0, 6.0)
            ]
        );
    }
}
