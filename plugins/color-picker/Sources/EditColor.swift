import SwiftUI

/// Sheet that names a color and files it in a group.
struct EditColor: View {
    @State var item: Saved
    var save: (Saved) -> Void
    @Environment(\.dismiss) var dismiss
    var body: some View {
        VStack(alignment: .leading, spacing: 17) {
            HStack(spacing: 12) {
                Swatch(value: item.value).frame(width: 40, height: 40)
                VStack(alignment: .leading, spacing: 3) {
                    Text("Color details").font(.title3.weight(.semibold))
                    Text(item.id).foregroundStyle(.secondary).monospaced()
                }
            }
            VStack(alignment: .leading, spacing: 6) {
                Text("Name").fontWeight(.medium)
                TextField(item.value.name, text: $item.title).controlSize(.large)
            }
            VStack(alignment: .leading, spacing: 6) {
                Text("Group").fontWeight(.medium)
                TextField("e.g. Work/Calendar", text: $item.group).controlSize(.large)
            }
            HStack {
                Spacer()
                Button("Cancel") { dismiss() }.keyboardShortcut(.cancelAction)
                Button("Save") {
                    item.title = String(item.title.trimmingCharacters(in: .whitespacesAndNewlines).prefix(80))
                    item.group = item.group.split(separator: "/").prefix(8).map {
                        String($0.trimmingCharacters(in: .whitespaces).prefix(48))
                    }.filter { !$0.isEmpty }.joined(separator: "/")
                    save(item)
                    dismiss()
                }.keyboardShortcut(.defaultAction)
            }
        }.padding(24).frame(width: 350)
    }
}
