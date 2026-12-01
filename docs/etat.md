# State contract (option b: a JSON file)

Decision (JB's choice proposed in `PLAN-omarchy.md` § 3, option b, taken by the agent on branch `omarchy`, to be confirmed by JB in § 6.3): while an editor is open, it publishes its state in a small JSON file. Outside layers (a bar widget, a script) only read it. It is not a command channel: nothing in it must ever be executed or interpolated into a command.

## Where

1. `SMPLTRCKR_STATE`, if set (`off` or empty disables the file);
2. else `$XDG_RUNTIME_DIR/smpltrckr-state.json`;
3. else `smpltrckr-$USER-state.json` in the temp folder.

All paths come from `src/paths.rs` (the `directories` crate), the single place to adapt for macOS and Windows. The socket path is there too, unchanged on Linux.

## When

Rewritten by `src/state.rs` from the TUI loop when a value changed, at most every 200 ms (during playback `row` changes, so about 5 writes per second), and every 2 s when nothing changed (heartbeat). Written beside then renamed (a reader never sees half a file), mode 0600, removed when the editor quits. After a crash the file may remain: a reader treats a file whose `updated` is older than about 6 s as stale (the editor is gone). Never run a command built from `pid` or any other field.

## Format (version 1)

```json
{"version":1,"pid":1165518,"title":"Kaze no Uta","file":"kaze-no-uta.mod","playing":true,
 "dirty":false,"position":0,"row":13,"bpm":100,"speed":6,"agents":0,"agent_active":false,
 "updated":1764622400}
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

Only one editor per user is expected (the live socket is single too); a second editor would overwrite the file.
