import SwiftUI

struct PaletteView: View {
    @ObservedObject var library: Library
    let run: (String, ColorValue?) -> Void
    let convert: Bool

    @Environment(\.colorScheme) private var scheme
    @State private var mix = ColorMix(SwatchLibrary.starters[8])
    @State private var editing: Saved?
    @State private var removing: Saved?
    @State private var text = ""
    @State private var converting = false
    @FocusState private var typing: Bool

    private var dark: Bool { scheme == .dark }
    private var invalid: Bool { converting && !text.isEmpty && ColorValue.parse(text) == nil }

    private func select(_ value: ColorValue) {
        converting = false
        mix = ColorMix(value)
        text = ""
    }

    var body: some View {
        let value = mix.value
        let stored = library.items.first { $0.value == value }
        let entry = stored ?? Saved(value: value)
        HStack(spacing: 0) {
            SwatchLibrary(library: library, active: value.hex, select: select, edit: { editing = $0 },
                          remove: { removing = $0 }, extract: { run("extract", nil) })
                .frame(width: 312)
                .background(dark ? Color(rgb: 0x1B1C20) : Color(rgb: 0xF1F2F5))
            Rectangle().fill(dark ? Color(rgb: 0x303136) : Color(rgb: 0xE5E6E9)).frame(width: 1)
            VStack(spacing: 0) {
                header(entry, known: stored != nil).padding(.horizontal, 26).frame(height: 88)
                ColorMixer(mix: Binding(get: { mix }, set: { new in
                    converting = false
                    mix = new
                }), wheel: { run("wheel", mix.value) }).padding(.horizontal, 26)
                VStack(spacing: 0) {
                    ForEach([Output.rgb, .hsl, .oklch], id: \.self) { format in
                        let code = value.format(format)
                        FormatRow(title: format.rawValue, code: code) { library.copy(code) }
                    }
                }.padding(.horizontal, 16).padding(.vertical, 13).disabled(invalid)
                Divider().opacity(0.6)
                footer(entry, known: stored != nil)
            }.frame(maxWidth: .infinity)
                .background(dark ? Color(rgb: 0x232429) : Color(rgb: 0xFCFCFD))
        }
        .frame(minWidth: 794, minHeight: 516)
        .onReceive(library.$selection) { id in
            if let value = library.items.first(where: { $0.id == id })?.value { select(value) }
        }
        .onAppear { if convert { converting = true } }
        .onChange(of: converting) { if !$0 { text = "" } }
        .sheet(item: $editing) { entry in
            EditColor(item: entry) { library.update($0) }
        }
        .alert("Delete this color?", isPresented: Binding(get: { removing != nil }, set: { if !$0 { removing = nil } }),
               presenting: removing) { item in
            Button("Cancel", role: .cancel) {}
            Button("Delete", role: .destructive) {
                library.remove(item)
                if mix.value == item.value { select(library.visible.first?.value ?? SwatchLibrary.starters[8]) }
            }
        } message: { item in Text(item.id) }
    }

    private func header(_ entry: Saved, known: Bool) -> some View {
        HStack(spacing: 13) {
            Button { library.copy(entry.id) } label: {
                Swatch(value: entry.value, radius: 15).frame(width: 46, height: 46)
            }.buttonStyle(.plain).help("Copy \(entry.id)").accessibilityLabel("Copy HEX")
            if converting {
                VStack(alignment: .leading, spacing: 5) {
                    colorField.onAppear { typing = true }
                    Text(invalid ? "Check your color value" : "HEX, RGB, HSL or OKLCH  ·  Return to save")
                        .font(.system(size: 11)).foregroundStyle(invalid ? Color.red : Color.secondary)
                }
                Button { converting = false } label: { Image(systemName: "xmark").iconLabel("Close editor") }
                    .buttonStyle(.plain)
            } else {
                Button { converting = true } label: {
                    VStack(alignment: .leading, spacing: 3) {
                        HStack(spacing: 7) {
                            Text(entry.id).font(.system(size: 23, weight: .semibold, design: .rounded))
                                .monospacedDigit().lineLimit(1).minimumScaleFactor(0.8)
                            Image(systemName: "pencil").font(.system(size: 12)).foregroundStyle(.secondary)
                        }
                        Text(entry.group.isEmpty ? entry.label : "\(entry.label)  ·  \(entry.group)")
                            .font(.system(size: 12.5, weight: .medium)).foregroundStyle(.secondary)
                            .lineLimit(1).truncationMode(.middle)
                    }
                    .contentShape(Rectangle())
                }.buttonStyle(.plain).keyboardShortcut("l")
                .help("Enter or paste a color  ⌘L")
                Spacer(minLength: 2)
                Button { library.star(entry) } label: {
                    Image(systemName: entry.favorite ? "star.fill" : "star")
                        .foregroundStyle(entry.favorite ? Color.orange : Color.secondary)
                        .iconLabel(entry.favorite ? "Remove from favorites" : "Add to favorites")
                }.buttonStyle(.plain)
                Menu {
                    Button("Convert Color…") { converting = true }
                    Button("Copy HEX without #") { library.copy(entry.value.format(.plain)) }
                    Button("Edit Name & Group…") { editing = entry }
                    if known {
                        Divider()
                        Button("Delete Color…", role: .destructive) { removing = entry }
                    }
                } label: {
                    Image(systemName: "ellipsis").iconLabel("More actions")
                }.menuStyle(.borderlessButton).menuIndicator(.hidden).fixedSize()
            }
            Button { run("pick", nil) } label: {
                HStack(spacing: 7) {
                    Image(systemName: "eyedropper").font(.system(size: 15, weight: .medium))
                    Text("Pick color").fontWeight(.semibold)
                    Text("⌘P").font(.system(size: 11.5, weight: .medium)).opacity(0.6)
                }.foregroundStyle(dark ? Color.black : Color.white)
                    .padding(.horizontal, 14).frame(height: 36)
                    .background(dark ? Color.white : Color(rgb: 0x24252A), in: Capsule())
            }.buttonStyle(.plain).keyboardShortcut("p").fixedSize()
        }
    }

