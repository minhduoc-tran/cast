import AppKit

/// What can be done to the selected text: the bar over it, the Format menu and a table's menu all
/// take their names, icons and keys from here. The raw values are the core's names.
enum FormatCommand: String, CaseIterable {
    case bold, italic, strike, code, link
    case heading1, heading2, heading3, bullet, numbered, todo, quote
    case left, center, right
    case rowAbove, rowBelow, columnBefore, columnAfter, deleteRow, deleteColumn

    static let words: [Self] = [.bold, .italic, .strike, .code, .link]
    static let headings: [Self] = [.heading1, .heading2, .heading3]
    static let lists: [Self] = [.bullet, .numbered, .todo, .quote]
    static let aligns: [Self] = [.left, .center, .right]
    static let cells: [Self] = [.rowAbove, .rowBelow, .columnBefore, .columnAfter, .deleteRow, .deleteColumn]

    private static func special(_ key: Int) -> String { String(UnicodeScalar(UInt32(key))!) }

    /// The headings and lists are numbered as they stand in the bar.
    var key: (String, NSEvent.ModifierFlags) {
        switch self {
        case .bold: return ("b", .command)
        case .italic: return ("i", .command)
        case .strike: return ("x", [.command, .shift])
        case .code: return ("c", [.command, .shift])
        case .link: return ("k", .command)
        case .heading1: return ("1", [.command, .option])
        case .heading2: return ("2", [.command, .option])
        case .heading3: return ("3", [.command, .option])
        case .bullet: return ("4", [.command, .option])
        case .numbered: return ("5", [.command, .option])
        case .todo: return ("6", [.command, .option])
        case .quote: return ("7", [.command, .option])
        case .left: return ("l", [.command, .option])
        case .center: return ("e", [.command, .option])
        case .right: return ("r", [.command, .option])
        case .rowAbove: return (Self.special(NSUpArrowFunctionKey), [.command, .control])
        case .rowBelow: return (Self.special(NSDownArrowFunctionKey), [.command, .control])
        case .columnBefore: return (Self.special(NSLeftArrowFunctionKey), [.command, .control])
        case .columnAfter: return (Self.special(NSRightArrowFunctionKey), [.command, .control])
        case .deleteRow: return ("\u{8}", [.command, .control])
        case .deleteColumn: return ("\u{8}", [.command, .control, .shift])
        }
    }

    /// The key as a tooltip writes it: `⌘⇧X`.
    var keyLabel: String {
        let (key, modifiers) = key
        let marks: [(NSEvent.ModifierFlags, String)] = [(.control, "⌃"), (.option, "⌥"), (.command, "⌘"), (.shift, "⇧")]
        let names = [Self.special(NSUpArrowFunctionKey): "↑", Self.special(NSDownArrowFunctionKey): "↓",
                     Self.special(NSLeftArrowFunctionKey): "←", Self.special(NSRightArrowFunctionKey): "→", "\u{8}": "⌫"]
        return marks.filter { modifiers.contains($0.0) }.map(\.1).joined() + (names[key] ?? key.uppercased())
    }

    func title(_ strings: Strings) -> String {
        let names = strings.quickInsertNames
        switch self {
        case .bold: return names[13]
        case .italic: return names[14]
        case .strike: return names[15]
        case .code: return names[16]
        case .link: return names[10]
        case .heading1: return names[0]
        case .heading2: return names[1]
        case .heading3: return names[2]
        case .bullet: return names[4]
        case .numbered: return names[5]
        case .todo: return names[6]
        case .quote: return names[7]
        case .left: return strings.alignLeft
        case .center: return strings.alignCenter
        case .right: return strings.alignRight
        case .rowAbove: return strings.addRowAbove
        case .rowBelow: return strings.addRow
        case .columnBefore: return strings.addColumnBefore
        case .columnAfter: return strings.addColumn
        case .deleteRow: return strings.deleteRow
        case .deleteColumn: return strings.deleteColumn
        }
    }
    func tip(_ strings: Strings) -> String { title(strings) + " " + keyLabel }

    var glyph: Glyph {
        switch self {
        case .bold: return Glyph.inserts[13]
        case .italic: return Glyph.inserts[14]
        case .strike: return Glyph.inserts[15]
        case .code: return Glyph.inserts[16]
        case .link: return Glyph.inserts[10]
        case .heading1: return Glyph.inserts[0]
        case .heading2: return Glyph.inserts[1]
        case .heading3: return Glyph.inserts[2]
        case .bullet: return Glyph.inserts[4]
        case .numbered: return Glyph.inserts[5]
        case .todo: return Glyph.inserts[6]
        case .quote: return Glyph.inserts[7]
        case .left: return .alignLeft
        case .center: return .alignCenter
        case .right: return .alignRight
        case .rowAbove, .rowBelow: return .addRow
        case .columnBefore, .columnAfter: return .addColumn
        case .deleteRow: return .deleteRow
        case .deleteColumn: return .deleteColumn
        }
    }

    /// Whether the table the caret is in can have it.
    func isPossible(in table: FormatBar.State.Table) -> Bool {
        switch self {
        case .rowAbove, .deleteRow: return table.body
        case .deleteColumn: return table.columns > 1
        default: return true
        }
    }
}

extension EditorController {
    /// `false`: it cannot be done where the selection is.
    @discardableResult func format(_ command: FormatCommand) -> Bool {
        if command == .link { return key("link") }
        if FormatCommand.words.contains(command) { return key("format", ["format": command.rawValue]) }
        if (FormatCommand.headings + FormatCommand.lists).contains(command) { return key("line", ["format": command.rawValue]) }
        return key("table", ["do": command.rawValue])
    }
}
