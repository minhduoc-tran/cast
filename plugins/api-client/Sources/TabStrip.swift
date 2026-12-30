import SwiftUI

/// The open requests. They can be dragged into another order, which is kept.
struct TabStrip: View {
    @ObservedObject var workspace: Workspace
    @State private var widths: [UUID: CGFloat] = [:]
    @State private var drag: Drag?
    private let gap: CGFloat = 2

    private struct Drag {
        let id: UUID
        /// Where in the tab it was taken.
        let grip: CGFloat
        var pointer: CGFloat
    }

    var body: some View {
        ScrollViewReader { reader in
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: gap) {
                    ForEach(workspace.tabs) { tab in
                        let held = drag?.id == tab.id
                        TabItem(tab: tab, workspace: workspace, held: held)
                            .background(GeometryReader { Color.clear.preference(key: Widths.self, value: [tab.id: $0.size.width]) })
                            .offset(x: held ? offset : 0).zIndex(held ? 1 : 0)
                            // The others make room, the held one stays under the pointer.
                            .transaction { if held { $0.animation = nil } }
                            .simultaneousGesture(gesture(tab, reader))
                            .id(tab.id)
                    }
                }
                .coordinateSpace(name: "tabs")
                .onPreferenceChange(Widths.self) { widths = $0 }
            }
            .onChange(of: workspace.selected) { id in
                if let id { DispatchQueue.main.async { reader.scrollTo(id) } }
            }
        }
    }

    private func gesture(_ tab: Session, _ reader: ScrollViewProxy) -> some Gesture {
        DragGesture(minimumDistance: 5, coordinateSpace: .named("tabs"))
            .onChanged { value in
                if drag?.id != tab.id {
                    drag = Drag(id: tab.id, grip: value.startLocation.x - start(of: tab.id), pointer: value.location.x)
                    workspace.selected = tab.id
                }
                drag?.pointer = value.location.x
                reorder(tab, reader)
            }
            .onEnded { _ in
                withAnimation(.easeOut(duration: 0.15)) { drag = nil }
                show(tab, reader)
            }
    }

    /// Changes places once the held tab covers half of its neighbour.
    private func reorder(_ tab: Session, _ reader: ScrollViewProxy) {
        guard let index = workspace.tabs.firstIndex(where: { $0 === tab }) else { return }
        let left = start(of: tab.id) + offset, right = left + (widths[tab.id] ?? 0)
        let target = workspace.tabs.indices.first { i in
            let other = workspace.tabs[i].id, middle = start(of: other) + (widths[other] ?? 0) / 2
            return i < index && left < middle
        } ?? workspace.tabs.indices.last { i in
            let other = workspace.tabs[i].id, middle = start(of: other) + (widths[other] ?? 0) / 2
            return i > index && right > middle
        }
        guard let target else { return }
        withAnimation(.easeOut(duration: 0.15)) { workspace.move(tab, to: target) }
        show(tab, reader)
    }

    /// Once the row is laid out in its new order.
    private func show(_ tab: Session, _ reader: ScrollViewProxy) {
        DispatchQueue.main.async { withAnimation(.easeOut(duration: 0.15)) { reader.scrollTo(tab.id) } }
    }

    private func start(of id: UUID) -> CGFloat {
        workspace.tabs.prefix { $0.id != id }.reduce(0) { $0 + (widths[$1.id] ?? 0) + gap }
    }

    /// From its place in the row to the pointer, but never out of the row.
    private var offset: CGFloat {
        guard let drag else { return 0 }
        let row = workspace.tabs.reduce(-gap) { $0 + (widths[$1.id] ?? 0) + gap }
        return min(max(0, drag.pointer - drag.grip), row - (widths[drag.id] ?? 0)) - start(of: drag.id)
    }

    private struct Widths: PreferenceKey {
        static let defaultValue: [UUID: CGFloat] = [:]
        static func reduce(value: inout [UUID: CGFloat], nextValue: () -> [UUID: CGFloat]) { value.merge(nextValue()) { $1 } }
    }
}

private struct TabItem: View {
    @ObservedObject var tab: Session
    @ObservedObject var workspace: Workspace
    let held: Bool
    @State private var hovering = false

    var body: some View {
        let selected = workspace.current === tab
        let title = workspace.saved.first { $0.id == tab.entryID }?.name ?? "Untitled"
        HStack(spacing: Gap.small) {
            Button { workspace.selected = tab.id } label: {
                HStack(spacing: 6) {
                    tab.request.tagView.opacity(selected ? 1 : 0.6)
                    Text(title.short(24)).lineLimit(1).fixedSize().font(.system(size: 13, weight: .medium)).foregroundStyle(selected ? Color.primary : .secondary)
                }
                .frame(height: Gap.row).contentShape(Rectangle())
            }
            // The dot of unsaved changes becomes the close button under the pointer.
            Button { workspace.close(tab) } label: {
                ZStack {
                    if hovering { Image(systemName: "xmark").font(.system(size: 8, weight: .bold)).foregroundStyle(.secondary) }
                    else if tab.busy || tab.dirty { Circle().fill(tab.busy ? Color(nsColor: .apiGreen) : .secondary).frame(width: 5, height: 5) }
                }
                .frame(width: 14, height: Gap.row).contentShape(Rectangle())
            }
            .help("Close  ⌘W").accessibilityLabel("Close \(title)")
        }
        .padding(.leading, Gap.inner).padding(.trailing, 4).contentShape(Rectangle()).filled(selected ? .field : .primary.opacity(hovering ? 0.03 : 0))
        // Nothing shows through while it passes over the others.
        .background(RoundedRectangle(cornerRadius: 7, style: .continuous).fill(held ? Color.desk : .clear))
        .buttonStyle(.plain).onHover { hovering = $0 }.help(title)
    }
}
