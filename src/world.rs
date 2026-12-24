use std::collections::HashMap;

use eframe::egui::{Id, Pos2, Rect, Vec2, ViewportId};

use crate::{
    marks::Marks,
    model::{Data, Line, Look, Note, Phase, Place, Task, lines},
    platform,
    skin::{Dress, FONTS, Skins},
    sticky,
    store::{Loaded, Store},
    theme, when,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Win {
    Board,
    Pomodoro,
    Today,
    Quick,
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
            Self::Today => 3,
            Self::Quick => 4,
            Self::Note(id) => id + 10,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Todo,
    Today,
    Done,
    Progress,
    Looks,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Board,
    Pomodoro,
    Today,
    NewNotes,
    Note(u64),
}

pub struct Spark {
    pub from: Pos2,
    pub speed: Vec2,
    pub born: f64,
    pub frame: u32,
}

pub struct Edited {
    pub task: u64,
    pub before: String,
    pub literal: bool,
    pub chip: Option<Rect>,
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
    pub edited: Option<Edited>,
    pub focus_draft: bool,
    pub focus_title: bool,
    pub ticked: HashMap<u64, f64>,
    pub sparks: Vec<Spark>,
    pub cheer: Option<(f64, String)>,
    pub details: Option<u64>,
    pub typed: String,
    pub misheard: bool,
    pub literal: bool,
    pub picking: bool,
    pub shake: Option<(f64, Pos2)>,
    pub shake_soon: bool,
    pub gentle: bool,
    pub used: f64,
}

impl Live {
    pub fn look_into(&mut self, task: Option<u64>) {
        self.details = task;
        self.typed.clear();
        (self.misheard, self.sure) = (false, false);
    }
}

pub enum Lost {
    Moved {
        task: u64,
        from: u64,
        at: usize,
        made: Option<u64>,
        name: String,
    },
    Brought(Vec<u64>),
    Task(u64, usize, Task),
    Note(usize, Note),
    Tidied(Vec<u64>),
    Looks(Vec<(Target, Look)>),
    Plans(Vec<(u64, Option<i32>)>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carrying {
    pub task: u64,
    pub from: Win,
    pub onto: Option<u64>,
    pub outside: bool,
}

pub struct World {
    pub carrying: Option<Carrying>,
    pub newer: Option<String>,
    pub brought: Option<String>,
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
    pub news: Option<(String, String)>,
    pub quick_place: Place,
    pub quick_note: Option<u64>,
    pub search: String,
    pub weeks_back: u32,
    pub by_week: bool,
    pub tuning: bool,
    pub looks_opened: u64,
    pub rang: Vec<Win>,
    pub tray: bool,
    pub shortcut_taken: bool,
    pub phone: crate::phone::Doing,
    focus_since: Option<(i64, Option<u64>)>,
    saved: Data,
}

pub const INBOX: &str = "Inbox";
const WELCOME: &str = "Your sticky notes are separate windows. Put them anywhere on your desktop. This window lists the tasks from all of them.";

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

fn full_lines(text: &str, marks: &Marks) -> Vec<Line> {
    lines(text, marks)
        .into_iter()
        .filter(|line| !line.text.is_empty())
        .collect()
}

impl World {
    pub fn new(store: Store, quiet: bool) -> std::io::Result<Self> {
        let themes = theme::load_all(&store.folder.join("themes"));
        let loaded = store.load()?;
        let first_time = matches!(loaded, Loaded::FirstTime);
        let mut notice = None;
        let mut data = match loaded {
            Loaded::Notes(data) => data,
            Loaded::FirstTime => {
                notice = Some(WELCOME.to_owned());
                first_run()
            }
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
            carrying: None,
            newer: None,
            brought: None,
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
            news: None,
            quick_place: Place::default(),
            quick_note: None,
            search: String::new(),
            weeks_back: 0,
            by_week: false,
            tuning: false,
            looks_opened: 0,
            rang: Vec::new(),
            tray: false,
            shortcut_taken: false,
            phone: crate::phone::Doing::default(),
            focus_since: None,
        };
        if world.starts_with_pc {
            platform::start_with_pc(true);
        }
        for (note, text) in std::mem::take(&mut world.data.drafts) {
            world.add_lines(Win::Board, note, &text, &Marks::default());
        }
        world.skins.earned = world.data.best;
        world.count_finished();
        Ok(world)
    }

    pub fn keep_draft(&mut self, win: Win) {
        if let Some(live) = self.live.get_mut(&win) {
            let (note, text) = (live.draft_note, std::mem::take(&mut live.draft));
            let marks = std::mem::take(&mut live.draft_marks);
            self.add_lines(win, note, &text, &marks);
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
        self.mark_touched();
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
        if self.data.today_place.open {
            open.push(Win::Today);
        }
        if self.quick_place.open {
            open.push(Win::Quick);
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
            Win::Today => Some(&mut self.data.today_place),
            Win::Quick => Some(&mut self.quick_place),
            Win::Note(id) => self.data.note_mut(id).map(|n| &mut n.place),
        }
    }

    pub fn look(&self, win: Win) -> &Look {
        match win {
            Win::Board | Win::Quick => &self.data.board_look,
            Win::Today => &self.data.today_look,
            Win::Pomodoro => &self.data.pomodoro.look,
            Win::Note(id) => self.data.note(id).map_or(&self.data.new_look, |n| &n.look),
        }
    }

    pub fn target_look(&mut self, target: Target) -> Option<&mut Look> {
        match target {
            Target::Board => Some(&mut self.data.board_look),
            Target::Pomodoro => Some(&mut self.data.pomodoro.look),
            Target::Today => Some(&mut self.data.today_look),
            Target::NewNotes => Some(&mut self.data.new_look),
            Target::Note(id) => self.data.note_mut(id).map(|n| &mut n.look),
        }
    }

    pub fn live(&mut self, win: Win) -> &mut Live {
        self.live.entry(win).or_default()
    }

    pub fn open(&mut self, win: Win) {
        let lost = self.place(win).is_some_and(|place| place.pos.is_none());
        if lost
            && !matches!(win, Win::Board | Win::Quick)
            && let Some([x, y]) = self.data.board_place.pos
        {
            let want = [x + self.data.board_place.size[0] + 16.0, y];
            let size = self.place(win).map_or([0.0; 2], |place| place.size);
            let spot = self.open_spot(win, want, size);
            let spot = spot.unwrap_or_else(|| self.free_spot(want, 34.0));
            if let Some(place) = self.place(win) {
                place.pos = Some(spot);
            }
        }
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

    pub fn toggle(&mut self, win: Win) {
        if self.place(win).is_some_and(|place| place.open) {
            self.close(win);
        } else {
            self.open(win);
        }
    }

    pub fn go(&mut self, page: Page, filter: Option<u64>) {
        self.keep_draft(Win::Board);
        self.page = page;
        self.filter = filter;
        self.search.clear();
        let live = self.live(Win::Board);
        live.look_into(None);
        live.picking = false;
        self.tuning = false;
        self.looks_opened += u64::from(page == Page::Looks);
    }

    pub fn new_note(&mut self, from: Win) {
        let near = self.place(from).map(|p| (p.pos, p.size));
        let step = 34.0;
        let pos = match (from, near) {
            (Win::Board, Some((Some([x, y]), size))) => {
                let open = self.data.notes.iter().filter(|n| n.place.open).count() as f32;
                Some([
                    x + size[0] + 16.0 + step * (open % 6.0),
                    y + 60.0 + step * (open % 6.0),
                ])
            }
            (_, Some((Some([x, y]), _))) => Some([x + step, y + step]),
            _ => None,
        };
        let size = Place::default().size;
        let pos = pos.map(|pos| {
            let open = self.open_spot(Win::Quick, pos, size);
            open.unwrap_or_else(|| self.free_spot(pos, step))
        });
        let look = if self.data.surprise_new {
            self.surprise()
        } else {
            self.data.new_look.clone()
        };
        let id = self.data.add_note(look, pos);
        self.live(Win::Note(id)).focus_title = true;
        self.raise = Some(Win::Note(id));
    }

    fn open_spot(&mut self, own: Win, want: [f32; 2], size: [f32; 2]) -> Option<[f32; 2]> {
        let taken: Vec<_> = self
            .windows()
            .into_iter()
            .filter(|win| *win != own)
            .filter_map(|win| {
                let weight = if win == Win::Board { 4.0 } else { 1.0 };
                self.place(win).and_then(|p| Some((p.pos?, p.size, weight)))
            })
            .collect();
        let on_desk = |[x, y]: [f32; 2]| {
            let [right, bottom] = [x + size[0], y + size[1]];
            [(x, y), (right, y), (x, bottom), (right, bottom)]
                .into_iter()
                .all(|(x, y)| platform::on_desk(x, y))
        };
        let covered = |[x, y]: [f32; 2]| -> f32 {
            let along = |from: f32, long: f32, other: f32, width: f32| {
                ((from + long).min(other + width) - from.max(other) + 8.0).max(0.0)
            };
            taken
                .iter()
                .map(|([a, b], [wide, tall], weight)| {
                    along(x, size[0], *a, *wide) * along(y, size[1], *b, *tall) * weight
                })
                .sum()
        };
        if on_desk(want) && covered(want) == 0.0 {
            return Some(want);
        }
        let [left, top, wide, tall] = platform::screen()?;
        let step = 24.0;
        let across = |room: f32| (0..(room / step).max(0.0) as i32).map(move |i| i as f32 * step);
        let far = |[x, y]: [f32; 2]| (x - want[0]).powi(2) + (y - want[1]).powi(2);
        across(wide)
            .flat_map(|x| across(tall).map(move |y| [left + x + 8.0, top + y + 8.0]))
            .filter(|spot| on_desk(*spot))
            .map(|spot| (covered(spot), far(spot), spot))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|(.., spot)| spot)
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

    pub fn add_lines(&mut self, win: Win, note: Option<u64>, text: &str, marks: &Marks) {
        let lines = full_lines(text, marks);
        if !lines.is_empty() {
            let literal = std::mem::take(&mut self.live(win).literal);
            let for_today = win == Win::Today || (win == Win::Board && self.page == Page::Today);
            self.write_down(note, lines, literal, for_today);
        }
    }

    pub fn add_from_phone(&mut self, note: Option<u64>, text: &str, for_today: bool) {
        self.write_down(note, full_lines(text, &Marks::default()), false, for_today);
    }

    fn write_down(&mut self, note: Option<u64>, lines: Vec<Line>, literal: bool, for_today: bool) {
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
        let stamp = now();
        let today = when::day_of(stamp);
        for mut line in lines {
            let mut plan = when::Plan::default();
            if !literal {
                let (end, heard) = when::read(&line.text, when::local(stamp));
                plan = heard;
                line.text.truncate(end);
                line.marks = line.marks.cut(0..line.text.chars().count());
            }
            let added = self.data.add_line(note, None, line, stamp);
            if let Some(task) = added.and_then(|id| self.data.task_mut(id)) {
                task.follow(&plan, stamp);
                task.today = (for_today && plan.due.is_none()).then_some(today);
            }
        }
    }

    pub fn surprise(&self) -> Look {
        let seed = now() as u64;
        let any = |n: u64| {
            let themes: Vec<_> = self.skins.open_themes().collect();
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
        if item.done.is_some() {
            self.data.unfinish(task);
            self.live(win).ticked.remove(&task);
            return;
        }
        self.data.finish(task, stamp);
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

    pub fn move_task(&mut self, win: Win, task: u64, to: u64, time: f64) {
        if let Some((from, at)) = self.data.move_task(task, to, None) {
            let name = self.data.note(to).map_or(String::new(), Note::name);
            self.moved(win, task, from, at, None, name, time);
        }
    }

    pub fn move_to_new(&mut self, win: Win, task: u64, time: f64) {
        self.new_note(win);
        let Some(to) = self.data.notes.last().map(|n| n.id) else {
            return;
        };
        if let Some((from, at)) = self.data.move_task(task, to, None) {
            self.moved(win, task, from, at, Some(to), "a new note".into(), time);
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn moved(
        &mut self,
        win: Win,
        task: u64,
        from: u64,
        at: usize,
        made: Option<u64>,
        name: String,
        time: f64,
    ) {
        let lost = Lost::Moved {
            task,
            from,
            at,
            made,
            name,
        };
        self.lost = Some((lost, win, time));
    }

    pub fn note_under(&mut self, from: Win, spot: Pos2) -> Option<u64> {
        let own = *self.place(from)?;
        let [left, top] = own.pos?;
        let (x, y) = ((left + spot.x) * own.scale, (top + spot.y) * own.scale);
        let over = |place: &Place| {
            place.pos.is_some_and(|[left, top]| {
                let [wide, tall] = place.size;
                (left * place.scale..=(left + wide) * place.scale).contains(&x)
                    && (top * place.scale..=(top + tall) * place.scale).contains(&y)
            })
        };
        let mut hit: Vec<_> = self
            .windows()
            .into_iter()
            .filter_map(|win| {
                let place = *self.place(win)?;
                let used = self.live.get(&win).map_or(0.0, |live| live.used);
                over(&place).then_some((place.on_top, used, win))
            })
            .collect();
        hit.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        match hit.last() {
            Some((.., Win::Note(id))) => Some(*id),
            _ => None,
        }
    }

    pub fn bring_sticky_notes(&mut self, as_tasks: bool, time: f64) {
        let notes = match sticky::find(&self.store.folder) {
            sticky::Found::Notes(notes) => notes,
            sticky::Found::NoStickyNotes => {
                self.brought = Some("No Windows Sticky Notes found on this PC.".into());
                return;
            }
            sticky::Found::Unreadable => {
                self.brought =
                    Some("Could not read your Sticky Notes. Close that app and try again.".into());
                return;
            }
        };
        let kept: Vec<u64> = self.data.notes.iter().map(|n| n.id).collect();
        self.data.brought.retain(|(_, id)| kept.contains(id));
        let stamp = now();
        let mut made = Vec::new();
        for sticky in &notes {
            if self.data.brought.iter().any(|(id, _)| *id == sticky.id) {
                continue;
            }
            let id = self.data.add_note(self.data.new_look.clone(), None);
            if as_tasks {
                for (line, done) in sticky.as_tasks() {
                    let task = self.data.add_line(id, None, line, stamp);
                    if let Some(task) = task.and_then(|task| self.data.task_mut(task)) {
                        task.done = done.then_some(sticky.changed.unwrap_or(stamp));
                    }
                }
            } else {
                self.data.add_line(id, None, sticky.as_text(), stamp);
            }
            if let Some(place) = self.place(Win::Note(id)) {
                place.open = false;
            }
            if sticky.open {
                self.open(Win::Note(id));
            }
            self.data.brought.push((sticky.id.clone(), id));
            made.push(id);
        }
        self.brought = Some(match made.len() {
            0 if notes.is_empty() => "Your Sticky Notes are empty.".into(),
            0 => "Every Sticky Note is already here.".into(),
            1 => "Copied 1 note. Find it under Notes on the left.".into(),
            n => format!("Copied {n} notes. Find them under Notes on the left."),
        });
        if !made.is_empty() {
            self.raise = Some(Win::Board);
            self.lost = Some((Lost::Brought(made), Win::Board, time));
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
            Some((
                Lost::Moved {
                    task,
                    from,
                    at,
                    made,
                    ..
                },
                ..,
            )) => {
                self.data.move_task(task, from, Some(at));
                self.data
                    .notes
                    .retain(|n| Some(n.id) != made || !n.tasks.is_empty() || !n.title.is_empty());
            }
            Some((Lost::Brought(ids), ..)) => {
                self.data.notes.retain(|n| !ids.contains(&n.id));
                self.data.brought.retain(|(_, id)| !ids.contains(id));
                self.brought = None;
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
            Some((Lost::Plans(plans), ..)) => {
                for (task, day) in plans {
                    if let Some(task) = self.data.task_mut(task) {
                        task.today = day;
                    }
                }
            }
            None => {}
        }
    }

    pub fn plan_for(&mut self, win: Win, tasks: &[u64], day: i32, time: f64) {
        let mut old = Vec::new();
        for id in tasks {
            if let Some(task) = self.data.task_mut(*id) {
                old.push((*id, task.today.replace(day)));
            }
        }
        self.lost = Some((Lost::Plans(old), win, time));
    }

    pub fn dress_everything(&mut self, look: &Look, time: f64) {
        let mut targets = vec![
            Target::Board,
            Target::Pomodoro,
            Target::Today,
            Target::NewNotes,
        ];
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
        let pomo = &mut self.data.pomodoro;
        pomo.task = Some(task);
        if pomo.phase != Phase::Focus {
            pomo.phase = Phase::Focus;
            pomo.restart();
        }
        if pomo.ends.is_none() {
            pomo.toggle(now());
        }
        self.open(Win::Pomodoro);
    }

    pub fn answer(&mut self, ask: &str) {
        match ask {
            "add" => self.ask_quickly(),
            "today" => self.open(Win::Today),
            "pomodoro" => self.open(Win::Pomodoro),
            "quit" => self.quit = true,
            _ => self.open(Win::Board),
        }
    }

    pub fn ask_quickly(&mut self) {
        if self.quick_place.open {
            self.quick_place.open = false;
            return;
        }
        let size = [520.0, 124.0];
        let pos = platform::main_screen()
            .map(|[wide, tall]| [(wide - size[0]) / 2.0, (tall * 0.24).round()]);
        self.quick_place = Place {
            pos,
            size,
            on_top: true,
            ..Place::default()
        };
        self.quick_note = None;
        self.live(Win::Quick).focus_draft = true;
        self.open(Win::Quick);
    }

    fn mark_touched(&mut self) {
        let stamp = now();
        for note in &mut self.data.notes {
            let before = self.saved.notes.iter().find(|n| n.id == note.id);
            if note.touched == 0 || before.is_none_or(|before| !note.same_work(before)) {
                note.touched = stamp;
            }
        }
    }

    pub fn count_finished(&mut self) {
        let finished = self.data.finished();
        if finished <= self.data.best {
            return;
        }
        let won: Vec<_> = self
            .skins
            .themes
            .iter()
            .filter(|t| t.spec.unlock > self.data.best && t.spec.unlock <= finished)
            .map(|t| (t.id.clone(), t.spec.name.clone()))
            .collect();
        self.data.best = finished;
        self.skins.earned = finished;
        if let Some((id, _)) = won.last() {
            let names: Vec<_> = won.iter().map(|(_, name)| name.as_str()).collect();
            self.news = Some((id.clone(), names.join(" and ")));
        }
    }

    pub fn ring(&mut self, time: f64) -> bool {
        let stamp = now();
        let mut rang = Vec::new();
        for note in &mut self.data.notes {
            for task in &mut note.tasks {
                if task.wants_to_ring(stamp) {
                    (task.rung, task.ringing, task.snooze) = (true, true, None);
                    note.place.open = true;
                    rang.push(Win::Note(note.id));
                }
            }
        }
        rang.dedup();
        for win in &rang {
            let live = self.live(*win);
            live.gentle = !live.shown;
            live.shake_soon = true;
            live.menu = false;
            live.look_into(None);
            live.cheer = Some((time + 6.0, "Oi!".into()));
        }
        if !rang.is_empty() && self.data.settings.sound {
            platform::alarm();
        }
        self.rang.extend(&rang);
        !rang.is_empty()
    }

    pub fn ringing(&self, win: Win) -> Option<&Task> {
        let Win::Note(id) = win else {
            return None;
        };
        let tasks = &self.data.note(id)?.tasks;
        tasks.iter().find(|t| t.ringing && t.open())
    }

    pub fn wild(&self, win: Win) -> u8 {
        match win {
            Win::Note(id) if self.data.settings.wild => {
                self.data.note(id).map_or(0, |note| note.wild(now()))
            }
            _ => 0,
        }
    }

    pub fn new_day(&mut self) {
        let today = when::day_of(now());
        let before = std::mem::replace(&mut self.data.last_day, today);
        if before == today {
            return;
        }
        for task in self.data.notes.iter_mut().flat_map(|n| &mut n.tasks) {
            if task.next.is_some() && task.done.is_some_and(|at| when::day_of(at) < today) {
                task.tidied = true;
            }
        }
        self.data.focus_days.retain(|(day, _)| *day > today - 800);
        let used = self.data.today_place.pos.is_some();
        if used && self.data.settings.morning {
            let live = self.live(Win::Today);
            live.gentle = !live.shown;
            live.picking = true;
            self.data.today_place.open = true;
            self.rang.push(Win::Today);
        }
    }

    pub fn count_focus(&mut self) {
        let stamp = now();
        let pomo = &self.data.pomodoro;
        let running = pomo.phase == Phase::Focus && pomo.ends.is_some();
        let (task, ends) = (pomo.task, pomo.ends.unwrap_or(stamp));
        let Some((since, on)) = self.focus_since else {
            self.focus_since = running.then_some((stamp, task));
            return;
        };
        let upto = stamp.min(ends);
        if running && on == task && upto - since < 60_000 && ends > stamp {
            return;
        }
        let spent = (upto - since).clamp(0, self.data.pomodoro.length(Phase::Focus));
        if let Some(task) = on.and_then(|id| self.data.task_mut(id)) {
            task.spent += spent;
        }
        let today = when::day_of(stamp);
        match self.data.focus_days.last_mut() {
            Some((day, total)) if *day == today => *total += spent,
            _ => self.data.focus_days.push((today, spent)),
        }
        self.focus_since = (running && ends > stamp).then_some((stamp, task));
    }

    pub fn run_pomodoro(&mut self) -> bool {
        self.count_focus();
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
        "Click the box to finish this",
        "Type below to add one, like: call Sam friday 3pm",
        "Click the dots beside a task for dates and reminders",
        "Press + at the top for another note",
        "Press Ctrl+Alt+N in any program to add a task",
    ] {
        data.add_task(note, None, text, stamp);
    }
    if let Some([wide, tall]) = platform::main_screen() {
        let (note, board) = (Place::default().size, data.board_place.size);
        let room = wide - note[0] - board[0] - 16.0;
        let beside = note[0] + 32.0;
        let left = if room / 2.0 < beside {
            room - beside
        } else {
            room / 2.0
        };
        let left = left.max(8.0);
        let top = ((tall - board[1]) / 2.0).max(8.0);
        data.notes[0].place.pos = Some([left, top]);
        data.board_place.pos = Some([left + note[0] + 16.0, top]);
    }
    data
}
