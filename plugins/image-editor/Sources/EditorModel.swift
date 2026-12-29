import SwiftUI

enum Tool: Equatable {
    case select, crop, erase
    case draw(Kind)
}

/// The open picture, its undo history and the current tool.
@MainActor
final class EditorModel: ObservableObject {
    let shortcuts: ToolShortcuts
    @Published private(set) var state: EditState?
    @Published private(set) var tool = Tool.select
    @Published var selectedIDs = Set<UUID>()
    var selection: UUID? {
        get { selectedIDs.count == 1 ? selectedIDs.first : nil }
        set { selectedIDs = newValue.map { [$0] } ?? [] }
    }
    @Published private(set) var toolLocked: Bool
    func toggleToolLock() {
        toolLocked.toggle()
        defaults.set(toolLocked, forKey: "toolLocked")
    }
    func didDraw(_ kind: Kind) {
        if !toolLocked && (kind.isShape || kind.isLine || kind == .pixelate || kind == .spotlight) {
            tool = .select
        }
    }
    /// The crop being chosen, while the crop tool is on.
    @Published var cropDraft: CGRect?
    @Published private(set) var cropRatio: CGFloat?
    /// 1 fits the window.
    @Published private(set) var zoom: CGFloat = 1
    @Published var pan = CGSize.zero
    @Published private(set) var notice: String?

    @Published private(set) var ink: Ink
    @Published private(set) var level: Int
    @Published private(set) var filled = false
    @Published private(set) var hatched = false
    @Published private(set) var sketch: Bool
    @Published private(set) var dash = Dash.solid

