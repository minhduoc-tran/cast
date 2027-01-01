import SwiftUI

/// The pointer says what a place is for: a hand that grabs what can be dragged, one that points at what can be clicked.
@MainActor
final class Pointer {
    static let shared = Pointer()
    /// Where two are one inside the other, the later kind counts: a button in a row that can be dragged is for clicking.
    enum Kind: Int { case grab, press, text }
    private var under = [UUID: Kind]()

    func set(_ id: UUID, _ kind: Kind?) {
        guard under[id] != kind else { return }
        under[id] = kind
        if under.isEmpty { NSCursor.arrow.set() } else { apply() }
    }

    /// The window asks for it after each move as well: AppKit puts the arrow back on its own.
    func apply() {
        switch kind {
        case .grab: (NSEvent.pressedMouseButtons & 1 == 0 ? NSCursor.openHand : .closedHand).set()
        case .press: NSCursor.pointingHand.set()
        case .text: NSCursor.iBeam.set()
        case nil: break
        }
    }

    var kind: Kind? { under.values.max { $0.rawValue < $1.rawValue } }
}

private struct Pointing: ViewModifier {
    let kind: Pointer.Kind
    @State private var id = UUID()
    func body(content: Content) -> some View {
        content.onHover { Pointer.shared.set(id, $0 ? kind : nil) }.onDisappear { Pointer.shared.set(id, nil) }
    }
}
extension View { func pointer(_ kind: Pointer.Kind) -> some View { modifier(Pointing(kind: kind)) } }
