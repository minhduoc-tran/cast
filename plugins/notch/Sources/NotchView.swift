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
            shape.fill(expanded ? Color.desk : .black)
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
                    .frame(height: model.height(of: page))
                }
                .padding(.horizontal, model.placement.margin)
                .frame(width: frame.width, height: frame.height, alignment: .top)
                .id(page)
                .transition(.opacity.combined(with: .scale(scale: 0.94, anchor: .top)))
                // SwiftUI draws a leaving view behind its siblings, where the filled shape would hide it.
                .zIndex(1)
            } else {
                GlanceView(model: model).frame(width: frame.width, height: frame.height)
                    .environment(\.colorScheme, .dark)
                    .contentShape(Rectangle())
                    .onTapGesture { model.open() }
                    .transition(.opacity)
                    .zIndex(1)
            }
        }
        .frame(width: frame.width, height: frame.height, alignment: edge)
        .clipShape(shape)
        // A black pill needs an edge on a dark desktop. Beside a camera it must blend into the bezel until it opens.
        .overlay {
            if model.preferences.edge && (expanded || !model.placement.attached) {
                shape.strokeBorder(expanded ? Color.ink.opacity(0.14) : .white.opacity(0.14), lineWidth: 1)
            }
        }
        .id(model.preferences.accent)
        .foregroundStyle(Color.ink)
        .buttonStyle(.plain)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: model.edge)
    }

    private var header: some View {
        HStack(spacing: 14) {
            tab("Overview", .overview)
            // A page opened by its command keeps its tab even when its widget is off.
            if model.preferences.shows(.focus) || model.page == .focus { tab("Focus", .focus) }
            if model.preferences.shows(.files) || model.page == .shelf { tab("Files", .shelf) }
            Spacer(minLength: 0)
            HStack(spacing: 0) {
                IconButton(icon: model.pinned ? "pin.fill" : "pin", label: model.pinned ? "Unpin" : "Keep open",
                           bright: model.pinned) { model.pinned.toggle() }
                IconButton(icon: "gearshape", label: "Settings") { model.settings() }
                IconButton(icon: "chevron.up", label: "Collapse") { model.collapse() }
            }
            // The last symbol, not its button, lines up with the content.
            .padding(.trailing, -8)
        }
    }

    private func tab(_ title: String, _ page: Page) -> some View {
        let selected = (preview == nil ? model.page : .overview) == page
        return Button { model.select(page) } label: {
            Text(title).font(.system(size: 12, weight: .semibold)).fixedSize()
                .foregroundStyle(selected ? Color.ink : .muted)
                .frame(height: 28).contentShape(Rectangle())
        }
        .focusable(false).accessibilityAddTraits(selected ? .isSelected : [])
    }
}
