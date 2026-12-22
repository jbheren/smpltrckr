# The story file

`song.mod.story.jsonl` sits next to a saved song and tells how it was made. The text journal
(`song.mod.journal.txt`) is for reading; the story is for programs, such as a player that shows who
wrote each note. smpltrckr writes it and never reads it back: delete it freely.

One JSON object per line, each holding either `start` or `step`.

**`start`** opens a session with the whole song as it was: `version` (1), `time`, `title`, `voices`,
`patterns` (count), `orders`, `cells` (non-empty ones), `samples`.

**`step`** is one change:

| Field | Meaning |
|---|---|
| `time` | milliseconds since 1970 |
| `who` | `agent` or `keyboard` |
| `kind` | `edit`, `undo` or `redo` |
| `what` | description, in English for the agent, in the interface language for the keyboard |
| `cells` | cells that changed, with their new content |
| `patterns` | new pattern count, applied **after** the cells |
| `orders`, `title` | new order list, new title |
| `samples` | samples that changed: `number` (from 1), `name`, `bytes`, `volume`, `finetune` |

Fields that did not change are left out. A cell is `[pattern, row, voice, period, sample, effect,
parameter]`; pattern, row and voice count from 0, the rest is as in the `.mod`. All zeros means the
cell was cleared. A cell may belong to a pattern that does not exist yet: create it empty.

Sample data is not in the story: take it from the `.mod`, which holds the latest version only.

Saving again adds the new steps. A later session on the same file adds its own `start` and steps.
Saving under another name writes the current session only.

The safety copy of unsaved work has a story too, `song.autosave.mod.story.jsonl`, with only what is
not saved yet. After a crash, the next save adds it to the song's story.
