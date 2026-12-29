import SwiftUI
import UniformTypeIdentifiers

/// What the window asks of the app.
struct EditorActions {
    var open: () -> Void = {}
    var paste: () -> Void = {}
    var latest: () -> Void = {}
    var capture: () -> Void = {}
    var copy: () -> Void = {}
    var save: () -> Void = {}
    var pickBackdrop: () -> Void = {}
    var drop: (URL) -> Void = { _ in }
}

/// One plain surface: tools above, the picture, the style of a drawing below, its frame on the right.
struct EditorView: View {
    @ObservedObject var model: EditorModel
    let actions: EditorActions
    @State private var dropping = false
    @State private var fullScreen = false

    var body: some View {
        GeometryReader { area in content(width: area.size.width) }
            .onReceive(NotificationCenter.default.publisher(for: NSWindow.willEnterFullScreenNotification)) { _ in fullScreen = true }
            .onReceive(NotificationCenter.default.publisher(for: NSWindow.willExitFullScreenNotification)) { _ in fullScreen = false }
            .withoutFocusRings()
            .ignoresSafeArea()
            .frame(minWidth: 1040, minHeight: 620)
    }

    private func content(width: CGFloat) -> some View {
        ZStack {
            Color.desk
            if model.state == nil {
                StartView(actions: actions)
                WindowDragArea().frame(height: 52).frame(maxHeight: .infinity, alignment: .top)
            } else {
                VStack(spacing: 0) {
                    topBar
                    HStack(spacing: 0) {
                        VStack(spacing: 0) {
                            Canvas(model: model).clipped()
                            // Always there, so the picture doesn't jump when a tool is chosen.
                            StyleBar(model: model).frame(maxWidth: .infinity).frame(height: 54)
                        }
                        // A little wider on a large screen.
                        Inspector(width: min(max(width * 0.19, 248), 330), model: model, actions: actions)
                    }
                }
            }
            if dropping { Rectangle().strokeBorder(Color.accentColor, lineWidth: 3) }
        }
        .onDrop(of: [.fileURL], isTargeted: $dropping) { items in
            guard let item = items.first else { return false }
            _ = item.loadObject(ofClass: URL.self) { url, _ in
                if let url { DispatchQueue.main.async { actions.drop(url) } }
            }
            return true
        }
    }

    /// Level with the traffic lights.
    private var topBar: some View {
        HStack(spacing: 1) {
            Menu {
                Button("Open…", action: actions.open)
                Button("Paste Image", action: actions.paste)
                Button("Latest Screenshot", action: actions.latest)
                Button("Capture Area…", action: actions.capture)
            } label: {
                Image(systemName: "plus").font(.system(size: 14, weight: .medium))
            }
            .menuStyle(.borderlessButton).menuIndicator(.hidden).frame(width: 32, height: 30)
            .focusable(false)
            .help("New picture")
            BarButton(symbol: "arrow.uturn.backward", help: "Undo  ⌘Z", action: model.undo).disabled(!model.canUndo)
            BarButton(symbol: "arrow.uturn.forward", help: "Redo  ⇧⌘Z", action: model.redo).disabled(!model.canRedo)
            Spacer(minLength: 12)
            ToolStrip(model: model)
            Spacer(minLength: 12)
            ResultButton(title: "Copy", done: "Copied", notice: model.notice, action: actions.copy).help("Copy the result  ⌘C")
            ResultButton(title: "Save", done: "Saved", notice: model.notice, main: true, action: actions.save).help("Save the result  ⌘S")
                .padding(.leading, 4)
        }
        // No traffic lights in full screen.
        .padding(.leading, fullScreen ? 20 : 94).padding(.trailing, 20)
        .frame(height: 52)
        .background(WindowDragArea())
    }
}

struct ToolStrip: View {
    @ObservedObject var model: EditorModel

    static let tools: [[(tool: Tool, symbol: String, name: String, key: String)]] = [
        [(.select, "cursorarrow", "Select", "V"), (.crop, "crop", "Crop", "C"), (.erase, "eraser", "Erase", "X")],
        [(.draw(.rectangle), "rectangle", "Rectangle", "R"), (.draw(.diamond), "diamond", "Diamond", "G"), (.draw(.ellipse), "circle", "Ellipse", "E"),
         (.draw(.arrow), "arrow.up.right", "Arrow", "A"), (.draw(.line), "line.diagonal", "Line", "L"),
         (.draw(.pen), "scribble.variable", "Draw", "D"), (.draw(.highlighter), "highlighter", "Highlight", "H"),
         (.draw(.text), "character.cursor.ibeam", "Text", "T"), (.draw(.number), "1.circle", "Step number", "N")],
        [(.draw(.pixelate), "checkerboard.rectangle", "Pixelate", "P"), (.draw(.spotlight), "rays", "Spotlight", "S")],
    ]

    var body: some View {
        HStack(spacing: 16) {
            BarButton(symbol: model.toolLocked ? "lock.fill" : "lock.open",
                      help: model.toolLocked ? "Return to Select after drawing  Q" : "Keep drawing with this tool  Q",
                      on: model.toolLocked, action: model.toggleToolLock)
            ForEach(Self.tools.indices, id: \.self) { group in
                HStack(spacing: 1) {
                    ForEach(Self.tools[group], id: \.name) { item in
                        BarButton(symbol: item.symbol, help: "\(item.name)  \(item.key)", on: model.tool == item.tool) { model.choose(item.tool) }
                    }
                }
            }
        }
        .fixedSize()
    }

    static func tool(for key: String) -> Tool? {
        tools.joined().first { $0.key.lowercased() == key }?.tool
    }
}

/// Before a picture is open: an empty desk and the ways to fill it.
private struct StartView: View {
    let actions: EditorActions

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text("Drop an image anywhere").font(.system(size: 13)).foregroundStyle(.tertiary)
                .padding(.bottom, 8)
            StartLine(title: "Paste", key: "⌘V", action: actions.paste)
            StartLine(title: "Latest Screenshot", key: "⌘L", action: actions.latest)
            StartLine(title: "Capture Area", key: "⌘N", action: actions.capture)
            StartLine(title: "Open File", key: "⌘O", action: actions.open)
        }
        .frame(width: 210)
    }
}

private struct StartLine: View {
    let title, key: String
    let action: () -> Void
    @State private var hovering = false

    var body: some View {
        Button(action: action) {
            HStack {
                Text(title).foregroundStyle(hovering ? Color.accentColor : .primary.opacity(0.75))
                Spacer()
                Text(key).foregroundStyle(.tertiary)
            }
            .font(.system(size: 13)).frame(height: 26).contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { hovering = $0 }
    }
}
