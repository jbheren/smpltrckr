//! Tells a story again: the song as it was after any step, and who wrote each note.
//! « Il était une fois, au pattern 00… »
//!
//! The story comes from a file, so nothing in it is trusted: whatever falls outside the song is
//! skipped. Samples always come from the `.mod`, which only holds their latest version.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Context;

use crate::editor::Origin;
use crate::song::{Cell, Pattern, Song};
use crate::story::{Kind, Line, Placed, Start, Step};

const MAX_PATTERNS: usize = 256;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Author {
    /// Empty, or already there when the story begins.
    #[default]
    Unknown,
    Agent,
    Keyboard,
}

impl From<Origin> for Author {
    fn from(who: Origin) -> Self {
        match who {
            Origin::Agent => Self::Agent,
            Origin::Keyboard => Self::Keyboard,
        }
    }
}

/// Authors of a cell. A glide added under someone's note does not take the note away.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Credit {
    pub note: Author,
    pub effect: Author,
}

type Place = (usize, usize, usize);

pub struct Telling {
    /// The song from the `.mod`: how the story ends.
    song: Song,
    lines: Vec<Line>,
    /// Index in `lines` of each step.
    steps: Vec<usize>,
    /// Author of everything when there is no story.
    author: Author,

    done: usize,
    patterns: Vec<Pattern>,
    orders: Vec<u8>,
    credits: HashMap<Place, Credit>,
    /// Earlier contents of each cell, so that undo gives a note back to its author.
    past: HashMap<Place, Vec<(Cell, Credit)>>,
}

impl Telling {
    /// `story` is the text of the `.story.jsonl`; when it is empty, all is credited to `author`.
    /// Opens on the last step, that is the song itself.
    pub fn new(song: Song, story: &str, author: Author) -> anyhow::Result<Self> {
        let mut lines = Vec::new();
        for (i, line) in story.lines().enumerate() {
            if !line.trim().is_empty() {
                let line = serde_json::from_str(line).with_context(|| format!("line {}", i + 1))?;
                lines.push(line);
            }
        }
        let steps = lines
            .iter()
            .enumerate()
            .filter_map(|(i, l)| matches!(l, Line::Step(_)).then_some(i))
            .collect();
        let mut telling = Self {
            song,
            lines,
            steps,
            author,
            done: 0,
            patterns: Vec::new(),
            orders: Vec::new(),
            credits: HashMap::new(),
            past: HashMap::new(),
        };
        telling.rewind();
        telling.seek(telling.steps.len());
        Ok(telling)
    }

    pub fn steps(&self) -> impl Iterator<Item = &Step> {
        self.steps.iter().filter_map(|&i| match &self.lines[i] {
            Line::Step(step) => Some(step),
            Line::Start(_) => None,
        })
    }

    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    /// Goes to the song as it was after `step` changes (0: before the first one).
    pub fn seek(&mut self, step: usize) {
        let step = step.min(self.steps.len());
        if step < self.done {
            self.rewind();
        }
        while self.done < step {
            let from = match self.done {
                0 => 0,
                n => self.steps[n - 1] + 1,
            };
            for i in from..=self.steps[self.done] {
                self.tell(i);
            }
            self.done += 1;
        }
        if step == self.steps.len() {
            self.finish();
        }
    }

    /// The song at the current step, ready to play.
    pub fn song(&self) -> Arc<Song> {
        let mut song = self.song.clone();
        song.patterns = self.patterns.clone();
        if self.done < self.steps.len() {
            let length = self.orders.len().min(128);
            song.orders = [0; 128];
            song.orders[..length].copy_from_slice(&self.orders[..length]);
            song.song_length = length as u8;
        }
        Arc::new(song)
    }

    pub fn credit(&self, pattern: usize, row: usize, voice: usize) -> Credit {
        let credit = self.credits.get(&(pattern, row, voice)).copied();
        credit.unwrap_or_default()
    }

    /// Notes written by the agent, at the keyboard, and by nobody we know.
    pub fn shares(&self) -> [usize; 3] {
        let mut shares = [0; 3];
        for (p, pattern) in self.patterns.iter().enumerate() {
            for (r, row) in pattern.rows.iter().enumerate() {
                for (v, _) in row.iter().enumerate().filter(|(_, c)| c.period != 0) {
                    shares[match self.credit(p, r, v).note {
                        Author::Agent => 0,
                        Author::Keyboard => 1,
                        Author::Unknown => 2,
                    }] += 1;
                }
            }
        }
        shares
    }