    @Published private var undoStack: [EditState] = []
    @Published private var redoStack: [EditState] = []
    /// The state before the drag in progress.
    private var before: EditState?
    private var lastGesture: (name: String, time: Date, result: EditState)?
    /// What was last opened, copied or saved of each picture.
    private var kept: [UUID: EditState] = [:]
    /// Pictures replaced by another one while they had changes.
    private var left: Set<UUID> = []
    private var noticeEnd: DispatchWorkItem?
    private let defaults: UserDefaults
    /// Set by the canvas: takes over a text still being typed.
    var commitText: () -> Void = {}

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        shortcuts = ToolShortcuts(defaults: defaults)
        toolLocked = defaults.bool(forKey: "toolLocked")
        ink = defaults.data(forKey: "ink").flatMap { try? JSONDecoder().decode(Ink.self, from: $0) } ?? Ink.presets[0]
        sketch = defaults.object(forKey: "sketch") as? Bool ?? true
        level = min(max(defaults.object(forKey: "level") as? Int ?? 1, 0), 4)
    }

    var selected: Annotation? { selection.flatMap { id in state?.annotations.first { $0.id == id } } }
    var canUndo: Bool { !undoStack.isEmpty }
    var canRedo: Bool { !redoStack.isEmpty }
    /// Only opening a picture is not work.
    var hasUnkeptChanges: Bool { state.map { kept[$0.document] != $0 } ?? false }
    /// Whether closing would lose work, on this picture or on one opened before it.
    var hasUnkeptWork: Bool { hasUnkeptChanges || !left.subtracting([state?.document].compactMap { $0 }).isEmpty }
    /// Whether a drag is in progress. Keys and menus wait for its end.
    var isDragging: Bool { before != nil }

    // MARK: History

    /// Opens a picture. Undo returns to the one before, and its frame settings carry over.
    func load(_ picture: Picture) {
        finish()
        end()
        var next = EditState(picture: picture)
        if let state {
            next.layout = state.layout
            leaveDocument()
            undoStack.append(state)
        }
        kept[next.document] = next
        redoStack = []
        state = next
        pruneHistory()
        leave()
        resetZoom()
    }

    /// One undo step. Quick repeats of the same `gesture`, such as dragging in the color panel, stay one step.
    func edit(gesture: String? = nil, _ change: (inout EditState) -> Void) {
        let old = state
        if let gesture, let lastGesture, lastGesture.name == gesture, Date().timeIntervalSince(lastGesture.time) < 0.8,
           lastGesture.result == old {
            update(change)
        } else {
            begin()
            update(change)
            end()
        }
        lastGesture = gesture.flatMap { name in state.map { (name, Date(), $0) } }
    }

    func begin() { before = before ?? state }

    /// Changes the state without a step of its own, between `begin` and `end`.
    func update(_ change: (inout EditState) -> Void) {
        guard var next = state else { return }
        change(&next)
        next.followLinks()
        if next != state { state = next }
    }

    func end() {
        defer { before = nil }
        guard let before, before != state else { return }
        undoStack.append(before)
        redoStack = []
        pruneHistory()
    }

    /// Keep only reachable documents. Count shared images once, including
    /// backdrops and the versions retained to detect unsaved changes.
    private func pruneHistory() {
        guard let state else { return }
        var seen = Set<ObjectIdentifier>(), documents = Set<UUID>(), bytes = 0
        func count(_ image: CGImage) {
            guard seen.insert(ObjectIdentifier(image)).inserted else { return }
            bytes += image.bytesPerRow * image.height
        }
        func include(_ entry: EditState) {
            count(entry.picture.image)
            if case .image(let backdrop) = entry.layout.backdrop { count(backdrop) }
            if documents.insert(entry.document).inserted, let original = kept[entry.document] {
                count(original.picture.image)
                if case .image(let backdrop) = original.layout.backdrop { count(backdrop) }
            }
        }
        include(state)
        var retained = 0
        for entry in undoStack.reversed().prefix(100) {
            include(entry)
            if retained > 0 && bytes > 500_000_000 { break }
            retained += 1
        }
        if retained < undoStack.count { undoStack.removeFirst(undoStack.count - retained) }
        let reachable = Set(undoStack.map(\.document)).union([state.document])
        kept = kept.filter { reachable.contains($0.key) }
        left.formIntersection(reachable)
        if let lastGesture, !reachable.contains(lastGesture.result.document) { self.lastGesture = nil }
    }

    private func leaveDocument() {
        guard let state else { return }
        if hasUnkeptChanges { left.insert(state.document) } else { left.remove(state.document) }
    }

    /// Takes over what is still being typed or cropped.
    func finish() {
        commitText()
        applyCrop()
    }

    func undo() { step(from: \.undoStack, to: \.redoStack) }
    func redo() { step(from: \.redoStack, to: \.undoStack) }

    private func step(from: ReferenceWritableKeyPath<EditorModel, [EditState]>, to: ReferenceWritableKeyPath<EditorModel, [EditState]>) {
        commitText()
        if tool == .crop { return cancelCrop() }
        guard before == nil, let state, let next = self[keyPath: from].popLast() else { return }
        self[keyPath: to].append(state)
        if next.document != state.document { leaveDocument() }
        self.state = next
        if next.picture !== state.picture { resetZoom() }
        selectedIDs.formIntersection(next.annotations.lazy.filter { !$0.hidden }.map(\.id))
    }

    func markKept(_ state: EditState) {
        kept[state.document] = state
        left.remove(state.document)
    }

    /// The user agreed to lose what was not kept.
    func discard() {
        if let state { markKept(state) }
        left = []
    }

    func say(_ text: String) {
        notice = text
        noticeEnd?.cancel()
        let end = DispatchWorkItem { [weak self] in self?.notice = nil }
        noticeEnd = end
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.8, execute: end)
    }

    // MARK: Tools

    func choose(_ next: Tool) {
        finish()
        guard let state else { return }
        leave()
        tool = next
        if next == .crop {
            cropDraft = state.crop ?? state.picture.bounds
            cropRatio = nil
            resetZoom()
        }
    }

    private func leave() {
        tool = .select
        selection = nil
        cropDraft = nil
    }

    func setCropRatio(_ ratio: CGFloat?) {
        cropRatio = ratio
        if let ratio, let picture = state?.picture { cropDraft = picture.bounds.fitting(ratio: ratio) }
    }

    func applyCrop() {
        guard let draft = cropDraft else { return }
        leave()
        edit { $0.applyCrop(draft) }
        resetZoom()
    }

    func cancelCrop() { leave() }

    func turn(_ turn: Picture.Turn) {
        let cropping = tool == .crop
        finish()
        edit { $0.turn(turn) }
        if cropping { choose(.crop) }
        resetZoom()
    }

    func setZoom(_ value: CGFloat) {
        zoom = min(max(value, 1), 16)
        if zoom == 1 { pan = .zero }
    }
    /// Keeps the middle of the view in place.
    func scaleZoom(by factor: CGFloat) {
        let old = zoom
        setZoom(zoom * factor)
        pan = CGSize(width: pan.width * zoom / old, height: pan.height * zoom / old)
    }
    func resetZoom() { setZoom(1) }

    // MARK: Style

    /// The kind the style bar is about.
    var styledKind: Kind? {
        if let selected { return selected.kind.hasStyle ? selected.kind : nil }
        if case .draw(let kind) = tool, kind.hasStyle { return kind }
        return nil
    }
    var shownInk: Ink { selected?.ink ?? ink }
    var shownFilled: Bool { selected?.filled ?? filled }
    var shownLevel: Int {
        guard let selected else { return level }
        return selected.kind.sizes.enumerated().min { abs($0.element - selected.size) < abs($1.element - selected.size) }!.offset
    }

    func setInk(_ value: Ink) {
        ink = value
        defaults.set(try? JSONEncoder().encode(value), forKey: "ink")
        editSelected(gesture: "ink") { $0.ink = value }
    }

    func setLevel(_ value: Int) {
        level = value
        defaults.set(value, forKey: "level")
        editSelected { $0.size = $0.kind.sizes[value] }
    }

    /// Texts only have a flat background.
    func setFill(_ on: Bool, hatched lines: Bool = false) {
        filled = on
        hatched = lines
        editSelected {
            $0.filled = on
            $0.hatched = lines && $0.kind.isShape
        }
    }

    var shownHatched: Bool { selected?.hatched ?? hatched }
    var shownSketch: Bool { selected?.sketch ?? sketch }
    var shownDash: Dash { selected?.dash ?? dash }

    func setSketch(_ value: Bool) {
        sketch = value
        defaults.set(value, forKey: "sketch")
        editSelected { $0.sketch = value }
    }

    func setDash(_ value: Dash) {
        dash = value
        editSelected { $0.dash = value }
    }

    // MARK: Annotations

    func editSelected(gesture: String? = nil, _ change: (inout Annotation) -> Void) {
        guard let id = selection else { return }
        edit(gesture: gesture.map { $0 + id.uuidString }) { state in
            if let i = state.annotations.firstIndex(where: { $0.id == id }) { change(&state.annotations[i]) }
        }
    }

    func make(_ kind: Kind, at point: CGPoint) -> Annotation {
        var new = Annotation(kind: kind, points: kind.isFreehand || kind == .text || kind == .number ? [point] : [point, point],
                             ink: ink, size: kind.sizes[level], filled: kind.canFill && filled)
        new.hatched = new.filled && hatched && kind.isShape
        new.sketch = sketch && kind.canSketch
        if kind.canDash { new.dash = dash }
        if kind == .number { new.number = (state?.annotations.map(\.number).max() ?? 0) + 1 }
        return new
    }

    func deleteSelected() {
        // An open text field would bring its text back.
        commitText()
        let ids = selectedIDs
        guard !ids.isEmpty else { return }
        edit { $0.annotations.removeAll { ids.contains($0.id) } }
        selection = nil
    }

    /// Without a history step of its own: one drag of the eraser is one step.
    func erase(at point: CGPoint, slop: CGFloat) {
        guard let found = hit(point, slop: slop, strict: true) else { return }
        update { $0.annotations.removeAll { $0.id == found.id } }
    }

    func eraseAll() {
        commitText()
        edit { $0.annotations = [] }
        selection = nil
    }

    /// The top annotation at a point in picture pixels, on its drawing or, unless `strict`, inside its outline.
    func hit(_ point: CGPoint, slop: CGFloat, strict: Bool = false) -> Annotation? {
        guard let state else { return nil }
        var interior: Annotation?
        for mark in state.annotations.reversed() where !mark.hidden {
            if mark.contains(point, unit: state.picture.unit, slop: slop, loose: false) { return mark }
            if !strict && interior == nil && mark.kind.isShape && mark.contains(point, unit: state.picture.unit, slop: slop, loose: true) {
                interior = mark
            }
        }
        return interior
    }
}
