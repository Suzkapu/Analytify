use crate::{Change, Engine, StoreError, Task, memory};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    fs::{self, File, OpenOptions, TryLockError},
    future::ready,
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

/// One file on a computer, a phone or a server.
///
/// Every commit adds one line with its checksum. A line that was cut off by a crash was never
/// confirmed, so it is dropped on the next start. Damage anywhere else stops the start instead of
/// silently losing data.
pub struct FileEngine(RefCell<State>);

struct State {
    map: memory::Map,
    path: PathBuf,
    file: File,
    /// Length of everything that is confirmed.
    length: u64,
    /// The size after the last clean-up.
    compact: u64,
    /// Whether older lines may still tell about something that was removed.
    leftovers: bool,
}

/// Small files are never worth a clean-up.
const CLEAN_UP_FROM: u64 = 1 << 20;

fn blocked(_: std::io::Error) -> StoreError {
    StoreError::Blocked
}

fn checksum(text: &str) -> String {
    let hash = Sha256::digest(text.as_bytes());
    hash.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// `[["key","value"],["removed key",null]]`
fn line(changes: &[Change]) -> String {
    let list: Vec<(&str, Option<&str>)> = changes
        .iter()
        .map(|change| match change {
            Change::Put(key, value) => (key.as_str(), Some(value.as_str())),
            Change::Remove(key) => (key.as_str(), None),
        })
        .collect();
    let text = serde_json::to_string(&list).expect("text always becomes JSON");
    format!("{} {text}\n", checksum(&text))
}

fn changes(line: &str) -> Option<Vec<Change>> {
    let (sum, text) = line.split_once(' ')?;
    if sum != checksum(text) {
        return None;
    }
    let list: Vec<(String, Option<String>)> = serde_json::from_str(text).ok()?;
    let change = |(key, value)| match value {
        Some(value) => Change::Put(key, value),
        None => Change::Remove(key),
    };
    Some(list.into_iter().map(change).collect())
}

fn removes(changes: &[Change]) -> bool {
    changes.iter().any(|c| matches!(c, Change::Remove(_)))
}

/// Reads all complete lines. Returns the length up to the last one and whether one removes something.
fn replay(bytes: &[u8]) -> Result<(memory::Map, u64, bool), StoreError> {
    let mut map = memory::Map::new();
    let mut length = 0;
    let mut leftovers = false;
    for (index, line) in bytes.split_inclusive(|b| *b == b'\n').enumerate() {
        let Some(line) = line.strip_suffix(b"\n") else {
            break;
        };
        let batch = std::str::from_utf8(line).ok().and_then(changes);
        let Some(batch) = batch else {
            return Err(StoreError::Damaged(format!("line {}", index + 1)));
        };
        leftovers |= removes(&batch);
        memory::apply(&mut map, batch);
        length += line.len() as u64 + 1;
    }
    Ok((map, length, leftovers))
}

/// Where a clean-up is prepared. The whole name stays in front, so that no other file is meant.
fn draft(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".cleanup");
    name.into()
}

/// Whether at least half of a file that is worth the effort can be outdated.
fn is_wasteful(length: u64, compact: u64) -> bool {
    length > CLEAN_UP_FROM.max(compact * 2)
}

