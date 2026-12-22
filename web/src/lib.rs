//! The replayer and the story, seen from JavaScript. « La même coque, une autre mer. »
//!
//! Plain C functions, no bindings generator: the audio worklet has none of the browser helpers
//! such tools expect. The page runs two copies of the module, one in the worklet for the sound,
//! one in the page for the score. Text and sound go out through buffers read by address.

use std::cell::RefCell;
use std::sync::Arc;

use serde_json::json;
use smpltrckr::format::{protracker, text};
use smpltrckr::monitor::Monitor;
use smpltrckr::replayer::Replayer;
use smpltrckr::telling::{Author, Telling};

/// Points drawn for each scope.
const SCOPE_POINTS: usize = 128;

struct Player {
    telling: Telling,
    replayer: Replayer,
    monitor: Arc<Monitor>,
    voices: usize,
}

#[derive(Default)]
struct State {
    input: Vec<u8>,
    text: String,
    sound: Vec<f32>,
    scopes: Vec<f32>,
    player: Option<Player>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    STATE.with_borrow_mut(f)
}

fn with_player<T: Default>(f: impl FnOnce(&mut Player) -> T) -> T {
    with(|s| s.player.as_mut().map(f).unwrap_or_default())
}

/// Makes room for `len` bytes that the page fills before `load`.
#[unsafe(no_mangle)]
pub extern "C" fn input(len: usize) -> *mut u8 {
    with(|s| {
        s.input = vec![0; len];
        s.input.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn text_ptr() -> *const u8 {
    with(|s| s.text.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn text_len() -> usize {
    with(|s| s.text.len())
}

/// Loads the input: `mod_len` bytes of `.mod`, then the story (may be empty). `author` signs a
/// song without a story: 0 nobody, 1 the agent, 2 the keyboard. Returns the number of steps, or
/// -1 with the reason as text.
#[unsafe(no_mangle)]
pub extern "C" fn load(mod_len: usize, author: u32, rate: u32, french: u32) -> i32 {
    rust_i18n::set_locale(if french != 0 { "fr" } else { "en" });
    with(|s| {
        let input = std::mem::take(&mut s.input);
        let (module, story) = input.split_at(mod_len.min(input.len()));
        let author = match author {
            1 => Author::Agent,
            2 => Author::Keyboard,
            _ => Author::Unknown,
        };
        let telling = protracker::read(module)
            .and_then(|song| Telling::new(song, &String::from_utf8_lossy(story), author));
        match telling {
            Ok(telling) => {
                let song = telling.song();
                let voices = song.channels;
                let monitor = Monitor::new(voices);
                let mut replayer = Replayer::new(song, rate);
                replayer.set_monitor(monitor.clone());
                replayer.stop();
                let steps = telling.step_count() as i32;
                s.player = Some(Player {
                    telling,
                    replayer,
                    monitor,
                    voices,
                });
                steps
            }
            Err(e) => {
                s.text = format!("{e:#}");
                -1
            }
        }
    })
}

/// Goes to a step of the story, without cutting the sound.
#[unsafe(no_mangle)]
pub extern "C" fn seek(step: usize) {
    with_player(|p| {
        p.telling.seek(step);
        p.replayer.set_song(p.telling.song());
    });
}

// --- The score -----------------------------------------------------------------------------

fn author_code(author: Author) -> u8 {
    match author {
        Author::Unknown => 0,
        Author::Agent => 1,
        Author::Keyboard => 2,
    }
}

/// The song at the current step, as JSON in the text buffer. Each cell is
/// `[row, voice, note, sample, effect, author of the note, author of the effect]`.
#[unsafe(no_mangle)]
pub extern "C" fn score() {
    with(|s| {
        let Some(p) = &s.player else { return };
        let song = p.telling.song();
        let patterns: Vec<_> = song
            .patterns
            .iter()
            .enumerate()
            .map(|(i, pattern)| {
                let mut cells = Vec::new();
                for (r, row) in pattern.rows.iter().enumerate() {
                    for (v, cell) in row.iter().enumerate() {
                        let shown = text::cell_to_text(cell);
                        let parts: Vec<&str> = shown.split(' ').collect();
                        let [note, sample, effect] = parts[..] else {
                            continue;
                        };
                        if shown != "... .. ..." {
                            let credit = p.telling.credit(i, r, v);
                            let (n, e) = (author_code(credit.note), author_code(credit.effect));
                            cells.push(json!([r, v, note, sample, effect, n, e]));
                        }
                    }
                }
                cells
            })
            .collect();
        s.text = json!({
            "title": song.display_title(),
            "voices": song.channels,
            "orders": song.order_list(),
            "patterns": patterns,
            "shares": p.telling.shares(),
        })
        .to_string();
    });
}

/// Every step, as JSON in the text buffer: `[author, kind, time, description, pattern]`.
#[unsafe(no_mangle)]
pub extern "C" fn story() {
    with(|s| {
        let Some(p) = &s.player else { return };
        let steps: Vec<_> = p
            .telling
            .steps()
            .map(|step| {
                let author = author_code(step.who.into());
                let pattern = step.cells.first().map(|c| c.0);
                json!([author, step.kind, step.time, step.what, pattern])
            })
            .collect();
        s.text = json!(steps).to_string();
    });
}

// --- The sound -----------------------------------------------------------------------------

#[unsafe(no_mangle)]
pub extern "C" fn play(position: usize) {
    with_player(|p| p.replayer.play(position.min(127), false));
}

#[unsafe(no_mangle)]
pub extern "C" fn stop() {
    with_player(|p| p.replayer.stop());
}

/// Bit `v` of `mask` mutes voice `v`.
#[unsafe(no_mangle)]
pub extern "C" fn mute(mask: u32) {
    with_player(|p| {
        for (v, mute) in p.replayer.mixer.mute.iter_mut().enumerate() {
            *mute = v < 32 && mask & (1 << v) != 0;
        }
    });
}

/// Renders `frames` frames of interleaved stereo.
#[unsafe(no_mangle)]
pub extern "C" fn render(frames: usize) -> *const f32 {
    with(|s| {
        s.sound.resize(frames * 2, 0.0);
        match &mut s.player {
            Some(p) => p.replayer.process(&mut s.sound),
            None => s.sound.fill(0.0),
        }
        s.sound.as_ptr()
    })
}

/// Position in the order list × 64 + row.
#[unsafe(no_mangle)]
pub extern "C" fn position() -> usize {
    with_player(|p| {
        let (position, row) = p.replayer.position();
        position * 64 + row
    })
}

/// `SCOPE_POINTS` points per voice, back to back.
#[unsafe(no_mangle)]
pub extern "C" fn scopes() -> *const f32 {
    with(|s| {
        s.scopes.clear();
        if let Some(p) = &s.player {
            for v in 0..p.voices {
                let wave = p.monitor.triggered_scope(Some(v));
                let step = wave.len() / SCOPE_POINTS;
                s.scopes
                    .extend(wave.iter().step_by(step).take(SCOPE_POINTS));
            }
        }
        s.scopes.as_ptr()
    })
}
