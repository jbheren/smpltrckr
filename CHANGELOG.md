# Changelog

## 0.2.0 — 2026-12-02

smpltrckr stays a plain Linux program; everything Omarchy-specific is optional and only runs when you
ask for it.

- **State file.** While an editor is open it publishes a small JSON file (title, play state, position,
  tempo, agents, levels) in `$XDG_RUNTIME_DIR`, written atomically, mode 0600, removed on quit.
  Read only, never a command channel. `SMPLTRCKR_STATE` moves it, `off` disables it.
  Format: [docs/etat.md](docs/etat.md).
- **Omarchy bar widget.** `smpltrckr omarchy install-plugin` copies the widget (embedded in the binary)
  to `~/.config/omarchy/plugins/jbheren.smpltrckr/`. It shows ▶ / ■, the song title scrolling while it
  plays, and a thin level bar with a smooth fall in the theme's accent colour. Translated in en, fr, ja.
- **Omarchy menu.** `omarchy/menu.jsonc`: a `smpltrckr` entry (open, open floating) to merge into the
  Omarchy menu extensions. Fixed commands only.
- **Arch package.** `packaging/arch/PKGBUILD` (`smpltrckr-bin`) installs the release binary, a generic
  `.desktop` entry and icons (`packaging/desktop/`), so the app shows up in any launcher.
- **Centralised paths.** Socket and state file paths now come from one place (`src/paths.rs`), ready for
  macOS and Windows later. Nothing changes on Linux.

## 0.1.0 — 2026-10-04

First public release: ProTracker `.mod` editor for the terminal, byte-exact round trip, its own
replayer, 23 MCP tools to compose alone or live with you, Linux x86_64 and ARM64 binaries.