    fn rewind(&mut self) {
        self.done = 0;
        self.patterns.clear();
        self.orders.clear();
        self.credits.clear();
        self.past.clear();
        if let Some(Line::Start(_)) = self.lines.first() {
            self.tell(0);
        }
    }

    fn tell(&mut self, line: usize) {
        match self.lines[line].clone() {
            Line::Start(start) => self.start(start),
            Line::Step(step) => self.step(step),
        }
    }

    /// Every session opens with the whole song. What did not move keeps its author.
    fn start(&mut self, start: Start) {
        self.resize(start.patterns);
        let mut cells = HashMap::new();
        for &Placed(p, r, v, period, sample, effect, param) in &start.cells {
            let cell = Cell {
                period,
                sample,
                effect,
                param,
            };
            cells.insert((p, r, v), cell);
        }
        for (place, cell) in self.places() {
            let new = cells.remove(&place).unwrap_or_default();
            if new != cell {
                self.write(place, new, Credit::default());
            }
        }
        for (place, cell) in cells {
            self.write(place, cell, Credit::default());
        }
        self.orders = start.orders;
    }

    fn step(&mut self, step: Step) {
        let who = Author::from(step.who);
        let origin = (step.kind == Kind::Edit)
            .then(|| self.copied_from(&step.cells))
            .flatten();
        for &Placed(p, r, v, period, sample, effect, param) in &step.cells {
            let place = (p, r, v);
            let new = Cell {
                period,
                sample,
                effect,
                param,
            };
            let credit = match (step.kind, origin) {
                (_, Some(source)) => self.credit(source, r, v),
                (Kind::Undo | Kind::Redo, _) => self
                    .past
                    .get(&place)
                    .and_then(|past| past.iter().rev().find(|(cell, _)| *cell == new))
                    .map_or_else(|| self.credit_for(place, new, who), |(_, credit)| *credit),
                _ => self.credit_for(place, new, who),
            };
            self.write(place, new, credit);
        }
        if let Some(count) = step.patterns {
            self.resize(count);
        }
        if let Some(orders) = step.orders {
            self.orders = orders;
        }
    }

    /// The last word goes to the `.mod`, even if another tracker changed it since.
    fn finish(&mut self) {
        let patterns = self.song.patterns.clone();
        self.patterns
            .resize_with(patterns.len(), || Pattern { rows: Vec::new() });
        for (p, pattern) in patterns.into_iter().enumerate() {
            for (r, row) in pattern.rows.iter().enumerate() {
                for (v, &cell) in row.iter().enumerate() {
                    let known = self.patterns[p].rows.get(r).and_then(|row| row.get(v));
                    if self.lines.is_empty() {
                        let credit = self.credit_for((p, r, v), cell, self.author);
                        self.credits.insert((p, r, v), credit);
                    } else if known.copied().unwrap_or_default() != cell {
                        self.credits.remove(&(p, r, v));
                    }
                }
            }
            self.patterns[p] = pattern;
        }
    }

    /// Who signs `new` at `place` when `who` writes it: only the half that changed moves.
    fn credit_for(&self, place: Place, new: Cell, who: Author) -> Credit {
        let (p, r, v) = place;
        let old = if self.lines.is_empty() {
            Cell::default()
        } else {
            self.cell(place).unwrap_or_default()
        };
        let mut credit = self.credit(p, r, v);
        if (new.period, new.sample) != (old.period, old.sample) {
            credit.note = who;
        }
        if (new.effect, new.param) != (old.effect, old.param) {
            credit.effect = who;
        }
        if (new.period, new.sample) == (0, 0) {
            credit.note = Author::Unknown;
        }
        if (new.effect, new.param) == (0, 0) {
            credit.effect = Author::Unknown;
        }
        credit
    }

