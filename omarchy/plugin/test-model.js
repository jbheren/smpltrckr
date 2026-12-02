// Run: node omarchy/plugin/test-model.js  (no dependency)
const assert = require("assert");
const fs = require("fs");
const src = fs.readFileSync(__dirname + "/Model.js", "utf8").replace(/^\.pragma.*$/m, "");
const m = { exports: {} };
new Function("module", src)(m);
const { parseState, statePath, cleanText, ballistics, marqueeCopies } = m.exports;

const now = 1_800_000_000;
const ok = JSON.stringify({ version: 1, title: "Kaze", playing: true, dirty: false, position: 2, row: 9,
  agents: 1, agent_active: true, updated: now - 1 });
let s = parseState(ok, now);
assert(s.visible && s.playing && s.agentActive && s.title === "Kaze" && s.row === 9);

assert(!parseState("", now).visible, "missing file");
assert(!parseState("{not json", now).visible, "bad json");
assert(!parseState(JSON.stringify({ version: 2, updated: now }), now).visible, "unknown version");
assert(!parseState(JSON.stringify({ version: 1, updated: now - 60 }), now).visible, "stale file");
assert(!parseState("x".repeat(5000), now).visible, "oversized file");

// Markup-shaped and hostile titles stay plain, bounded text (the QML shows it as PlainText).
const evil = '<img src="https://example.invalid/t"> \u0007\n$(rm -rf ~) `x`' + "a".repeat(200);
s = parseState(JSON.stringify({ version: 1, title: evil, updated: now }), now);
assert(s.title.length <= 60 && !/[\u0000-\u001f]/.test(s.title));
assert(s.title.startsWith("<img"), "text is kept as is, never interpreted or stripped of markup");
assert.strictEqual(parseState(JSON.stringify({ version: 1, title: 42, agents: "9", row: -3, updated: now }), now).title, "");
s = parseState(JSON.stringify({ version: 1, agents: 1e9, updated: now }), now);
assert.strictEqual(s.agents, 99);

// Meter: one global level 0..1, hostile values clamped, zero when stopped.
s = parseState(JSON.stringify({ version: 1, playing: true, levels: [0, 4, 8, 2], level: 57, updated: now }), now);
assert.deepStrictEqual(s.levels, [0, 4, 8, 2]);
assert.strictEqual(s.level, 0.57);
s = parseState(JSON.stringify({ version: 1, playing: false, levels: [8, 8], level: 90, updated: now }), now);
assert.strictEqual(s.level, 0, "stopped: no meter");
assert.strictEqual(parseState(JSON.stringify({ version: 1, playing: true, level: 1e9, updated: now }), now).level, 1);
assert.strictEqual(parseState(JSON.stringify({ version: 1, playing: true, level: -5, updated: now }), now).level, 0);
assert.strictEqual(parseState(JSON.stringify({ version: 1, playing: true, level: "99", levels: [2, 4], updated: now }), now).level, 0.5,
  "a level that is not a number falls back to the voices");
s = parseState(JSON.stringify({ version: 1, playing: true, levels: [99, -1, "x", 3.7], updated: now }), now);
assert.deepStrictEqual(s.levels, [8, 0, 0, 3]);
assert.strictEqual(s.level, 1, "older editor: loudest voice");
assert.strictEqual(parseState(JSON.stringify({ version: 1, playing: true, levels: "8888", updated: now }), now).level, 0);

// Ballistics: fast attack, slow steady fall, never past the target, bad input harmless.
let v = 0;
for (let i = 0; i < 6; i++) v = ballistics(v, 1, 1 / 60);
assert(v > 0.99, "attack reaches the peak within 100 ms");
v = 1;
for (let i = 0; i < 30; i++) v = ballistics(v, 0, 1 / 60);
assert(v > 0.5 && v < 0.6, "half a second later the bar is still falling: " + v);
for (let i = 0; i < 60; i++) v = ballistics(v, 0, 1 / 60);
assert.strictEqual(v, 0, "it lands on the floor");
assert.strictEqual(ballistics(0.8, 0.79, 1), 0.79, "the fall stops at the target");
assert.strictEqual(ballistics(NaN, Infinity, -1), 0);
assert(ballistics(0, 1, 10) <= 1);

// Marquee: a short title is repeated until the zone is covered, a long one needs two copies.
assert.strictEqual(marqueeCopies(120, 300), 2, "long title: itself and the copy sliding in");
assert.strictEqual(marqueeCopies(120, 120), 2);
assert.strictEqual(marqueeCopies(120, 50), 4, "short title: 3 copies cover the zone, a 4th slides in");
assert.strictEqual(marqueeCopies(120, 0), 1);
assert.strictEqual(marqueeCopies(NaN, 40), 1);
assert.strictEqual(marqueeCopies(1e9, 1), 32, "bounded");

assert.strictEqual(statePath("off", "/run/user/1000", "/tmp", "jb"), "");
assert.strictEqual(statePath("", "/run/user/1000", "/tmp", "jb"), "/run/user/1000/smpltrckr-state.json");
assert.strictEqual(statePath("", "", "/var/tmp", "jb"), "/var/tmp/smpltrckr-jb-state.json");
console.log("model tests OK");
