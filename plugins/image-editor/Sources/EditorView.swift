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
            .editorTips()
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
                ShortcutButton(shortcuts: model.shortcuts).padding(12).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomTrailing)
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
            .editorTip("New picture")
            BarButton(symbol: "arrow.uturn.backward", help: "Undo", key: "⌘Z", action: model.undo).disabled(!model.canUndo)
            BarButton(symbol: "arrow.uturn.forward", help: "Redo", key: "⇧⌘Z", action: model.redo).disabled(!model.canRedo)
            ShortcutButton(shortcuts: model.shortcuts)
            Spacer(minLength: 12)
            ToolStrip(model: model, shortcuts: model.shortcuts)
            Spacer(minLength: 12)
            ResultButton(title: "Copy", done: "Copied", notice: model.notice, action: actions.copy).editorTip("Copy the result", key: "⌘C")
            ResultButton(title: "Save", done: "Saved", notice: model.notice, main: true, action: actions.save).editorTip("Save the result", key: "⌘S")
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

    @ObservedObject var shortcuts: ToolShortcuts

    var body: some View {
        HStack(spacing: 16) {
            BarButton(symbol: model.toolLocked ? "lock.fill" : "lock.open",
                      help: model.toolLocked ? "Return to Select after drawing" : "Keep drawing with this tool",
                      key: shortcuts.key(.lock), on: model.toolLocked, action: model.toggleToolLock)
            ForEach(ToolShortcut.groups.indices, id: \.self) { group in
                HStack(spacing: 1) {
                    ForEach(ToolShortcut.groups[group]) { item in
                        if let tool = item.tool {
                            BarButton(symbol: item.symbol, help: item.name, key: shortcuts.key(item), on: model.tool == tool) {
                                model.choose(tool)
                            }
                        }
                    }
                }
            }
        }
        .fixedSize()
    }
}

private struct ShortcutButton: View {
    @ObservedObject var shortcuts: ToolShortcuts

    var body: some View {
        BarButton(symbol: "keyboard", help: "Keyboard shortcuts", key: "⌘/") {
            shortcuts.presented = true
        }
        .sheet(isPresented: $shortcuts.presented) { ShortcutSheet(shortcuts: shortcuts) }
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
