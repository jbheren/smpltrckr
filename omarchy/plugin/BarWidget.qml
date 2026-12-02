import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Ui
import "Model.js" as Model

// Bar widget for smpltrckr. Reads the state file the editor publishes (docs/etat.md in the
// smpltrckr repository), shows playing or stopped and the song title, and a click opens or
// focuses the editor. The file is untrusted: text goes through Model.js and is displayed as
// plain text, and the only command this widget runs is a fixed string.
BarWidget {
  id: root
  moduleName: "jbheren.smpltrckr"

  Translations { id: strings; directory: Qt.resolvedUrl("i18n") }

  property var info: Model.parseState("", 0)
  property real nowSeconds: Date.now() / 1000

  readonly property string statePath: Model.statePath(
    Quickshell.env("SMPLTRCKR_STATE"), Quickshell.env("XDG_RUNTIME_DIR"),
    Quickshell.env("TMPDIR"), Quickshell.env("USER"))

  function refresh() {
    nowSeconds = Date.now() / 1000
    info = Model.parseState(stateFile.text(), nowSeconds)
  }

  FileView {
    id: stateFile
    path: root.statePath
    printErrors: false
    // The editor rewrites the file by rename, which a watch can miss: poll instead.
    onLoaded: root.refresh()
    onLoadFailed: root.info = Model.parseState("", 0)
  }

  Timer {
    interval: 1000
    running: root.statePath !== ""
    repeat: true
    triggeredOnStart: true
    onTriggered: stateFile.reload()
  }

  // Playing: ▶, stopped: ■ (plain Unicode, no dependence on a Nerd Font).
  readonly property string glyph: info.playing ? "▶" : "■"
  readonly property string tip: {
    if (!info.visible) return ""
    var line = info.title !== "" ? info.title : strings.t("widget.untitled")
    line += " — " + (info.playing ? strings.t("widget.playing") : strings.t("widget.stopped"))
    if (info.agents > 0)
      line += "\n" + strings.tn("widget.agents", info.agents).arg(I18n.formatNumber(info.agents))
    return line
  }

  visible: info.visible
  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  BarIconButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: root.glyph
    labelText: root.vertical ? "" : root.info.title
    active: root.info.agentActive
    tooltipText: root.tip
    onPressed: function(b) {
      if (!root.bar) return
      // Fixed command, nothing from the state file in it.
      root.bar.run("omarchy-launch-or-focus-tui --app-id=smpltrckr smpltrckr edit")
    }
  }
}
