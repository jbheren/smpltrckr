//! The story of a song: every change with its content, its author and its time, in
//! `song.mod.story.jsonl` next to the song. The text journal says "pattern 00: rows written";
//! the story says which notes, so a session can be told again from the first one.
//! « On peut enfin raconter la traversée. »
//!
//! One JSON object per line (see `docs/story.md`). A `start` line opens each session with the
//! whole song as it was; `step` lines follow. Sample data stays in the `.mod`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::editor::{Change, Origin};
use crate::song::{Cell, Pattern, Sample, Song, text_from_bytes};

pub const VERSION: u32 = 1;

/// A cell and where it goes: pattern, row, voice (from 0), then period, sample, effect and
/// parameter as in the file. All zeros: the cell was cleared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placed(
    pub usize,
    pub usize,
    pub usize,
    pub u16,
    pub u8,
    pub u8,
    pub u8,
);

impl Placed {
    fn new(pattern: usize, row: usize, voice: usize, c: &Cell) -> Self {
        Self(pattern, row, voice, c.period, c.sample, c.effect, c.param)
    }
}

/// What the story keeps of a sample.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SampleInfo {
    /// Sample number, from 1.
    pub number: usize,
    pub name: String,
    pub bytes: usize,
    pub volume: u8,
    pub finetune: i8,
}

