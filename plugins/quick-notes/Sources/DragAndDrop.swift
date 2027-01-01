import SwiftUI

/// Where a dragged note or notebook can be let go.
enum DropPlace: Hashable {
    case notebook(Int), inbox, top, status(Int), tag(Int), trash
    var parent: Int? { if case .notebook(let id) = self { return id }; return nil }
}

extension NotesModel {
    func drag(_ what: Dragged) -> NSItemProvider {
        dragged = what
        return NSItemProvider(object: "Quick Notes" as NSString)
    }

    func canDrop(_ place: DropPlace) -> Bool {
        switch dragged {
        case .note(let id, let from):
            switch place {
            case .top: return false
            case .notebook, .inbox: return from != place.parent
            case .status(let status): return note(id).map { $0.status != status } ?? false
            case .tag(let tag): return note(id).map { !$0.tags.contains(tag) } ?? false
            case .trash: return true
            }
        case .notebook(let id):
            switch place {
            case .notebook, .top: return notebooks.canMove(id, to: place.parent)
            case .trash: return true
            default: return false
            }
        case nil: return false
        }
    }

    func drop(on place: DropPlace) {
        switch dragged {
        case .note(let id, _):
            switch place {
            case .status(let status): setStatus(status, of: id)
            case .tag(let tag): toggleTag(tag, of: id)
            case .trash: trash(note: id)
            default: move(note: id, to: place.parent)
            }
        case .notebook(let id):
            // Its notes go with it: that is asked first, once the drag is over.
            if place == .trash, let notebook = notebooks.first(where: { $0.id == id }) {
                DispatchQueue.main.async { self.ask(.notebook(notebook)) }
            } else { move(notebook: id, to: place.parent) }
        case nil: break
        }
        dragged = nil
    }
}

struct PlaceDrop: DropDelegate {
    let model: NotesModel
    let place: DropPlace
    func validateDrop(info: DropInfo) -> Bool { model.canDrop(place) }
    func dropEntered(info: DropInfo) { model.dropPlace = place }
    func dropExited(info: DropInfo) { if model.dropPlace == place { model.dropPlace = nil } }
    func dropUpdated(info: DropInfo) -> DropProposal? { DropProposal(operation: .move) }
    func performDrop(info: DropInfo) -> Bool {
        model.dropPlace = nil
        model.drop(on: place)
        return true
    }
}

/// What follows the pointer.
struct DragChip: View {
    let glyph: Glyph
    let title: String
    let theme: Theme
    var body: some View {
        HStack(spacing: 6) {
            Icon(glyph, 14, theme.muted.ui)
            Text(title).lineLimit(1).font(theme.font(theme.size)).foregroundColor(theme.text.ui)
        }
        .padding(.horizontal, 10).frame(height: 28).frame(maxWidth: 220, alignment: .leading).fixedSize(horizontal: false, vertical: true)
        .background(RoundedRectangle(cornerRadius: 6).fill(theme.solidPanel.ui))
    }
}
