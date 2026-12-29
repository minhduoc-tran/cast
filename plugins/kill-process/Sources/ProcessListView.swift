import SwiftUI

private let cpuWidth: CGFloat = 76
private let memoryWidth: CGFloat = 84

/// The whole panel: search, column titles, the processes, then what the keys do.
struct ProcessListView: View {
    @ObservedObject var model: ProcessModel
    let close: () -> Void
    @FocusState private var searching: Bool

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 12) {
                Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
                TextField("Search by name or process ID", text: $model.query)
                    .textFieldStyle(.plain).focused($searching)
            }.font(.system(size: 18)).padding(.horizontal, 20).frame(height: 54)
            Divider()
            titles
            list
            Divider()
            footer
        }
        .background(Color(nsColor: .windowBackgroundColor).opacity(0.72))
        .background(.ultraThickMaterial)
        .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
        .overlay(RoundedRectangle(cornerRadius: 14, style: .continuous).strokeBorder(.primary.opacity(0.14), lineWidth: 0.5))
        // Not on appear: the panel has no keyboard yet then, and the focus would be lost.
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.didBecomeKeyNotification)) { _ in
            searching = false
            DispatchQueue.main.async { searching = true }
        }
    }

    private var titles: some View {
        HStack(spacing: 0) {
            Text(model.isLoaded ? "\(model.rows.count) \(model.rows.count == 1 ? "result" : "results")" : "Reading processes…")
            Spacer()
            title("CPU", .cpu).frame(width: cpuWidth, alignment: .trailing)
            title("Memory", .memory).frame(width: memoryWidth, alignment: .trailing)
        }.font(.system(size: 11)).foregroundStyle(.secondary).padding(.horizontal, 20).frame(height: 30)
    }

    private func title(_ text: String, _ key: SortKey) -> some View {
        let on = model.sort == key
        return Button { model.sort(by: key) } label: {
            HStack(spacing: 3) {
                if on { Image(systemName: "chevron.down").font(.system(size: 8, weight: .bold)) }
                Text(text).fontWeight(on ? .semibold : .regular)
            }.foregroundStyle(.primary.opacity(on ? 1 : 0.55)).frame(height: 30).contentShape(Rectangle())
        }.buttonStyle(.plain).help("Sort by \(text)  ⇥").accessibilityAddTraits(on ? .isSelected : [])
    }

    private var list: some View {
        ScrollViewReader { reader in
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(model.rows) { row in
                        ProcessRow(row: row, sort: model.sort, isSelected: row.id == model.selected,
                                   armed: model.armed?.id == row.id ? model.armed : nil, isEnding: model.ending.contains(row.id))
                            .onTapGesture { model.select(row.id) }
                            .contextMenu { menu(row) }
                    }
                }.padding(.horizontal, 8).padding(.bottom, 8)
            }
            .onChange(of: model.reveal) { _ in if let id = model.selected { reader.scrollTo(id) } }
        }
        .overlay {
            if model.isLoaded && model.rows.isEmpty {
                Text("No process matches “\(model.query)”.").foregroundStyle(.secondary)
            }
        }
    }

    @ViewBuilder private func menu(_ row: ProcessGroup) -> some View {
        if let path = row.bundle ?? row.members.first?.path, path.hasPrefix("/") {
            Button("Show in Finder") {
                NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)])
                close()
            }
        }
        Button(row.members.count == 1 ? "Copy Process ID" : "Copy Process IDs") {
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(row.members.map { String($0.pid) }.joined(separator: " "), forType: .string)
            model.say("Copied", isError: false)
        }
    }

    private var footer: some View {
        HStack(spacing: 4) {
            if let notice = model.notice {
                Text(notice.text).foregroundStyle(notice.isError ? Color.red : Color.secondary).lineLimit(1)
            }
            Spacer(minLength: 12)
            action("Quit", "↵", force: false)
            action("Force Quit", "⌘↵", force: true)
            KeyAction(title: "Close", key: "esc", action: close)
        }.font(.system(size: 12)).padding(.leading, 20).padding(.trailing, 10).frame(height: 40)
    }

    private func action(_ title: String, _ key: String, force: Bool) -> some View {
        KeyAction(title: title, key: key) { model.pressEnd(force: force) }
            .disabled(model.selectedRow.map { $0.restriction != nil } ?? true)
    }
}

