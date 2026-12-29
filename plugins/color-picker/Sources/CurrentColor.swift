import SwiftUI

extension ColorValue {
    /// Whether white text reads better than black on this color (WCAG contrast).
    var prefersWhiteText: Bool {
        func linear(_ byte: UInt8) -> Double {
            let c = Double(byte) / 255
            return c <= 0.04045 ? c / 12.92 : pow((c + 0.055) / 1.055, 2.4)
        }
        let luminance = 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
        return luminance < 0.179
    }
}

/// Lets the user move the window by its top row, which replaces the title bar.
struct WindowDragArea: NSViewRepresentable {
    final class DragView: NSView {
        override func mouseDown(with event: NSEvent) { window?.performDrag(with: event) }
    }
    func makeNSView(context: Context) -> NSView { DragView() }
    func updateNSView(_ view: NSView, context: Context) {}
}

/// The current color above the mixer: a sample, its code and name, and what can be done with it.
struct CurrentColor: View {
    @ObservedObject var library: Library
    let entry: Saved
    let known: Bool
    let invalid: Bool
    @Binding var editing: Bool
    @Binding var text: String
    let submit: () -> Void
    let wheel: () -> Void
    let rename: () -> Void
    let remove: () -> Void
    @FocusState private var typing: Bool

    var body: some View {
        HStack(spacing: 12) {
            Swatch(value: entry.value, radius: 9).frame(width: 44, height: 44)
            VStack(alignment: .leading, spacing: 1) {
                if editing { field } else { code }
                subtitle.font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1).truncationMode(.middle)
            }
            Spacer(minLength: 0)
            if editing {
                Button { editing = false } label: { Image(systemName: "xmark").smallIcon("Cancel") }.buttonStyle(.plain)
            } else {
                actions
            }
        }.frame(height: 44)
    }

    private var code: some View {
        HStack(spacing: 2) {
            Button { library.copy(entry.id) } label: {
                Text(entry.id).font(.system(size: 20, weight: .medium, design: .monospaced))
                    .lineLimit(1).fixedSize().contentShape(Rectangle())
            }.buttonStyle(.plain).help("Copy \(entry.id)").accessibilityLabel("Copy \(entry.id)")
            Button { editing = true } label: { Image(systemName: "pencil").smallIcon("Enter or paste a color  ⌘L") }
                .buttonStyle(.plain).keyboardShortcut("l")
        }.frame(height: 26)
    }

    private var field: some View {
        TextField("Paste a color", text: $text).textFieldStyle(.plain).focused($typing)
            .font(.system(size: 16, weight: .medium, design: .monospaced)).frame(height: 26)
            .onSubmit(submit).onExitCommand { editing = false }
            .onAppear { typing = true }
    }

    @ViewBuilder private var subtitle: some View {
        if editing {
            Text(invalid ? "That is not a color code" : "Press Return to save")
        } else if !library.notice.isEmpty {
            Text(library.notice)
        } else {
            Text(entry.group.isEmpty ? entry.label : "\(entry.label), \(entry.group)")
        }
    }

    private var actions: some View {
        HStack(spacing: 0) {
            Button { library.star(entry) } label: {
                Image(systemName: entry.favorite ? "star.fill" : "star")
                    .smallIcon(entry.favorite ? "Remove from favorites" : "Add to favorites")
            }.buttonStyle(.plain)
            Menu {
                Button("Copy HEX without #") { library.copy(entry.value.format(.plain)) }
                Picker("Default Copy Format", selection: $library.output) {
                    ForEach(Output.allCases, id: \.self) { Text($0.rawValue).tag($0) }
                }
                Divider()
                Button("Open macOS Color Panel…", action: wheel)
                Button("Edit Name & Group…", action: rename)
                if known {
                    Divider()
                    Button("Delete Color…", role: .destructive, action: remove)
                }
            } label: {
                Image(systemName: "ellipsis").smallIcon("More actions")
            }.menuStyle(.button).buttonStyle(.plain).menuIndicator(.hidden).fixedSize()
        }.padding(.trailing, -6)
    }
}
