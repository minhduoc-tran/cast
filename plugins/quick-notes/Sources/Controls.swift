import SwiftUI

/// The views keys and menus have to find: the fields that take the focus, the buttons menus hang from.
@MainActor
final class Anchors {
    enum Key: Hashable { case title, search, draft, tag, find, replace, notebook, status, row(Int) }
    private struct Held { weak var view: NSView? }
    private var held: [Key: Held] = [:]
    subscript(key: Key) -> NSView? {
        get { held[key]?.view }
        set { held[key] = Held(view: newValue) }
    }
    /// Whether this field is being typed in.
    func has(_ key: Key) -> Bool { (self[key] as? NSTextField)?.currentEditor() != nil }
}

/// Marks where a menu opens.
struct Anchor: NSViewRepresentable {
    let anchors: Anchors
    let key: Anchors.Key
    func makeNSView(context: Context) -> NSView { let view = NSView(); anchors[key] = view; return view }
    func updateNSView(_ view: NSView, context: Context) { anchors[key] = view }
}

/// A one-line field without a frame of its own.
struct PlainField: NSViewRepresentable {
    @Binding var text: String
    let placeholder: String
    let font: NSFont
    let theme: Theme
    let anchors: Anchors
    let key: Anchors.Key
    var isEnabled = true
    /// Enter, arrows, Tab, Esc; `true`: handled.
    var onCommand: (Selector) -> Bool = { _ in false }

    func makeCoordinator() -> Coordinator { Coordinator(self) }
    func makeNSView(context: Context) -> Field {
        let field = Field()
        field.isBordered = false
        field.drawsBackground = false
        field.focusRingType = .none
        field.usesSingleLineMode = true
        field.lineBreakMode = .byTruncatingTail
        field.cell?.isScrollable = true
        field.delegate = context.coordinator
        field.setContentHuggingPriority(.defaultLow, for: .horizontal)
        field.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        updateNSView(field, context: context)
        return field
    }
    func updateNSView(_ field: Field, context: Context) {
        context.coordinator.parent = self
        anchors[key] = field
        // Not under an input method that is still composing (Telex).
        if field.stringValue != text, (field.currentEditor() as? NSTextView)?.hasMarkedText() != true { field.stringValue = text }
        if field.font != font { field.font = font }
        field.textColor = theme.text
        field.caret = theme.accent
        field.isEditable = isEnabled
        let hint = NSAttributedString(string: placeholder, attributes: [.font: font, .foregroundColor: theme.muted])
        if field.placeholderAttributedString != hint { field.placeholderAttributedString = hint }
    }

    final class Field: NSTextField {
        var caret = NSColor.controlAccentColor
        override func becomeFirstResponder() -> Bool {
            guard super.becomeFirstResponder() else { return false }
            (currentEditor() as? NSTextView)?.insertionPointColor = caret
            return true
        }
    }

    @MainActor final class Coordinator: NSObject, NSTextFieldDelegate {
        var parent: PlainField
        init(_ parent: PlainField) { self.parent = parent }
        func controlTextDidChange(_ note: Notification) {
            guard let field = note.object as? NSTextField else { return }
            parent.text = field.stringValue
        }
        func control(_ control: NSControl, textView: NSTextView, doCommandBy command: Selector) -> Bool { parent.onCommand(command) }
    }
}

/// Shows an AppKit view the window keeps for as long as it lives, `width` wide whatever the room:
/// while a column slides away the room grows at every frame, and a long note's lines are broken only once.
struct Kept: NSViewRepresentable {
    let view: NSView, width: CGFloat

    final class Holder: NSView {
        var width: CGFloat = 0 { didSet { if width != oldValue { needsLayout = true } } }
        override var isFlipped: Bool { true }
        /// What was at the top before an edge began to be dragged, put back there once it rests:
        /// at every step it would cost laying out all that is above.
        private var place: TextPlace?
        private var lastChange = 0.0
        private var rest: Timer?

        private func keepPlace(_ change: () -> Void) {
            let isDragged = CACurrentMediaTime() - lastChange < 0.15
            // From its end: a slow step must not make the next one look like a new drag.
            defer { lastChange = CACurrentMediaTime() }
            if !isDragged { place = ((subviews.first as? NSScrollView)?.documentView as? NSTextView).flatMap(TextPlace.init) }
            change()
            rest?.invalidate()
            guard isDragged else { place?.restore(); return }
            rest = Timer.scheduledTimer(withTimeInterval: 0.15, repeats: false) { [weak self] _ in
                MainActor.assumeIsolated { self?.place?.restore(); self?.place = nil }
            }
        }

        override func layout() {
            super.layout()
            // Another holder may have the view by now (the mode changed).
            guard let view = subviews.first else { return }
            let frame = NSRect(x: 0, y: 0, width: width, height: bounds.height)
            guard view.frame != frame else { return }
            if view.frame.width == width { view.frame = frame } else { keepPlace { view.frame = frame } }
        }
    }
    func makeNSView(context: Context) -> Holder {
        let holder = Holder()
        holder.clipsToBounds = true
        holder.addSubview(view)
        return holder
    }
    func updateNSView(_ holder: Holder, context: Context) { holder.width = max(width, 0) }
}

/// The empty part of the top bar moves the window.
struct WindowDragArea: NSViewRepresentable {
    final class Area: NSView {
        override func mouseDown(with event: NSEvent) {
            if event.clickCount == 2 { window?.performZoom(nil) } else { window?.performDrag(with: event) }
        }
    }
    func makeNSView(context: Context) -> Area { Area() }
    func updateNSView(_ view: Area, context: Context) {}
}

