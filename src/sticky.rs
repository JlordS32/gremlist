use std::{
    env, fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use rusqlite::{Connection, OpenFlags, types::Value};

use crate::{
    marks::{BOLD, ITALIC, Marks, STRIKE, UNDER},
    model::{Line, lines},
};

pub struct Sticky {
    pub id: String,
    pub text: String,
    pub marks: Marks,
    pub open: bool,
    pub changed: Option<i64>,
}

pub enum Found {
    Notes(Vec<Sticky>),
    NoStickyNotes,
    Unreadable,
}

const PACKAGE: &str = "Microsoft.MicrosoftStickyNotes_";
const TICKS_IN_1970: i64 = 621_355_968_000_000_000;

pub fn find(scratch: &Path) -> Found {
    let file = env::var_os("LOCALAPPDATA")
        .and_then(|local| newest_file(&PathBuf::from(local).join("Packages")));
    let Some(file) = file else {
        return Found::NoStickyNotes;
    };
    let copy = scratch.join("sticky-copy");
    let notes = copied(&file, &copy).and_then(|file| read(&file).ok());
    let _ = fs::remove_dir_all(copy);
    notes.map_or(Found::Unreadable, Found::Notes)
}

fn newest_file(packages: &Path) -> Option<PathBuf> {
    fs::read_dir(packages)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(PACKAGE))
        .map(|entry| entry.path().join("LocalState").join("plum.sqlite"))
        .filter_map(|file| Some((changed_at(&file)?, file)))
        .max()
        .map(|(_, file)| file)
}

fn changed_at(file: &Path) -> Option<SystemTime> {
    let when = |file: &Path| fs::metadata(file).ok()?.modified().ok();
    when(file).max(when(&beside(file, "-wal")))
}

fn beside(file: &Path, ending: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(ending);
    name.into()
}

fn copied(file: &Path, folder: &Path) -> Option<PathBuf> {
    fs::create_dir_all(folder).ok()?;
    let copy = folder.join("plum.sqlite");
    fs::copy(file, &copy).ok()?;
    let log = beside(file, "-wal");
    if log.exists() {
        fs::copy(log, beside(&copy, "-wal")).ok()?;
    }
    Some(copy)
}

fn read(file: &Path) -> rusqlite::Result<Vec<Sticky>> {
    let base = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    let mut ask = base.prepare("SELECT * FROM Note")?;
    let columns: Vec<String> = ask
        .column_names()
        .into_iter()
        .map(str::to_lowercase)
        .collect();
    let place = |name: &str| columns.iter().position(|column| column == name);
    let text_at = place("text").ok_or(rusqlite::Error::InvalidQuery)?;
    let (id_at, open_at) = (place("id"), place("isopen"));
    let (gone_at, changed) = (place("deletedat"), place("updatedat"));
    let mut rows = ask.query([])?;
    let mut notes = Vec::new();
    while let Some(row) = rows.next()? {
        let value = |at: Option<usize>| at.and_then(|at| row.get::<_, Value>(at).ok());
        if number(value(gone_at)).is_some_and(|at| at != 0) {
            continue;
        }
        let Some(Value::Text(raw)) = value(Some(text_at)) else {
            continue;
        };
        let (text, marks) = plain(&raw);
        if text.trim().is_empty() {
            continue;
        }
        let id = match value(id_at) {
            Some(Value::Text(id)) => id,
            _ => raw,
        };
        notes.push(Sticky {
            id,
            text,
            marks,
            open: number(value(open_at)).is_none_or(|open| open != 0),
            changed: number(value(changed))
                .filter(|ticks| *ticks > TICKS_IN_1970)
                .map(|ticks| (ticks - TICKS_IN_1970) / 10_000),
        });
    }
    Ok(notes)
}

fn number(value: Option<Value>) -> Option<i64> {
    match value? {
        Value::Integer(number) => Some(number),
        Value::Text(text) => text.parse().ok(),
        _ => None,
    }
}

enum Sign {
    NewLine,
    On(u8),
    Off(u8),
}

fn sign(rest: &str) -> Option<(Sign, usize)> {
    if let Some(id) = rest.strip_prefix("\\id=") {
        let long = id
            .chars()
            .take_while(|c| c.is_ascii_hexdigit() || *c == '-')
            .count();
        return (long == 36).then_some((Sign::NewLine, 4 + long));
    }
    [
        ("\\ulnone", Sign::Off(UNDER)),
        ("\\ul0", Sign::Off(UNDER)),
        ("\\ul", Sign::On(UNDER)),
        ("\\strike0", Sign::Off(STRIKE)),
        ("\\strike", Sign::On(STRIKE)),
        ("\\b0", Sign::Off(BOLD)),
        ("\\b", Sign::On(BOLD)),
        ("\\i0", Sign::Off(ITALIC)),
        ("\\i", Sign::On(ITALIC)),
    ]
    .into_iter()
    .find_map(|(word, sign)| {
        let after = rest.strip_prefix(word)?.chars().next();
        after
            .is_none_or(|c| !c.is_ascii_alphanumeric())
            .then_some((sign, word.len()))
    })
}

