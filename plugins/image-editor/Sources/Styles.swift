import CoreGraphics
import Foundation

enum Fill: CaseIterable { case none, hatch, cross, solid }

/// How freely an outline is drawn by hand.
enum Sloppiness: Int, CaseIterable {
    case exact, sketched, wild

    /// Scales every wobble of a sketch.
    var gain: CGFloat { self == .wild ? 2.2 : 1 }
}

/// What can be changed step by step with a key.
enum StyleTrait { case color, fill, line, sloppiness, edges, opacity }

extension Kind {
    /// Texts only have a flat background.
    func fill(_ fill: Fill) -> Fill { isShape || (self == .text && fill == .solid) ? fill : .none }
}

/// The style of what is selected, or of the next drawing.
extension EditorModel {
    /// The selected drawings that have a style.
    var styledMarks: [Annotation] {
        guard !selectedIDs.isEmpty else { return [] }
        return selectedMarks.filter(\.kind.hasStyle)
    }

    /// The kinds the style controls are about.
    var styledKinds: [Kind] {
        guard selectedIDs.isEmpty else { return styledMarks.map(\.kind) }
        if case .draw(let kind) = tool, kind.hasStyle { return [kind] }
        return []
    }

    /// What all selected drawings share, nil when they differ.
    func shown<Value: Equatable>(_ value: KeyPath<Annotation, Value>, or next: Value, where applies: (Kind) -> Bool = { _ in true }) -> Value? {
        let marks = styledMarks.filter { applies($0.kind) }
        guard let first = marks.first?[keyPath: value] else { return next }
        return marks.allSatisfy { $0[keyPath: value] == first } ? first : nil
    }
    var shownInk: Ink? { shown(\.ink, or: ink) }
    var shownLevel: Int? { shown(\.level, or: level) }

    func setInk(_ value: Ink) {
        ink = value
        defaults.set(try? JSONEncoder().encode(value), forKey: "ink")
        restyle(gesture: "ink") { $0.ink = value }
    }

    func setLevel(_ value: Int) {
        level = value
        defaults.set(value, forKey: "level")
        restyle { $0.size = $0.kind.sizes[value] }
    }

    func setFill(_ value: Fill) {
        fill = value
        restyle { if $0.kind.isShape || $0.kind == .text { $0.fill = $0.kind.fill(value) } }
    }

    func setSloppiness(_ value: Sloppiness) {
        sloppiness = value
        defaults.set(value.rawValue, forKey: "sloppiness")
        restyle { if $0.kind.canSketch { $0.sloppiness = value } }
    }

    func setDash(_ value: Dash) {
        dash = value
        restyle { if $0.kind.canDash { $0.dash = value } }
    }

    func setRound(_ value: Bool) {
        round = value
        defaults.set(value, forKey: "round")
        restyle { if $0.kind.canRound { $0.round = value } }
    }

    /// Not remembered after quitting: a see-through box must not come as a surprise when it should cover something.
    func setOpacity(_ value: CGFloat) {
        opacity = value
        restyle(gesture: "opacity") { $0.opacity = value }
    }

    /// The next choice, or the one before. Only what the style bar shows can change.
    func step(_ trait: StyleTrait, back: Bool = false) {
        let kinds = styledKinds
        guard !kinds.isEmpty else { return }
        func next<Value: Equatable>(_ all: [Value], _ current: Value?) -> Value {
            guard let i = current.flatMap(all.firstIndex) else { return all[0] }
            return all[(i + (back ? all.count - 1 : 1)) % all.count]
        }
        switch trait {
        case .color: setInk(next(Ink.presets, shownInk))
        case .fill where kinds.contains(where: \.isShape): setFill(next(Fill.allCases, shown(\.fill, or: fill, where: \.isShape)))
        case .fill where kinds.contains(.text):
            setFill(next([.none, .solid], shown(\.fill, or: Kind.text.fill(fill), where: { $0 == .text })))
        case .line where kinds.contains(where: \.canDash): setDash(next(Dash.allCases, shown(\.dash, or: dash, where: \.canDash)))
        case .sloppiness where kinds.contains(where: \.canDash):
            setSloppiness(next(Sloppiness.allCases, shown(\.sloppiness, or: sloppiness, where: \.canDash)))
        case .sloppiness where kinds.contains(.text):
            setSloppiness(shown(\.sketch, or: sloppiness != .exact, where: { $0 == .text }) == true ? .exact : .sketched)
        case .edges where kinds.contains(where: \.canRound): setRound(next([false, true], shown(\.round, or: round, where: \.canRound)))
        case .opacity:
            // From any value to the next quarter.
            let steps: [CGFloat] = [1, 0.75, 0.5, 0.25], now = shown(\.opacity, or: opacity) ?? 0
            setOpacity(back ? steps.last { $0 > now + 0.001 } ?? 0.25 : steps.first { $0 < now - 0.001 } ?? 1)
        default: break
        }
    }

    private func restyle(gesture: String? = nil, _ change: (inout Annotation) -> Void) {
        let ids = Set(styledMarks.map(\.id))
        guard !ids.isEmpty else { return }
        func apply(_ state: inout EditState) {
            for i in state.annotations.indices where ids.contains(state.annotations[i].id) { change(&state.annotations[i]) }
        }
        // While a slider is dragged, the drag is the step.
        if isDragging { return update(apply) }
        edit(gesture: gesture.map { $0 + ids.map(\.uuidString).sorted().joined() }, apply)
    }
}
