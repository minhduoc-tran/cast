import SwiftUI

/// Find, and replace under it: plain lines over the text, no box.
struct FindBar: View {
    @EnvironmentObject var model: NotesModel
    @ObservedObject var find: FindModel

    var body: some View {
        if find.isOpen, model.mode.showsText {
            let theme = model.theme, strings = model.strings
            VStack(spacing: 0) {
                line
                HStack(spacing: 8) {
                    Icon(.search, 14, theme.muted.ui)
                    field($find.query, strings.findPlaceholder, .find) { find.step(back: NSEvent.modifierFlags.contains(.shift)) }
                    if !find.query.isEmpty {
                        Text("\(find.current.map { $0 + 1 } ?? 0)/\(find.matches.count)").font(theme.font(theme.small)).monospacedDigit()
                            .foregroundColor((find.matches.isEmpty ? theme.danger : theme.muted).ui)
                    }
                    HStack(spacing: 0) {
                        GlyphButton(glyph: .chevronUp, size: 14, padding: 5, tip: strings.findPrevious + " ⌘⇧G") { find.step(back: true) }
                        GlyphButton(glyph: .chevronDown, size: 14, padding: 5, tip: strings.findNext + " ⌘G") { find.step() }
                        GlyphButton(glyph: .replace, size: 14, padding: 5, isOn: find.replacing, tip: strings.replaceOne + " ⌥⌘F") { find.toggleReplace() }
                        GlyphButton(glyph: .close, size: 14, padding: 5, tip: strings.closeFind + " Esc") { find.close() }
                    }
                }
                .frame(height: 36)
                if find.replacing {
                    HStack(spacing: 8) {
                        Color.clear.frame(width: 14, height: 14)
                        field($find.replacement, strings.replacePlaceholder, .replace) { find.replaceOne() }
                        action(strings.replaceOne) { find.replaceOne() }
                        action(strings.replaceAll) { find.replaceAll() }
                    }
                    .frame(height: 36)
                }
                line
            }
            .padding(.horizontal, 32).padding(.bottom, 4)
        }
    }

    private var line: some View { Rectangle().fill(model.theme.border.ui).frame(height: 1) }

    private func action(_ title: String, _ run: @escaping () -> Void) -> some View {
        FlatButton(action: run) { Text(title).font(model.theme.font(model.theme.small)).foregroundColor(model.theme.accent.ui) }
            .disabled(find.matches.isEmpty).opacity(find.matches.isEmpty ? 0.4 : 1)
    }

    private func field(_ text: Binding<String>, _ placeholder: String, _ key: Anchors.Key, _ enter: @escaping () -> Void) -> some View {
        PlainField(text: text, placeholder: placeholder, font: model.theme.nsFont(model.theme.size), theme: model.theme, anchors: model.anchors, key: key) { command in
            switch command {
            case #selector(NSResponder.insertNewline(_:)): enter()
            case #selector(NSResponder.insertTab(_:)), #selector(NSResponder.insertBacktab(_:)):
                guard find.replacing else { find.toggleReplace(); return true }
                model.focusSoon(key == .find ? .replace : .find)
            case #selector(NSResponder.cancelOperation(_:)): find.close()
            default: return false
            }
            return true
        }
    }
}