/// An icon that lights up under the pointer.
struct GlyphButton: View {
    @EnvironmentObject var model: NotesModel
    let glyph: Glyph
    var size: CGFloat = 18, padding: CGFloat = 6
    var isOn = false, isEnabled = true
    var color: NSColor?
    var tip = ""
    let action: () -> Void
    @State private var isHovered = false

    var body: some View {
        Button(action: action) {
            Icon(glyph, size, (color ?? (isOn ? model.theme.accent : model.theme.muted)).ui)
                .padding(padding)
                .background(RoundedRectangle(cornerRadius: 6).fill((isOn || isHovered && isEnabled ? model.theme.shade(0.09) : .clear).ui))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain).focusable(false)
        .disabled(!isEnabled).opacity(isEnabled ? 1 : 0.35)
        .onHover { isHovered = $0 }
        .help(tip)
    }
}

/// A flat text button, as in the meta row and the find bar.
struct FlatButton<Label: View>: View {
    @EnvironmentObject var model: NotesModel
    var isOn = false
    var tip = ""
    let action: () -> Void
    @ViewBuilder let label: Label
    @State private var isHovered = false

    var body: some View {
        Button(action: action) {
            HStack(spacing: 6) { label }
                .padding(.horizontal, 6).padding(.vertical, 3)
                .background(RoundedRectangle(cornerRadius: 6).fill((isOn || isHovered ? model.theme.shade(0.09) : .clear).ui))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain).focusable(false).onHover { isHovered = $0 }.help(tip)
    }
}

/// A tag in the list.
struct TagChip: View {
    let tag: Tag
    let theme: Theme
    private let width: CGFloat = 60
    private var isLong: Bool { (tag.name as NSString).size(withAttributes: [.font: theme.nsFont(theme.small)]).width + 14 > width }
    var body: some View {
        Text(tag.name).lineLimit(1).font(theme.font(theme.small)).foregroundColor(.white)
            .padding(.horizontal, 7).padding(.vertical, 1)
            .background(Capsule().fill(Theme.tagColor(tag.color).ui))
            .frame(width: isLong ? width : nil).fixedSize()
    }
}

/// Where a note in the list is, from the top notebook down; a click lists that notebook's notes.
struct NotebookLink: View {
    @EnvironmentObject var model: NotesModel
    let note: Note
    @State private var isHovered = false

    var body: some View {
        let theme = model.theme, place = note.notebook.map(Filter.notebook) ?? .inbox, path = model.path(ofNotebook: note.notebook)
        Button { model.toggleFilter(place, from: note.id) } label: {
            HStack(spacing: 5) {
                Icon(model.glyph(ofNotebook: note.notebook), 12, theme.muted.ui)
                Text(path).underline(isHovered).lineLimit(1).truncationMode(.head)
            }
            .font(theme.font(theme.small)).foregroundColor(theme.muted.ui).contentShape(Rectangle())
        }
        .buttonStyle(.plain).focusable(false).onHover { isHovered = $0 }
        // In the Trash it only tells where the note was.
        .allowsHitTesting(note.deleted == nil)
        .help(model.filterTip(place, path))
    }
}

/// A tag of the open note, as in the left column: its colour in a dot, its name in grey.
struct TagLabel: View {
    @EnvironmentObject var model: NotesModel
    let tag: Tag
    private let width: CGFloat = 120
    let filter: () -> Void
    /// Under the pointer the dot becomes the button for it.
    var remove: (() -> Void)?
    @State private var isHovered = false
    private var isLong: Bool { (tag.name as NSString).size(withAttributes: [.font: model.theme.nsFont(model.theme.small)]).width + 12 > width }
    var body: some View {
        let theme = model.theme
        HStack(spacing: 5) {
            Circle().fill(Theme.tagColor(tag.color).ui).frame(width: 7, height: 7).opacity(isHovered && remove != nil ? 0 : 1)
                .overlay {
                    if isHovered, let remove {
                        Button(action: remove) { Icon(.close, 11, theme.text.ui).frame(width: 16, height: 16).contentShape(Rectangle()) }
                            .buttonStyle(.plain).focusable(false).help(model.strings.removeTagTooltip)
                    }
                }
            Button(action: filter) { Text(tag.name).lineLimit(1).foregroundColor((isHovered ? theme.text : theme.muted).ui).contentShape(Rectangle()) }
                .buttonStyle(.plain).focusable(false).help(model.filterTip(.tag(tag.id), tag.name))
        }
        .font(theme.font(theme.small)).foregroundColor(theme.muted.ui)
        .frame(width: isLong ? width : nil, alignment: .leading).fixedSize()
        .contentShape(Rectangle()).onHover { isHovered = $0 }
    }
}

/// A status's mark: an icon for the built-in ones, a dot for the user's.
struct StatusMark: View {
    @EnvironmentObject var model: NotesModel
    let status: Status?
    let size: CGFloat
    var body: some View {
        if let status, !status.builtin {
            Circle().fill(model.color(status).ui).frame(width: size * 0.7, height: size * 0.7).frame(width: size, height: size)
        } else {
            Icon(.status(status?.id ?? 0), size, (status.map(model.color) ?? model.theme.muted).ui)
        }
    }
}
