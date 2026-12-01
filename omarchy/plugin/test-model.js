// Run: node omarchy/plugin/test-model.js  (no dependency)
const assert = require("assert");
const fs = require("fs");
const src = fs.readFileSync(__dirname + "/Model.js", "utf8").replace(/^\.pragma.*$/m, "");
const m = { exports: {} };
new Function("module", src)(m);
const { parseState, statePath, cleanText } = m.exports;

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

assert.strictEqual(statePath("off", "/run/user/1000", "/tmp", "jb"), "");
assert.strictEqual(statePath("", "/run/user/1000", "/tmp", "jb"), "/run/user/1000/smpltrckr-state.json");
assert.strictEqual(statePath("", "", "/var/tmp", "jb"), "/var/tmp/smpltrckr-jb-state.json");
console.log("model tests OK");
