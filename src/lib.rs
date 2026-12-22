//! smpltrckr — a ProTracker-style text-mode tracker, played from the keyboard or by an agent
//! through MCP. « Hissez les samples ! »

rust_i18n::i18n!("locales", fallback = "en");

#[cfg(feature = "app")]
pub mod audio;
#[cfg(feature = "app")]
pub mod autosave;
pub mod editor;
pub mod format;
#[cfg(feature = "app")]
pub mod lang;
#[cfg(feature = "app")]
pub mod mcp;
pub mod monitor;
pub mod note;
#[cfg(feature = "app")]
pub mod omarchy;
#[cfg(feature = "app")]
pub mod paths;
#[cfg(feature = "app")]
pub mod reference;
pub mod render;
pub mod replayer;
pub mod samples;
#[cfg(feature = "app")]
pub mod session;
pub mod song;
#[cfg(feature = "app")]
pub mod state;
pub mod story;
pub mod telling;
#[cfg(feature = "app")]
pub mod tone;
#[cfg(feature = "app")]
pub mod tui;
pub mod wav;