    /// Copying a whole pattern does not change who wrote it: finds the pattern that a step
    /// brings, note for note, into an empty one.
    fn copied_from(&self, cells: &[Placed]) -> Option<usize> {
        let target = cells.first()?.0;
        let empty = |p: &Pattern| p.rows.iter().flatten().all(|c| *c == Cell::default());
        if !self.patterns.get(target).is_none_or(empty) || cells.iter().any(|c| c.0 != target) {
            return None;
        }
        let filled = |p: &Pattern| {
            let cells = p.rows.iter().flatten();
            cells.filter(|c| **c != Cell::default()).count()
        };
        self.patterns.iter().position(|pattern| {
            filled(pattern) == cells.len()
                && cells
                    .iter()
                    .all(|&Placed(_, r, v, period, sample, effect, param)| {
                        let cell = Cell {
                            period,
                            sample,
                            effect,
                            param,
                        };
                        pattern.rows.get(r).and_then(|row| row.get(v)) == Some(&cell)
                    })
        })
    }

    fn cell(&self, (p, r, v): Place) -> Option<Cell> {
        self.patterns.get(p)?.rows.get(r)?.get(v).copied()
    }

    fn places(&self) -> Vec<(Place, Cell)> {
        let mut out = Vec::new();
        for (p, pattern) in self.patterns.iter().enumerate() {
            for (r, row) in pattern.rows.iter().enumerate() {
                out.extend(row.iter().enumerate().map(|(v, &c)| ((p, r, v), c)));
            }
        }
        out
    }

    fn write(&mut self, place: Place, cell: Cell, credit: Credit) {
        let (p, r, v) = place;
        if p >= MAX_PATTERNS || r >= 64 || v >= self.song.channels {
            return;
        }
        if p >= self.patterns.len() {
            self.resize(p + 1);
        }
        let old = std::mem::replace(&mut self.patterns[p].rows[r][v], cell);
        let before = self.credits.insert(place, credit).unwrap_or_default();
        self.past.entry(place).or_default().push((old, before));
    }

