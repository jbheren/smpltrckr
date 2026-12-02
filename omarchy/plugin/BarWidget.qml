import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Commons as Commons
import qs.Ui
import "Model.js" as Model

// Bar widget for smpltrckr. Reads the state file the editor publishes (docs/etat.md in the
// smpltrckr repository): ▶ with a thin level bar while playing, ■ when stopped, and the
// song title in a bounded width that scrolls when it does not fit. A click opens or focuses
// the editor. The file is untrusted: text goes through Model.js and is displayed as plain
// text, and the only command this widget runs is a fixed string.
BarWidget {
  id: root
  moduleName: "jbheren.smpltrckr"
  fixedEdge: "start"

  Translations { id: strings; directory: Qt.resolvedUrl("i18n") }

  property var info: Model.parseState("", 0)
  // Title box width in pixels; tunable per bar with { "maxWidth": 200 } in shell.json.
  readonly property int maxTitleWidth: Math.max(40, Number(setting("maxWidth", 160)))

  readonly property string statePath: Model.statePath(
    Quickshell.env("SMPLTRCKR_STATE"), Quickshell.env("XDG_RUNTIME_DIR"),
    Quickshell.env("TMPDIR"), Quickshell.env("USER"))

  function refresh() {
    info = Model.parseState(stateFile.text(), Date.now() / 1000)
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
    // Ten reads a second while playing (the meter), one otherwise. The file lives in
    // $XDG_RUNTIME_DIR, in memory.
    interval: root.info.playing ? 100 : 1000
    running: root.statePath !== ""
    repeat: true
    triggeredOnStart: true
    onTriggered: stateFile.reload()
  }

  // Playing: ▶, stopped: ■ (plain Unicode, no dependence on a Nerd Font).
  readonly property string glyph: info.playing ? "▶" : "■"
  // The level bar: shown while playing, horizontal bar only, and not with reduced motion
  // (a moving bar is all it is).
  readonly property bool meterOn: info.playing && !vertical && Style.duration(1000) > 0
  // Displayed level, 0..1, eased frame by frame toward info.level (Model.ballistics).
  property real shown: 0
  onMeterOnChanged: if (!meterOn) shown = 0

  FrameAnimation {
    // Runs only while the bar is shown and not yet at rest.
    running: root.meterOn && (root.shown > 0.001 || root.info.level > 0)
    onTriggered: root.shown = Model.ballistics(root.shown, root.info.level, frameTime)
  }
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

  Behavior on implicitWidth {
    NumberAnimation { duration: Style.duration(180); easing.type: Easing.OutCubic }
  }

  WidgetButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: ""
    labelVisible: false
    hasVisualContent: true
    active: root.info.agentActive
    tooltipText: root.tip
    // The width is reserved here, so neighbours never overlap the title.
    fixedWidth: root.vertical ? -1 : Math.ceil(content.implicitWidth + Style.spacing.controlPaddingX * 2)
    fixedHeight: root.vertical ? Style.bar.iconSlot : -1
    onPressed: function(b) {
      if (!root.bar) return
      // Fixed command, nothing from the state file in it.
      root.bar.run("omarchy-launch-or-focus-tui --app-id=smpltrckr smpltrckr edit")
    }

    readonly property color ink: active && useActiveColor ? activeColor : foreground

    Row {
      id: content
      anchors.centerIn: parent
      spacing: Style.space(6)
      scale: button.pressScale

      Text {
        id: glyphText
        anchors.verticalCenter: parent.verticalCenter
        textFormat: Text.PlainText
        text: root.glyph
        color: button.ink
        font.family: button.fontFamily
        font.pixelSize: Style.font.body
        renderType: Text.NativeRendering
      }

      // One thin bar in the theme accent, fixed width so the title never moves with it.
      Item {
        id: meter
        visible: root.meterOn
        anchors.verticalCenter: parent.verticalCenter
        width: Style.space(28)
        height: Math.max(2, Style.space(3))

        Rectangle {
          // The track, barely there.
          anchors.fill: parent
          radius: height / 2
          color: Commons.Color.accent
          opacity: 0.2
        }

        Rectangle {
          height: parent.height
          width: Math.round(parent.width * Math.max(0, Math.min(1, root.shown)))
          radius: height / 2
          color: Commons.Color.accent
          antialiasing: true
        }
      }

      // Bounded title box; a longer title scrolls slowly in a loop, a short one stays still.
      Item {
        id: titleBox
        visible: !root.vertical && root.info.title !== ""
        anchors.verticalCenter: parent.verticalCenter
        width: Math.min(root.maxTitleWidth, titleText.implicitWidth)
        height: titleText.implicitHeight
        clip: true

        readonly property real gap: Style.space(24)
        readonly property real distance: titleText.implicitWidth + gap
        // With reduced motion the title is cut instead of scrolled.
        readonly property bool scrolling: visible && titleText.implicitWidth > root.maxTitleWidth
          && Style.duration(1000) > 0
        onScrollingChanged: marquee.x = 0
        onDistanceChanged: { marquee.x = 0; if (scroll.running) scroll.restart() }

        Row {
          id: marquee
          spacing: titleBox.gap

          Text {
            id: titleText
            textFormat: Text.PlainText
            text: root.info.title
            color: button.ink
            opacity: 0.85
            font.family: button.fontFamily
            font.pixelSize: Style.font.body
            renderType: Text.NativeRendering
            width: titleBox.scrolling || implicitWidth <= root.maxTitleWidth ? implicitWidth : root.maxTitleWidth
            elide: titleBox.scrolling ? Text.ElideNone : Text.ElideRight
          }

          // A second copy follows the first, so the loop has no jump.
          Text {
            visible: titleBox.scrolling
            textFormat: Text.PlainText
            text: root.info.title
            color: button.ink
            opacity: 0.85
            font.family: button.fontFamily
            font.pixelSize: Style.font.body
            renderType: Text.NativeRendering
          }
        }

        SequentialAnimation {
          id: scroll
          running: titleBox.scrolling
          loops: Animation.Infinite
          PauseAnimation { duration: 2500 }
          NumberAnimation {
            target: marquee
            property: "x"
            from: 0
            to: -titleBox.distance
            // About 30 pixels a second: read, not chased.
            duration: Math.max(1000, titleBox.distance / 30 * 1000)
          }
        }
      }
    }
  }
}
