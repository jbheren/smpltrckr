# The web player

A page to listen to a song and see who wrote each note. `web/build.py` puts the replayer
(WebAssembly), the songs and the page in one file, `web/dist/index.html`: open it from disk, or put
it on any static host. It loads nothing from anywhere else.

```sh
mise exec -- rustup target add wasm32-unknown-unknown   # once
mise exec -- python3 web/build.py
```

- `src/lib.rs`: the replayer and the story behind plain C functions. The core comes from smpltrckr
  itself, without its `app` feature (no terminal, no sound card, no MCP).
- `page.html`: the page, English and French. Sound runs in an audio worklet.
- `songs/`: the story of "Duo en la mineur", rebuilt by `duo-story.py` from the session note.

"Open a .mod" also takes the `.story.jsonl` written next to a song (`docs/story.md`): choose both.
A copied pattern keeps its authors, and a glide added under a note does not take the note.