impl SampleInfo {
    fn new(number: usize, s: &Sample) -> Self {
        Self {
            number,
            name: s.display_name(),
            bytes: s.data.len(),
            volume: s.volume,
            finetune: s.finetune(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Edit,
    Undo,
    Redo,
}

/// The song when the session began.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {
    pub version: u32,
    /// Milliseconds since 1970, like every time in the story.
    pub time: u64,
    pub title: String,
    pub voices: usize,
    pub patterns: usize,
    pub orders: Vec<u8>,
    pub cells: Vec<Placed>,
    pub samples: Vec<SampleInfo>,
}

/// One change: only what differs from the song just before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub time: u64,
    pub who: Origin,
    pub kind: Kind,
    /// Description, in the language of whoever made the change.
    pub what: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New pattern count, applied after the cells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patterns: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<Placed>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub samples: Vec<SampleInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Line {
    Start(Start),
    Step(Step),
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Cells of `new` that differ from `old` (an absent pattern counts as empty).
fn differences(index: usize, old: Option<&Pattern>, new: &Pattern, out: &mut Vec<Placed>) {
    for (r, row) in new.rows.iter().enumerate() {
        for (v, cell) in row.iter().enumerate() {
            let before = old
                .and_then(|p| p.rows.get(r)?.get(v))
                .copied()
                .unwrap_or_default();
            if before != *cell {
                out.push(Placed::new(index, r, v, cell));
            }
        }
    }
}

impl Start {
    fn of(song: &Song) -> Self {
        let mut cells = Vec::new();
        for (i, p) in song.patterns.iter().enumerate() {
            differences(i, None, p, &mut cells);
        }
        let used = song.samples.iter().enumerate();
        Self {
            version: VERSION,
            time: now(),
            title: song.display_title(),
            voices: song.channels,
            patterns: song.patterns.len(),
            orders: song.order_list().to_vec(),
            cells,
            samples: used
                .filter(|(_, s)| !s.data.is_empty())
                .map(|(i, s)| SampleInfo::new(i + 1, s))
                .collect(),
        }
    }
}

impl Step {
    pub fn new(who: Origin, kind: Kind, what: &str) -> Self {
        Self {
            time: now(),
            who,
            kind,
            what: what.to_string(),
            title: None,
            patterns: None,
            orders: None,
            cells: Vec::new(),
            samples: Vec::new(),
        }
    }

    /// Notes what `change` is about to do to `song`. Call it before applying the change.
    pub fn record(&mut self, song: &Song, change: &Change) {
        match change {
            Change::Title(title) if *title != song.title => {
                self.title = Some(text_from_bytes(title));
            }
            Change::Title(_) => {}
            Change::Pattern(i, Some(pattern)) => {
                differences(*i, song.patterns.get(*i), pattern, &mut self.cells);
                if *i == song.patterns.len() {
                    self.patterns = Some(i + 1);
                }
            }
            Change::Pattern(i, None) => {
                if let Some(old) = song.patterns.last() {
                    let empty = Pattern::new(old.rows.len(), song.channels);
                    differences(*i, Some(old), &empty, &mut self.cells);
                }
                self.patterns = Some(*i);
            }
            Change::Orders { length, orders } => {
                let list = &orders[..*length as usize];
                if list != song.order_list() {
                    self.orders = Some(list.to_vec());
                }
            }
            Change::Sample(i, sample) => self.samples.push(SampleInfo::new(i + 1, sample)),
        }
    }
}

/// The story of the current session, kept by the editor.
#[derive(Debug)]
pub struct Story {
    start: Start,
    steps: Vec<Step>,
    /// File written last, and how many steps it already holds.
    written: Option<(PathBuf, usize)>,
    /// The song when the story was written last (or when the session began).
    since: Start,
    /// Lines of an earlier run that crashed before saving them.
    earlier: String,
}

fn line(line: &Line) -> std::io::Result<String> {
    Ok(serde_json::to_string(line)? + "\n")
}

impl Story {
    pub fn new(song: &Song) -> Self {
        let start = Start::of(song);
        Self {
            since: start.clone(),
            start,
            steps: Vec::new(),
            written: None,
            earlier: String::new(),
        }
    }

    /// Takes over what a crashed run had to tell. A damaged text is left out.
    pub fn resume(&mut self, earlier: String) {
        let sound = |l: &str| serde_json::from_str::<Line>(l).is_ok();
        if earlier.lines().all(sound) {
            self.earlier = earlier;
        }
    }

    /// What is not in the song's story yet, for the safety copy. It opens with its own `start`,
    /// so it makes sense after the saved story as well as alone.
    pub fn unsaved(&self) -> std::io::Result<String> {
        let from = self.written.as_ref().map_or(0, |(_, steps)| *steps);
        let mut text = self.earlier.clone();
        if from < self.steps.len() {
            text += &line(&Line::Start(self.since.clone()))?;
            for step in &self.steps[from..] {
                text += &line(&Line::Step(step.clone()))?;
            }
        }
        Ok(text)
    }

    pub fn push(&mut self, step: Step) {
        self.steps.push(step);
    }

    /// Number of changes so far, undo and redo included.
    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    /// Writes the story next to the song saved at `song`. Saving again adds the new steps.
    /// `continues` tells that the song came from that very file: its earlier sessions are kept.
    pub fn save(&mut self, song: &Song, file: &Path, continues: bool) -> std::io::Result<()> {
        let path = story_path(file);
        let known = match &self.written {
            Some((file, steps)) if *file == path && path.exists() => Some(*steps),
            _ => None,
        };
        let from = known.unwrap_or(0);
        let nothing_new = from == self.steps.len() && self.earlier.is_empty();
        if nothing_new && (known.is_some() || continues) {
            return Ok(());
        }
        let mut text = self.earlier.clone();
        if known.is_none() && (from < self.steps.len() || text.is_empty()) {
            text += &line(&Line::Start(self.start.clone()))?;
        }
        for step in &self.steps[from..] {
            text += &line(&Line::Step(step.clone()))?;
        }
        let append = known.is_some() || continues;
        std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .append(append)
            .truncate(!append)
            .open(&path)?
            .write_all(text.as_bytes())?;
        self.written = Some((path, self.steps.len()));
        self.since = Start::of(song);
        self.earlier.clear();
        Ok(())
    }
}

/// Story file, next to the song: `song.mod.story.jsonl`.
pub fn story_path(song: &Path) -> PathBuf {
    let mut name = song.as_os_str().to_owned();
    name.push(".story.jsonl");
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;
    use crate::format::text::parse_cell;

    /// Tells a story again: patterns, orders and title at the end.
    fn replay(text: &str) -> (Vec<Pattern>, Vec<u8>, String) {
        let (mut patterns, mut orders, mut title) = (Vec::new(), Vec::new(), String::new());
        let mut voices = 4;
        fn place(patterns: &mut Vec<Pattern>, voices: usize, cells: &[Placed]) {
            for &Placed(p, r, v, period, sample, effect, param) in cells {
                while patterns.len() <= p {
                    patterns.push(Pattern::new(64, voices));
                }
                patterns[p].rows[r][v] = Cell {
                    period,
                    sample,
                    effect,
                    param,
                };
            }
        }
        for line in text.lines() {
            match serde_json::from_str(line).unwrap() {
                Line::Start(s) => {
                    voices = s.voices;
                    patterns = vec![Pattern::new(64, voices); s.patterns];
                    place(&mut patterns, voices, &s.cells);
                    (orders, title) = (s.orders, s.title);
                }
                Line::Step(s) => {
                    place(&mut patterns, voices, &s.cells);
                    if let Some(n) = s.patterns {
                        patterns.resize(n, Pattern::new(64, voices));
                    }
                    orders = s.orders.unwrap_or(orders);
                    title = s.title.unwrap_or(title);
                }
            }
        }
        (patterns, orders, title)
    }

    fn write_note(ed: &mut Editor, who: Origin, pattern: usize, row: usize, cell: &str) {
        let mut p = match ed.song().patterns.get(pattern) {
            Some(p) => p.clone(),
            None => Pattern::new(64, 4),
        };
        p.rows[row][1] = parse_cell(cell).unwrap();
        let change = ed.set_pattern(pattern, p).unwrap();
        ed.apply(who, "note", vec![change]);
    }

    fn assert_told(ed: &Editor, song: &Path) {
        let (patterns, orders, title) = replay(&std::fs::read_to_string(story_path(song)).unwrap());
        assert_eq!(patterns, ed.song().patterns);
        assert_eq!(orders, ed.song().order_list());
        assert_eq!(title, ed.song().display_title());
    }

    #[test]
    fn the_story_rebuilds_the_song_across_saves_and_sessions() {
        let song = std::env::temp_dir().join(format!("smpltrckr-story-{}.mod", std::process::id()));
        let _ = std::fs::remove_file(story_path(&song));

        let mut ed = Editor::new(Song::new("one"));
        write_note(&mut ed, Origin::Agent, 0, 0, "C-2 01 ...");
        write_note(&mut ed, Origin::Keyboard, 1, 3, "E-3 02 C20");
        let orders = ed.set_orders(&[0, 1]).unwrap();
        ed.apply(Origin::Agent, "orders", vec![orders]);
        ed.save_story(&song, false).unwrap();
        assert_told(&ed, &song);

        // Undo takes back the orders and the second pattern, redo brings them again.
        ed.undo(Origin::Keyboard);
        ed.undo(Origin::Keyboard);
        ed.save_story(&song, true).unwrap();
        assert_told(&ed, &song);
        ed.redo(Origin::Keyboard);
        write_note(&mut ed, Origin::Agent, 1, 9, "A-2 01 037");
        ed.save_story(&song, true).unwrap();
        assert_told(&ed, &song);
        let text = std::fs::read_to_string(story_path(&song)).unwrap();
        assert_eq!(text.lines().count(), 8, "one start and seven steps");
        assert!(text.contains(r#""who":"agent""#) && text.contains(r#""who":"keyboard""#));

        // A later session on the same file adds its chapter.
        let mut later = Editor::new(ed.song().clone());
        write_note(&mut later, Origin::Keyboard, 0, 0, "... .. ...");
        later.save_story(&song, true).unwrap();
        assert_told(&later, &song);
        let text = std::fs::read_to_string(story_path(&song)).unwrap();
        assert_eq!(text.matches(r#"{"start":"#).count(), 2);

        // Another song saved over it starts a new story.
        let mut other = Editor::new(Song::new("two"));
        write_note(&mut other, Origin::Agent, 0, 0, "C-1 01 ...");
        other.save_story(&song, false).unwrap();
        assert_told(&other, &song);
        std::fs::remove_file(story_path(&song)).unwrap();
    }

    #[test]
    fn nothing_changed_writes_nothing() {
        let song = std::env::temp_dir().join(format!("smpltrckr-calm-{}.mod", std::process::id()));
        let mut ed = Editor::new(Song::new("calm"));
        ed.save_story(&song, true).unwrap();
        assert!(!story_path(&song).exists());
    }
}
