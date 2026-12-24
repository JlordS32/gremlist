use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use crate::model::Data;

pub struct Store {
    pub folder: PathBuf,
    _lock: Option<File>,
}

pub enum Loaded {
    Notes(Data),
    Recovered(Option<Data>),
    FirstTime,
}

enum Found {
    Good(Data),
    Damaged,
    Nothing,
}

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub enum Opened {
    Ready(Store),
    AlreadyRunning,
}

impl Store {
    pub fn open(ask: &str) -> io::Result<Opened> {
        Self::open_in(home(), ask)
    }

    fn open_in(folder: PathBuf, ask: &str) -> io::Result<Opened> {
        fs::create_dir_all(folder.join("themes"))?;
        let lock = File::create(folder.join("running.lock"))?;
        if let Err(fs::TryLockError::WouldBlock) = lock.try_lock() {
            fs::write(folder.join("show"), ask)?;
            return Ok(Opened::AlreadyRunning);
        }
        let _ = fs::remove_file(folder.join("show"));
        Ok(Opened::Ready(Self {
            folder,
            _lock: Some(lock),
        }))
    }

    pub fn close_running() -> bool {
        Self::close_running_in(&home(), Duration::from_secs(15))
    }

    fn close_running_in(folder: &Path, patience: Duration) -> bool {
        let Ok(lock) = File::options()
            .write(true)
            .open(folder.join("running.lock"))
        else {
            return true;
        };
        if lock.try_lock().is_ok() {
            return true;
        }
        if fs::write(folder.join("show"), "quit").is_err() {
            return false;
        }
        let start = Instant::now();
        while start.elapsed() < patience {
            std::thread::sleep(Duration::from_millis(100));
            if lock.try_lock().is_ok() {
                return true;
            }
        }
        false
    }

    pub fn asked_to_show(&self) -> Option<String> {
        let file = self.folder.join("show");
        let ask = fs::read_to_string(&file).ok()?;
        fs::remove_file(file).ok().map(|()| ask)
    }

    pub fn load(&self) -> io::Result<Loaded> {
        let main = self.folder.join("gremlist.json");
        let backup = self.folder.join("gremlist.backup.json");
        let found = read(&main)?;
        if let Found::Good(data) = found {
            let _ = fs::copy(&main, &backup);
            return Ok(Loaded::Notes(data));
        }
        if matches!(found, Found::Damaged) {
            let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
            fs::copy(&main, self.folder.join(format!("damaged-{stamp}.json")))?;
        }
        Ok(match (read(&backup)?, found) {
            (Found::Good(data), _) => Loaded::Recovered(Some(data)),
            (_, Found::Damaged) => Loaded::Recovered(None),
            _ => Loaded::FirstTime,
        })
    }

    pub fn save(&self, data: &Data) -> io::Result<()> {
        let main = self.folder.join("gremlist.json");
        let backup = self.folder.join("gremlist.backup.json");
        if age(&backup).is_some_and(|age| age > DAY) && matches!(read(&main), Ok(Found::Good(_))) {
            let _ = fs::copy(&main, &backup);
        }
        let fresh = self.folder.join("gremlist.json.new");
        let mut file = File::create(&fresh)?;
        file.write_all(&serde_json::to_vec_pretty(data)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(fresh, main)
    }
}

fn age(path: &Path) -> Option<Duration> {
    fs::metadata(path).ok()?.modified().ok()?.elapsed().ok()
}

fn read(path: &Path) -> io::Result<Found> {
    let mut tries = 0;
    let bytes = loop {
        match fs::read(path) {
            Ok(bytes) => break bytes,
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(Found::Nothing),
            Err(why) if tries == 20 => return Err(why),
            Err(_) => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    };
    Ok(match serde_json::from_slice::<Data>(&bytes) {
        Ok(mut data) => {
            data.clean();
            Found::Good(data)
        }
        Err(_) => Found::Damaged,
    })
}

fn home() -> PathBuf {
    if let Some(folder) = env::var_os("GREMLIST_HOME") {
        return folder.into();
    }
    let base = env::var_os("APPDATA").map(PathBuf::from).or_else(|| {
        env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share"))
    });
    base.unwrap_or_else(env::temp_dir).join("Gremlist")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Look;

    fn fresh(name: &str) -> (PathBuf, Store) {
        let folder = env::temp_dir().join(format!("gremlist-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let Opened::Ready(store) = Store::open_in(folder.clone(), "").unwrap() else {
            panic!("locked")
        };
        (folder, store)
    }

    fn sample() -> Data {
        let mut data = Data::default();
        let note = data.add_note(Look::of("ghost"), Some([4.0, 5.0]));
        data.add_task(note, None, "haunt the attic", 3);
        data
    }

    #[test]
    fn what_is_saved_comes_back() {
        let (_, store) = fresh("round");
        store.save(&sample()).unwrap();
        assert!(matches!(store.load().unwrap(), Loaded::Notes(data) if data == sample()));
    }

    #[test]
    fn a_damaged_file_falls_back_and_is_kept() {
        let (folder, store) = fresh("damaged");
        store.save(&sample()).unwrap();
        store.load().unwrap();
        fs::write(folder.join("gremlist.json"), "{ oh no").unwrap();
        assert!(matches!(store.load().unwrap(), Loaded::Recovered(Some(data)) if data == sample()));
        let kept = fs::read_dir(folder).unwrap().any(|f| {
            f.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("damaged-")
        });
        assert!(kept);
    }

    #[test]
    fn a_running_copy_is_asked_to_quit() {
        let (folder, store) = fresh("quit");
        let short = Duration::from_millis(300);
        assert!(!Store::close_running_in(&folder, short));
        assert_eq!(store.asked_to_show().as_deref(), Some("quit"));
        drop(store);
        assert!(Store::close_running_in(&folder, short));
        assert!(Store::close_running_in(&folder.join("nowhere"), short));
    }

    #[test]
    fn a_damaged_file_never_replaces_an_old_backup() {
        let (folder, store) = fresh("old-backup");
        store.save(&sample()).unwrap();
        store.load().unwrap();
        let backup = folder.join("gremlist.backup.json");
        let old = std::time::SystemTime::now() - DAY * 3;
        File::options()
            .write(true)
            .open(&backup)
            .unwrap()
            .set_modified(old)
            .unwrap();
        fs::write(folder.join("gremlist.json"), "{ oh no").unwrap();
        store.save(&Data::default()).unwrap();
        assert!(matches!(read(&backup), Ok(Found::Good(data)) if data == sample()));
    }

    #[test]
    fn a_second_copy_asks_the_first_to_show_itself() {
        let (folder, store) = fresh("twice");
        assert!(matches!(
            Store::open_in(folder, "add").unwrap(),
            Opened::AlreadyRunning
        ));
        assert_eq!(store.asked_to_show().as_deref(), Some("add"));
        assert!(store.asked_to_show().is_none());
    }
}
