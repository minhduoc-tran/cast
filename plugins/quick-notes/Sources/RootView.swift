import SwiftUI

struct RootView: View {
    @EnvironmentObject var model: NotesModel
    /// A column's width when its edge was taken hold of.
    @State private var heldWidth: CGFloat?

    var body: some View {
        let theme = model.theme
        GeometryReader { space in
            let nav = navSpace(space.size.width)
            let editor = model.listCollapsed ? space.size.width : space.size.width - nav - listWidth(space.size.width) - 1
            HStack(spacing: 0) {
                if !model.listCollapsed {
                    if !model.navCollapsed {
                        SidebarView(width: navWidth(space.size.width)).transition(.move(edge: .leading))
                        edge(navWidth(space.size.width), 160...360, $model.navWidth)
                    }
                    NoteListView().frame(width: listWidth(space.size.width))
                    edge(listWidth(space.size.width), 200...640, $model.listWidth)
                }
                EditorPane(width: editor).frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .clipped()
            .animation(.easeOut(duration: 0.16), value: model.navCollapsed)
            .animation(.easeOut(duration: 0.16), value: model.listCollapsed)
            FormatBarView(bar: model.editor.bar)
            QuickMenuView(menu: model.editor.menu)
        }
        .background((Theme.hasGlass ? theme.panel : theme.solidPanel).ui)
        .ignoresSafeArea()
        .preferredColorScheme(theme.isDark ? .dark : .light)
    }

    /// The left column's width; the smallest list and editor always fit beside it.
    private func navWidth(_ window: CGFloat) -> CGFloat { min(max(model.navWidth ?? 200, 160), 360, window - 500) }
    /// With the line at its edge.
    private func navSpace(_ window: CGFloat) -> CGFloat { model.navCollapsed ? 0 : navWidth(window) + 1 }

    /// The width set by hand, or a share of the window; the editor always keeps 298.
    private func listWidth(_ window: CGFloat) -> CGFloat {
        let room = window - navSpace(window) - 299
        let wanted = model.listWidth ?? min(max(window * 0.28, 240), 380)
        return max(200, min(wanted, 640, room))
    }

    /// A line to drag; a double click puts the column back to its own width.
    private func edge(_ width: CGFloat, _ range: ClosedRange<CGFloat>, _ set: Binding<CGFloat?>) -> some View {
        Rectangle().fill(model.theme.border.ui).frame(width: 1)
            .overlay {
                Color.clear.frame(width: 9).contentShape(Rectangle())
                    .onHover { if $0 { NSCursor.resizeLeftRight.push() } else { NSCursor.pop() } }
                    .gesture(DragGesture(minimumDistance: 1, coordinateSpace: .global).onChanged { drag in
                        let start = heldWidth ?? width
                        heldWidth = start
                        set.wrappedValue = min(max(start + drag.translation.width, range.lowerBound), range.upperBound)
                    }.onEnded { _ in heldWidth = nil })
                    .simultaneousGesture(TapGesture(count: 2).onEnded { set.wrappedValue = nil })
            }
            .zIndex(1)
    }
}
