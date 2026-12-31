import SwiftUI

struct RootView: View {
    @EnvironmentObject var model: NotesModel
    /// The list's width when its edge was taken hold of.
    @State private var heldWidth: CGFloat?

    var body: some View {
        let theme = model.theme
        GeometryReader { space in
            let nav: CGFloat = model.navCollapsed ? 0 : 201
            let editor = model.listCollapsed ? space.size.width : space.size.width - nav - listWidth(space.size.width) - 1
            HStack(spacing: 0) {
                if !model.listCollapsed {
                    if !model.navCollapsed {
                        SidebarView().transition(.move(edge: .leading))
                        Rectangle().fill(theme.border.ui).frame(width: 1)
                    }
                    NoteListView().frame(width: listWidth(space.size.width))
                    edge(space.size.width)
                }
                EditorPane(isNarrow: !model.listCollapsed && editor < 344, width: editor).frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .clipped()
            .animation(.easeOut(duration: 0.16), value: model.navCollapsed)
            .animation(.easeOut(duration: 0.16), value: model.listCollapsed)
            QuickMenuView(menu: model.editor.menu)
        }
        .background((Theme.hasGlass ? theme.panel : theme.solidPanel).ui)
        .ignoresSafeArea()
        .preferredColorScheme(theme.isDark ? .dark : .light)
    }

    /// The width set by hand, or a share of the window; the editor always keeps 298.
    private func listWidth(_ window: CGFloat) -> CGFloat {
        let room = window - (model.navCollapsed ? 0 : 201) - 299
        let wanted = model.listWidth ?? min(max(window * 0.28, 240), 380)
        return max(200, min(wanted, 640, room))
    }

    private func edge(_ window: CGFloat) -> some View {
        Rectangle().fill(model.theme.border.ui).frame(width: 1)
            .overlay {
                Color.clear.frame(width: 9).contentShape(Rectangle())
                    .onHover { if $0 { NSCursor.resizeLeftRight.push() } else { NSCursor.pop() } }
                    .gesture(DragGesture(minimumDistance: 1, coordinateSpace: .global).onChanged { drag in
                        let start = heldWidth ?? listWidth(window)
                        heldWidth = start
                        model.listWidth = min(max(start + drag.translation.width, 200), 640)
                    }.onEnded { _ in heldWidth = nil })
                    .simultaneousGesture(TapGesture(count: 2).onEnded { model.listWidth = nil })
            }
            .zIndex(1)
    }
}
