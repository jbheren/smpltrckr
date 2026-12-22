# Changelog

## 0.3.0 — 2026-12-22

smpltrckr remembers who wrote each note, plays its songs in a web page, and comes to the Mac.

- **macOS binaries.** Apple Silicon and Intel archives join the Linux ones. Tested on an M4 Pro.
- **Story file.** Saving a song also writes `song.mod.story.jsonl`: every change with its notes, its
  author (agent or keyboard) and its time, enough to replay how the song was made. Sessions on the
  same file follow one another. Format: [docs/story.md](docs/story.md).
- **Safety copy.** The editor copies unsaved work every 30 seconds (`song.autosave.mod` next to the
  song, or the state folder for an untitled one) and offers it back after a crash, with who wrote
  what. The song file itself is only written when you save.
- **Web player.** `web/build.py` makes one HTML page that plays the example songs with smpltrckr's own
  replayer (WebAssembly), colours each note by its author and replays how a song was made. It also opens
  a `.mod` with its story. See [web/README.md](web/README.md).
- **Mac keyboards.** The layout is read from the macOS settings, with an "AZERTY Mac" of its own.
  Mute, solo and reset also work when the terminal keeps Option for special characters. `<` and `>`
  change the current sample like `[` and `]`, on every system.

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
