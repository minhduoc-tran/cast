import SwiftUI

/// What is being dragged and where it would go. Apart from the model, so that only the views below follow
/// the pointer: the rest of the window is not drawn again.
@MainActor
final class Dragging: ObservableObject {
    /// The tasks, or the column, that were picked up.
    @Published private(set) var ids = Set<String>()
    @Published private(set) var place: DropPlace?
    /// How much room it takes where it would go.
    private(set) var height: CGFloat = 32
    /// The height of each row in the board, as it was last drawn.
    var heights = [String: CGFloat]()
    /// Room that is still there where rows were taken away.
    @Published var holes = [DropPlace: CGFloat]()
    /// macOS may go on asking about a drop that is done. Told no, it would let the picture fly back.
    private(set) var landed = Date.distantPast
    var hasLanded: Bool { ids.isEmpty && landed.timeIntervalSinceNow > -1 }
    private var leaving: DispatchWorkItem?
    private var watch: Timer?
    /// Whether the mouse button is down.
    static var isHeld: () -> Bool = { NSEvent.pressedMouseButtons & 1 != 0 }

    private static var isStill = false
    static func smoothly(_ work: () -> Void) {
        if isStill { return work() }
        withAnimation(NSWorkspace.shared.accessibilityDisplayShouldReduceMotion ? nil : .easeOut(duration: 0.18), work)
    }
    /// All of it at once, whatever glides otherwise.
    static func still(_ work: () -> Void) {
        isStill = true
        defer { isStill = false }
        var transaction = Transaction()
        transaction.disablesAnimations = true
        withTransaction(transaction, work)
    }

    /// Once they have been drawn: closed in the same moment, they would never have been there.
    func closeHoles() {
        landed = Date()
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.02) { [weak self] in MainActor.assumeIsolated {
            guard let self, !self.holes.isEmpty else { return }
            Self.smoothly { self.holes = [:] }
        } }
    }

    func set(_ place: DropPlace?) {
        leaving?.cancel()
        if place != self.place { Self.smoothly { self.place = place } }
    }

    /// The pointer left a place; it is mostly on its way to the next one.
    func leave(_ place: DropPlace?) {
        guard self.place == place else { return }
        leaving?.cancel()
        let work = DispatchWorkItem { [weak self] in MainActor.assumeIsolated { self?.set(nil) } }
        leaving = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.08, execute: work)
    }

    /// macOS reports a drop a good moment after the button is let go, and SwiftUI never says that a drag was given up.
    /// So the button is watched: `released` comes with the place the pointer is over, or with none. It calls `end`.
    func begin(_ ids: [String], height: CGFloat = 32, released: @escaping @MainActor (DropPlace?) -> Void) {
        self.height = height
        Self.smoothly { self.ids = Set(ids) }
        watch?.invalidate()
        let timer = Timer(timeInterval: 1 / 60, repeats: true) { [weak self] timer in
            MainActor.assumeIsolated {
                guard !Self.isHeld() else { NSCursor.closedHand.set(); return }
                timer.invalidate()
                released(self?.place)
            }
        }
        watch = timer
        RunLoop.main.add(timer, forMode: .common)
    }

    func end() {
        watch?.invalidate()
        watch = nil
        set(nil)
        if !ids.isEmpty { Self.smoothly { ids = [] } }
    }
}

/// The room that opens where dragged tasks would go, and closes where they were. It takes them as well: the pointer is over it once it is open.
struct DropGap: View {
    @EnvironmentObject var model: TasksModel
    @EnvironmentObject var dragging: Dragging
    let place: DropPlace
    var body: some View {
        let isOn = dragging.place == place && model.order == .manual
        Rectangle().fill((isOn ? model.look.lit : .clear).ui).frame(height: isOn ? dragging.height : dragging.holes[place] ?? 0).clipped()
            .onDrop(of: [.text], delegate: PlaceDrop(model: model, place: place))
    }
}

/// Lights up while what is dragged would go to one of these places.
struct DropShade: View {
    @EnvironmentObject var model: TasksModel
    @EnvironmentObject var dragging: Dragging
    let isTarget: (DropPlace) -> Bool
    var body: some View { Rectangle().fill((dragging.place.map(isTarget) ?? false ? model.look.lit : .clear).ui) }
}

/// The side of a column on which a dragged one would come to stand.
struct ColumnEdge: View {
    @EnvironmentObject var model: TasksModel
    @EnvironmentObject var dragging: Dragging
    let stage: String
    var body: some View {
        let ids = model.db.stages.map(\.id)
        if dragging.place == .column(stage), let from = ids.firstIndex(where: dragging.ids.contains), let to = ids.firstIndex(of: stage) {
            Rectangle().fill(model.look.accent.ui).frame(width: 2).frame(maxWidth: .infinity, alignment: from < to ? .trailing : .leading).allowsHitTesting(false)
        }
    }
}

/// The row under the pointer while it is dragged, just as it looks in its place. Solid, so that what is under it
/// does not show through the text. How many go along stands on its corner.
struct Carried<Row: View>: View {
    let model: TasksModel, count: Int
    @ViewBuilder let row: Row
    var body: some View {
        let look = model.look
        // macOS draws this apart from the window, so nothing comes from there by itself.
        row.font(look.font()).foregroundColor(look.text.ui)
            .background(RoundedRectangle(cornerRadius: 8).fill(look.panel.ui))
            .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(look.line.ui))
            .overlay(alignment: .topTrailing) {
                if count > 1 { Text("\(count)").font(look.font(11, .semibold)).foregroundColor(.white).padding(.horizontal, 6).frame(height: 18).background(Capsule().fill(look.accent.ui)).offset(x: 8, y: -8) }
            }
            .padding(count > 1 ? 9 : 0)
            .environmentObject(model).environmentObject(model.dragging)
    }
}

/// What was picked up is pale where it came from.
private struct PickedUp: ViewModifier {
    @EnvironmentObject var dragging: Dragging
    let id: String
    func body(content: Content) -> some View { content.opacity(dragging.ids.contains(id) ? 0.35 : 1) }
}
extension View { func picksUp(_ id: String) -> some View { modifier(PickedUp(id: id)) } }
