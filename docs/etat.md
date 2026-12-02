# State contract (option b: a JSON file)

Decision (JB's choice proposed in `PLAN-omarchy.md` § 3, option b, taken by the agent on branch `omarchy`, to be confirmed by JB in § 6.3): while an editor is open, it publishes its state in a small JSON file. Outside layers (a bar widget, a script) only read it. It is not a command channel: nothing in it must ever be executed or interpolated into a command.

## Where

1. `SMPLTRCKR_STATE`, if set (`off` or empty disables the file);
2. else `$XDG_RUNTIME_DIR/smpltrckr-state.json`;
3. else `smpltrckr-$USER-state.json` in the temp folder.

All paths come from `src/paths.rs` (the `directories` crate), the single place to adapt for macOS and Windows. The socket path is there too, unchanged on Linux.

## When

Rewritten by `src/state.rs` from the TUI loop when a value changed, at most every 100 ms during playback (`levels`, `level` and `row` change, so about 10 writes per second) and every 200 ms otherwise, and every 2 s when nothing changed (heartbeat). Written beside then renamed (a reader never sees half a file), mode 0600, removed when the editor quits. After a crash the file may remain: a reader treats a file whose `updated` is older than about 6 s as stale (the editor is gone). Never run a command built from `pid` or any other field.

### Why the levels go through this file

The VU meter of the bar widget needs about ten values a second. They ride in the same file rather than in a second channel: `$XDG_RUNTIME_DIR` is a tmpfs (memory, never the disk), a rename of a few hundred bytes ten times a second costs nothing, and readers keep a single, read-only source. The levels are read by the TUI thread from the lock-free monitor (the same peaks the editor's meters show): nothing is asked of the audio thread. When stopped, `levels` is empty and writes fall back to the slower pace. Only the temp-folder fallback (no `XDG_RUNTIME_DIR`) may land on a disk; set `SMPLTRCKR_STATE=off` there if it matters.

## Format (version 1)

```json
{"version":1,"pid":1165518,"title":"Kaze no Uta","file":"kaze-no-uta.mod","playing":true,
 "dirty":false,"position":0,"row":13,"bpm":100,"speed":6,"agents":0,"agent_active":false,
 "levels":[3,0,5,8],"level":71,"updated":1764622400}
```

| Key | Meaning |
|---|---|
| `version` | format version; readers ignore a version they do not know |
| `pid` | process id of the editor (informational) |
| `updated` | unix time in seconds of the last write; heartbeat every 2 s |
| `title` | song title, free text from the file: display as plain text only |
| `file` | file name of the song without folder, or `null` |
| `playing` | playback running |
| `dirty` | unsaved changes |
| `position`, `row` | order-list position and row, 0-based |
| `bpm`, `speed` | tempo and ticks per row |
| `agents` | agents connected to this editor |
| `agent_active` | an agent changed something in the last 2 seconds |
| `levels` | recent peak of each voice, integers 0 to 8 (one step per `▁▂▃▄▅▆▇█`), square-root scaled; `[]` when stopped. Added within version 1: a reader that does not know it ignores it |
| `level` | recent peak of the whole mix, integer 0 to 100, doubled then square-root scaled like `levels`; `0` when stopped. Feeds the single-bar meter of the widget, which smooths it itself (fast attack, slow fall). Added within version 1; a reader that finds no `level` may use the loudest of `levels` (0 to 8) instead |

Only one editor per user is expected (the live socket is single too); a second editor would overwrite the file.
