import SwiftUI

struct Ink: ViewModifier {
    @State private var hovering = false
    var radius: CGFloat
    func body(content: Content) -> some View {
        content.background(.primary.opacity(hovering ? 0.08 : 0),
                           in: RoundedRectangle(cornerRadius: radius, style: .continuous))
            .contentShape(Rectangle()).onHover { hovering = $0 }
    }
}

extension View {
    func highlight(_ radius: CGFloat = 8) -> some View { modifier(Ink(radius: radius)) }
    func smallIcon(_ text: String) -> some View {
        font(.system(size: 12)).foregroundStyle(.secondary).frame(width: 26, height: 26)
            .highlight(6).accessibilityLabel(text).help(text)
    }
}

extension Output {
    var shortName: String { self == .plain ? "HEX (no #)" : rawValue }
}

/// One color of the chart or of the recent colors.
private struct Tile: View {
    let entry: Saved
    let active: Bool
    let select: () -> Void
    @State private var hover = false

    var body: some View {
        Button(action: select) {
            Swatch(value: entry.value).aspectRatio(1, contentMode: .fit)
                .overlay(alignment: .bottomTrailing) {
                    if entry.favorite {
                        Image(systemName: "star.fill").font(.system(size: 8))
                            .foregroundStyle(entry.value.prefersWhiteText ? .white : .black).padding(4)
                    }
                }
                .overlay(RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .strokeBorder(.primary.opacity(active ? 0.9 : hover ? 0.35 : 0), lineWidth: 2).padding(-3))
                .contentShape(Rectangle())
        }.buttonStyle(.plain).onHover { hover = $0 }
        .accessibilityLabel("\(entry.label) \(entry.id)").help("\(entry.label) \(entry.id)")
    }
}

/// A color with its name, for favorites, groups and search results.
private struct NamedRow: View {
    let entry: Saved
    let active: Bool
    let select: () -> Void

    var body: some View {
        Button(action: select) {
            HStack(spacing: 10) {
                Swatch(value: entry.value).frame(width: 26, height: 26)
                Text(entry.label).lineLimit(1)
                if !entry.group.isEmpty {
                    Text(entry.group).foregroundStyle(.secondary).lineLimit(1).truncationMode(.middle)
                }
                Spacer(minLength: 8)
                Text(entry.id).font(.system(size: 12, design: .monospaced)).foregroundStyle(.secondary)
            }
            .font(.system(size: 13)).padding(.horizontal, 8).frame(height: 38)
            .background(.primary.opacity(active ? 0.08 : 0), in: RoundedRectangle(cornerRadius: 8, style: .continuous))
            .highlight()
        }.buttonStyle(.plain)
    }
}

struct SwatchLibrary: View {
    @ObservedObject var library: Library
    let active: String
    let select: (ColorValue) -> Void
    let edit: (Saved) -> Void
    let remove: (Saved) -> Void
    let pick: () -> Void
    @FocusState private var searching: Bool

    var body: some View {
        let visible = library.visible
        let filtered = library.favoritesOnly || !library.search.isEmpty || !library.group.isEmpty
        VStack(spacing: 0) {
            HStack(spacing: 12) {
                HStack(spacing: 0) {
                    tab("Library", favorites: false)
                    tab("Favorites", favorites: true)
                }
                // One block: only its outer corners are round, the tabs meet in a straight edge.
                .background(.primary.opacity(0.06))
                .clipShape(RoundedRectangle(cornerRadius: 7, style: .continuous))
                search(first: visible.first)
                Button(action: pick) { Label("Pick", systemImage: "eyedropper") }
                    .buttonStyle(.borderedProminent).keyboardShortcut("p").help("Pick a color from the screen  ⌘P")
            }.padding(.horizontal, 20).frame(height: 48).background(WindowDragArea())
            ScrollViewReader { reader in
                ScrollView {
                    VStack(alignment: .leading, spacing: 0) {
                        if filtered || !visible.isEmpty {
                            heading(count: visible.count)
                            if visible.isEmpty { empty }
                            else if filtered { list(visible) }
                            else { grid(visible, saved: true) }
                        }
                        if !filtered {
                            Text("Color chart").sectionTitle()
                            grid(StarterPalette.colors.map { value in
                                library.items.first { $0.value == value } ?? Saved(value: value)
                            }, saved: false)
                        }
                    }.padding(.horizontal, 20).padding(.bottom, 16)
                }.onChange(of: library.selection) { id in if let id { reader.scrollTo(id) } }
            }
        }
    }

