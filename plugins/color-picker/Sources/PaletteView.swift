import SwiftUI

/// The window: the current color, its mixer and its codes on the left, saved colors on the right.
struct PaletteView: View {
    @ObservedObject var library: Library
    let run: (String, ColorValue?) -> Void
    let convert: Bool

    @State private var mix = ColorMix(StarterPalette.first)
    @State private var editing: Saved?
    @State private var removing: Saved?
    @State private var text = ""
    @State private var converting = false

    private var invalid: Bool { converting && !text.isEmpty && ColorValue.parse(text) == nil }

    // Actions behind keyboard shortcuts must read these when they run: SwiftUI can keep
    // an older closure for a shortcut, which would save or copy a previous color.
    private var stored: Saved? { library.items.first { $0.value == mix.value } }
    private var entry: Saved { stored ?? Saved(value: mix.value) }

    private func select(_ value: ColorValue) {
        converting = false
        mix = ColorMix(value)
    }

    private func save(_ value: ColorValue) {
        library.record(value)
        library.flash("Saved")
    }

    var body: some View {
        let value = mix.value
        HStack(spacing: 0) {
            VStack(spacing: 14) {
                CurrentColor(library: library, entry: entry, known: stored != nil, invalid: invalid,
                             editing: $converting, text: $text, submit: submit,
                             wheel: { run("wheel", mix.value) },
                             rename: { editing = entry }, remove: { removing = entry })
                ColorMixer(mix: Binding(get: { mix }, set: { new in
                    converting = false
                    mix = new
                }))
                VStack(spacing: 0) {
                    ForEach([Output.rgb, .hsl, .oklch], id: \.self) { format in
                        let code = value.format(format)
                        FormatRow(title: format.rawValue, code: code) { library.copy(code) }
                    }
                }.padding(.horizontal, -8).disabled(invalid)
            }
            // The traffic lights sit above the current color.
            .padding(.top, 44).padding([.horizontal, .bottom], 20).frame(width: 330)
            .background(alignment: .top) { WindowDragArea().frame(height: 44) }
            Divider()
            VStack(spacing: 0) {
                SwatchLibrary(library: library, active: value.hex, select: select, edit: { editing = $0 },
                              remove: { removing = $0 }, pick: { run("pick", nil) })
                Divider()
                footer(known: stored != nil)
            }
        }
        .background(Color(nsColor: .windowBackgroundColor))
        .background {
            // No visible control: copies in the default format from anywhere in the window.
            Button("") { library.copy(mix.value.format(library.output)) }
                .keyboardShortcut("c", modifiers: [.command, .shift]).disabled(invalid)
                .opacity(0).accessibilityHidden(true)
        }
        .ignoresSafeArea()
        .frame(minWidth: 740, minHeight: 460)
        .onReceive(library.$selection) { id in
            if let value = library.items.first(where: { $0.id == id })?.value { select(value) }
        }
        .onAppear { if convert { converting = true } }
        .onChange(of: converting) { if !$0 { text = "" } }
        .onChange(of: text) { input in
            if let value = ColorValue.parse(input) { mix = ColorMix(value) }
        }
        .sheet(item: $editing) { entry in
            EditColor(item: entry) { library.update($0) }
        }
        .alert("Delete this color?", isPresented: Binding(get: { removing != nil }, set: { if !$0 { removing = nil } }),
               presenting: removing) { item in
            Button("Cancel", role: .cancel) {}
            Button("Delete", role: .destructive) {
                library.remove(item)
                if mix.value == item.value { select(library.visible.first?.value ?? StarterPalette.first) }
            }
        } message: { item in Text(item.id) }
    }

    private func submit() {
        guard let value = ColorValue.parse(text) else { return }
        save(value)
        converting = false
    }

    private func footer(known: Bool) -> some View {
        HStack {
            Button { run("extract", nil) } label: {
                Label("Extract from Image…", systemImage: "photo").footerLabel()
            }.keyboardShortcut("i").help("Save the main colors of an image  ⌘I")
            Spacer()
            Button { if let stored { editing = stored } else { save(mix.value) } } label: {
                Label(known ? "Name & Group…" : "Save Color", systemImage: known ? "tag" : "plus").footerLabel()
            }.keyboardShortcut("s").disabled(invalid).help(known ? "Edit name and group  ⌘S" : "Save this color  ⌘S")
        }.buttonStyle(.plain).padding(.horizontal, 12).frame(height: 44)
    }
}

private extension View {
    func footerLabel() -> some View {
        font(.system(size: 12, weight: .medium)).padding(.horizontal, 8).frame(height: 28).highlight(6)
    }
}

private struct FormatRow: View {
    let title: String
    let code: String
    let copy: () -> Void

    var body: some View {
        Button(action: copy) {
            HStack(spacing: 0) {
                Text(title).font(.system(size: 11)).foregroundStyle(.secondary).frame(width: 50, alignment: .leading)
                Text(code).font(.system(size: 12, design: .monospaced)).lineLimit(1).minimumScaleFactor(0.8)
                Spacer(minLength: 6)
                Image(systemName: "doc.on.doc").font(.system(size: 11)).foregroundStyle(.tertiary)
            }.padding(.horizontal, 8).frame(height: 28).highlight(6)
        }.buttonStyle(.plain).help("Copy \(code)")
    }
}
