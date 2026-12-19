//! Private, native solo saves. Never used by the dedicated server.
use lantern_vale::world::{self, Progress, School};
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread::{self, JoinHandle},
};
const LIMIT: u64 = 16 * 1024;
static SEQ: AtomicU64 = AtomicU64::new(0);

pub struct Profile {
    path: PathBuf,
    previous: Option<Progress>,
    blocked: bool,
    // Dropped before the slot lock so that orderly exit drains writes
    // before a second instance can reopen the profile.
    worker: Option<SaveWorker>,
    // Held for the entire writable session; closing the file releases the OS lock.
    lock: Option<File>,
}
pub fn directory() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base =
        std::env::var_os("HOME").map(|p| PathBuf::from(p).join("Library/Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")));
    Some(base?.join("Lantern Vale"))
}
fn filename(name: &str, school: School) -> String {
    let slot = match school {
        School::JadeBlade => "jade",
        School::MistFan => "mist",
        School::StoneStaff => "stone",
    };
    let name = world::safe_name(name).to_ascii_lowercase();
    format!("{slot}-{name}.json")
}
pub fn available(name: &str, school: School) -> bool {
    directory()
        .and_then(|d| read(&d.join("saves").join(filename(name, school))).ok())
        .is_some_and(|p| p.schema == 1 && p.school == school)
}
impl Profile {
    pub fn open(
        name: &str,
        school: School,
    ) -> Option<(Self, Option<Progress>, Option<&'static str>)> {
        Some(Self::at(
            directory()?.join("saves").join(filename(name, school)),
        ))
    }
    fn at(path: PathBuf) -> (Self, Option<Progress>, Option<&'static str>) {
        let (lock, lock_warning) = match lock_slot(&path) {
            Ok(lock) => (Some(lock), None),
            Err(SlotLockError::Busy) => (
                None,
                Some("This solo save is open in another game window. This session won't save."),
            ),
            Err(SlotLockError::Unavailable) => (
                None,
                Some("This solo save could not be locked. This session won't save."),
            ),
        };
        let (loaded, read_warning) = match read(&path) {
            Ok(v) => (Some(v), None),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (None, None),
            Err(_) => (
                None,
                Some("Solo save could not be read. It was kept intact."),
            ),
        };
        let warning = read_warning.or(lock_warning);
        (
            Self {
                path,
                previous: loaded.clone(),
                blocked: warning.is_some(),
                worker: None,
                lock: if warning.is_none() { lock } else { None },
            },
            loaded,
            warning,
        )
    }
    pub fn disable(&mut self) {
        self.blocked = true;
        self.worker.take();
        self.lock.take();
    }
    pub fn writable(&self) -> bool {
        !self.blocked && self.lock.is_some()
    }
    pub fn checkpoint(&mut self, progress: Progress) -> io::Result<()> {
        if !self.writable() {
            return Ok(());
        }
        // Observe worker errors even when the progress snapshot hasn't
        // changed. Render frames never wait for fsync or disk replacement.
        if let Some(worker) = &self.worker {
            let mut state = worker.shared.0.lock().expect("save queue");
            if let Some(error) = state.error.take() {
                return Err(error);
            }
        }
        if self.previous.as_ref() == Some(&progress) {
            return Ok(());
        }
        if self.worker.is_none() {
            self.worker = Some(SaveWorker::start(self.path.clone())?);
        }
        let worker = self.worker.as_ref().expect("save worker");
        let (lock, wake) = &*worker.shared;
        let mut state = lock.lock().expect("save queue");
        if let Some(error) = state.error.take() {
            return Err(error);
        }
        state.pending = Some(progress.clone());
        self.previous = Some(progress);
        wake.notify_one();
        Ok(())
    }

    #[cfg(test)]
    fn save(&mut self, progress: Progress) -> io::Result<()> {
        if !self.writable() || self.previous.as_ref() == Some(&progress) {
            return Ok(());
        }
        write(&self.path, &progress)?;
        self.previous = Some(progress);
        Ok(())
    }
}
#[derive(Default)]
struct SaveQueue {
    pending: Option<Progress>,
    closing: bool,
    error: Option<io::Error>,
}
struct SaveWorker {
    shared: Arc<(Mutex<SaveQueue>, Condvar)>,
    handle: Option<JoinHandle<()>>,
}