fn plain(raw: &str) -> (String, Marks) {
    let raw = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut text = String::new();
    let mut letters = Vec::new();
    let mut style = 0;
    let mut rest = raw.as_str();
    while let Some(letter) = rest.chars().next() {
        if let Some((sign, long)) = sign(rest) {
            match sign {
                Sign::NewLine if !text.is_empty() && !text.ends_with('\n') => {
                    text.push('\n');
                    letters.push(0);
                }
                Sign::NewLine => {}
                Sign::On(mark) => style |= mark,
                Sign::Off(mark) => style &= !mark,
            }
            rest = &rest[long..];
            rest = rest.strip_prefix(' ').unwrap_or(rest);
            continue;
        }
        let escaped = ["\\\\", "\\{", "\\}"]
            .iter()
            .any(|two| rest.starts_with(two));
        let letter = if escaped {
            rest = &rest[1..];
            rest.chars().next().unwrap_or(letter)
        } else {
            letter
        };
        rest = &rest[letter.len_utf8()..];
        if letter == '\n' || letter == '\t' || !letter.is_control() {
            text.push(letter);
            letters.push(style);
        }
    }
    let marks = Marks::gather(&letters);
    let start = text.chars().take_while(|c| c.is_whitespace()).count();
    let words = text.trim().to_owned();
    let marks = marks.cut(start..start + words.chars().count());
    (words, marks)
}

impl Sticky {
    pub fn as_tasks(&self) -> Vec<(Line, bool)> {
        lines(&self.text, &self.marks)
            .into_iter()
            .filter(|line| !line.text.is_empty())
            .map(|mut line| {
                let long = line.text.chars().count();
                let struck = line.marks.shared(0..long) & STRIKE != 0;
                if struck {
                    line.marks = line.marks.toggle(long, 0..long, STRIKE);
                }
                (line, struck)
            })
            .collect()
    }

    pub fn as_text(&self) -> Line {
        Line {
            text: self.text.clone(),
            marks: self.marks.clone(),
            plain: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "\\id=3f2b8a10-5c4d-4e6f-8a9b-0c1d2e3f4a5b";

    fn folder(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!("gremlist-sticky-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn the_signs_go_and_the_styles_stay() {
        let raw =
            format!("{ID} Buy \\b milk\\b0  now\r\n{ID} \\ul\\i tea\\i0\\ulnone\r\n{ID} C:\\\\big");
        let (text, marks) = plain(&raw);
        assert_eq!(text, "Buy milk now\ntea\nC:\\big");
        assert_eq!(
            marks.runs(&text),
            [
                (0..4, 0),
                (4..8, BOLD),
                (8..13, 0),
                (13..16, UNDER | ITALIC),
                (16..23, 0)
            ]
        );
    }

    #[test]
    fn blocks_without_a_line_break_still_become_lines() {
        let (text, _) = plain(&format!("{ID} one{ID} two\r\n\r\n{ID} three"));
        assert_eq!(text, "one\ntwo\n\nthree");
    }

    #[test]
    fn notes_from_before_the_signs_are_kept_as_they_are() {
        assert_eq!(plain("a \\bold move \\id=5").0, "a \\bold move \\id=5");
        assert_eq!(plain("  hi\r\nyou  ").0, "hi\nyou");
    }

    #[test]
    fn a_line_struck_through_is_finished() {
        let (text, marks) = plain("\\strike sent\\strike0\r\n- half \\strike this\\strike0");
        let note = Sticky {
            id: String::new(),
            text,
            marks,
            open: true,
            changed: None,
        };
        let tasks = note.as_tasks();
        assert_eq!((tasks[0].0.text.as_str(), tasks[0].1), ("sent", true));
        assert!(tasks[0].0.marks.is_empty());
        assert_eq!((tasks[1].0.text.as_str(), tasks[1].1), ("half this", false));
        assert!(note.as_text().plain);
    }

    #[test]
    fn deleted_and_empty_notes_stay_behind_and_the_log_is_read() {
        let home = folder("read");
        let packages = home.join("Packages");
        let state = packages
            .join(format!("{PACKAGE}8wekyb3d8bbwe"))
            .join("LocalState");
        fs::create_dir_all(&state).unwrap();
        let file = state.join("plum.sqlite");
        let base = Connection::open(&file).unwrap();
        base.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE Note (Text TEXT, IsOpen INTEGER, Id TEXT, DeletedAt INTEGER, UpdatedAt INTEGER);
             INSERT INTO Note VALUES ('keep', 0, 'a', NULL, 638986500693000925);
             INSERT INTO Note VALUES ('gone', 1, 'b', 638986500693000925, 0);
             INSERT INTO Note VALUES ('  ', 1, 'c', NULL, 0);",
        )
        .unwrap();
        assert_eq!(newest_file(&packages), Some(file.clone()));
        let copy = copied(&file, &home.join("copy")).unwrap();
        let notes = read(&copy).unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!((notes[0].text.as_str(), notes[0].open), ("keep", false));
        assert_eq!(notes[0].changed, Some(1_763_053_269_300));
        drop(base);
        fs::write(&copy, "not a database at all").unwrap();
        let _ = fs::remove_file(beside(&copy, "-wal"));
        assert!(read(&copy).is_err());
        fs::remove_dir_all(home).unwrap();
    }
}
