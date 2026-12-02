.pragma library

// Pure state handling for the smpltrckr widget, free of Qt so node can test it
// (omarchy/plugin/test-model.js). The state file is untrusted input: every field is
// type-checked, strings are bounded and stripped of control characters, and nothing
// here ever builds a command.

var MAX_TITLE = 60
var STALE_SECONDS = 6
var KNOWN_VERSION = 1

// Per-voice levels (0..8) from the file: at most 64 voices, each clamped.
function levels(value) {
  if (!Array.isArray(value)) return []
  return value.slice(0, 64).map(function (x) { return count(x, 8) })
}

// Level of the whole mix for the single-bar meter, 0.0 to 1.0. Uses `level` (0..100) when
// the editor publishes it, else the loudest voice of `levels` (editors before the field).
function meterLevel(raw) {
  if (!raw || raw.playing !== true) return 0
  if (typeof raw.level === "number") return count(raw.level, 100) / 100
  var peak = 0
  levels(raw.levels).forEach(function (x) { peak = Math.max(peak, x) })
  return peak / 8
}

// One step of the meter's ballistics, for a frame of dt seconds: a fast attack (time
// constant 20 ms) and a slow, steady fall (full scale in about 1.2 s), like a needle.
var ATTACK_SECONDS = 0.02
var FALL_PER_SECOND = 0.85
function ballistics(shown, target, dt) {
  shown = isFinite(shown) ? shown : 0
  target = Math.max(0, Math.min(1, isFinite(target) ? target : 0))
  dt = Math.max(0, Math.min(0.25, isFinite(dt) ? dt : 0))
  if (target >= shown) return shown + (target - shown) * (1 - Math.exp(-dt / ATTACK_SECONDS))
  return Math.max(target, shown - FALL_PER_SECOND * dt)
}

// Copies of "title · " the marquee row needs so a zone of zoneWidth pixels never shows a
// hole, whatever the scroll offset: enough to cover the zone, plus the one sliding in.
function marqueeCopies(zoneWidth, period) {
  if (!(period > 0) || !(zoneWidth > 0) || !isFinite(zoneWidth) || !isFinite(period)) return 1
  return Math.min(32, Math.ceil(zoneWidth / period) + 1)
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
// Returns { visible, playing, dirty, title, agents, agentActive, position, row, levels, level }.
function parseState(text, nowSeconds) {
  var hidden = { visible: false, playing: false, dirty: false, title: "", agents: 0,
                 agentActive: false, position: 0, row: 0, levels: [], level: 0 }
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
    levels: raw.playing === true ? levels(raw.levels) : [],
    level: meterLevel(raw)
  }
}

// Path of the state file, from the environment values the shell hands us.
function statePath(override, runtimeDir, tmpDir, user) {
  if (override === "off") return ""
  if (override) return override
  if (runtimeDir) return runtimeDir + "/smpltrckr-state.json"
  return (tmpDir || "/tmp") + "/smpltrckr-" + (user || "user") + "-state.json"
}

if (typeof module !== "undefined") module.exports = { parseState: parseState, statePath: statePath, cleanText: cleanText, ballistics: ballistics, marqueeCopies: marqueeCopies }
