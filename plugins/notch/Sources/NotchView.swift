import SwiftUI

struct NotchView: View {
    @ObservedObject var model: Notch
    /// Settings draws a second copy, open or collapsed whatever the panel does.
    var preview: Bool?

    var body: some View {
        let expanded = preview ?? model.expanded
        let page = preview == nil ? model.page : .overview
        let frame = preview == nil ? model.frame : model.frame(expanded: expanded, page: page)
        let edge = model.edge
        let shape = Outline(attached: model.placement.attached)
        // Only this outline changes size. What it uncovers is laid out once, at its own full size.
        ZStack(alignment: edge) {
            shape.fill(.black)
            if expanded {
                VStack(spacing: 0) {
                    header.frame(height: model.placement.header)
                    Group {
                        switch page {
                        case .overview: Overview(model: model)
                        case .focus: TimerFace(model: model)
                        case .shelf: ShelfView(model: model)
                        }
                    }
                    .frame(height: page.height)
                }
                .padding(.horizontal, model.placement.attached ? 25 : 16)
                .frame(width: frame.width, height: frame.height, alignment: .top)
                .id(page)
                .transition(.opacity.combined(with: .scale(scale: 0.94, anchor: .top)))
                // SwiftUI draws a leaving view behind its siblings, where the black shape would hide it.
                .zIndex(1)
            } else {
                GlanceView(model: model).frame(width: frame.width, height: frame.height)
                    .contentShape(Rectangle())
                    .onTapGesture { model.open() }
                    .transition(.opacity)
                    .zIndex(1)
            }
        }
        .frame(width: frame.width, height: frame.height, alignment: edge)
        .clipShape(shape)
        // A black pill needs an edge on a dark desktop. Beside a camera it must blend into the bezel.
        .overlay { if !model.placement.attached && model.preferences.edge { shape.strokeBorder(.white.opacity(0.14), lineWidth: 1) } }
        .id(model.preferences.accent)
        .foregroundStyle(.white)
        .buttonStyle(.plain)
        .environment(\.colorScheme, .dark)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: model.edge)
    }

    private var header: some View {
        HStack(spacing: 6) {
            let overview = model.page == .overview
            // A page opened by its command keeps its icon even when its widget is off.
            let focus = model.preferences.shows(.focus) || model.page == .focus
            let files = model.preferences.shows(.files) || model.page == .shelf
            Button { model.select(.overview) } label: {
                HStack(spacing: 6) {
                    Image(systemName: "square.grid.2x2").font(.system(size: 11, weight: .semibold))
                    Text("Overview").font(.system(size: 12, weight: .semibold))
                }
                .foregroundStyle(overview ? .white : .muted)
                .padding(.horizontal, 11).frame(height: 28)
                .background(.white.opacity(overview ? 0.16 : 0.07), in: RoundedRectangle(cornerRadius: 10, style: .continuous))
            }
            .focusable(false)
            Spacer()
            HStack(spacing: 2) {
                if focus {
                    IconButton(icon: "timer", label: "Focus timer", selected: model.page == .focus) { model.select(.focus) }
                }
                if files {
                    IconButton(icon: model.shelf.items.isEmpty ? "tray" : "tray.full.fill", label: "File shelf",
                               selected: model.page == .shelf) { model.select(.shelf) }
                }
            }
            .padding(2).background(.white.opacity(focus || files ? 0.07 : 0), in: Capsule())
            HStack(spacing: 2) {
                IconButton(icon: model.pinned ? "pin.fill" : "pin", label: model.pinned ? "Unpin" : "Keep open",
                           selected: model.pinned) { model.pinned.toggle() }
                IconButton(icon: "gearshape", label: "Settings") { model.settings() }
                IconButton(icon: "chevron.up", label: "Collapse") { model.collapse() }
            }
            .padding(2).background(.white.opacity(0.07), in: Capsule())
        }
    }
}
