import SwiftUI

/// The toolbar, shortcut sheet and event handler share these definitions.
struct ToolShortcut: Identifiable {
    let tool: Tool?
    /// What a style key goes through.
    var trait: StyleTrait?
    let symbol, name, defaultKey: String
    var id: String { defaultKey }

    init(_ tool: Tool?, _ symbol: String, _ name: String, _ key: String) {
        self.tool = tool
        self.symbol = symbol
        self.name = name
        defaultKey = key
    }

    init(_ trait: StyleTrait, _ symbol: String, _ name: String, _ key: String) {
        self.init(nil, symbol, name, key)
        self.trait = trait
    }

    static let lock = ToolShortcut(nil, "lock", "Lock tool", "Q")
    static let groups: [[ToolShortcut]] = [
        [.init(.select, "cursorarrow", "Select", "V"), .init(.crop, "crop", "Crop", "C"), .init(.erase, "eraser", "Erase", "X")],
        [.init(.draw(.rectangle), "rectangle", "Rectangle", "R"), .init(.draw(.diamond), "diamond", "Diamond", "G"),
         .init(.draw(.ellipse), "circle", "Ellipse", "E"), .init(.draw(.arrow), "arrow.up.right", "Arrow", "A"),
         .init(.draw(.line), "line.diagonal", "Line", "L"), .init(.draw(.pen), "scribble.variable", "Draw", "D"),
         .init(.draw(.highlighter), "highlighter", "Highlight", "H"), .init(.draw(.text), "character.cursor.ibeam", "Text", "T"),
         .init(.draw(.number), "1.circle", "Step number", "N")],
        [.init(.draw(.pixelate), "checkerboard.rectangle", "Pixelate", "P"), .init(.draw(.spotlight), "rays", "Spotlight", "S")],
    ]
    static let styles: [ToolShortcut] = [
        .init(.color, "paintpalette", "Color", "K"), .init(.fill, "square.lefthalf.filled", "Fill", "F"), .init(.line, "square.dashed", "Line", "B"),
        .init(.sloppiness, "scribble", "Sloppiness, font", "W"), .init(.edges, "app", "Edges", "U"), .init(.opacity, "circle.lefthalf.filled", "Opacity", "O"),
    ]
    static let tools = groups.flatMap { $0 } + [lock]
    static let all = tools + styles
}

@MainActor
final class ToolShortcuts: ObservableObject {
    private let defaults: UserDefaults
    private static let storageKey = "toolShortcuts"
    @Published private(set) var overrides: [String: String] = [:]
    @Published var presented = false {
        didSet { if !presented { record(nil) } }
    }
    @Published private(set) var recording: ToolShortcut?
    @Published private(set) var error: String?

    init(defaults: UserDefaults) {
        self.defaults = defaults
        guard let saved = defaults.dictionary(forKey: Self.storageKey) as? [String: String] else { return }
        let keys = ToolShortcut.all.compactMap { saved[$0.id] }
        if keys.allSatisfy(Self.valid), Set(keys).count == keys.count { overrides = saved }
    }

    private static func valid(_ key: String) -> Bool {
        key.utf8.count == 1 && (("A"..."Z").contains(key) || ("0"..."9").contains(key))
    }

    /// Empty when the user gave the key to something else before this item existed.
    func key(_ item: ToolShortcut) -> String {
        overrides[item.id] ?? (overrides.values.contains(item.defaultKey) ? "" : item.defaultKey)
    }
    func key(_ trait: StyleTrait) -> String? {
        ToolShortcut.styles.first { $0.trait == trait }.map(key).flatMap { $0.isEmpty ? nil : $0 }
    }
    /// 1 to 5, unless the digit was given to something else.
    func key(level: Int) -> String? { match("\(level + 1)") == nil ? "\(level + 1)" : nil }

    func match(_ input: String) -> ToolShortcut? {
        let key = input.uppercased()
        guard !key.isEmpty else { return nil }
        return ToolShortcut.all.first { self.key($0) == key }
    }

    func record(_ item: ToolShortcut?) {
        error = nil
        recording = item
    }

    func assign(_ input: String) {
        guard let item = recording else { return }
        let key = input.uppercased()
        guard Self.valid(key) else {
            error = "Use one letter or number."
            return
        }
        if let other = match(key), other.id != item.id {
            error = "“\(key)” is already used by \(other.name)."
            return
        }
        overrides[item.id] = key == item.defaultKey ? nil : key
        defaults.set(overrides, forKey: Self.storageKey)
        record(nil)
    }

    func reset() {
        record(nil)
        overrides = [:]
        defaults.removeObject(forKey: Self.storageKey)
    }
}

struct KeyCap: View {
    let key: String
    var body: some View {
        Text(verbatim: key).font(.system(size: 11, weight: .medium))
            .padding(.horizontal, 5).frame(minWidth: 22, minHeight: 18)
            .background(RoundedRectangle(cornerRadius: 4).fill(.foreground.opacity(0.09)))
            .overlay(RoundedRectangle(cornerRadius: 4).strokeBorder(.foreground.opacity(0.12)))
            .fixedSize()
    }
}

