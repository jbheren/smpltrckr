//! Where smpltrckr keeps its small local files, in one place (so that macOS and Windows get
//! their own answer later, through `directories`). « Un seul port d'attache. »

use std::path::PathBuf;

/// Per-user file name in the temp folder, for systems with no runtime folder.
fn temp_file(name: &str) -> PathBuf {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "user".into());
    std::env::temp_dir().join(format!("smpltrckr-{user}{name}"))
}

/// Socket where an open editor waits for agents: `SMPLTRCKR_SOCKET`, else
/// `$XDG_RUNTIME_DIR/smpltrckr.sock`, else `smpltrckr-$USER.sock` in the temp folder.
pub fn socket_path() -> PathBuf {
    if let Some(path) = std::env::var_os("SMPLTRCKR_SOCKET") {
        return PathBuf::from(path);
    }
    match directories::BaseDirs::new().and_then(|d| d.runtime_dir().map(|p| p.to_path_buf())) {
        Some(dir) => dir.join("smpltrckr.sock"),
        // No runtime dir (macOS, some Linux setups): the same name for editor and agent.
        None => temp_file(".sock"),
    }
}

/// File where the editor publishes its state (see `docs/etat.md`): `SMPLTRCKR_STATE`
/// (`off` or empty disables it), else `$XDG_RUNTIME_DIR/smpltrckr-state.json`, else
/// `smpltrckr-$USER-state.json` in the temp folder. `None` when disabled.
pub fn state_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("SMPLTRCKR_STATE") {
        return match path.to_str() {
            Some("") | Some("off") => None,
            _ => Some(PathBuf::from(path)),
        };
    }
    Some(
        match directories::BaseDirs::new().and_then(|d| d.runtime_dir().map(|p| p.to_path_buf())) {
            Some(dir) => dir.join("smpltrckr-state.json"),
            None => temp_file("-state.json"),
        },
    )
}

/// Folder for safety copies of untitled songs: `$XDG_STATE_HOME/smpltrckr` on Linux,
/// `~/Library/Application Support/smpltrckr` on macOS (which ignores the variable).
pub fn recovery_dir() -> PathBuf {
    match directories::BaseDirs::new() {
        Some(d) => d
            .state_dir()
            .unwrap_or_else(|| d.data_local_dir())
            .join("smpltrckr"),
        None => temp_file("-recovery"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_path_can_be_switched_off_or_moved() {
        // Env vars are process-wide: one test only touches them.
        unsafe {
            std::env::set_var("SMPLTRCKR_STATE", "off");
            assert_eq!(state_path(), None);
            std::env::set_var("SMPLTRCKR_STATE", "/tmp/x.json");
            assert_eq!(state_path(), Some(PathBuf::from("/tmp/x.json")));
            std::env::remove_var("SMPLTRCKR_STATE");
        }
        assert!(
            state_path()
                .unwrap()
                .to_string_lossy()
                .contains("smpltrckr")
        );
    }
}
