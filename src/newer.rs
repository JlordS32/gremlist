use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use crate::{platform, world::World};

pub const PAGE: &str = "https://github.com/JlordS32/gremlist/releases/latest";
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Default)]
pub struct Newer {
    asked: Option<Instant>,
}

impl Newer {
    pub fn follow(&mut self, world: &mut World, shared: &Arc<Mutex<World>>) {
        if !world.data.settings.newer {
            self.asked = None;
            world.newer = None;
            return;
        }
        if self.asked.is_some_and(|at| at.elapsed() < DAY) {
            return;
        }
        self.asked = Some(Instant::now());
        let shared = shared.clone();
        let _ = thread::Builder::new().spawn(move || {
            let Some(version) = platform::latest_release().as_deref().and_then(version_in) else {
                return;
            };
            let mut world = shared
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let own = env!("CARGO_PKG_VERSION");
            let settings = &world.data.settings;
            if settings.newer && is_newer(&version, own) && settings.skipped != version {
                world.newer = Some(version);
            }
        });
    }
}

fn version_in(answer: &str) -> Option<String> {
    let answer: serde_json::Value = serde_json::from_str(answer).ok()?;
    let version = answer.get("tag_name")?.as_str()?.trim_start_matches('v');
    parts(version).map(|_| version.to_owned())
}

fn parts(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    let three = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(three)
}

fn is_newer(version: &str, own: &str) -> bool {
    parts(version) > parts(own)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_higher_version_counts() {
        assert!(is_newer("0.10.0", "0.9.3"));
        assert!(!is_newer("0.7.0", "0.7.0"));
        assert!(!is_newer("0.6.9", "0.7.0"));
    }

    #[test]
    fn odd_answers_say_nothing() {
        let read = |tag: &str| version_in(&format!("{{\"tag_name\":\"{tag}\"}}"));
        assert_eq!(read("v1.2.3").as_deref(), Some("1.2.3"));
        assert_eq!(read("v1.2.3-beta"), None);
        assert_eq!(read("1.2"), None);
        assert_eq!(version_in("{\"message\":\"Not Found\"}"), None);
        assert_eq!(version_in("<html>"), None);
    }
}
