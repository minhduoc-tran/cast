import SwiftUI

struct Ink: ViewModifier {
    @State private var hovering = false
    var radius: CGFloat
    func body(content: Content) -> some View {
        content.background(.primary.opacity(hovering ? 0.07 : 0),
                           in: RoundedRectangle(cornerRadius: radius, style: .continuous))
            .contentShape(Rectangle()).onHover { hovering = $0 }
    }
}

extension View {
    func highlight(_ radius: CGFloat = 8) -> some View { modifier(Ink(radius: radius)) }
    func iconLabel(_ text: String) -> some View {
        self.font(.system(size: 14, weight: .medium)).frame(width: 30, height: 30)
            .highlight().accessibilityLabel(text).help(text)
    }
}

extension Output {
    var shortName: String { self == .plain ? "HEX (no #)" : rawValue }
}

private struct Tile: View {
    let entry: Saved
    let active: Bool
    let select: () -> Void
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var hover = false

    var body: some View {
        Button(action: select) {
            VStack(spacing: 7) {
                Swatch(value: entry.value, radius: 13)
                    .aspectRatio(1.13, contentMode: .fit)
                    .overlay(alignment: .topTrailing) {
                        if entry.favorite {
                            Image(systemName: "star.fill").font(.system(size: 10, weight: .medium))
                                .foregroundStyle(.white).shadow(color: .black.opacity(0.35), radius: 1.5)
                                .padding(7)
                        }
                    }
                    .overlay(RoundedRectangle(cornerRadius: 16, style: .continuous)
                        .stroke(.primary.opacity(active ? 0.92 : 0), lineWidth: 1.8).padding(-3))
                    .scaleEffect(hover && !active && !reduceMotion ? 1.05 : 1)
                    .animation(reduceMotion ? nil : .spring(response: 0.22, dampingFraction: 0.78), value: hover)
                Text(String(entry.id.dropFirst())).font(.system(size: 10.5, weight: active ? .semibold : .medium, design: .monospaced))
                    .lineLimit(1).minimumScaleFactor(0.75)
                    .foregroundStyle(.primary.opacity(active || hover ? 1 : 0.62))
            }
            .contentShape(Rectangle())
        }.buttonStyle(.plain).onHover { hover = $0 }
        .accessibilityLabel("\(entry.label) \(entry.id)").help("\(entry.label) · \(entry.id)")
    }
}

struct SwatchLibrary: View {
    @ObservedObject var library: Library
    let active: String
    let select: (ColorValue) -> Void
    let edit: (Saved) -> Void
    let remove: (Saved) -> Void
    let extract: () -> Void
    @FocusState private var searching: Bool

    // Reference swatches are never written to the user's history until explicitly saved.
    static let starters = ["#F66960","#FF9F58","#F7CD62","#ABD880",
                           "#30C598","#45C7D7","#579AF6","#596CEF",
                           "#8663EE","#B985F6","#ED87C6","#E65384",
                           "#F1E8D5","#A6B6C5","#536176","#20232B"].compactMap(ColorValue.parse)