    fn resize(&mut self, count: usize) {
        let count = count.min(MAX_PATTERNS);
        self.patterns
            .resize_with(count, || Pattern::new(64, self.song.channels));
        self.credits.retain(|place, _| place.0 < count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::text::parse_cell;

    fn cell(p: usize, r: usize, v: usize, text: &str) -> Placed {
        let c = parse_cell(text).unwrap();
        Placed(p, r, v, c.period, c.sample, c.effect, c.param)
    }

    fn step(who: Origin, kind: Kind, cells: &[Placed]) -> String {
        let mut step = Step::new(who, kind, "test");
        step.cells = cells.to_vec();
        serde_json::to_string(&Line::Step(step)).unwrap()
    }

    fn start(cells: Vec<Placed>) -> String {
        let start = Start {
            version: 1,
            time: 0,
            title: String::new(),
            voices: 4,
            patterns: 1,
            orders: vec![0],
            cells,
            samples: Vec::new(),
        };
        serde_json::to_string(&Line::Start(start)).unwrap()
    }

    /// Song whose pattern 00 holds `cells`, `patterns` patterns in all.
    fn song(patterns: usize, cells: &[Placed]) -> Song {
        let mut song = Song::new("test");
        song.patterns = vec![Pattern::new(64, 4); patterns];
        for &Placed(p, r, v, period, sample, effect, param) in cells {
            song.patterns[p].rows[r][v] = Cell {
                period,
                sample,
                effect,
                param,
            };
        }
        song
    }

    use Author::{Agent, Keyboard, Unknown};
    use Kind::{Edit, Undo};

    #[test]
    fn a_glide_does_not_take_the_note() {
        let end = [cell(0, 4, 3, "C-2 06 310")];
        let story = [
            start(vec![]),
            step(Origin::Keyboard, Edit, &[cell(0, 4, 3, "C-2 06 ...")]),
            step(Origin::Agent, Edit, &end),
        ]
        .join("\n");
        let mut t = Telling::new(song(1, &end), &story, Unknown).unwrap();
        let credit = t.credit(0, 4, 3);
        assert_eq!((credit.note, credit.effect), (Keyboard, Agent));
        assert_eq!(t.shares(), [0, 1, 0]);
        t.seek(1);
        assert_eq!(t.credit(0, 4, 3).effect, Unknown);
        assert_eq!(t.song().patterns[0].rows[4][3].param, 0);
        t.seek(0);
        assert_eq!(t.shares(), [0, 0, 0]);
        t.seek(99);
        assert_eq!(*t.song(), song(1, &end));
    }

    #[test]
    fn undo_gives_the_note_back() {
        let note = cell(0, 0, 0, "C-2 01 ...");
        let story = [
            start(vec![]),
            step(Origin::Agent, Edit, &[note]),
            step(Origin::Keyboard, Edit, &[cell(0, 0, 0, "E-2 01 ...")]),
            step(Origin::Keyboard, Undo, &[note]),
        ]
        .join("\n");
        let mut t = Telling::new(song(1, &[note]), &story, Unknown).unwrap();
        assert_eq!(t.credit(0, 0, 0).note, Agent);
        t.seek(2);
        assert_eq!(t.credit(0, 0, 0).note, Keyboard);
    }

    #[test]
    fn copying_a_pattern_keeps_its_authors() {
        let first = [cell(0, 0, 0, "C-2 01 ..."), cell(0, 8, 1, "E-2 02 ...")];
        let copy = [cell(1, 0, 0, "C-2 01 ..."), cell(1, 8, 1, "E-2 02 ...")];
        let story = [
            start(vec![]),
            step(Origin::Keyboard, Edit, &first[..1]),
            step(Origin::Agent, Edit, &first[1..]),
            step(Origin::Agent, Edit, &copy),
        ]
        .join("\n");
        let end = [first, copy].concat();
        let t = Telling::new(song(2, &end), &story, Unknown).unwrap();
        assert_eq!(t.credit(1, 0, 0).note, Keyboard);
        assert_eq!(t.credit(1, 8, 1).note, Agent);
    }

    #[test]
    fn a_new_session_keeps_known_authors() {
        let note = cell(0, 0, 0, "C-2 01 ...");
        let other = cell(0, 1, 0, "D-2 01 ...");
        let last = cell(0, 2, 0, "E-2 01 ...");
        let story = [
            start(vec![]),
            step(Origin::Agent, Edit, &[note]),
            start(vec![note, other]),
            step(Origin::Keyboard, Edit, &[last]),
        ]
        .join("\n");
        let t = Telling::new(song(1, &[note, other, last]), &story, Unknown).unwrap();
        let notes = [0, 1, 2].map(|r| t.credit(0, r, 0).note);
        assert_eq!(notes, [Agent, Unknown, Keyboard]);
    }

    #[test]
    fn the_mod_has_the_last_word() {
        let story = [
            start(vec![]),
            step(Origin::Agent, Edit, &[cell(0, 0, 0, "C-2 01 ...")]),
        ]
        .join("\n");
        let end = song(1, &[cell(0, 0, 0, "G-2 01 ...")]);
        let t = Telling::new(end.clone(), &story, Unknown).unwrap();
        assert_eq!(*t.song(), end);
        assert_eq!(t.credit(0, 0, 0).note, Unknown);
    }

    #[test]
    fn without_a_story_the_song_has_one_author() {
        let note = cell(0, 0, 0, "C-2 01 ...");
        let t = Telling::new(song(1, &[note]), "", Agent).unwrap();
        assert_eq!((t.step_count(), t.shares()), (0, [1, 0, 0]));
        assert_eq!(t.credit(0, 0, 1), Credit::default());
    }

    #[test]
    fn a_wild_story_does_no_harm() {
        let story = [
            start(vec![Placed(9999, 70, 40, 1, 1, 1, 1)]),
            r#"{"step":{"time":0,"who":"agent","kind":"edit","what":"","patterns":999999,"orders":[255,7],"cells":[[3,64,0,1,1,1,1],[0,0,4,1,1,1,1]]}}"#.into(),
            step(Origin::Agent, Edit, &[]),
        ]
        .join("\n");
        let mut t = Telling::new(song(1, &[]), &story, Unknown).unwrap();
        t.seek(1);
        assert_eq!(t.song().patterns.len(), MAX_PATTERNS);
        let mut replayer = crate::replayer::Replayer::new(t.song(), 8000);
        replayer.process(&mut [0.0; 4096]);
        assert!(Telling::new(song(1, &[]), "not json", Unknown).is_err());
    }
}