    private func tab(_ title: String, favorites: Bool) -> some View {
        let on = library.favoritesOnly == favorites
        return Button { show(favorites: favorites) } label: {
            Text(title).font(.system(size: 12, weight: .medium)).foregroundStyle(.primary.opacity(on ? 1 : 0.6))
                .padding(.horizontal, 12).frame(height: 26)
                .background(.primary.opacity(on ? 0.12 : 0)).contentShape(Rectangle())
        }.buttonStyle(.plain).accessibilityAddTraits(on ? .isSelected : [])
    }

    private func show(favorites: Bool) {
        library.favoritesOnly = favorites
        library.search = ""
        library.group = ""
        if let first = library.visible.first { select(first.value) }
    }

    private func search(first: Saved?) -> some View {
        HStack(spacing: 6) {
            Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
            TextField("Search", text: $library.search).textFieldStyle(.plain).focused($searching)
                .onSubmit { if let first { select(first.value); searching = false } }
            if !library.search.isEmpty {
                Button { library.search = "" } label: { Image(systemName: "xmark.circle.fill").foregroundStyle(.secondary) }
                    .buttonStyle(.plain).accessibilityLabel("Clear search")
            }
        }
        .font(.system(size: 12)).padding(.horizontal, 8).frame(height: 26)
        .background(.primary.opacity(0.06), in: RoundedRectangle(cornerRadius: 7, style: .continuous))
        .background {
            Button("") { searching = true }.keyboardShortcut("f").opacity(0).accessibilityHidden(true)
        }
        .help("Search by code, name or group  ⌘F")
    }

    private func heading(count: Int) -> some View {
        HStack(spacing: 2) {
            Text(library.group.isEmpty ? (library.favoritesOnly ? "Favorites" : filteredTitle) : library.group)
                .lineLimit(1).truncationMode(.middle).sectionTitle()
            Spacer()
            if !library.groups.isEmpty {
                Menu {
                    Picker("Group", selection: $library.group) {
                        Text("All Groups").tag("")
                        ForEach(library.groups, id: \.self) { Text($0).tag($0) }
                    }.pickerStyle(.inline)
                } label: { Image(systemName: "folder").smallIcon("Filter by group") }
                    .menuStyle(.button).buttonStyle(.plain).menuIndicator(.hidden).fixedSize()
            }
            Menu {
                Button("Copy as CSS Variables") { library.copy(library.export(json: false)) }
                Button("Copy as JSON") { library.copy(library.export(json: true)) }
            } label: { Image(systemName: "square.and.arrow.up").smallIcon("Export these colors") }
                .menuStyle(.button).buttonStyle(.plain).menuIndicator(.hidden).fixedSize().disabled(count == 0)
        }
    }

    private var filteredTitle: String { library.search.isEmpty ? "Recent" : "Results" }

    private func grid(_ colors: [Saved], saved: Bool) -> some View {
        LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 6), count: StarterPalette.columns), spacing: 6) {
            ForEach(colors) { entry in
                Tile(entry: entry, active: entry.id == active) { select(entry.value) }
                    .contextMenu { menu(entry, saved: saved) }
            }
        }
    }

    private func list(_ colors: [Saved]) -> some View {
        LazyVStack(spacing: 0) {
            ForEach(colors) { entry in
                NamedRow(entry: entry, active: entry.id == active) { select(entry.value) }
                    .contextMenu { menu(entry, saved: true) }
            }
        }.padding(.horizontal, -8)
    }

    @ViewBuilder private func menu(_ entry: Saved, saved: Bool) -> some View {
        Button("Copy \(library.output.shortName)") { library.copy(entry.value.format(library.output)) }
        Button(entry.favorite ? "Remove from Favorites" : "Add to Favorites") { library.star(entry) }
        Button("Edit Name & Group…") { edit(entry) }
        if saved { Button("Delete…", role: .destructive) { remove(entry) } }
        else { Button("Save Color") { library.record(entry.value) } }
    }

    private var empty: some View {
        let noStars = library.favoritesOnly && library.search.isEmpty && library.group.isEmpty
        return Text(noStars ? "Star a color to keep it here." : "No colors match.")
            .font(.system(size: 13)).foregroundStyle(.secondary)
            .frame(maxWidth: .infinity).padding(.top, 72)
    }
}

private extension View {
    func sectionTitle() -> some View {
        font(.system(size: 12, weight: .medium)).foregroundStyle(.secondary).frame(height: 40)
    }
}
