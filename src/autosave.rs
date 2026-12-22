//! Safety copy of unsaved work, so a crash or a closed terminal loses half a minute at most.
//! It never touches the user's file: `song.mod` gets a `song.autosave.mod` neighbour, an
//! untitled song goes to the state folder. The copy goes away on save and on a normal quit;
//! one still there at the next start is offered back. « L'homme à la mer se repêche. »

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::editor::Editor;
use crate::format::protracker;
use crate::song::Song;
use crate::story::story_path;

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
    pub fn update(&mut self, editor: &Editor, path: Option<&Path>) -> std::io::Result<()> {
        if self.last.elapsed() < EVERY || editor.change_count() == self.seen {
            return Ok(());
        }
        self.last = Instant::now();
        self.write(editor, path)
    }

    fn write(&mut self, editor: &Editor, path: Option<&Path>) -> std::io::Result<()> {
        let target = path.map_or_else(|| self.untitled.clone(), copy_path);
        if let Some(folder) = target.parent().filter(|f| !f.as_os_str().is_empty()) {
            std::fs::create_dir_all(folder)?;
        }
        // Written aside then renamed: a crash in between leaves the previous copy whole.
        let part = target.with_extension("part");
        std::fs::write(&part, protracker::write(editor.song()))?;
        std::fs::rename(&part, &target)?;
        std::fs::write(&part, editor.unsaved_story()?)?;
        std::fs::rename(&part, story_path(&target))?;
        if self.copy.as_ref().is_some_and(|old| *old != target) {
            self.discard();
        }
        self.copy = Some(target);
        self.seen = editor.change_count();
        Ok(())
    }

    /// The work is saved, or given up: the copy has no reason to stay.
    pub fn discard(&mut self) {
        self.seen = 0;
        if let Some(copy) = self.copy.take() {
            let _ = std::fs::remove_file(story_path(&copy));
            let _ = std::fs::remove_file(copy);
        }
    }
}

/// `song.mod` → `song.autosave.mod`, in the same folder.
pub fn copy_path(song: &Path) -> PathBuf {
    song.with_extension("autosave.mod")
}

/// Unsaved work left by an earlier run: the song, its unsaved story (may be empty) and the copy
/// they come from.
pub fn recover(file: Option<&Path>, folder: &Path) -> Option<(Song, String, PathBuf)> {
    let copy = match file {
        Some(file) => Some(copy_path(file)).filter(|c| is_newer(c, file)),
        None => abandoned(folder),
    }?;
    let song = protracker::read(&std::fs::read(&copy).ok()?).ok()?;
    let story = std::fs::read_to_string(story_path(&copy)).unwrap_or_default();
    Some((song, story, copy))
}

fn is_newer(copy: &Path, file: &Path) -> bool {
    let time = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    match (time(copy), time(file)) {
        (Some(copy), Some(file)) => copy > file,
        (copy, _) => copy.is_some(),
    }
}

/// Signal 0 only asks whether the process is there. macOS has no `/proc` to look into.
fn is_running(pid: &str) -> bool {
    std::process::Command::new("kill")
        .args(["-0", pid])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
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
            pid.is_some_and(|pid| !is_running(pid))
        })
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
        .map(|e| e.path())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Origin;
    use crate::telling::{Author, Telling};

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("smpltrckr-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_note(ed: &mut Editor, who: Origin, row: usize) {
        let mut pattern = ed.song().patterns[0].clone();
        pattern.rows[row][0].period = 428;
        pattern.rows[row][0].sample = 1;
        let change = ed.set_pattern(0, pattern).unwrap();
        ed.apply(who, "note", vec![change]);
    }

    fn edited(title: &str) -> Editor {
        let mut ed = Editor::new(Song::new(title));
        write_note(&mut ed, Origin::Agent, 0);
        ed
    }

    /// Copies the work, crashes, and starts again from the copy.
    fn crash(ed: &Editor, path: Option<&Path>, dir: &Path) -> Editor {
        let mut a = Autosave::new(dir);
        a.write(ed, path).unwrap();
        if path.is_none() {
            let gone = dir.join("untitled-999999999.autosave.mod");
            std::fs::rename(story_path(&a.untitled), story_path(&gone)).unwrap();
            std::fs::rename(&a.untitled, &gone).unwrap();
        }
        let (song, story, _) = recover(path, dir).unwrap();
        let mut ed = Editor::new(song);
        ed.resume_story(story);
        ed
    }

    #[test]
    fn a_crash_does_not_forget_who_wrote_the_notes() {
        for (name, titled) in [("titled-story", true), ("untitled-story", false)] {
            let dir = folder(name);
            let file = dir.join("duo.mod");
            let path = titled.then_some(file.as_path());
            // The agent's note is saved (when the song has a name), the next ones are not.
            let mut ed = edited("duo");
            if titled {
                std::fs::write(&file, protracker::write(ed.song())).unwrap();
                ed.save_story(&file, false).unwrap();
                std::thread::sleep(Duration::from_millis(20));
            }
            write_note(&mut ed, Origin::Keyboard, 1);
            let mut ed = crash(&ed, path, &dir);
            write_note(&mut ed, Origin::Agent, 2);
            let mut ed = crash(&ed, path, &dir);
            // Saving twice must not tell the same thing twice.
            ed.save_story(&file, titled).unwrap();
            ed.save_story(&file, true).unwrap();

            let text = std::fs::read_to_string(story_path(&file)).unwrap();
            let t = Telling::new(ed.song().clone(), &text, Author::Unknown).unwrap();
            let notes = [0, 1, 2].map(|r| t.credit(0, r, 0).note);
            let expected = [Author::Agent, Author::Keyboard, Author::Agent];
            assert_eq!((notes, t.step_count()), (expected, 3), "{name}");
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn a_named_song_is_copied_aside_and_recovered() {
        let dir = folder("named");
        let file = dir.join("duo.mod");
        std::fs::write(&file, protracker::write(&Song::new("saved"))).unwrap();
        assert!(recover(Some(&file), &dir).is_none());

        let mut a = Autosave::new(&dir);
        // Too early, then nothing new: no copy.
        a.update(&edited("work"), Some(&file)).unwrap();
        assert!(!copy_path(&file).exists());
        std::thread::sleep(Duration::from_millis(20));
        a.write(&edited("work"), Some(&file)).unwrap();

        let (song, _, copy) = recover(Some(&file), &dir).unwrap();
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
            .write(&edited("old"), Some(&file))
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
        a.write(&edited("ghost"), None).unwrap();
        // This very process still runs: not abandoned.
        assert!(recover(None, &dir).is_none());
        let gone = dir.join("untitled-999999999.autosave.mod");
        std::fs::rename(&a.untitled, &gone).unwrap();
        let (song, _, copy) = recover(None, &dir).unwrap();
        assert_eq!((song.display_title().as_str(), copy), ("ghost", gone));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
