//! Safety copy of unsaved work, so a crash or a closed terminal loses half a minute at most.
//! It never touches the user's file: `song.mod` gets a `song.autosave.mod` neighbour, an
//! untitled song goes to the state folder. The copy goes away on save and on a normal quit;
//! one still there at the next start is offered back. « L'homme à la mer se repêche. »

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::format::protracker;
use crate::song::Song;

/// Time between two copies.
const EVERY: Duration = Duration::from_secs(30);

pub struct Autosave {
    /// Where untitled songs go, one file per editor.
    untitled: PathBuf,
    last: Instant,
    /// Number of changes already copied.
    seen: usize,
    /// Copy on disk to remove once the work is safe.
    copy: Option<PathBuf>,
}

impl Autosave {
    pub fn new(folder: &Path) -> Self {
        Self {
            untitled: folder.join(format!("untitled-{}.autosave.mod", std::process::id())),
            last: Instant::now(),
            seen: 0,
            copy: None,
        }
    }

    /// Takes charge of a copy recovered from an earlier run.
    pub fn adopt(&mut self, copy: PathBuf) {
        self.copy = Some(copy);
    }

    /// Copies unsaved work when it is time and something changed since the last copy.
    pub fn update(
        &mut self,
        song: &Song,
        path: Option<&Path>,
        changes: usize,
    ) -> std::io::Result<()> {
        if self.last.elapsed() < EVERY || changes == self.seen {
            return Ok(());
        }
        self.last = Instant::now();
        self.write(song, path, changes)
    }

    fn write(&mut self, song: &Song, path: Option<&Path>, changes: usize) -> std::io::Result<()> {
        let target = path.map_or_else(|| self.untitled.clone(), copy_path);
        if let Some(folder) = target.parent().filter(|f| !f.as_os_str().is_empty()) {
            std::fs::create_dir_all(folder)?;
        }
        // Written aside then renamed: a crash in between leaves the previous copy whole.
        let part = target.with_extension("part");
        std::fs::write(&part, protracker::write(song))?;
        std::fs::rename(&part, &target)?;
        if self.copy.as_ref().is_some_and(|old| *old != target) {
            self.discard();
        }
        self.copy = Some(target);
        self.seen = changes;
        Ok(())
    }

    /// The work is saved, or given up: the copy has no reason to stay.
    pub fn discard(&mut self) {
        self.seen = 0;
        if let Some(copy) = self.copy.take() {
            let _ = std::fs::remove_file(copy);
        }
    }
}

/// `song.mod` → `song.autosave.mod`, in the same folder.
pub fn copy_path(song: &Path) -> PathBuf {
    song.with_extension("autosave.mod")
}

/// Unsaved work left by an earlier run: the song and the copy it comes from.
pub fn recover(file: Option<&Path>, folder: &Path) -> Option<(Song, PathBuf)> {
    let copy = match file {
        Some(file) => Some(copy_path(file)).filter(|c| is_newer(c, file)),
        None => abandoned(folder),
    }?;
    let song = protracker::read(&std::fs::read(&copy).ok()?).ok()?;
    Some((song, copy))
}

fn is_newer(copy: &Path, file: &Path) -> bool {
    let time = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    match (time(copy), time(file)) {
        (Some(copy), Some(file)) => copy > file,
        (copy, _) => copy.is_some(),
    }
}

/// Latest untitled copy whose editor is no longer running.
fn abandoned(folder: &Path) -> Option<PathBuf> {
    std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            let pid = name
                .to_str()
                .and_then(|n| n.strip_prefix("untitled-")?.strip_suffix(".autosave.mod"));
            pid.is_some_and(|pid| !Path::new("/proc").join(pid).exists())
        })
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
        .map(|e| e.path())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("smpltrckr-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_named_song_is_copied_aside_and_recovered() {
        let dir = folder("named");
        let file = dir.join("duo.mod");
        std::fs::write(&file, protracker::write(&Song::new("saved"))).unwrap();
        assert!(recover(Some(&file), &dir).is_none());

        let mut a = Autosave::new(&dir);
        // Too early, then nothing new: no copy.
        a.update(&Song::new("work"), Some(&file), 3).unwrap();
        assert!(!copy_path(&file).exists());
        std::thread::sleep(Duration::from_millis(20));
        a.write(&Song::new("work"), Some(&file), 3).unwrap();

        let (song, copy) = recover(Some(&file), &dir).unwrap();
        assert_eq!(song.display_title(), "work");
        assert_eq!(copy, dir.join("duo.autosave.mod"));
        // The user's file is untouched.
        let saved = protracker::read(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(saved.display_title(), "saved");

        a.discard();
        assert!(recover(Some(&file), &dir).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_older_copy_is_ignored() {
        let dir = folder("older");
        let file = dir.join("a.mod");
        Autosave::new(&dir)
            .write(&Song::new("old"), Some(&file), 1)
            .unwrap();
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(&file, protracker::write(&Song::new("new"))).unwrap();
        assert!(recover(Some(&file), &dir).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn untitled_work_is_recovered_once_its_editor_is_gone() {
        let dir = folder("untitled");
        let mut a = Autosave::new(&dir);
        a.write(&Song::new("ghost"), None, 1).unwrap();
        // This very process still runs: not abandoned (where /proc can tell).
        if Path::new("/proc/self").exists() {
            assert!(recover(None, &dir).is_none());
        }
        let gone = dir.join("untitled-999999999.autosave.mod");
        std::fs::rename(&a.untitled, &gone).unwrap();
        let (song, copy) = recover(None, &dir).unwrap();
        assert_eq!((song.display_title().as_str(), copy), ("ghost", gone));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
