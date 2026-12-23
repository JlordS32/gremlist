use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

use crate::model::Data;

pub struct Store {
    pub folder: PathBuf,
    _lock: Option<File>,
}

pub enum Opened {
    Ready(Store),
    AlreadyRunning,
}

impl Store {
    pub fn open() -> io::Result<Opened> {
        Self::open_in(home())
    }

    fn open_in(folder: PathBuf) -> io::Result<Opened> {
        fs::create_dir_all(folder.join("themes"))?;
        let lock = File::create(folder.join("running.lock"))?;
        if let Err(fs::TryLockError::WouldBlock) = lock.try_lock() {
            fs::write(folder.join("show"), "")?;
            return Ok(Opened::AlreadyRunning);
        }
        let _ = fs::remove_file(folder.join("show"));
        Ok(Opened::Ready(Self {
            folder,
            _lock: Some(lock),
        }))
    }

    pub fn asked_to_show(&self) -> bool {
        fs::remove_file(self.folder.join("show")).is_ok()
    }

    pub fn load(&self) -> Option<Data> {
        let main = self.folder.join("gremlist.json");
        let backup = self.folder.join("gremlist.backup.json");
        if let Some(data) = read(&main) {
            let _ = fs::copy(&main, &backup);
            return Some(data);
        }
        if main.exists() {
            let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
            let _ = fs::copy(&main, self.folder.join(format!("damaged-{stamp}.json")));
        }
        read(&backup)
    }

    pub fn save(&self, data: &Data) -> io::Result<()> {
        let fresh = self.folder.join("gremlist.json.new");
        let mut file = File::create(&fresh)?;
        file.write_all(&serde_json::to_vec_pretty(data)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(fresh, self.folder.join("gremlist.json"))
    }
}

fn read(path: &Path) -> Option<Data> {
    let mut data: Data = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    data.clean();
    Some(data)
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
        let Opened::Ready(store) = Store::open_in(folder.clone()).unwrap() else {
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
        assert_eq!(store.load(), Some(sample()));
    }

    #[test]
    fn a_damaged_file_falls_back_and_is_kept() {
        let (folder, store) = fresh("damaged");
        store.save(&sample()).unwrap();
        store.load();
        fs::write(folder.join("gremlist.json"), "{ oh no").unwrap();
        assert_eq!(store.load(), Some(sample()));
        let kept = fs::read_dir(folder).unwrap().any(|f| {
            f.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("damaged-")
        });
        assert!(kept);
    }

    #[test]
    fn a_second_copy_asks_the_first_to_show_itself() {
        let (folder, store) = fresh("twice");
        assert!(matches!(
            Store::open_in(folder).unwrap(),
            Opened::AlreadyRunning
        ));
        assert!(store.asked_to_show());
        assert!(!store.asked_to_show());
    }
}
