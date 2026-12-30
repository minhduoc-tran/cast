import SwiftUI

/// Both representations edit the same line list. Preserve ordering, duplicate
/// keys and values containing additional separators.
struct FieldsView: View {
    @Binding var text: String
    let params: Bool
    let locked: Bool
    var names: (String, String)?
    @State private var hovered: Int?
    private var rows: [String] { text.isEmpty ? [] : text.components(separatedBy: "\n") }
    private var separator: String { params ? "=" : ":" }

    var body: some View {
        let lines = rows
        // There is always one empty row at the end to type in.
        let count = lines.last?.isEmpty == true ? lines.count : lines.count + 1
        ScrollView {
            LazyVStack(spacing: 0) {
                ForEach(0..<count, id: \.self) { index in
                    HStack(spacing: Gap.item) {
                        TextField(names?.0 ?? (params ? "Name" : "Header"), text: field(index, key: true)).frame(width: 130)
                        TextField(names?.1 ?? "Value", text: field(index, key: false)).foregroundStyle(.secondary)
                        Button {
                            var next = rows
                            if next.indices.contains(index) { next.remove(at: index); text = next.joined(separator: "\n") }
                        } label: { Image(systemName: "xmark").font(.system(size: 9, weight: .bold)).foregroundStyle(.tertiary).frame(width: 20, height: Gap.row).contentShape(Rectangle()) }
                            .buttonStyle(.plain).help("Remove").opacity(hovered == index && index < lines.count ? 1 : 0)
                    }
                    .textFieldStyle(.plain).font(.system(size: 13, design: .monospaced)).disabled(locked)
                    .padding(.leading, Gap.edge).padding(.trailing, Gap.edge - 5).frame(height: Gap.field).contentShape(Rectangle()).ruled(inset: Gap.edge)
                    .onHover { hovered = $0 ? index : hovered == index ? nil : hovered }
                }
            }
        }
    }

    private func parts(_ index: Int) -> (String, String) {
        let values = rows
        guard values.indices.contains(index) else { return ("", "") }
        let line = values[index]
        guard let range = line.range(of: separator) else { return (line, "") }
        var value = String(line[range.upperBound...])
        if !params && value.first == " " { value.removeFirst() }
        return (String(line[..<range.lowerBound]), value)
    }

    private func field(_ index: Int, key: Bool) -> Binding<String> {
        Binding(get: {
            let (name, value) = parts(index)
            return key ? name : value
        }, set: { updated in
            var lines = rows
            let (k, v) = parts(index)
            // Leaving a field reports its text again. That is no change.
            guard updated != (key ? k : v) else { return }
            let name = key ? updated : k, value = key ? v : updated
            let line = name.isEmpty && value.isEmpty ? "" : name + (params ? "=" : ": ") + value
            if lines.indices.contains(index) { lines[index] = line } else { lines.append(line) }
            text = lines.joined(separator: "\n")
        })
    }
}
