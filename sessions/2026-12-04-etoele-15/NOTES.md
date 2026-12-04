# etoele 15

The tune for etoele's 15th birthday party mode: copper bars, sine scroller, bouncing logo.
Composed headless by the agent through smpltrckr's MCP tools (04/12/2026). All samples are
generated, all melodies original.

## Musical idea

A keygen / Amiga intro chiptune: bright, catchy, built to loop forever in the background.
E minor resolving to G major (Em – C – G – D, the "uplifting" vi–IV–I–V), 140 BPM, speed 6.
The hook climbs and lands, like the little figure in the logo reaching for the star.

- Voice 1: drums on one voice (kick, snare, hi-hat), with snare rolls fading out (C30).
- Voice 2: square bass (64-byte cycle) bouncing in octaves on eighth notes.
- Voice 3: arpeggiated chords (0xy: 037 minor, 047 major, 057 sus4), the keygen shimmer.
- Voice 4: pulse lead with vibrato (446) on the long notes.

## Structure

| Pos | Pattern | Part |
|-----|---------|------|
| 00 | 00 | intro: four-on-the-floor kick, bass, arps, roll into the hook |
| 01 | 01 | hook A |
| 02 | 02 | hook B, an octave higher, with a roll |
| 03 | 03 | bridge: Am – C – D – Dsus4, half-time drums, long lead notes |
| 04 | 01 | hook A |
| 05 | 04 | hook B, ends with `B01` on its last row |

`B01` jumps back to position 01, so the intro plays once and the loop skips it.

- Full play: 41.1 s (smpltrckr and openmpt123 agree). Loop (positions 01–05): 34.3 s.
- Size: **19,426 bytes** (8.2 KB gzipped), mostly the drum samples (13 KB); the tonal
  samples are 32–64-byte cycles.

## With more time

- A second drum kit pass: shorter kick and snare would halve the file.
- Echo on the lead (a delayed copy on a free row, lower volume) and a counter-melody in the
  bridge, now played by nothing but the arps.
- Pitch slides (1xx/2xx) on the bass for the transitions, a portamento intro on the lead.
- A real ending variant (for when the party mode closes), even if the page just stops it.

## v2 — low, heavy arps

JB, after listening: « les arpèges fais-les graves, et plus appuyés, comme Massive Attack. »
`etoele-15-v2.mod` (with its journal and `etoele-15-v2.wav`); v1 is kept as it was.

- Arps (voice 3): saw instead of square, 64-byte cycle, every chord now rooted in octave 3
  (E3, C3, G3, D3; A3 in the bridge). Em, C and D drop an octave from v1; G and Am were
  already there and keep their pitch, going lower would land on the bass. Average pitch of
  the voice ~335 Hz → ~197 Hz. Sample volume 26 → 60, retriggered on every beat instead of
  every half bar. A saw at the same volume carries less energy than a square, hence the big
  volume jump.
- Knock-on change, bass (voice 2): the arps now sit where the bass jumped to on its high
  octave, so the bass stays on its low root (E2, C2, G2, D2, A2) and no longer bounces;
  volume 44 → 40 to leave room. The arps carry the movement, the bass the floor.
- Unchanged: drums, lead, harmony, structure, tempo, `B01` loop.
- Duration unchanged: 41.1 s full, 34.3 s loop (openmpt123 agrees). Mix peak 0.73.
- Size: **19,458 bytes** (8.3 KB gzipped), +32 bytes for the longer arp cycle.
