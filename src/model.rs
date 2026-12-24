use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::{
    marks::Marks,
    when::{self, Due, Plan, Repeat},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    #[serde(default = "theme_before_dark")]
    pub theme: String,
    pub critter: Option<String>,
    pub tick: Option<String>,
    pub drift: Option<String>,
    pub scene: Option<String>,
    pub font: Option<String>,
    pub ink: Option<[u8; 3]>,
    pub hue: i32,
    pub strength: f32,
    pub light: f32,
    pub text: f32,
    pub pixel: u8,
    pub solid: f32,
    #[serde(default = "lively")]
    pub weird: u8,
}

fn theme_before_dark() -> String {
    "plain".into()
}

fn lively() -> u8 {
    2
}

impl Default for Look {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            critter: None,
            tick: None,
            drift: None,
            scene: None,
            font: None,
            ink: None,
            hue: 0,
            strength: 1.0,
            light: 0.0,
            text: 1.0,
            pixel: 3,
            solid: 1.0,
            weird: 0,
        }
    }
}

impl Look {
    pub fn of(theme: &str) -> Self {
        let weird = match theme {
            "light" | "dark" | "linen" | "slate" | "sage" | "mono" | "graphite" | "navy" => 0,
            _ => lively(),
        };
        Self {
            theme: theme.into(),
            weird,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub id: u64,
    pub text: String,
    pub made: i64,
    pub done: Option<i64>,
    pub tidied: bool,
    pub rounds: u32,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plain: bool,
    #[serde(skip_serializing_if = "Marks::is_empty")]
    pub marks: Marks,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<Due>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub asleep: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rung: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ringing: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snooze: Option<i64>,
    #[serde(skip_serializing_if = "is_zero")]
    pub urgent: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub today: Option<i32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    #[serde(skip_serializing_if = "nothing")]
    pub spent: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Step {
    pub text: String,
    pub done: bool,
}

fn is_zero(level: &u8) -> bool {
    *level == 0
}

fn nothing(spent: &i64) -> bool {
    *spent == 0
}

impl Task {
    pub fn open(&self) -> bool {
        self.done.is_none() && !self.plain
    }

    pub fn sleeping(&self, today: i32) -> bool {
        self.asleep && self.done.is_none() && self.due.is_some_and(|due| due.day > today)
    }

    pub fn set_due(&mut self, due: Option<Due>, now: i64) {
        self.due = due;
        self.snooze = None;
        self.ringing = false;
        self.asleep = false;
        self.rung = due.is_none_or(|due| due.rings_at() <= now);
        if due.is_none() {
            self.repeat = None;
        }
    }

    pub fn follow(&mut self, plan: &Plan, now: i64) {
        if plan.due.is_some() {
            self.set_due(plan.due, now);
            self.repeat = plan.repeat;
        }
        self.urgent = self.urgent.max(plan.urgent);
    }

    pub fn wants_to_ring(&self, now: i64) -> bool {
        self.open()
            && !self.rung
            && self
                .due
                .is_some_and(|due| self.snooze.unwrap_or(due.rings_at()) <= now)
    }

    pub fn for_today(&self, today: i32) -> bool {
        !self.plain
            && !self.sleeping(today)
            && (self.today == Some(today) || (self.due_by(today) && self.fresh(today)))
    }

    fn fresh(&self, today: i32) -> bool {
        self.done.is_none_or(|at| when::day_of(at) == today)
    }

    fn due_by(&self, today: i32) -> bool {
        self.due.is_some_and(|due| due.day <= today)
    }

    pub fn may_be_picked(&self, today: i32) -> bool {
        self.open() && !self.sleeping(today) && !self.left_over(today) && !self.due_by(today)
    }

    pub fn left_over(&self, today: i32) -> bool {
        self.open() && self.today.is_some_and(|day| day < today) && !self.due_by(today)
    }

    pub fn holds(&self, search: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(search);
        match search {
            "!" => self.urgent > 0,
            "!!" => self.urgent > 1,
            _ => has(&self.text) || self.steps.iter().any(|step| has(&step.text)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    pub open: bool,
    pub on_top: bool,
    pub pos: Option<[f32; 2]>,
    pub scale: f32,
    pub size: [f32; 2],
}

impl Default for Place {
    fn default() -> Self {
        Self {
            open: false,
            on_top: false,
            pos: None,
            scale: 0.0,
            size: [310.0, 390.0],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub tasks: Vec<Task>,
    pub look: Look,
    pub place: Place,
    pub touched: i64,
}

impl Note {
    pub fn left(&self) -> usize {
        let today = when::day_of(chrono::Utc::now().timestamp_millis());
        self.tasks
            .iter()
            .filter(|t| t.open() && !t.sleeping(today))
            .count()
    }

    pub fn wild(&self, now: i64) -> u8 {
        let today = when::day_of(now);
        if self.touched == 0 {
            return 0;
        }
        let touched = when::day_of(self.touched);
        let waiting = self.tasks.iter().filter(|t| t.open());
        let since = waiting
            .map(|t| t.due.map_or(touched, |due| due.day.max(touched)))
            .min()
            .unwrap_or(today);
        match today - since {
            ..3 => 0,
            3..5 => 1,
            5..8 => 2,
            _ => 3,
        }
    }

    pub fn same_work(&self, other: &Self) -> bool {
        self.title == other.title
            && self.tasks.len() == other.tasks.len()
            && self.tasks.iter().zip(&other.tasks).all(|(a, b)| {
                a.text == b.text && a.done == b.done && a.steps == b.steps && a.urgent == b.urgent
            })
    }

    pub fn name(&self) -> String {
        if !self.title.trim().is_empty() {
            return self.title.trim().to_owned();
        }
        self.tasks
            .iter()
            .flat_map(|t| t.text.lines())
            .find(|line| !line.trim().is_empty())
            .map_or("Untitled note".into(), |line| line.trim().to_owned())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    #[default]
    Focus,
    Short,
    Long,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pomodoro {
    pub focus: u32,
    pub short: u32,
    pub long: u32,
    pub rounds: u32,
    pub sound: bool,
    pub phase: Phase,
    pub ends: Option<i64>,
    pub left: i64,
    pub finished: u32,
    pub payoff: bool,
    pub task: Option<u64>,
    pub look: Look,
    pub place: Place,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            focus: 25,
            short: 5,
            long: 15,
            rounds: 4,
            sound: true,
            phase: Phase::Focus,
            ends: None,
            left: 25 * 60_000,
            finished: 0,
            payoff: false,
            task: None,
            look: Look::default(),
            place: Place {
                on_top: true,
                size: [270.0, 440.0],
                ..Place::default()
            },
        }
    }
}

impl Pomodoro {
    pub fn length(&self, phase: Phase) -> i64 {
        let minutes = match phase {
            Phase::Focus => self.focus,
            Phase::Short => self.short,
            Phase::Long => self.long,
        };
        i64::from(minutes.max(1)) * 60_000
    }

    pub fn left_at(&self, now: i64) -> i64 {
        self.ends
            .map_or(self.left, |ends| ends - now)
            .clamp(0, self.length(self.phase))
    }

    pub fn progress(&self, now: i64) -> f32 {
        1.0 - self.left_at(now) as f32 / self.length(self.phase) as f32
    }

    pub fn toggle(&mut self, now: i64) {
        self.payoff = false;
        match self.ends.take() {
            Some(ends) => self.left = (ends - now).clamp(0, self.length(self.phase)),
            None => self.ends = Some(now + self.left),
        }
    }

    pub fn restart(&mut self) {
        self.ends = None;
        self.payoff = false;
        self.left = self.length(self.phase);
    }

    pub fn skip(&mut self) {
        let next = match self.phase {
            Phase::Focus if (self.finished + 1).is_multiple_of(self.rounds.max(1)) => Phase::Long,
            Phase::Focus => Phase::Short,
            _ => Phase::Focus,
        };
        self.go(next);
    }

    pub fn length_changed(&mut self, before: i64, now: i64) {
        let length = self.length(self.phase);
        if length == before {
            return;
        }
        match &mut self.ends {
            Some(ends) => *ends = now + (*ends - now + length - before).max(60_000),
            None => self.left = (self.left + length - before).max(60_000),
        }
    }

    pub fn finish_if_due(&mut self, now: i64) -> Option<Phase> {
        if self.ends.is_none_or(|ends| ends > now) {
            return None;
        }
        let over = self.phase;
        if over == Phase::Focus {
            self.finished += 1;
        }
        let next = match over {
            Phase::Focus if self.finished.is_multiple_of(self.rounds.max(1)) => Phase::Long,
            Phase::Focus => Phase::Short,
            _ => Phase::Focus,
        };
        self.go(next);
        self.payoff = true;
        Some(over)
    }

    fn go(&mut self, phase: Phase) {
        self.phase = phase;
        self.restart();
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub next_id: u64,
    pub notes: Vec<Note>,
    pub board_look: Look,
    pub board_place: Place,
    pub pomodoro: Pomodoro,
    pub new_look: Look,
    pub surprise_new: bool,
    pub wardrobe: Vec<(String, Look)>,
    pub drafts: Vec<(Option<u64>, String)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub finished_and_deleted: Vec<i64>,
    pub today_look: Look,
    pub today_place: Place,
    pub focus_days: Vec<(i32, i64)>,
    pub best: usize,
    pub last_day: i32,
    pub told_about_tray: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub brought: Vec<(String, u64)>,
    pub settings: Settings,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub shortcut: String,
    pub stay: bool,
    pub sound: bool,
    pub wild: bool,
    pub morning: bool,
    pub by_date: bool,
    pub phone: bool,
    pub phone_key: String,
    pub newer: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub skipped: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: crate::platform::SHORTCUTS[0].0.into(),
            stay: true,
            sound: true,
            wild: true,
            morning: true,
            by_date: false,
            phone: false,
            phone_key: String::new(),
            newer: true,
            skipped: String::new(),
        }
    }
}

impl Default for Data {
    fn default() -> Self {
        Self {
            next_id: 1,
            notes: Vec::new(),
            board_look: Look::default(),
            board_place: Place {
                size: [860.0, 620.0],
                ..Place::default()
            },
            pomodoro: Pomodoro::default(),
            new_look: Look::default(),
            surprise_new: false,
            wardrobe: Vec::new(),
            drafts: Vec::new(),
            finished_and_deleted: Vec::new(),
            today_look: Look::default(),
            today_place: Place::default(),
            focus_days: Vec::new(),
            best: 0,
            last_day: 0,
            told_about_tray: false,
            brought: Vec::new(),
            settings: Settings::default(),
        }
    }
}

impl Data {
    pub fn id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    pub fn note(&self, id: u64) -> Option<&Note> {
        self.notes.iter().find(|n| n.id == id)
    }

    pub fn note_mut(&mut self, id: u64) -> Option<&mut Note> {
        self.notes.iter_mut().find(|n| n.id == id)
    }

    pub fn task(&self, id: u64) -> Option<&Task> {
        self.notes
            .iter()
            .flat_map(|n| &n.tasks)
            .find(|t| t.id == id)
    }

    pub fn task_mut(&mut self, id: u64) -> Option<&mut Task> {
        self.notes
            .iter_mut()
            .flat_map(|n| &mut n.tasks)
            .find(|t| t.id == id)
    }

    pub fn add_note(&mut self, look: Look, pos: Option<[f32; 2]>) -> u64 {
        let id = self.id();
        self.notes.push(Note {
            id,
            look,
            place: Place {
                open: true,
                pos,
                ..Place::default()
            },
            ..Note::default()
        });
        id
    }

    pub fn add_task(&mut self, note: u64, after: Option<u64>, text: &str, now: i64) -> Option<u64> {
        self.add_line(
            note,
            after,
            Line {
                text: text.to_owned(),
                ..Line::default()
            },
            now,
        )
    }

    pub fn add_line(&mut self, note: u64, after: Option<u64>, line: Line, now: i64) -> Option<u64> {
        let id = self.id();
        let tasks = &mut self.note_mut(note)?.tasks;
        let at = after
            .and_then(|task| tasks.iter().position(|t| t.id == task))
            .map_or(tasks.len(), |i| i + 1);
        tasks.insert(
            at,
            Task {
                id,
                text: line.text,
                marks: line.marks,
                plain: line.plain,
                made: now,
                ..Task::default()
            },
        );
        Some(id)
    }

    pub fn move_task(&mut self, task: u64, to: u64, at: Option<usize>) -> Option<(u64, usize)> {
        self.note(to)?;
        let (from, was) = self.notes.iter().find_map(|note| {
            let at = note.tasks.iter().position(|t| t.id == task)?;
            Some((note.id, at))
        })?;
        if from == to {
            return None;
        }
        let item = self.note_mut(from)?.tasks.remove(was);
        let tasks = &mut self.note_mut(to)?.tasks;
        tasks.insert(at.unwrap_or(tasks.len()).min(tasks.len()), item);
        Some((from, was))
    }

    pub fn write_task(
        &mut self,
        note: u64,
        task: u64,
        text: &str,
        marks: &Marks,
        now: i64,
    ) -> Option<u64> {
        let item = self.task_mut(task)?;
        if item.plain {
            item.text = text.to_owned();
            item.marks = marks.clone();
            return None;
        }
        let first = text.split('\n').next()?.trim_end_matches('\r');
        item.text = first.to_owned();
        item.marks = marks.cut(0..first.chars().count());
        let mut last = task;
        let mut added = None;
        for line in lines(text, marks).into_iter().skip(1) {
            last = self.add_line(note, Some(last), line, now)?;
            added = Some(last);
        }
        added
    }

    pub fn into_text(&mut self, note: u64, task: u64, spot: usize) -> Option<(u64, usize)> {
        let tasks = &mut self.note_mut(note)?.tasks;
        let at = tasks.iter().position(|t| t.id == task)?;
        tasks[at].plain = true;
        tasks[at].done = None;
        (tasks[at].due, tasks[at].repeat, tasks[at].today) = (None, None, None);
        let mut spot = spot;
        let mut keep = at;
        if let Some(before) = tasks[..at].iter().rposition(|t| !t.tidied)
            && tasks[before].plain
        {
            spot += tasks[before].text.chars().count() + 1;
            let gone = tasks.remove(at);
            tasks[before].join(&gone);
            keep = before;
        }
        let after = tasks[keep + 1..].iter().position(|t| !t.tidied);
        if let Some(after) = after.map(|i| i + keep + 1)
            && tasks[after].plain
        {
            let gone = tasks.remove(after);
            tasks[keep].join(&gone);
        }
        Some((tasks[keep].id, spot))
    }

    pub fn into_tasks(
        &mut self,
        note: u64,
        task: u64,
        chosen: Range<usize>,
        now: i64,
    ) -> Option<(u64, usize)> {
        let block = self.task(task)?.clone();
        let letters: Vec<char> = block.text.chars().collect();
        let end = chosen.end.min(letters.len());
        let start = chosen.start.min(end);
        let from = letters[..start]
            .iter()
            .rposition(|c| *c == '\n')
            .map_or(0, |i| i + 1);
        let to = letters[end..]
            .iter()
            .position(|c| *c == '\n')
            .map_or(letters.len(), |i| i + end);
        let part = |range: Range<usize>| Line {
            text: letters[range.clone()].iter().collect(),
            marks: block.marks.cut(range),
            plain: true,
        };
        let middle = part(from..to);
        let mut pieces = Vec::new();
        if from > 0 {
            pieces.push(part(0..from - 1));
        }
        let mut made = lines(&middle.text, &middle.marks);
        if made.len() > 1 {
            made.retain(|line| !line.text.is_empty());
        }
        if made.is_empty() {
            made.push(Line::default());
        }
        let count = pieces.len() + made.len();
        pieces.extend(made);
        if to < letters.len() {
            pieces.push(part(to + 1..letters.len()));
        }
        let mut last = task;
        let mut focus = task;
        for (i, piece) in pieces.into_iter().enumerate() {
            if i == 0 {
                let item = self.task_mut(task)?;
                (item.text, item.marks, item.plain) = (piece.text, piece.marks, piece.plain);
            } else {
                last = self.add_line(note, Some(last), piece, now)?;
            }
            if i + 1 == count {
                focus = last;
            }
        }
        Some((focus, usize::MAX))
    }

    pub fn finish(&mut self, task: u64, now: i64) {
        let Some(item) = self.task_mut(task) else {
            return;
        };
        item.done = Some(now);
        (item.ringing, item.snooze) = (false, None);
        let (Some(repeat), Some(due)) = (item.repeat, item.due) else {
            return;
        };
        let today = when::day_of(now);
        let day = repeat.after(due.day, today);
        let copy = Task {
            made: now,
            done: None,
            rounds: 0,
            spent: 0,
            next: None,
            today: None,
            tidied: false,
            rung: false,
            asleep: true,
            due: Some(Due { day, ..due }),
            steps: item
                .steps
                .iter()
                .map(|step| Step {
                    done: false,
                    ..step.clone()
                })
                .collect(),
            ..item.clone()
        };
        let id = self.id();
        for note in &mut self.notes {
            if let Some(at) = note.tasks.iter().position(|t| t.id == task) {
                note.tasks[at].next = Some(id);
                note.tasks.insert(at + 1, Task { id, ..copy });
                return;
            }
        }
    }

    pub fn unfinish(&mut self, task: u64) {
        let Some(item) = self.task_mut(task) else {
            return;
        };
        (item.done, item.tidied) = (None, false);
        let (next, text) = (item.next.take(), item.text.clone());
        for note in &mut self.notes {
            note.tasks
                .retain(|t| Some(t.id) != next || t.done.is_some() || t.text != text);
        }
    }

    pub fn done_days(&self) -> Vec<chrono::NaiveDate> {
        let kept = self.notes.iter().flat_map(|n| &n.tasks);
        kept.filter_map(|t| t.done.as_ref())
            .chain(&self.finished_and_deleted)
            .map(|at| when::local(*at).date_naive())
            .collect()
    }

    pub fn finished(&self) -> usize {
        let kept = self.notes.iter().flat_map(|n| &n.tasks);
        kept.filter(|t| t.done.is_some()).count() + self.finished_and_deleted.len()
    }

    pub fn bring_back(&mut self, stamps: impl IntoIterator<Item = i64>) {
        for stamp in stamps {
            let list = &mut self.finished_and_deleted;
            if let Some(i) = list.iter().rposition(|at| *at == stamp) {
                list.remove(i);
            }
        }
    }

    pub fn clean(&mut self) {
        let mut seen = std::collections::HashSet::new();
        let mut top = self.next_id;
        for note in &mut self.notes {
            top = top.max(note.id + 1);
            note.tasks.retain(|t| !t.text.trim().is_empty());
            for task in &note.tasks {
                top = top.max(task.id + 1);
            }
        }
        self.next_id = top;
        self.notes.retain(|n| seen.insert(n.id));
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub text: String,
    pub marks: Marks,
    pub plain: bool,
}

impl Task {
    fn join(&mut self, other: &Task) {
        let count = self.text.chars().count();
        self.marks = self.marks.join(count, &other.marks);
        self.text.push('\n');
        self.text.push_str(&other.text);
    }
}

pub fn lines(text: &str, marks: &Marks) -> Vec<Line> {
    let mut at = 0;
    text.split('\n')
        .map(|line| {
            let words = strip_bullet(line);
            let skipped = line[..line.trim_end().len() - words.len()].chars().count();
            let from = at + skipped;
            at += line.chars().count() + 1;
            Line {
                text: words.to_owned(),
                marks: marks.cut(from..from + words.chars().count()),
                plain: false,
            }
        })
        .collect()
}

pub fn strip_bullet(line: &str) -> &str {
    let line = line.trim();
    ["- [ ] ", "- [x] ", "- ", "* ", "• ", "•"]
        .iter()
        .find_map(|mark| line.strip_prefix(mark))
        .unwrap_or(line)
        .trim()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marks::BOLD;

    fn with_note() -> (Data, u64) {
        let mut data = Data::default();
        let note = data.add_note(Look::default(), None);
        (data, note)
    }

    #[test]
    fn a_saved_look_keeps_its_old_meaning_while_new_ones_are_dark() {
        let saved: Look = serde_json::from_str("{}").unwrap();
        assert_eq!((saved.theme.as_str(), saved.weird), ("plain", 2));
        let new = Look::default();
        assert_eq!((new.theme.as_str(), new.weird), ("dark", 0));
        for calm in [
            "light", "linen", "slate", "sage", "mono", "graphite", "navy",
        ] {
            assert_eq!(Look::of(calm).weird, 0);
        }
        assert_eq!(Look::of("ghost").weird, 2);
    }

    #[test]
    fn a_task_moves_to_another_note_and_back() {
        let (mut data, from) = with_note();
        let to = data.add_note(Look::default(), None);
        let first = data.add_task(from, None, "a", 1).unwrap();
        data.add_task(from, None, "b", 1);
        data.add_task(to, None, "z", 1);
        assert_eq!(data.move_task(first, to, None), Some((from, 0)));
        assert_eq!(data.move_task(first, to, None), None);
        assert_eq!(data.move_task(first, 999, None), None);
        let texts = |data: &Data, note: usize| -> Vec<String> {
            data.notes[note]
                .tasks
                .iter()
                .map(|t| t.text.clone())
                .collect()
        };
        assert_eq!(texts(&data, 1), ["z", "a"]);
        assert_eq!(data.move_task(first, from, Some(0)), Some((to, 1)));
        assert_eq!(texts(&data, 0), ["a", "b"]);
    }

    #[test]
    fn enter_splits_a_task_in_place() {
        let (mut data, note) = with_note();
        let first = data.add_task(note, None, "ab", 1).unwrap();
        data.add_task(note, None, "z", 1);
        let new = data
            .write_task(note, first, "a\nb", &Marks::default(), 2)
            .unwrap();
        let texts: Vec<_> = data.notes[0]
            .tasks
            .iter()
            .map(|t| t.text.as_str())
            .collect();
        assert_eq!(texts, ["a", "b", "z"]);
        assert_eq!(data.task(new).unwrap().text, "b");
    }

    #[test]
    fn a_pasted_list_becomes_tasks() {
        let (mut data, note) = with_note();
        let first = data.add_task(note, None, "", 1).unwrap();
        data.write_task(note, first, "one\r\n- two\r\n• three", &Marks::default(), 2);
        let texts: Vec<_> = data.notes[0]
            .tasks
            .iter()
            .map(|t| t.text.as_str())
            .collect();
        assert_eq!(texts, ["one", "two", "three"]);
    }

    fn texts(data: &Data) -> Vec<(&str, bool)> {
        data.notes[0]
            .tasks
            .iter()
            .map(|t| (t.text.as_str(), t.plain))
            .collect()
    }

    #[test]
    fn styles_follow_their_words_when_a_task_splits() {
        let (mut data, note) = with_note();
        let first = data.add_task(note, None, "", 1).unwrap();
        let marks = Marks::default().toggle(11, 4..11, BOLD);
        data.write_task(note, first, "abc\n- d e  ", &marks, 2);
        let tasks = &data.notes[0].tasks;
        assert!(tasks[0].marks.is_empty());
        assert_eq!(tasks[1].text, "d e");
        assert_eq!(tasks[1].marks, Marks::default().toggle(3, 0..3, BOLD));
    }

    #[test]
    fn enter_stays_inside_plain_text() {
        let (mut data, note) = with_note();
        let first = data.add_task(note, None, "x", 1).unwrap();
        data.into_text(note, first, 0);
        let none = Marks::default();
        assert_eq!(data.write_task(note, first, "x\n\n- y", &none, 2), None);
        assert_eq!(texts(&data), [("x\n\n- y", true)]);
        assert_eq!(data.notes[0].left(), 0);
    }

    #[test]
    fn only_the_chosen_lines_become_tasks() {
        let (mut data, note) = with_note();
        let first = data.add_task(note, None, "a", 1).unwrap();
        data.into_text(note, first, 0);
        data.write_task(note, first, "a\nbb\n- cc\nd", &Marks::default(), 2);
        let (focus, _) = data.into_tasks(note, first, 3..6, 3).unwrap();
        assert_eq!(
            texts(&data),
            [("a", true), ("bb", false), ("cc", false), ("d", true)]
        );
        assert_eq!(data.task(focus).unwrap().text, "cc");
    }

    #[test]
    fn an_empty_line_becomes_an_empty_task() {
        let (mut data, note) = with_note();
        let first = data.add_task(note, None, "", 1).unwrap();
        data.into_text(note, first, 0);
        data.write_task(note, first, "a\n", &Marks::default(), 2);
        let (focus, _) = data.into_tasks(note, first, 2..2, 3).unwrap();
        assert_eq!(texts(&data), [("a", true), ("", false)]);
        assert_eq!(data.task(focus).unwrap().text, "");
    }

    #[test]
    fn text_blocks_that_touch_become_one() {
        let (mut data, note) = with_note();
        let ids: Vec<_> = ["one", "two", "three"]
            .map(|text| data.add_task(note, None, text, 1).unwrap())
            .into();
        data.into_text(note, ids[0], 0);
        data.into_text(note, ids[2], 0);
        assert_eq!(data.into_text(note, ids[1], 1), Some((ids[0], 5)));
        assert_eq!(texts(&data), [("one\ntwo\nthree", true)]);
    }

    #[test]
    fn four_rounds_earn_a_long_break() {
        let mut pomo = Pomodoro::default();
        let mut now = 0;
        let mut breaks = Vec::new();
        for _ in 0..4 {
            pomo.toggle(now);
            now += 25 * 60_000;
            assert_eq!(pomo.finish_if_due(now), Some(Phase::Focus));
            breaks.push(pomo.phase);
            pomo.toggle(now);
            now += 15 * 60_000;
            assert!(pomo.finish_if_due(now).is_some());
        }
        assert_eq!(
            breaks,
            [Phase::Short, Phase::Short, Phase::Short, Phase::Long]
        );
        assert_eq!(pomo.finished, 4);
    }

    #[test]
    fn pausing_keeps_the_time_left() {
        let mut pomo = Pomodoro::default();
        pomo.toggle(0);
        pomo.toggle(60_000);
        assert_eq!(pomo.left_at(9_000_000), 24 * 60_000);
        assert_eq!(pomo.finish_if_due(i64::MAX), None);
    }

    #[test]
    fn changing_a_length_respects_the_round_in_progress() {
        let minute = 60_000;
        let mut pomo = Pomodoro::default();
        let before = pomo.length(Phase::Focus);
        pomo.focus = 30;
        pomo.length_changed(before, 0);
        assert_eq!(pomo.left, 30 * minute);

        pomo.toggle(0);
        let before = pomo.length(Phase::Focus);
        pomo.focus = 5;
        pomo.length_changed(before, minute);
        assert_eq!(pomo.ends, Some(5 * minute));

        pomo.toggle(2 * minute);
        let before = pomo.length(Phase::Focus);
        pomo.short = 9;
        pomo.length_changed(before, 2 * minute);
        assert_eq!(pomo.left, 3 * minute);
    }

    #[test]
    fn a_repeating_task_comes_back_and_can_be_unticked() {
        let (mut data, note) = with_note();
        let first = data.add_task(note, None, "bins", 1).unwrap();
        let now = 1_800_000_000_000;
        let today = when::day_of(now);
        let task = data.task_mut(first).unwrap();
        task.set_due(
            Some(Due {
                day: today,
                minute: None,
            }),
            now,
        );
        task.repeat = Some(Repeat::Day);
        data.finish(first, now);
        assert_eq!(data.notes[0].tasks.len(), 2);
        let copy = data.notes[0].tasks[1].clone();
        assert_eq!(copy.due.unwrap().day, today + 1);
        assert!(copy.sleeping(today) && !copy.sleeping(today + 1));
        assert!(!copy.wants_to_ring(now) && copy.wants_to_ring(now + 3 * 86_400_000));
        data.unfinish(first);
        assert_eq!(data.notes[0].tasks.len(), 1);
        assert_eq!(data.notes[0].tasks[0].next, None);
    }

    #[test]
    fn a_reminder_rings_once_and_can_wait() {
        let mut task = Task::default();
        let now = 1_800_000_000_000;
        let due = Due {
            day: when::day_of(now) + 1,
            minute: Some(600),
        };
        task.set_due(Some(due), now);
        let at = due.rings_at();
        assert!(!task.wants_to_ring(at - 1) && task.wants_to_ring(at));
        task.rung = true;
        assert!(!task.wants_to_ring(at));
        (task.rung, task.snooze) = (false, Some(at + 600_000));
        assert!(!task.wants_to_ring(at + 1) && task.wants_to_ring(at + 600_000));
        task.set_due(Some(due), at + 5);
        assert!(!task.wants_to_ring(at + 5));
    }

    #[test]
    fn only_neglected_notes_go_wild() {
        let (mut data, note) = with_note();
        let task = data.add_task(note, None, "x", 1).unwrap();
        let day = 86_400_000;
        let now = 1_800_000_000_000;
        data.notes[0].touched = now;
        let wild: Vec<u8> = (0..10)
            .map(|days| data.notes[0].wild(now + days * day))
            .collect();
        assert_eq!(wild, [0, 0, 0, 1, 1, 2, 2, 2, 3, 3]);
        data.finish(task, now);
        assert_eq!(data.notes[0].wild(now + 9 * day), 0);
    }

    #[test]
    fn old_files_still_open() {
        let data: Data = serde_json::from_str(r#"{"notes":[{"id":7,"title":"Work"}]}"#).unwrap();
        assert_eq!(data.notes[0].name(), "Work");
        assert_eq!(data.pomodoro.focus, 25);
    }

    #[test]
    fn cleaning_never_reuses_an_id() {
        let mut data: Data =
            serde_json::from_str(r#"{"notes":[{"id":7,"tasks":[{"id":9,"text":"x"}]}]}"#).unwrap();
        data.clean();
        assert_eq!(data.id(), 10);
    }
}
