#!/usr/bin/env python3
"""Builds the player into one file, web/dist/index.html: module, songs and page together."""
import base64
import json
import os
import pathlib
import subprocess

here = pathlib.Path(__file__).resolve().parent
root = here.parent
target = "wasm32-unknown-unknown"
# The page is meant to be shared: no local path in the module.
flags = f"--remap-path-prefix={root}=smpltrckr --remap-path-prefix={pathlib.Path.home()}=~"
subprocess.run(["cargo", "build", "--release", "-p", "smpltrckr-web", "--target", target],
               cwd=root, check=True, env={**os.environ, "RUSTFLAGS": flags})


def pack(path):
    return base64.b64encode(path.read_bytes()).decode() if path else ""


def song(name, file, author, fr, en, story=None):
    return {"name": name, "mod": pack(root / "sessions" / file), "author": author,
            "story": pack(story), "about": {"fr": fr, "en": en}}


AGENT = 1
songs = [
    song("Duo en la mineur", "2026-10-03-duo-en-la-mineur/duo-en-la-mineur.mod", 0,
         "La première séance à quatre mains, le 3 octobre 2026. Récit reconstitué d'après les notes "
         "de séance\u00a0: les parties et leurs auteurs sont connus, l'ordre des notes de la mélodie est supposé.",
         "The first four-hands session, 3 October 2026. Its story is rebuilt from the session notes: "
         "the parts and their authors are known, the order of the melody's notes is assumed.",
         here / "songs/duo-en-la-mineur.story.jsonl"),
    song("Kaze no Uta", "2026-10-03-kaze-no-uta/kaze-no-uta.mod", AGENT,
         "L'agent seul, dans la gamme japonaise «\u00a0in\u00a0»\u00a0: taiko, koto et shakuhachi.",
         "The agent alone, in the Japanese “in” scale: taiko, koto and shakuhachi."),
    song("La Mineur Chip", "2026-10-03-chiptune-la-mineur/morceau.mod", AGENT,
         "L'agent seul, à partir d'une consigne d'une ligne.",
         "The agent alone, from a one-line request."),
    song("etoele 15", "2026-12-04-etoele-15/etoele-15-v4.mod", AGENT,
         "L'agent seul au clavier, mais guidé par les remarques de l'humain à chaque version.",
         "Every note is the agent's, but the human's remarks steered each version."),
]
wasm = root / "target" / target / "release/smpltrckr_web.wasm"
page = (here / "page.html").read_text()
page = page.replace("{{SONGS}}", json.dumps(songs, ensure_ascii=False).replace("<", "\\u003c"))
page = page.replace("{{WASM}}", pack(wasm))
out = here / "dist/index.html"
out.parent.mkdir(exist_ok=True)
out.write_text(page)
print(f"{out} ({out.stat().st_size // 1024} KB)")