    private var colorField: some View {
        TextField("Paste a color", text: $text).textFieldStyle(.plain).focused($typing)
            .font(.system(size: 15, weight: .medium, design: .monospaced))
            .onChange(of: text) { input in
                if let value = ColorValue.parse(input) { mix = ColorMix(value) }
            }
            .onSubmit {
                if let value = ColorValue.parse(text) {
                    library.record(value)
                    library.flash("Saved")
                    converting = false
                }
            }
            .onExitCommand { converting = false }
    }

    private func footer(_ entry: Saved, known: Bool) -> some View {
        HStack(spacing: 9) {
            Button {
                if known { editing = entry }
                else {
                    library.record(entry.value)
                    library.flash("Saved")
                }
            } label: {
                HStack(spacing: 7) {
                    Image(systemName: known ? "square.and.pencil" : "plus")
                    Text(known ? "Name & group" : "Save color").fontWeight(.medium)
                }.padding(.horizontal, 10).frame(height: 34).highlight()
            }.buttonStyle(.plain).disabled(invalid)
            Spacer()
            if !library.notice.isEmpty {
                Text(library.notice).foregroundStyle(.secondary).lineLimit(1).font(.callout)
            }
            HStack(spacing: 0) {
                Button { library.copy(entry.value.format(library.output)) } label: {
                    HStack(spacing: 8) {
                        Image(systemName: "doc.on.doc")
                        Text("Copy \(library.output.shortName)").fontWeight(.semibold)
                    }.padding(.horizontal, 15).frame(height: 36).highlight(12)
                }.buttonStyle(.plain).keyboardShortcut("c", modifiers: [.command, .shift])
                Rectangle().fill(.primary.opacity(0.14)).frame(width: 1, height: 17)
                Menu {
                    Picker("Default format", selection: $library.output) {
                        ForEach(Output.allCases, id: \.self) { Text($0.rawValue).tag($0) }
                    }.pickerStyle(.inline)
                } label: {
                    Image(systemName: "chevron.down").font(.system(size: 11, weight: .semibold))
                        .frame(width: 34, height: 36).highlight(12).accessibilityLabel("Default copy format")
                }.menuStyle(.borderlessButton).menuIndicator(.hidden).fixedSize().padding(.horizontal, 6)
            }
            .background(.primary.opacity(0.075), in: Capsule())
            .overlay(Capsule().strokeBorder(.primary.opacity(0.07)))
            .disabled(invalid)
        }.padding(.leading, 16).padding(.trailing, 26).frame(height: 64)
    }
}

private struct FormatRow: View {
    let title: String
    let code: String
    let copy: () -> Void

    var body: some View {
        Button(action: copy) {
            HStack(spacing: 8) {
                Text(title).font(.system(size: 11.5, weight: .semibold)).foregroundStyle(.secondary)
                    .frame(width: 57, alignment: .leading)
                Text(code).font(.system(size: 13, weight: .regular, design: .monospaced))
                    .lineLimit(1).minimumScaleFactor(0.79)
                Spacer(minLength: 2)
                Image(systemName: "doc.on.doc").font(.system(size: 13)).foregroundStyle(.secondary)
            }.padding(.horizontal, 10).frame(height: 37).highlight(9)
        }.buttonStyle(.plain).help("Copy \(code)")
    }
}

private struct EditColor: View {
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

private extension Color {
    init(rgb: Int) {
        self.init(.sRGB, red: Double(rgb >> 16) / 255, green: Double((rgb >> 8) & 255) / 255, blue: Double(rgb & 255) / 255)
    }
}