impl SaveWorker {
    fn start(path: PathBuf) -> io::Result<Self> {
        let shared = Arc::new((Mutex::new(SaveQueue::default()), Condvar::new()));
        let worker = Arc::clone(&shared);
        let handle = thread::Builder::new()
            .name("vale-save".into())
            .spawn(move || {
                let (lock, wake) = &*worker;
                loop {
                    let progress = {
                        let mut state = lock.lock().expect("save queue");
                        while state.pending.is_none() && !state.closing {
                            state = wake.wait(state).expect("save queue");
                        }
                        let Some(progress) = state.pending.take() else {
                            break;
                        };
                        progress
                    };
                    if let Err(error) = write(&path, &progress) {
                        let mut state = lock.lock().expect("save queue");
                        state.error = Some(error);
                        state.pending = None;
                        state.closing = true;
                        break;
                    }
                }
            })?;
        Ok(Self {
            shared,
            handle: Some(handle),
        })
    }
}
impl Drop for SaveWorker {
    fn drop(&mut self) {
        let (lock, wake) = &*self.shared;
        lock.lock().expect("save queue").closing = true;
        wake.notify_one();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

enum SlotLockError {
    Busy,
    Unavailable,
}

fn lock_slot(path: &Path) -> Result<File, SlotLockError> {
    let parent = path.parent().ok_or(SlotLockError::Unavailable)?;
    fs::create_dir_all(parent).map_err(|_| SlotLockError::Unavailable)?;
    // A separate stable lock file survives atomic replacement of the data.
    // Never delete it: a process holding the old handle must still exclude a new opener.
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.with_extension("lock"))
        .map_err(|_| SlotLockError::Unavailable)?;
    match lock.try_lock() {
        Ok(()) => Ok(lock),
        Err(TryLockError::WouldBlock) => Err(SlotLockError::Busy),
        Err(TryLockError::Error(_)) => Err(SlotLockError::Unavailable),
    }
}

fn read(path: &Path) -> io::Result<Progress> {
    let file = File::open(path)?;
    if file.metadata()?.len() > LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "save exceeds limit",
        ));
    }
    let mut data = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut data)?;
    if data.len() as u64 > LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "save exceeds limit",
        ));
    }
    serde_json::from_slice(&data).map_err(Into::into)
}
fn write(path: &Path, progress: &Progress) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("missing save directory"))?;
    fs::create_dir_all(parent)?;
    let temp = parent.join(format!(
        ".vale-{}-{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let made = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let result = (|| {
        let mut file = made;
        serde_json::to_writer_pretty(&mut file, progress)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Quest, World};
    fn test_root() -> PathBuf {
        std::env::temp_dir().join(format!(
            "vale-test-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ))
    }
    fn progress() -> Progress {
        let mut w = World::new();
        let id = w.join("Jade", School::JadeBlade).unwrap();
        w.progress(id).unwrap()
    }
    #[test]
    fn round_trip_replaces_only_the_selected_character_file() {
        let root = test_root();
        let a = root.join(filename("Jade", School::JadeBlade));
        let b = root.join(filename("Jade", School::MistFan));
        let (mut p, _, _) = Profile::at(a.clone());
        let mut data = progress();
        p.save(data.clone()).unwrap();
        data.quest = Quest::Trial;
        data.coins = 42;
        p.save(data.clone()).unwrap();
        drop(p);
        let (_, load, warn) = Profile::at(a);
        assert!(warn.is_none());
        assert_eq!(load, Some(data));
        assert!(!b.exists());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_second_window_loads_but_cannot_overwrite_the_active_slot() {
        let root = test_root();
        let path = root.join(filename("Jade", School::JadeBlade));
        let (mut first, _, _) = Profile::at(path.clone());
        let mut saved = progress();
        saved.coins = 10;
        first.save(saved.clone()).unwrap();

        let (mut second, loaded, warning) = Profile::at(path.clone());
        assert_eq!(loaded, Some(saved.clone()));
        assert!(warning.unwrap().contains("another game window"));
        assert!(!second.writable());
        let mut blocked = saved.clone();
        blocked.coins = 99;
        second.save(blocked).unwrap();
        assert_eq!(read(&path).unwrap(), saved);

        drop(first);
        let (mut third, _, warning) = Profile::at(path.clone());
        assert!(third.writable() && warning.is_none());
        saved.coins = 20;
        third.save(saved.clone()).unwrap();
        assert_eq!(read(&path).unwrap(), saved);
        drop(third);
        drop(second);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn corrupted_save_is_not_overwritten_and_names_stay_in_the_slot_directory() {
        let root = test_root();
        fs::create_dir_all(&root).unwrap();
        let path = root.join(filename("../..\\bad <name>", School::StoneStaff));
        assert_eq!(path.parent().unwrap(), root);
        fs::write(&path, b"not JSON").unwrap();
        let (mut p, load, warn) = Profile::at(path.clone());
        assert!(load.is_none() && warn.is_some());
        p.save(progress()).unwrap();
        assert_eq!(fs::read(path).unwrap(), b"not JSON");
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
#[test]
fn background_checkpoint_flushes_latest_progress_without_letting_go_of_slot() {
    let root = std::env::temp_dir().join(format!(
        "vale-async-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let path = root.join("solo.json");
    let (mut profile, _, warning) = Profile::at(path.clone());
    assert!(warning.is_none());
    let mut w = world::World::new();
    let id = w.join("Async", School::JadeBlade).unwrap();
    let mut latest = w.progress(id).unwrap();
    for silver in 1..=48 {
        latest.coins = silver;
        profile.checkpoint(latest.clone()).unwrap();
    }
    assert!(matches!(lock_slot(&path), Err(SlotLockError::Busy)));
    drop(profile);
    assert_eq!(read(&path).unwrap(), latest);
    assert!(lock_slot(&path).is_ok());
    fs::remove_dir_all(root).unwrap();
}