    var body: some View {
        let visible = library.visible
        let showStarters = library.items.count < 9 && !library.favoritesOnly && library.search.isEmpty && library.group.isEmpty
        VStack(spacing: 0) {
            HStack(spacing: 21) {
                tab("Library", favorites: false)
                tab("Favorites", favorites: true)
                Spacer(minLength: 0)
                Menu {
                    Button("Copy as CSS Variables") { library.copy(library.export(json: false)) }
                    Button("Copy as JSON") { library.copy(library.export(json: true)) }
                } label: {
                    Image(systemName: "square.and.arrow.up").iconLabel("Export visible colors")
                }.menuStyle(.borderlessButton).menuIndicator(.hidden).fixedSize().disabled(visible.isEmpty)
            }.padding(.horizontal, 22).frame(height: 68)
            HStack(spacing: 8) {
                Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
                TextField("Find a color", text: $library.search).textFieldStyle(.plain).focused($searching)
                    .onSubmit { if let first = visible.first { select(first.value); searching = false } }
                if !library.search.isEmpty {
                    Button { library.search = "" } label: {
                        Image(systemName: "xmark.circle.fill").foregroundStyle(.secondary)
                    }.buttonStyle(.plain)
                } else {
                    Button("⌘F") { searching = true }.buttonStyle(.plain).keyboardShortcut("f")
                        .font(.system(size: 11, weight: .medium)).foregroundStyle(.secondary)
                }
            }.padding(.horizontal, 12).frame(height: 36)
            .background(.primary.opacity(0.055), in: RoundedRectangle(cornerRadius: 10, style: .continuous))
            .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(.primary.opacity(searching ? 0.28 : 0.04)))
            .padding(.horizontal, 21)
            ScrollViewReader { reader in
                ScrollView {
                    VStack(alignment: .leading, spacing: 0) {
                        if !library.items.isEmpty || !showStarters {
                            HStack {
                                Text(library.group.isEmpty ? (library.favoritesOnly ? "Starred" : "Recent") : library.group)
                                    .lineLimit(1).truncationMode(.middle)
                                Text("\(visible.count)").foregroundStyle(.tertiary).monospacedDigit()
                                Spacer()
                                if !library.groups.isEmpty {
                                    Menu {
                                        Picker("Group", selection: $library.group) {
                                            Text("All groups").tag("")
                                            ForEach(library.groups, id: \.self) { Text($0).tag($0) }
                                        }.pickerStyle(.inline)
                                    } label: {
                                        Image(systemName: "line.3.horizontal.decrease.circle")
                                            .font(.system(size: 15)).accessibilityLabel("Filter by group")
                                    }.menuStyle(.borderlessButton).menuIndicator(.hidden).fixedSize()
                                }
                            }.font(.system(size: 12, weight: .medium)).foregroundStyle(.secondary)
                                .padding(.top, 20).padding(.bottom, 15)
                            grid(visible, saved: true)
                            if visible.isEmpty { empty }
                        }
                        if showStarters {
                            Text("Starter palette").font(.system(size: 12, weight: .medium))
                                .foregroundStyle(.secondary).padding(.top, 23).padding(.bottom, 15)
                            grid(Self.starters.filter { value in !library.items.contains { $0.value == value } }
                                .map { Saved(value: $0) }, saved: false)
                        }
                    }.padding(.horizontal, 22).padding(.bottom, 20)
                }.onChange(of: library.selection) { id in if let id { reader.scrollTo(id) } }
            }
            Divider().opacity(0.6)
            Button(action: extract) {
                HStack(spacing: 9) {
                    Image(systemName: "photo.on.rectangle.angled").font(.system(size: 15))
                    Text("Extract from image").fontWeight(.medium)
                    Spacer()
                    Text("⌘I").foregroundStyle(.secondary).font(.system(size: 12))
                }.padding(.horizontal, 11).frame(height: 36).highlight(10)
            }.buttonStyle(.plain).keyboardShortcut("i").padding(.horizontal, 11).frame(height: 64)
        }
    }

    private func tab(_ title: String, favorites: Bool) -> some View {
        let on = library.favoritesOnly == favorites
        return Button {
            library.favoritesOnly = favorites
            library.search = ""
            library.group = ""
            if let first = library.visible.first { select(first.value) }
        } label: {
            Text(title).font(.system(size: 15, weight: .semibold)).foregroundStyle(.primary.opacity(on ? 1 : 0.48))
                .padding(.vertical, 11).overlay(alignment: .bottom) {
                    if on { Capsule().frame(height: 2) }
                }
        }.buttonStyle(.plain).accessibilityAddTraits(on ? .isSelected : [])
    }

    private func grid(_ colors: [Saved], saved: Bool) -> some View {
        LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 12), count: 4), spacing: 16) {
            ForEach(colors) { entry in
                Tile(entry: entry, active: entry.id == active) { select(entry.value) }
                    .id(entry.id)
                    .contextMenu {
                        Button("Copy \(library.output.shortName)") { library.copy(entry.value.format(library.output)) }
                        Button(entry.favorite ? "Remove from Favorites" : "Add to Favorites") { library.star(entry) }
                        Button("Edit Name & Group…") { edit(entry) }
                        if saved { Button("Delete…", role: .destructive) { remove(entry) } }
                        else { Button("Save Color") { library.record(entry.value) } }
                    }
            }
        }
    }

    private var empty: some View {
        let noStars = library.favoritesOnly && library.search.isEmpty && library.group.isEmpty
        return VStack(spacing: 10) {
            Image(systemName: noStars ? "star" : "magnifyingglass").font(.system(size: 23, weight: .light))
            Text(noStars ? "Star a color to keep it here" : "No colors match this filter")
                .multilineTextAlignment(.center)
        }.foregroundStyle(.secondary).frame(maxWidth: .infinity).padding(.top, 72)
    }
}
