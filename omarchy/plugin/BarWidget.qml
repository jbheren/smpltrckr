import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Commons as Commons
import qs.Ui
import "Model.js" as Model

// Bar widget for smpltrckr. Reads the state file the editor publishes (docs/etat.md in the
// smpltrckr repository): ▶ with a thin level bar while playing, ■ when stopped, and the
// song title in a fixed zone where it runs in a loop while playing. A click opens or focuses
// the editor. The file is untrusted: text goes through Model.js and is displayed as plain
// text, and the only command this widget runs is a fixed string.
BarWidget {
  id: root
  moduleName: "jbheren.smpltrckr"
  fixedEdge: "start"

  Translations { id: strings; directory: Qt.resolvedUrl("i18n") }

  property var info: Model.parseState("", 0)
  // Title box width in pixels; tunable per bar with { "maxWidth": 200 } in shell.json.
  readonly property int maxTitleWidth: Math.max(40, Number(setting("maxWidth", 120)))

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

      // The title zone. While playing it is a fixed, reserved window where the title runs
      // in a loop (title · title · …), like a car radio or a module player; stopped, the
      // title stands still, cut with … when long. Reduced motion: never scrolls.
      Item {
        id: titleBox
        visible: !root.vertical && root.info.title !== ""
        anchors.verticalCenter: parent.verticalCenter
        width: scrolling ? root.maxTitleWidth : Math.min(root.maxTitleWidth, stillText.implicitWidth)
        height: stillText.implicitHeight
        clip: true

        readonly property bool scrolling: visible && root.info.playing && Style.duration(1000) > 0
        // One loop period: the title and its separator.
        readonly property real period: Math.max(1, copyProbe.implicitWidth)
        // Scroll offset, 0..period; the row is snapped to whole pixels so the text stays crisp.
        property real offset: 0
        onScrollingChanged: offset = 0
        onPeriodChanged: { offset = 0; if (scroll.running) scroll.restart() }

        Text {
          id: stillText
          visible: !titleBox.scrolling
          width: parent.width
          textFormat: Text.PlainText
          text: root.info.title
          color: button.ink
          opacity: 0.85
          font.family: button.fontFamily
          font.pixelSize: Style.font.body
          renderType: Text.NativeRendering
          elide: Text.ElideRight
        }

        Row {
          id: marquee
          visible: titleBox.scrolling
          // Clean cut at both edges, like a car radio display.
          x: -Math.round(titleBox.offset)
          Repeater {
            model: titleBox.scrolling ? Model.marqueeCopies(titleBox.width, titleBox.period) : 0
            delegate: TitleCopy {}
          }
        }

        // Same layout as a copy, never drawn: gives the period.
        TitleCopy { id: copyProbe; visible: false }

        SequentialAnimation {
          id: scroll
          running: titleBox.scrolling
          // A breath when playback starts, then a steady run, about 28 px a second.
          PauseAnimation { duration: 1200 }
          NumberAnimation {
            target: titleBox
            property: "offset"
            from: 0
            to: titleBox.period
            duration: Math.max(1500, titleBox.period / 28 * 1000)
            loops: Animation.Infinite
          }
        }
      }
    }
  }

  // One step of the marquee: the title, then a faint dot before the next one.
  component TitleCopy: Row {
    spacing: Style.space(12)
    rightPadding: Style.space(12)
    Text {
      textFormat: Text.PlainText
      text: root.info.title
      color: button.ink
      opacity: 0.85
      font.family: button.fontFamily
      font.pixelSize: Style.font.body
      renderType: Text.NativeRendering
    }
    Text {
      text: "·"
      color: button.ink
      opacity: 0.35
      font.family: button.fontFamily
      font.pixelSize: Style.font.body
      renderType: Text.NativeRendering
    }
  }
}