/// Makes the name of a new or replaced file survive a power cut as well.
fn sync_folder(path: &Path) {
    #[cfg(unix)]
    if let Some(folder) = path.parent().and_then(|folder| File::open(folder).ok()) {
        let _ = folder.sync_all();
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// Rust can't lock files on Android. There the app has one process with one window, and its folder is
/// closed to all others.
fn is_ours(lock: Result<(), TryLockError>, alone: bool) -> bool {
    match lock {
        Ok(()) => true,
        Err(TryLockError::Error(error)) => alone && error.kind() == std::io::ErrorKind::Unsupported,
        Err(TryLockError::WouldBlock) => false,
    }
}

fn open_locked(path: &Path) -> Result<File, StoreError> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(blocked)?;
    // A second window or process must not write in between.
    if is_ours(file.try_lock(), cfg!(target_os = "android")) {
        Ok(file)
    } else {
        Err(StoreError::Blocked)
    }
}

impl FileEngine {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, StoreError> {
        let path = path.into();
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(blocked)?;
        }
        let mut file = open_locked(&path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(blocked)?;
        let (map, length, leftovers) = replay(&bytes)?;
        file.set_len(length).map_err(blocked)?;
        sync_folder(&path);
        Ok(Self(RefCell::new(State {
            map,
            path,
            file,
            length,
            compact: length,
            leftovers,
        })))
    }
}

impl FileEngine {
    /// Empties a file that can't be read any more. A file that is open somewhere else stays.
    pub fn delete(path: impl Into<PathBuf>) -> Result<(), StoreError> {
        let path = path.into();
        let file = open_locked(&path)?;
        file.set_len(0).map_err(blocked)?;
        file.sync_all().map_err(blocked)?;
        match fs::remove_file(draft(&path)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(blocked(error)),
            _ => Ok(()),
        }
    }
}

impl State {
    fn append(&mut self, changes: Vec<Change>) -> Result<(), StoreError> {
        if changes.is_empty() {
            return Ok(());
        }
        let line = line(&changes);
        let written = self
            .file
            .seek(SeekFrom::Start(self.length))
            .and_then(|_| self.file.write_all(line.as_bytes()))
            .and_then(|()| self.file.sync_data());
        if written.is_err() {
            // Takes back whatever part arrived, so that the next commit starts on a clean line.
            let _ = self.file.set_len(self.length);
            return Err(StoreError::Blocked);
        }
        self.length += line.len() as u64;
        self.leftovers |= removes(&changes);
        memory::apply(&mut self.map, changes);
        if is_wasteful(self.length, self.compact) {
            // The data is safe either way. A failed clean-up is simply tried again later.
            let _ = self.clean_up();
        }
        Ok(())
    }

    /// Writes only what still counts into a second file and puts it in place of the first.
    fn clean_up(&mut self) -> Result<(), StoreError> {
        self.compact = self.length;
        let fresh_path = draft(&self.path);
        let _ = fs::remove_file(&fresh_path);
        let mut fresh = open_locked(&fresh_path)?;
        let mut length = 0;
        for (key, value) in &self.map {
            let line = line(&[Change::Put(key.clone(), value.clone())]);
            fresh.write_all(line.as_bytes()).map_err(blocked)?;
            length += line.len() as u64;
        }
        fresh.sync_all().map_err(blocked)?;
        fs::rename(&fresh_path, &self.path).map_err(blocked)?;
        sync_folder(&self.path);
        self.file = fresh;
        self.length = length;
        self.compact = length;
        self.leftovers = false;
        Ok(())
    }
}

impl Engine for FileEngine {
    fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
        Box::pin(ready(Ok(memory::read(&self.0.borrow().map, &keys))))
    }
    fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
        Box::pin(ready(Ok(memory::keys(&self.0.borrow().map, &prefix))))
    }
    fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
        Box::pin(ready(Ok(memory::scan(&self.0.borrow().map, &prefix))))
    }
    fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
        Box::pin(ready(self.0.borrow_mut().append(changes)))
    }
    fn erase(&self) -> Task<'_, ()> {
        let mut state = self.0.borrow_mut();
        let done = if state.leftovers {
            state.clean_up()
        } else {
            Ok(())
        };
        Box::pin(ready(done))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{self, now};
    use crate::{Archive, CoverageRecord, DeletionRecord, Item, Library, PlayRecord, SongRecord};
    use analytify_core::{Account, Moment, Retention, SourceId, StorageRules};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// A folder of its own for each test, removed at the end.
    struct Place(PathBuf);
    impl Place {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("analytify-{}-{number}", std::process::id());
            Self(std::env::temp_dir().join(name))
        }
        fn file(&self) -> PathBuf {
            self.0.join("library.log")
        }
        fn open(&self) -> FileEngine {
            FileEngine::open(self.file()).unwrap()
        }
    }
    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn put(key: &str, value: &str) -> Change {
        Change::Put(key.into(), value.into())
    }
    fn all(engine: &FileEngine) -> Vec<(String, String)> {
        now(engine.scan(String::new())).unwrap()
    }

    #[test]
    fn a_file_keeps_the_contract_and_everything_is_there_after_a_restart() {
        let place = Place::new();
        let engine = place.open();
        now(contract::check(&engine)).unwrap();
        let before = all(&engine);
        drop(engine);
        assert_eq!(all(&place.open()), before);
    }

    #[test]
    fn a_crash_at_any_byte_leaves_the_old_or_the_new_state() {
        let place = Place::new();
        let engine = place.open();
        now(engine.commit(vec![put("a", "1"), put("b", "1")])).unwrap();
        let old = all(&engine);
        let start = fs::metadata(place.file()).unwrap().len() as usize;
        now(engine.commit(vec![put("a", "2"), Change::Remove("b".into())])).unwrap();
        let new = all(&engine);
        drop(engine);
        let bytes = fs::read(place.file()).unwrap();
        for end in start..=bytes.len() {
            fs::write(place.file(), &bytes[..end]).unwrap();
            let engine = place.open();
            let expected = if end == bytes.len() { &new } else { &old };
            assert_eq!(&all(&engine), expected, "cut after {end} bytes");
            // Saving goes on after the crash, and nothing is mixed up.
            now(engine.commit(vec![put("c", "3")])).unwrap();
            drop(engine);
            assert_eq!(all(&place.open()).len(), expected.len() + 1);
        }
    }

    #[test]
    fn damage_in_the_middle_is_reported_and_the_file_stays_untouched() {
        let place = Place::new();
        let engine = place.open();
        now(engine.commit(vec![put("a", "1")])).unwrap();
        now(engine.commit(vec![put("b", "2")])).unwrap();
        drop(engine);
        let mut bytes = fs::read(place.file()).unwrap();
        bytes[20] ^= 1;
        fs::write(place.file(), &bytes).unwrap();
        let error = FileEngine::open(place.file()).err();
        assert_eq!(error, Some(StoreError::Damaged("line 1".into())));
        assert_eq!(fs::read(place.file()).unwrap(), bytes);
    }

    #[test]
    fn a_damaged_file_can_be_deleted_but_not_one_in_use() {
        let place = Place::new();
        let engine = place.open();
        now(engine.commit(vec![put("a", "1")])).unwrap();
        assert_eq!(FileEngine::delete(place.file()), Err(StoreError::Blocked));
        assert_eq!(all(&engine).len(), 1);
        drop(engine);
        fs::write(place.file(), "damaged\n").unwrap();
        fs::write(draft(&place.file()), "left over").unwrap();
        assert!(FileEngine::open(place.file()).is_err());
        assert_eq!(FileEngine::delete(place.file()), Ok(()));
        assert!(!draft(&place.file()).exists());
        assert_eq!(FileEngine::delete(place.file()), Ok(()));
        assert!(all(&place.open()).is_empty());
        // Something else in the way of the second file is reported.
        fs::create_dir(draft(&place.file())).unwrap();
        assert_eq!(FileEngine::delete(place.file()), Err(StoreError::Blocked));
    }

    #[test]
    fn cleaning_up_waits_until_it_is_worth_it() {
        let (small, large) = (CLEAN_UP_FROM / 4, CLEAN_UP_FROM * 4);
        assert!(!is_wasteful(CLEAN_UP_FROM, small));
        assert!(is_wasteful(CLEAN_UP_FROM + 1, small));
        assert!(!is_wasteful(large * 2, large));
        assert!(is_wasteful(large * 2 + 1, large));
    }

    #[test]
    fn cleaning_up_never_touches_another_file() {
        let place = Place::new();
        let neighbour = place.0.join("library.new");
        now(FileEngine::open(&neighbour)
            .unwrap()
            .commit(vec![put("a", "neighbour")]))
        .unwrap();
        let engine = place.open();
        now(engine.commit(vec![put("a", "mine")])).unwrap();
        engine.0.borrow_mut().clean_up().unwrap();
        drop(engine);
        for (path, value) in [(neighbour, "neighbour"), (place.file(), "mine")] {
            let engine = FileEngine::open(path).unwrap();
            assert_eq!(all(&engine), [("a".into(), value.into())]);
        }
    }

    fn account() -> Account {
        Account {
            source: SourceId::Spotify,
            id: "me".into(),
            former: None,
        }
    }
    fn library(engine: &Rc<FileEngine>, plays: Retention) -> Library {
        let rules = StorageRules {
            plays,
            ..Default::default()
        };
        now(Library::open(engine.clone(), account(), rules)).unwrap()
    }
    /// One play of a song called Uferlicht.
    fn one_play() -> Archive {
        let mut archive = Archive::new("spotify", "me");
        archive.items = vec![Item::Song(SongRecord {
            id: "a".into(),
            title: "Uferlicht".into(),
            ..Default::default()
        })];
        archive.plays = vec![PlayRecord {
            at: Moment::from_utc(PLAYED, 0).into(),
            song: "a".into(),
            ..Default::default()
        }];
        archive
    }
    const PLAYED: i64 = 1_777_788_000_000;
    const DAY: Retention = Retention::Limited(std::time::Duration::from_secs(86_400));

    fn tells_the_title(engine: &FileEngine) -> bool {
        tells(engine, "Uferlicht")
    }
    /// Reads through the open file, because Windows locks everyone else out.
    fn tells(engine: &FileEngine, what: &str) -> bool {
        let mut text = String::new();
        let file = &mut engine.0.borrow_mut().file;
        file.seek(SeekFrom::Start(0)).unwrap();
        file.read_to_string(&mut text).unwrap();
        text.contains(what)
    }

    #[test]
    fn expired_times_are_not_left_in_the_file() {
        let place = Place::new();
        let engine = Rc::new(place.open());
        let times = [PLAYED, PLAYED + 100_000_000].map(|from| CoverageRecord {
            from: Moment::from_utc(from, 0).into(),
            to: Moment::from_utc(from + 1_000, 0).into(),
            result: "recorded".into(),
        });
        let mut archive = Archive::new("spotify", "me");
        archive.coverage = times.to_vec();
        let kept = library(&engine, DAY);
        now(kept.import(archive)).unwrap();
        let (old, new) = (PLAYED.to_string(), times[1].from.utc_ms.to_string());
        assert!(tells(&engine, &old) && tells(&engine, &new));
        let later = Moment::from_utc(PLAYED + 100_002_000, 0);
        assert_eq!(now(kept.forget_expired(later)), Ok(0));
        assert!(!tells(&engine, &old) && tells(&engine, &new));
    }

    /// Someone who deletes a play expects that no older line in the file still tells about it.
    #[test]
    fn what_is_removed_is_not_left_in_the_file() {
        let later = Moment::from_utc(PLAYED + 100_000_000, 0);
        let mut removal = Archive::new("spotify", "me");
        removal.deleted = vec![DeletionRecord {
            record: crate::key::play(&one_play().plays[0]),
            ..Default::default()
        }];
        for way in 0..5 {
            let place = Place::new();
            let engine = Rc::new(place.open());
            let kept = library(&engine, Retention::Unlimited);
            now(kept.import(one_play())).unwrap();
            assert!(tells_the_title(&engine));
            match way {
                0 => now(kept.clear()).unwrap(),
                1 => {
                    let id = now(kept.plays(later)).unwrap().plays[0].id.clone();
                    now(kept.remove_play(&id, later)).unwrap();
                }
                2 => assert_eq!(now(library(&engine, DAY).forget_expired(later)), Ok(1)),
                3 => assert_eq!(now(kept.import(removal.clone())).unwrap().plays, 0),
                _ => now(crate::wipe(&*engine, None)).unwrap(),
            }
            assert!(!tells_the_title(&engine), "way {way}");
        }
    }

    /// A full disk can stop the clean-up after the removal itself was saved.
    #[test]
    fn a_failed_clean_up_is_reported_until_it_works() {
        for restart in [false, true] {
            let place = Place::new();
            let mut engine = Rc::new(place.open());
            let kept = library(&engine, Retention::Unlimited);
            now(kept.import(one_play())).unwrap();
            // A folder in the place of the second file, so that it can't be written.
            let obstacle = draft(&place.file());
            fs::create_dir(&obstacle).unwrap();
            assert_eq!(now(kept.clear()), Err(StoreError::Blocked));
            assert_eq!(now(kept.clear()), Err(StoreError::Blocked));
            assert!(tells_the_title(&engine));
            fs::remove_dir(&obstacle).unwrap();
            drop(kept);
            if restart {
                drop(engine);
                engine = Rc::new(place.open());
            }
            // Runs at every start of the app and finds nothing that is too old.
            let kept = library(&engine, Retention::Unlimited);
            assert_eq!(now(kept.forget_expired(Moment::from_utc(PLAYED, 0))), Ok(0));
            assert!(!tells_the_title(&engine), "restart: {restart}");
        }
    }

    #[test]
    fn a_file_without_removals_is_not_written_again() {
        let place = Place::new();
        let engine = Rc::new(place.open());
        for value in ["1", "2"] {
            now(engine.commit(vec![put("a", value)])).unwrap();
        }
        let length = engine.0.borrow().length;
        now(engine.erase()).unwrap();
        assert_eq!(engine.0.borrow().length, length);
        now(engine.commit(vec![Change::Remove("a".into())])).unwrap();
        now(engine.erase()).unwrap();
        assert_eq!(engine.0.borrow().length, 0);
        // The clean-up is done, so later lines are left alone as well.
        for value in ["1", "2"] {
            now(engine.commit(vec![put("a", value)])).unwrap();
        }
        let length = engine.0.borrow().length;
        now(engine.erase()).unwrap();
        assert_eq!(engine.0.borrow().length, length);
    }

    #[test]
    fn only_an_app_that_is_alone_works_without_locks() {
        use std::io::ErrorKind::{PermissionDenied, Unsupported};
        let failed = |kind: std::io::ErrorKind| Err(TryLockError::Error(kind.into()));
        assert!(is_ours(failed(Unsupported), true));
        assert!(!is_ours(failed(Unsupported), false));
        assert!(!is_ours(failed(PermissionDenied), true));
        assert!(!is_ours(Err(TryLockError::WouldBlock), true));
    }

    #[test]
    fn only_one_window_writes_at_a_time() {
        let place = Place::new();
        let first = place.open();
        let second = FileEngine::open(place.file()).err();
        assert_eq!(second, Some(StoreError::Blocked));
        drop(first);
        place.open();
    }

    #[test]
    fn overwriting_does_not_let_the_file_grow_forever() {
        let place = Place::new();
        let engine = place.open();
        let value = "x".repeat(100_000);
        now(engine.commit(vec![put("kept", "yes")])).unwrap();
        for round in 0..60 {
            now(engine.commit(vec![put("a", &format!("{round}{value}"))])).unwrap();
        }
        assert!(fs::metadata(place.file()).unwrap().len() < 2 * CLEAN_UP_FROM);
        // The new file is locked as well and holds the same data.
        assert!(FileEngine::open(place.file()).is_err());
        let before = all(&engine);
        drop(engine);
        let after = all(&place.open());
        assert_eq!(after, before);
        assert_eq!(after.len(), 2);
        assert!(after[0].1.starts_with("59x"));
    }
}
