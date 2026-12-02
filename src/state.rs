//! The state contract: while an editor is open it publishes a small JSON file that outside
//! layers (a bar widget, a script) can read. Read-only for them, never a command channel.
//! Format in `docs/etat.md`. « Un fanal pour la vigie. »

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::Serialize;

/// Version of the file format; bump on any breaking change.
pub const VERSION: u32 = 1;

/// An unchanged state is still rewritten this often (the `updated` field).
const HEARTBEAT: Duration = Duration::from_secs(2);

/// Shortest gap between two writes: 10 per second during playback (levels), 5 otherwise.
const MIN_GAP_PLAYING: Duration = Duration::from_millis(100);
const MIN_GAP: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct State {
    pub version: u32,
    pub pid: u32,
    /// Song title (free text from the file: show it as plain text, never interpret it).
    pub title: String,
    /// File name of the song (no folder), if it has one.
    pub file: Option<String>,
    pub playing: bool,
    pub dirty: bool,
    /// Position in the order list and row, 0-based.
    pub position: usize,
    pub row: usize,
    pub bpm: u32,
    pub speed: u32,
    /// Agents connected to this editor.
    pub agents: usize,
    /// An agent changed something in the last two seconds.
    pub agent_active: bool,
    /// Recent level of each voice, 0 to 8 (one step per ▁▂▃▄▅▆▇█); empty when stopped.
    pub levels: Vec<u8>,
    /// Recent peak of the whole mix, 0 to 100 (see `level_percent`); 0 when stopped.
    pub level: u8,
}

/// A voice peak (0.0 to 1.0) as a meter step from 0 to 8. The square root lifts quiet voices,
/// so a bar meter stays lively without clipping the loud ones.
pub fn level_step(peak: f32) -> u8 {
    ((peak * 2.0).clamp(0.0, 1.0).sqrt() * 8.0).round() as u8
}

/// The master peak (0.0 to 1.0) as a percentage for the single-bar meter, doubled and
/// square-root scaled like the voices: the mix rarely peaks past one half.
pub fn level_percent(peak: f32) -> u8 {
    ((peak * 2.0).clamp(0.0, 1.0).sqrt() * 100.0).round() as u8
}

/// Rewrites the state file when something changed, at most a few times per second, and
/// removes it when dropped. Write errors are ignored: the state is a courtesy.
pub struct Publisher {
    path: PathBuf,
    last: Option<State>,
    written: Instant,
}

impl Publisher {
    /// `None` when publishing is disabled (`SMPLTRCKR_STATE=off`).
    pub fn new() -> Option<Self> {
        Some(Self::at(crate::paths::state_path()?))
    }

    pub fn at(path: PathBuf) -> Self {
        Self {
            path,
            last: None,
            written: Instant::now() - Duration::from_secs(1),
        }
    }

    pub fn publish(&mut self, state: State) {
        let age = self.written.elapsed();
        let unchanged = self.last.as_ref() == Some(&state);
        // Unchanged: a heartbeat every 2 s tells readers the editor is still alive.
        let gap = if state.playing {
            MIN_GAP_PLAYING
        } else {
            MIN_GAP
        };
        if age < gap || (unchanged && age < HEARTBEAT) {
            return;
        }
        self.written = Instant::now();
        let mut value = serde_json::to_value(&state).unwrap_or_default();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        value["updated"] = now.into();
        if let Ok(json) = serde_json::to_string(&value) {
            // Write beside, then rename: a reader never sees half a file.
            let tmp = self.path.with_extension("json.tmp");
            if write_private(&tmp, json.as_bytes()).is_ok() {
                let _ = std::fs::rename(&tmp, &self.path);
            }
        }
        self.last = Some(state);
    }
}

fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(bytes)
}

impl Drop for Publisher {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> State {
        State {
            version: VERSION,
            pid: 1,
            title: "Démo \"x\"".into(),
            file: Some("demo.mod".into()),
            playing: true,
            dirty: false,
            position: 0,
            row: 3,
            bpm: 125,
            speed: 6,
            agents: 1,
            agent_active: false,
            levels: vec![0, 4, 8, 2],
            level: 57,
        }
    }

    #[test]
    fn level_steps() {
        assert_eq!(level_step(0.0), 0);
        assert_eq!(level_step(0.5), 8);
        assert_eq!(level_step(3.0), 8);
        assert_eq!(level_step(0.125), 4);
        assert_eq!(level_percent(0.0), 0);
        assert_eq!(level_percent(0.125), 50);
        assert_eq!(level_percent(2.0), 100);
        assert_eq!(level_percent(f32::NAN), 0);
    }

    #[test]
    fn publishes_json_and_cleans_up() {
        let path = std::env::temp_dir().join(format!("smpltrckr-test-{}.json", std::process::id()));
        {
            let mut p = Publisher::at(path.clone());
            p.publish(sample());
            let v: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(v["version"], 1);
            assert_eq!(v["title"], "Démo \"x\"");
            assert_eq!(v["playing"], true);
            assert_eq!(v["row"], 3);
            assert_eq!(v["levels"], serde_json::json!([0, 4, 8, 2]));
            assert_eq!(v["level"], 57);
            assert!(v["updated"].as_u64().unwrap() > 1_700_000_000);
        }
        assert!(!path.exists(), "the file goes away with the editor");
    }
}
