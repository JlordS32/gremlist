use std::collections::HashMap;

use eframe::egui::{Id, Pos2, Rect, Vec2, ViewportId};

use crate::{
    marks::Marks,
    model::{Data, Line, Look, Note, Phase, Place, Task, lines},
    platform,
    skin::{Dress, FONTS, Skins},
    store::{Loaded, Store},
    theme,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Win {
    Board,
    Pomodoro,
    Note(u64),
}

impl Win {
    pub fn viewport(self) -> ViewportId {
        ViewportId::from_hash_of(self)
    }

    pub fn seed(self) -> u64 {
        match self {
            Self::Board => 1,
            Self::Pomodoro => 2,
            Self::Note(id) => id + 10,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Todo,
    Done,
    Progress,
    DressUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Board,
    Pomodoro,
    NewNotes,
    Note(u64),
}

pub struct Spark {
    pub from: Pos2,
    pub speed: Vec2,
    pub born: f64,
    pub frame: u32,
}

#[derive(Clone)]
pub struct Writing {
    pub id: Id,
    pub task: Option<u64>,
    pub from: usize,
    pub to: usize,
}

#[derive(Default)]
pub struct Live {
    pub start: Place,
    pub shown: bool,
    pub frameless: bool,
    pub menu: bool,
    pub sure: bool,
    pub draft: String,
    pub draft_marks: Marks,
    pub writing: Option<Writing>,
    pub pen: Option<(Id, usize, u8)>,
    pub bar: Option<Rect>,
    pub draft_note: Option<u64>,
    pub focus: Option<(u64, usize)>,
    pub editing: Option<u64>,
    pub focus_draft: bool,
    pub ticked: HashMap<u64, f64>,
    pub sparks: Vec<Spark>,
    pub cheer: Option<(f64, String)>,
}

pub enum Lost {
    Task(u64, usize, Task),
    Note(usize, Note),
    Tidied(Vec<u64>),
    Looks(Vec<(Target, Look)>),
}

pub struct World {
    pub data: Data,
    pub skins: Skins,
    pub store: Store,
    pub live: HashMap<Win, Live>,
    pub lost: Option<(Lost, Win, f64)>,
    pub page: Page,
    pub filter: Option<u64>,
    pub target: Target,
    pub look_name: String,
    pub raise: Option<Win>,
    pub quit: bool,
    pub quit_failed: bool,
    pub trouble: Option<String>,
    pub starts_with_pc: bool,
    pub notice: Option<String>,
    saved: Data,
}

pub const INBOX: &str = "Inbox";

pub fn now() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn dice(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

pub fn unit(seed: u64) -> f32 {
    (dice(seed) % 10_000) as f32 / 10_000.0
}

impl World {
    pub fn new(store: Store, quiet: bool) -> std::io::Result<Self> {
        let themes = theme::load_all(&store.folder.join("themes"));
        let loaded = store.load()?;
        let first_time = matches!(loaded, Loaded::FirstTime);
        let mut notice = None;
        let mut data = match loaded {
            Loaded::Notes(data) => data,
            Loaded::FirstTime => first_run(),
            Loaded::Recovered(Some(data)) => {
                notice = Some(
                    "Your notes file was damaged, so this is the last backup. The damaged file was kept."
                        .to_owned(),
                );
                data
            }
            Loaded::Recovered(None) => {
                notice = Some(
                    "Your notes file could not be read and there was no backup. The damaged file was kept."
                        .to_owned(),
                );
                Data::default()
            }
        };
        let saved = data.clone();
        let quiet = quiet && notice.is_none();
        data.board_place.open = !quiet || first_time;
        if data.pomodoro.ends.is_some_and(|ends| ends <= now()) {
            data.pomodoro.restart();
        }
        let mut world = Self {
            data,
            saved,
            skins: Skins::new(themes),
            store,
            live: HashMap::new(),
            lost: None,
            page: Page::Todo,
            filter: None,
            target: Target::Board,
            look_name: String::new(),
            raise: None,
            quit: false,
            quit_failed: false,
            trouble: None,
            starts_with_pc: platform::starts_with_pc(),
            notice,
        };
        if world.starts_with_pc {
            platform::start_with_pc(true);
        }
        for (note, text) in std::mem::take(&mut world.data.drafts) {
            world.add_lines(note, &text, &Marks::default());
        }
        Ok(world)
    }

    pub fn keep_draft(&mut self, win: Win) {
        if let Some(live) = self.live.get_mut(&win) {
            let (note, text) = (live.draft_note, std::mem::take(&mut live.draft));
            let marks = std::mem::take(&mut live.draft_marks);
            self.add_lines(note, &text, &marks);
        }
        if let Win::Note(id) = win
            && let Some(note) = self.data.note_mut(id)
        {
            note.tasks.retain(|t| !t.text.trim().is_empty());
        }
    }

    pub fn save_if_changed(&mut self) -> bool {
        self.data.drafts = self
            .live
            .values()
            .filter(|live| !live.draft.trim().is_empty())
            .map(|live| (live.draft_note, live.draft.clone()))
            .collect();
        self.data.drafts.sort();
        if self.data == self.saved {
            return true;
        }
        match self.store.save(&self.data) {
            Ok(()) => {
                self.saved = self.data.clone();
                self.trouble = None;
                self.quit_failed = false;
                true
            }
            Err(why) => {
                if self.trouble.is_none() {
                    self.open(Win::Board);
                }
                self.trouble = Some(format!("Could not save your notes: {why}"));
                false
            }
        }
    }

    pub fn windows(&self) -> Vec<Win> {
        let mut open = Vec::new();
        if self.data.board_place.open {
            open.push(Win::Board);
        }
        if self.data.pomodoro.place.open {
            open.push(Win::Pomodoro);
        }
        open.extend(
            self.data
                .notes
                .iter()
                .filter(|n| n.place.open)
                .map(|n| Win::Note(n.id)),
        );
        open
    }

    pub fn place(&mut self, win: Win) -> Option<&mut Place> {
        match win {
            Win::Board => Some(&mut self.data.board_place),
            Win::Pomodoro => Some(&mut self.data.pomodoro.place),
            Win::Note(id) => self.data.note_mut(id).map(|n| &mut n.place),
        }
    }

    pub fn look(&self, win: Win) -> &Look {
        match win {
            Win::Board => &self.data.board_look,
            Win::Pomodoro => &self.data.pomodoro.look,
            Win::Note(id) => self.data.note(id).map_or(&self.data.new_look, |n| &n.look),
        }
    }

    pub fn target_look(&mut self, target: Target) -> Option<&mut Look> {
        match target {
            Target::Board => Some(&mut self.data.board_look),
            Target::Pomodoro => Some(&mut self.data.pomodoro.look),
            Target::NewNotes => Some(&mut self.data.new_look),
            Target::Note(id) => self.data.note_mut(id).map(|n| &mut n.look),
        }
    }

    pub fn live(&mut self, win: Win) -> &mut Live {
        self.live.entry(win).or_default()
    }

    pub fn open(&mut self, win: Win) {
        if let Some(place) = self.place(win) {
            place.open = true;
        }
        self.raise = Some(win);
    }

    pub fn close(&mut self, win: Win) {
        if let Some(place) = self.place(win) {
            place.open = false;
        }
    }

    pub fn new_note(&mut self, from: Win) {
        let near = self.place(from).map(|p| (p.pos, p.size));
        let step = 34.0;
        let pos = match (from, near) {
            (Win::Board, Some((Some([x, y]), size))) => {
                let open = self.data.notes.iter().filter(|n| n.place.open).count() as f32;
                Some([
                    x + size[0] - 120.0 + step * (open % 6.0),
                    y + 60.0 + step * (open % 6.0),
                ])
            }
            (_, Some((Some([x, y]), _))) => Some([x + step, y + step]),
            _ => None,
        };
        let pos = pos.map(|pos| self.free_spot(pos, step));
        let look = if self.data.surprise_new {
            self.surprise()
        } else {
            self.data.new_look.clone()
        };
        let id = self.data.add_note(look, pos);
        self.live(Win::Note(id)).focus_draft = true;
        self.raise = Some(Win::Note(id));
    }

    fn free_spot(&self, [mut x, mut y]: [f32; 2], step: f32) -> [f32; 2] {
        let [wide, tall] = Place::default().size;
        for _ in 0..40 {
            if let Some([left, top, width, height]) = platform::screen() {
                if y + tall > top + height {
                    y = top + step;
                }
                if x + wide > left + width {
                    x = left + width - wide - step * unit((x + y) as u64) * 6.0;
                }
                (x, y) = (x.max(left), y.max(top));
            }
            let taken = self.data.notes.iter().any(|n| {
                n.place.open
                    && n.place
                        .pos
                        .is_some_and(|[a, b]| (a - x).abs() < 12.0 && (b - y).abs() < 12.0)
            });
            if !taken {
                break;
            }
            x += step;
            y += step;
        }
        [x, y]
    }

    pub fn add_lines(&mut self, note: Option<u64>, text: &str, marks: &Marks) {
        let lines: Vec<Line> = lines(text, marks)
            .into_iter()
            .filter(|line| !line.text.is_empty())
            .collect();
        if lines.is_empty() {
            return;
        }
        let inbox = self.data.notes.iter().find(|n| n.title.trim() == INBOX);
        let known = note
            .filter(|id| self.data.note(*id).is_some())
            .or(inbox.map(|n| n.id));
        let note = known.unwrap_or_else(|| {
            let id = self.data.add_note(self.data.new_look.clone(), None);
            if let Some(note) = self.data.note_mut(id) {
                note.title = INBOX.into();
                note.place.open = false;
            }
            id
        });
        for line in lines {
            self.data.add_line(note, None, line, now());
        }
    }

    pub fn surprise(&self) -> Look {
        let seed = now() as u64;
        let any = |n: u64| {
            let themes = &self.skins.themes;
            themes[dice(seed + n) as usize % themes.len()].id.clone()
        };
        let some = |n: u64| (dice(seed + 50 + n) % 3 == 0).then(|| any(n));
        Look {
            theme: any(0),
            critter: some(1),
            tick: some(2),
            drift: some(3),
            scene: some(4),
            font: (dice(seed + 60) % 4 == 0)
                .then(|| FONTS[dice(seed + 61) as usize % 6].0.to_owned()),
            hue: if dice(seed + 62) % 2 == 0 {
                0
            } else {
                (dice(seed + 63) % 36) as i32 * 10
            },
            weird: 2 + (dice(seed + 64) % 2) as u8,
            ..Look::default()
        }
    }

    pub fn tick(&mut self, win: Win, task: u64, at: Pos2, dress: &Dress, time: f64) {
        let stamp = now();
        let Some(item) = self.data.task_mut(task) else {
            return;
        };
        if item.done.take().is_some() {
            item.tidied = false;
            self.live(win).ticked.remove(&task);
            return;
        }
        item.done = Some(stamp);
        if self.data.pomodoro.task == Some(task) {
            self.data.pomodoro.task = None;
        }
        self.live(win).ticked.insert(task, time);
        self.cheer(win, at, dress, time);
    }

    pub fn cheer(&mut self, win: Win, at: Pos2, dress: &Dress, time: f64) {
        let seed = now() as u64;
        let cheers = &dress.spec.words.cheers;
        let word = cheers
            .get(dice(seed) as usize % cheers.len().max(1))
            .cloned()
            .unwrap_or_default();
        let live = self.live(win);
        live.cheer = Some((time + 1.8, word));
        if !dress.moves() || dress.burst.is_none() {
            return;
        }
        let count = [0, 6, 12, 30][dress.look.weird.min(3) as usize];
        for i in 0..count {
            let angle = unit(seed + i * 3) * std::f32::consts::TAU;
            let force = 60.0 + unit(seed + i * 3 + 1) * 130.0;
            live.sparks.push(Spark {
                from: at,
                speed: Vec2::angled(angle) * force - Vec2::new(0.0, 90.0),
                born: time,
                frame: dice(seed + i * 3 + 2) as u32,
            });
        }
    }

    pub fn delete_task(&mut self, win: Win, task: u64, time: f64) {
        for note in &mut self.data.notes {
            if let Some(i) = note.tasks.iter().position(|t| t.id == task) {
                let gone = note.tasks.remove(i);
                if !gone.text.trim().is_empty() {
                    self.data.finished_and_deleted.extend(gone.done);
                    self.lost = Some((Lost::Task(note.id, i, gone), win, time));
                }
                return;
            }
        }
    }

    pub fn delete_note(&mut self, id: u64, time: f64) {
        if let Some(i) = self.data.notes.iter().position(|n| n.id == id) {
            let note = self.data.notes.remove(i);
            let finished = note.tasks.iter().filter_map(|t| t.done);
            self.data.finished_and_deleted.extend(finished);
            self.lost = Some((Lost::Note(i, note), Win::Board, time));
            if self.filter == Some(id) {
                self.filter = None;
            }
            if self.target == Target::Note(id) {
                self.target = Target::Board;
            }
            self.open(Win::Board);
        }
    }

    pub fn tidy(&mut self, win: Win, note: u64, time: f64) {
        let Some(note) = self.data.note_mut(note) else {
            return;
        };
        let mut gone = Vec::new();
        for task in &mut note.tasks {
            if task.done.is_some() && !task.tidied {
                task.tidied = true;
                gone.push(task.id);
            }
        }
        if !gone.is_empty() {
            self.lost = Some((Lost::Tidied(gone), win, time));
        }
    }

    pub fn undo(&mut self) {
        match self.lost.take() {
            Some((Lost::Task(note, i, task), ..)) => {
                self.data.bring_back(task.done);
                if let Some(note) = self.data.note_mut(note) {
                    note.tasks.insert(i.min(note.tasks.len()), task);
                }
            }
            Some((Lost::Note(i, note), ..)) => {
                self.data
                    .bring_back(note.tasks.iter().filter_map(|t| t.done));
                self.data.notes.insert(i.min(self.data.notes.len()), note);
            }
            Some((Lost::Tidied(ids), ..)) => {
                for id in ids {
                    if let Some(task) = self.data.task_mut(id) {
                        task.tidied = false;
                    }
                }
            }
            Some((Lost::Looks(looks), ..)) => {
                for (target, look) in looks {
                    if let Some(slot) = self.target_look(target) {
                        *slot = look;
                    }
                }
            }
            None => {}
        }
    }

    pub fn dress_everything(&mut self, look: &Look, time: f64) {
        let mut targets = vec![Target::Board, Target::Pomodoro, Target::NewNotes];
        targets.extend(self.data.notes.iter().map(|n| Target::Note(n.id)));
        let mut old = Vec::new();
        for target in targets {
            if let Some(slot) = self.target_look(target) {
                old.push((target, std::mem::replace(slot, look.clone())));
            }
        }
        self.lost = Some((Lost::Looks(old), Win::Board, time));
    }

    pub fn focus_on(&mut self, task: u64) {
        self.data.pomodoro.task = Some(task);
        self.open(Win::Pomodoro);
    }

    pub fn run_pomodoro(&mut self) -> bool {
        let Some(over) = self.data.pomodoro.finish_if_due(now()) else {
            return false;
        };
        if over == Phase::Focus
            && let Some(id) = self.data.pomodoro.task
            && let Some(task) = self.data.task_mut(id)
        {
            task.rounds += 1;
        }
        if self.data.pomodoro.sound {
            crate::platform::jingle();
        }
        self.data.pomodoro.place.open = true;
        true
    }
}

fn first_run() -> Data {
    let mut data = Data::default();
    let note = data.add_note(Look::default(), None);
    let stamp = now();
    if let Some(note) = data.note_mut(note) {
        note.title = "Start here".into();
    }
    for text in [
        "Tick me",
        "Press + for another sticky note",
        "Press the three dots, then Dress up",
    ] {
        data.add_task(note, None, text, stamp);
    }
    data
}
