import SwiftUI

/// The left column under the keys: ← from the list goes there, → comes back.
extension NotesModel {
    /// Its rows from the top, as they are shown.
    var navPlaces: [Filter] {
        var places = [Filter.all]
        if notebooksOpen { places += [.inbox] + notebooks.tree(collapsed: collapsed).map { .notebook($0.id) } }
        if statusOpen { places += statuses.map { .status($0.id) } }
        if tagsOpen { places += tags.map { .tag($0.id) } }
        return places + [.trash]
    }

    func stepNav(_ by: Int) {
        let places = navPlaces, at = places.firstIndex(of: filter).map { min(max($0 + by, 0), places.count - 1) } ?? 0
        if places[at] != filter { show(places[at]) }
    }

    /// ←: to the column, and there it closes a notebook.
    func goLeft() {
        guard !listCollapsed else { return }
        guard navHasKeys else {
            navCollapsed = false
            navHasKeys = true
            return
        }
        if case .notebook(let id) = filter, notebooks.contains(where: { $0.parent == id }) { collapsed.insert(id) }
    }

    /// →: opens a closed notebook, else back to the list.
    func goRight() {
        guard navHasKeys else { return }
        if case .notebook(let id) = filter, collapsed.remove(id) != nil { return }
        navHasKeys = false
    }

    func newNote(in place: Filter) {
        show(place)
        newNote()
    }

    /// A popover from a menu: once the menu is gone.
    func openSoon(_ popup: Popup) { DispatchQueue.main.async { self.popup = popup } }
}
