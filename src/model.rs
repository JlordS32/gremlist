use serde::{Deserialize, Serialize};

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
            "light" | "dark" => 0,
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
}

impl Note {
    pub fn left(&self) -> usize {
        self.tasks.iter().filter(|t| t.done.is_none()).count()
    }

    pub fn name(&self) -> String {
        if !self.title.trim().is_empty() {
            return self.title.trim().to_owned();
        }
        match self.tasks.iter().find(|t| !t.text.trim().is_empty()) {
            Some(task) => task.text.trim().to_owned(),
            None => "Untitled note".into(),
        }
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
            Some(ends) => *ends = (*ends).min(now + length),
            None if self.left == before => self.left = length,
            None => self.left = self.left.min(length),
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
        let id = self.id();
        let tasks = &mut self.note_mut(note)?.tasks;
        let at = after
            .and_then(|task| tasks.iter().position(|t| t.id == task))
            .map_or(tasks.len(), |i| i + 1);
        tasks.insert(
            at,
            Task {
                id,
                text: text.to_owned(),
                made: now,
                ..Task::default()
            },
        );
        Some(id)
    }

    pub fn write_task(&mut self, note: u64, task: u64, text: &str, now: i64) -> Option<u64> {
        let mut lines = text.split('\n').map(|line| line.trim_end_matches('\r'));
        self.task_mut(task)?.text = lines.next()?.to_owned();
        let mut last = task;
        let mut added = None;
        for line in lines {
            last = self.add_task(note, Some(last), strip_bullet(line), now)?;
            added = Some(last);
        }
        added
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
        assert_eq!(Look::of("ghost").weird, 2);
    }

    #[test]
    fn enter_splits_a_task_in_place() {
        let (mut data, note) = with_note();
        let first = data.add_task(note, None, "ab", 1).unwrap();
        data.add_task(note, None, "z", 1);
        let new = data.write_task(note, first, "a\nb", 2).unwrap();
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
        data.write_task(note, first, "one\r\n- two\r\n• three", 2);
        let texts: Vec<_> = data.notes[0]
            .tasks
            .iter()
            .map(|t| t.text.as_str())
            .collect();
        assert_eq!(texts, ["one", "two", "three"]);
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
        assert_eq!(pomo.ends, Some(6 * minute));

        pomo.toggle(3 * minute);
        let before = pomo.length(Phase::Focus);
        pomo.short = 9;
        pomo.length_changed(before, 3 * minute);
        assert_eq!(pomo.left, 3 * minute);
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
