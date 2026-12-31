import SwiftUI

extension NotesModel {
    func shows(_ which: Popup) -> Binding<Bool> {
        Binding(get: { self.popup == which }, set: { if !$0, self.popup == which { self.popup = nil } })
    }

    /// The field is in the popover's own window.
    func focusTagField() {
        DispatchQueue.main.async { [self] in
            guard let field = anchors[.tag] else { return }
            field.window?.makeFirstResponder(field)
        }
    }
}

/// The icon of a notebook, or of the one being named (`notebook` is `nil`).
struct IconPicker: View {
    @EnvironmentObject var model: NotesModel
    let notebook: Int?
    let current: String?

    var body: some View {
        ScrollView {
            LazyVGrid(columns: Array(repeating: GridItem(.fixed(30), spacing: 2), count: 8), spacing: 2) {
                ForEach(NotebookIcons.all, id: \.0) { key, glyph in
                    GlyphButton(glyph: glyph, isOn: key == (current ?? NotebookIcons.defaultKey)) { model.setIcon(key, of: notebook) }
                }
            }
            .padding(10)
        }
        .frame(width: 276, height: 280)
    }
}

struct ColorChoices: View {
    @EnvironmentObject var model: NotesModel
    let current: Int
    let pick: (Int) -> Void

    var body: some View {
        LazyVGrid(columns: Array(repeating: GridItem(.fixed(26), spacing: 4), count: 4), spacing: 4) {
            ForEach(Theme.tagColors.indices, id: \.self) { index in
                Button { pick(index) } label: {
                    Circle().fill(Theme.tagColors[index].ui).frame(width: 16, height: 16).frame(width: 26, height: 26)
                        .overlay(Circle().strokeBorder(index == current ? model.theme.muted.ui : .clear, lineWidth: 1.5).padding(1))
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain).focusable(false)
            }
        }
        .padding(10).frame(width: 136)
    }
}

/// The open note's tags (⌘⇧T): type to find one or make it.
struct TagPicker: View {
    @EnvironmentObject var model: NotesModel
    @State private var query = ""
    @State private var lit = 0

    private enum Pick: Hashable { case tag(Int), new(String) }
    private var picks: [Pick] {
        let name = query.trimmingCharacters(in: .whitespaces), lower = name.lowercased()
        let found = model.tags.filter { lower.isEmpty || $0.name.lowercased().contains(lower) }.map { Pick.tag($0.id) }
        return name.isEmpty || model.tags.contains { $0.name.lowercased() == lower } ? found : found + [.new(name)]
    }

    var body: some View {
        let theme = model.theme, picks = picks
        VStack(spacing: 0) {
            PlainField(text: Binding(get: { query }, set: { query = $0; lit = 0 }), placeholder: model.strings.tagFilterPlaceholder,
                       font: theme.nsFont(theme.size), theme: theme, anchors: model.anchors, key: .tag) { command in
                switch command {
                case #selector(NSResponder.moveUp(_:)): lit = max(lit - 1, 0)
                case #selector(NSResponder.moveDown(_:)): lit = max(min(lit + 1, picks.count - 1), 0)
                case #selector(NSResponder.insertNewline(_:)): if picks.indices.contains(lit) { choose(picks[lit]) }
                case #selector(NSResponder.cancelOperation(_:)): model.popup = nil
                default: return false
                }
                return true
            }
            .padding(.horizontal, 12).frame(height: 36)
            Rectangle().fill(theme.border.ui).frame(height: 1)
            ScrollViewReader { reader in
                ScrollView {
                    VStack(spacing: 0) {
                        ForEach(Array(picks.enumerated()), id: \.element) { index, pick in row(pick, index == lit).id(index) }
                    }
                    .padding(5)
                }
                .frame(height: min(CGFloat(max(picks.count, 1)) * 28 + 10, 234))
                .onChange(of: lit) { reader.scrollTo($0) }
            }
        }
        .frame(width: 220).font(theme.font(theme.size)).foregroundColor(theme.text.ui)
        .onAppear { model.focusTagField() }
    }

    @ViewBuilder private func row(_ pick: Pick, _ isLit: Bool) -> some View {
        HStack(spacing: 8) {
            switch pick {
            case .tag(let id):
                let tag = model.tags.first { $0.id == id }
                Circle().fill(Theme.tagColor(tag?.color ?? 0).ui).frame(width: 10, height: 10)
                Text(tag?.name ?? "").lineLimit(1)
                Spacer(minLength: 0)
                if model.open?.tags.contains(id) == true { Icon(.check, 13, model.theme.accent.ui) }
            case .new(let name):
                Icon(.plus, 12, model.theme.muted.ui)
                Text(model.strings.fill(model.strings.createTag, name)).lineLimit(1)
                Spacer(minLength: 0)
            }
        }
        .padding(.horizontal, 8).frame(height: 28)
        .background(RoundedRectangle(cornerRadius: 5).fill((isLit ? model.theme.lit : .clear).ui))
        .contentShape(Rectangle())
        .onTapGesture { choose(pick) }
    }

    private func choose(_ pick: Pick) {
        switch pick {
        case .tag(let id): model.toggleTag(id)
        case .new(let name): model.tagOpenNote(named: name); query = ""; lit = 0
        }
    }
}
