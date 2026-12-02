.pragma library

// Pure state handling for the smpltrckr widget, free of Qt so node can test it
// (omarchy/plugin/test-model.js). The state file is untrusted input: every field is
// type-checked, strings are bounded and stripped of control characters, and nothing
// here ever builds a command.

var MAX_TITLE = 60
var STALE_SECONDS = 6
var KNOWN_VERSION = 1
var VU_STEPS = "▁▁▂▃▄▅▆▇█"   // index = level 0..8; silence keeps a baseline
var VU_MAX_CHARS = 8

// Per-voice levels (0..8) from the file: at most 64 voices, each clamped.
function levels(value) {
  if (!Array.isArray(value)) return []
  return value.slice(0, 64).map(function (x) { return count(x, 8) })
}

// The meter as text, one character per voice; more than VU_MAX_CHARS voices are grouped
// (loudest of each group) so the width stays bounded.
function vuText(values) {
  if (!values || values.length === 0) return ""
  var n = Math.min(values.length, VU_MAX_CHARS)
  var out = ""
  for (var i = 0; i < n; i++) {
    var from = Math.floor(i * values.length / n), to = Math.floor((i + 1) * values.length / n)
    var peak = 0
    for (var k = from; k < to; k++) peak = Math.max(peak, values[k])
    out += VU_STEPS.charAt(peak)
  }
  return out
}

function cleanText(value, max) {
  if (typeof value !== "string") return ""
  var text = value.replace(/[\u0000-\u001f\u007f-\u009f\u2028\u2029]/g, " ").trim()
  return text.length > max ? text.slice(0, max - 1) + "…" : text
}

function count(value, max) {
  return typeof value === "number" && isFinite(value) && value >= 0 ? Math.min(Math.floor(value), max) : 0
}

// text: content of the state file ("" when missing). nowSeconds: Date.now() / 1000.
// Returns { visible, playing, dirty, title, agents, agentActive, position, row, levels }.
function parseState(text, nowSeconds) {
  var hidden = { visible: false, playing: false, dirty: false, title: "", agents: 0,
                 agentActive: false, position: 0, row: 0, levels: [] }
  if (typeof text !== "string" || text.length === 0 || text.length > 4096) return hidden
  var raw
  try { raw = JSON.parse(text) } catch (e) { return hidden }
  if (!raw || typeof raw !== "object" || raw.version !== KNOWN_VERSION) return hidden
  var updated = count(raw.updated, 4102444800)
  if (updated === 0 || nowSeconds - updated > STALE_SECONDS) return hidden
  return {
    visible: true,
    playing: raw.playing === true,
    dirty: raw.dirty === true,
    title: cleanText(raw.title, MAX_TITLE),
    agents: count(raw.agents, 99),
    agentActive: raw.agentActive === true || raw.agent_active === true,
    position: count(raw.position, 127),
    row: count(raw.row, 63),
    levels: raw.playing === true ? levels(raw.levels) : []
  }
}

// Path of the state file, from the environment values the shell hands us.
function statePath(override, runtimeDir, tmpDir, user) {
  if (override === "off") return ""
  if (override) return override
  if (runtimeDir) return runtimeDir + "/smpltrckr-state.json"
  return (tmpDir || "/tmp") + "/smpltrckr-" + (user || "user") + "-state.json"
}

if (typeof module !== "undefined") module.exports = { parseState: parseState, statePath: statePath, cleanText: cleanText, vuText: vuText }