struct ShortcutSheet: View {
    @ObservedObject var shortcuts: ToolShortcuts

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack(spacing: 10) {
                Image(systemName: "keyboard").foregroundStyle(.secondary)
                Text("Keyboard Shortcuts").fontWeight(.semibold)
            }.font(.system(size: 17))
            HStack(alignment: .top, spacing: 26) {
                VStack(spacing: 0) {
                    heading("Tools")
                    ForEach(ToolShortcut.tools) { item in toolRow(item) }
                }
                Divider()
                VStack(spacing: 0) {
                    heading("Style")
                    ForEach(ToolShortcut.styles) { item in toolRow(item) }
                    row("Size", "1 – 5")
                    row("Previous choice", "⇧ + Key")
                    section("Arrange", [("Group, ungroup", "⌘G ⇧⌘G"), ("Forward or backward", "⌥⌘] ⌥⌘["), ("To front or back", "⇧⌘] ⇧⌘[")])
                }
                Divider()
                VStack(spacing: 0) {
                    section("Edit", [("Undo", "⌘Z"), ("Redo", "⇧⌘Z"), ("Select all", "⌘A"), ("Duplicate", "⌘D"),
                                     ("Copy style", "⌥⌘C"), ("Paste style", "⌥⌘V"),
                                     ("Delete", "⌫"), ("Move", "← ↑ ↓ →"), ("Move by 10", "⇧ + Arrow"),
                                     ("Apply crop", "Return"), ("Cancel or deselect", "Esc")])
                    section("View", [("Zoom in", "⌘="), ("Zoom out", "⌘−"), ("Zoom to fit", "⌘0"),
                                     ("Full screen", "⌃⌘F"), ("Keyboard shortcuts", "⌘/")])
                }
                Divider()
                VStack(spacing: 0) {
                    section("Image", [("Open file", "⌘O"), ("Paste image", "⌘V"), ("Latest screenshot", "⌘L"),
                                      ("Capture area", "⌘N"), ("Rotate left", "⌘["), ("Rotate right", "⌘]"),
                                      ("Copy result", "⌘C"), ("Save as", "⌘S"), ("Close", "⌘W")])
                    section("Canvas", [("Toggle selection", "⇧ Click"), ("Constrain or snap 15°", "⇧ Drag"),
                                       ("Draw inside", "⌥ Drag"), ("Without snapping", "⌘ Drag"), ("Zoom at pointer", "⌘ Scroll")])
                }
            }
            .font(.system(size: 12)).fixedSize(horizontal: false, vertical: true)
            Divider()
            HStack {
                Button("Restore Defaults", action: shortcuts.reset).disabled(shortcuts.overrides.isEmpty)
                Spacer()
                if let item = shortcuts.recording {
                    Text(shortcuts.error ?? "Press a letter or number for \(item.name). Esc cancels.")
                        .foregroundColor(shortcuts.error == nil ? .accentColor : .orange)
                } else {
                    Text("Click a blue shortcut to change it.").foregroundStyle(.secondary)
                }
                Spacer()
                Button("Done") { shortcuts.presented = false }.keyboardShortcut(.defaultAction)
            }
        }
        .padding(24).frame(width: 1000)
        .background(Color(nsColor: .windowBackgroundColor))
    }

    private func heading(_ name: String) -> some View {
        Text(name).fontWeight(.semibold).foregroundStyle(.secondary)
            .frame(maxWidth: .infinity, minHeight: 25, alignment: .leading)
    }

    @ViewBuilder private func section(_ name: String, _ rows: [(String, String)]) -> some View {
        heading(name)
        ForEach(rows, id: \.0) { title, key in row(title, key) }
    }

    private func row(_ title: String, _ key: String) -> some View {
        HStack { Text(title); Spacer(); KeyCap(key: key).foregroundStyle(.secondary) }.frame(height: 25)
    }

    private func toolRow(_ item: ToolShortcut) -> some View {
        let active = shortcuts.recording?.id == item.id
        return Button { shortcuts.record(active ? nil : item) } label: {
            HStack {
                Image(systemName: item.symbol).frame(width: 18).foregroundStyle(.secondary)
                Text(item.name)
                Spacer()
                KeyCap(key: active ? "…" : shortcuts.key(item).isEmpty ? "–" : shortcuts.key(item)).foregroundStyle(Color.accentColor)
            }
            .frame(height: 25).contentShape(Rectangle())
            .background(RoundedRectangle(cornerRadius: 5).fill(Color.accentColor.opacity(active ? 0.1 : 0)).padding(.horizontal, -5))
        }
        .buttonStyle(.plain).help("Change shortcut for \(item.name)")
    }
}
