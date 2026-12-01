//! The Omarchy bar widget travels inside the binary and is copied on request, so a plain
//! binary install can get it too. Nothing else here is Omarchy-specific, and nothing runs
//! unless the user types `smpltrckr omarchy install-plugin`. « Un coffre à bord. »

use std::path::{Path, PathBuf};

/// Plugin id, also the folder name under `~/.config/omarchy/plugins/`.
pub const PLUGIN_ID: &str = "jbheren.smpltrckr";

/// (relative path, content) of every file of the widget (`omarchy/plugin/`).
const FILES: &[(&str, &str)] = &[
    (
        "manifest.json",
        include_str!("../omarchy/plugin/manifest.json"),
    ),
    (
        "BarWidget.qml",
        include_str!("../omarchy/plugin/BarWidget.qml"),
    ),
    ("Model.js", include_str!("../omarchy/plugin/Model.js")),
    (
        "i18n/en.json",
        include_str!("../omarchy/plugin/i18n/en.json"),
    ),
    (
        "i18n/fr.json",
        include_str!("../omarchy/plugin/i18n/fr.json"),
    ),
    (
        "i18n/ja.json",
        include_str!("../omarchy/plugin/i18n/ja.json"),
    ),
];

/// Where user plugins live: `$XDG_CONFIG_HOME/omarchy/plugins` (`~/.config/...`).
pub fn plugins_dir() -> Option<PathBuf> {
    Some(
        directories::BaseDirs::new()?
            .config_dir()
            .join("omarchy/plugins"),
    )
}

/// Copies the widget into `<plugins>/jbheren.smpltrckr/` and returns that folder.
pub fn install_plugin(plugins: &Path) -> anyhow::Result<PathBuf> {
    let target = plugins.join(PLUGIN_ID);
    for (name, content) in FILES {
        let file = target.join(name);
        std::fs::create_dir_all(file.parent().expect("file has a parent"))?;
        std::fs::write(&file, content)?;
    }
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_every_file() {
        let dir = std::env::temp_dir().join(format!("smpltrckr-omarchy-{}", std::process::id()));
        let target = install_plugin(&dir).unwrap();
        assert_eq!(target, dir.join("jbheren.smpltrckr"));
        for (name, content) in FILES {
            assert_eq!(
                &std::fs::read_to_string(target.join(name)).unwrap(),
                content
            );
        }
        let manifest: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(target.join("manifest.json")).unwrap())
                .unwrap();
        assert_eq!(manifest["id"], PLUGIN_ID);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
