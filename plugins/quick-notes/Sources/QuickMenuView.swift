import SwiftUI

/// The menu under the caret (see `QuickMenu`), over the window's other views.
struct QuickMenuView: View {
    @EnvironmentObject var model: NotesModel
    @ObservedObject var menu: QuickMenu

    var body: some View {
        GeometryReader { space in
            if menu.isOpen, model.mode.showsText {
                let width: CGFloat = menu.source == "word" ? 240 : 300, height = min(contentHeight, 320) + 10
                let fitsBelow = menu.place.maxY + 4 + height <= space.size.height - 8 || menu.place.minY < height + 8
                list.frame(width: width, height: height)
                    .background(RoundedRectangle(cornerRadius: 9).fill(model.theme.solidPanel.ui))
                    .overlay(RoundedRectangle(cornerRadius: 9).strokeBorder(model.theme.border.ui))
                    .shadow(color: .black.opacity(0.25), radius: 14, y: 6)
                    .offset(x: max(8, min(menu.place.minX, space.size.width - width - 8)),
                            y: fitsBelow ? menu.place.maxY + 4 : menu.place.minY - 4 - height)
            }
        }
        .font(model.theme.font(model.theme.size)).foregroundColor(model.theme.text.ui)
    }

    private func startsSection(_ index: Int) -> Bool {
        menu.rows[index].section != nil && (index == 0 || menu.rows[index - 1].section != menu.rows[index].section)
    }
    private var contentHeight: CGFloat {
        menu.rows.indices.reduce(0) { $0 + 28 + (startsSection($1) ? 28 : 0) }
    }

    private var list: some View {
        ScrollViewReader { reader in
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(menu.rows.indices, id: \.self) { index in
                        if startsSection(index), let section = menu.rows[index].section {
                            Text(model.strings.quickInsertSections[section]).font(model.theme.font(model.theme.small, .semibold))
                                .foregroundColor(model.theme.muted.ui).padding(.horizontal, 8).frame(height: 28)
                        }
                        row(menu.rows[index], index == menu.lit).id(index).onTapGesture { menu.pick(index) }
                    }
                }
                .padding(5)
            }
            .onChange(of: menu.lit) { reader.scrollTo($0) }
        }
    }

    private func row(_ row: QuickMenu.Row, _ isLit: Bool) -> some View {
        let isCode = row.kind != nil || row.attribute != nil
        return HStack(spacing: 10) {
            mark(row).frame(width: 18)
            Text(name(row)).font(isCode ? .custom("Menlo", size: model.theme.small) : model.theme.font(model.theme.size)).lineLimit(1)
            Spacer(minLength: 0)
            Text(hint(row)).font(model.theme.font(model.theme.small)).foregroundColor(model.theme.muted.ui).lineLimit(1)
        }
        .padding(.horizontal, 8).frame(height: 28)
        .background(RoundedRectangle(cornerRadius: 5).fill((isLit ? model.theme.lit : .clear).ui))
        .contentShape(Rectangle())
    }

    @ViewBuilder private func mark(_ row: QuickMenu.Row) -> some View {
        if let kind = row.kind {
            // Keyword, type, constant, function, name, framework: a letter in its colour in code.
            let letter = ["k", "T", "c", "ƒ", "x", "◆"][kind], color = model.theme.tokenColor([0, 1, 6, 2, 7, 8][kind])
            Text(letter).font(.custom("Menlo-Bold", size: 11)).foregroundColor(color.ui).frame(width: 16, height: 16)
                .background(RoundedRectangle(cornerRadius: 3).fill(color.faded(0.18).ui))
        } else if let alert = row.alert { Icon(Glyph.alerts[alert], 16, model.theme.alertColor(alert).ui) }
        else if row.diagram != nil { Icon(Glyph.inserts[19], 16, model.theme.accent.ui) }
        else if row.note != nil { Icon(.document, 16, model.theme.muted.ui) }
        else if let plain = row.plain { Icon(Glyph.inserts[plain], 16, model.theme.accent.ui) }
        else { Icon(Glyph.code, 16, (row.name == nil ? model.theme.muted : model.theme.accent).ui) }
    }

    private func name(_ row: QuickMenu.Row) -> String {
        row.name ?? row.diagram.map { model.strings.diagramNames[$0] } ?? row.alert.map { model.strings.alertTitles[$0] } ?? row.plain.map { model.strings.quickInsertNames[$0] } ?? model.strings.plainTextBlock
    }
    private func hint(_ row: QuickMenu.Row) -> String {
        row.hint ?? row.attribute.map { model.strings.fenceAttributeHints[$0] }
            ?? row.kind.flatMap { model.strings.completionKinds.indices.contains($0) ? model.strings.completionKinds[$0] : nil } ?? ""
    }
}