private struct KeyAction: View {
    let title: String
    let key: String
    let action: () -> Void
    @State private var hover = false
    @Environment(\.isEnabled) private var isEnabled

    var body: some View {
        Button(action: action) {
            HStack(spacing: 6) {
                Text(title)
                Text(key).font(.system(size: 11, weight: .medium)).foregroundStyle(.secondary)
                    .padding(.horizontal, 5).frame(minWidth: 20, minHeight: 18)
                    .background(.primary.opacity(0.08), in: RoundedRectangle(cornerRadius: 4, style: .continuous))
            }.padding(.horizontal, 8).frame(height: 28)
                .background(.primary.opacity(hover && isEnabled ? 0.08 : 0), in: RoundedRectangle(cornerRadius: 6, style: .continuous))
                .contentShape(Rectangle()).opacity(isEnabled ? 1 : 0.4)
        }.buttonStyle(.plain).onHover { hover = $0 }
    }
}

private struct ProcessRow: View {
    let row: ProcessGroup
    let sort: SortKey
    let isSelected: Bool
    let armed: ProcessModel.Armed?
    let isEnding: Bool

    var body: some View {
        HStack(spacing: 0) {
            ProcessIcon(row: row).frame(width: 24, height: 24).padding(.trailing, 10)
            Text(row.name).font(.system(size: 13, weight: .medium)).lineLimit(1).truncationMode(.middle)
            detail.font(.system(size: 12)).lineLimit(1).padding(.leading, 8).layoutPriority(1)
            Spacer(minLength: 8)
            value(row.cpu.formatted(.number.precision(.fractionLength(1))) + "%", .cpu).frame(width: cpuWidth, alignment: .trailing)
            value(row.memory.formatted(.byteCount(style: .memory)), .memory).frame(width: memoryWidth, alignment: .trailing)
        }
        .padding(.horizontal, 12).frame(height: 38)
        .background(armed != nil ? Color.red.opacity(0.16) : Color.primary.opacity(isSelected ? 0.09 : 0),
                    in: RoundedRectangle(cornerRadius: 8, style: .continuous))
        .contentShape(Rectangle()).opacity(isEnding ? 0.5 : 1)
        .accessibilityElement(children: .combine).accessibilityAddTraits(isSelected ? .isSelected : [])
        .help(row.bundle ?? row.members.first?.path ?? row.name)
    }

    @ViewBuilder private var detail: some View {
        if isEnding {
            Text("Quitting…").foregroundStyle(.secondary)
        } else if let armed {
            Text(armed.force ? "Press ⌘↵ again to force quit" : "Press ↵ again to quit").fontWeight(.medium).foregroundStyle(.red)
        } else if row.restriction != nil {
            Image(systemName: "lock.fill").font(.system(size: 9)).foregroundStyle(.tertiary)
                .help(row.restriction ?? "").accessibilityLabel(row.restriction ?? "")
        } else if row.members.count > 1 {
            Text("\(row.members.count) processes").foregroundStyle(.secondary)
        } else if let pid = row.members.first?.pid, row.bundle == nil {
            Text(verbatim: "\(pid)").foregroundStyle(.secondary)
        }
    }

    private func value(_ text: String, _ key: SortKey) -> some View {
        Text(text).font(.system(size: 12)).monospacedDigit().foregroundStyle(.primary.opacity(sort == key ? 1 : 0.6))
    }
}

/// The app's own icon, or a plain tile for a background process.
private struct ProcessIcon: View {
    let row: ProcessGroup
    private static let cache = NSCache<NSString, NSImage>()

    var body: some View {
        if let bundle = row.bundle {
            Image(nsImage: Self.icon(bundle)).resizable()
        } else {
            Image(systemName: "gearshape").font(.system(size: 12)).foregroundStyle(.secondary)
                .frame(width: 22, height: 22)
                .background(.primary.opacity(0.07), in: RoundedRectangle(cornerRadius: 5, style: .continuous))
        }
    }

    private static func icon(_ bundle: String) -> NSImage {
        if let icon = cache.object(forKey: bundle as NSString) { return icon }
        let icon = NSWorkspace.shared.icon(forFile: bundle)
        cache.setObject(icon, forKey: bundle as NSString)
        return icon
    }
}
