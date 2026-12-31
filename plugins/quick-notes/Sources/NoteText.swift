import Foundation

extension Note {
    /// What the list shows of the text, without a first line that only says the title again.
    var excerpt: String? {
        guard let preview else { return nil }
        let title = title.trimmingCharacters(in: .whitespaces)
        guard !title.isEmpty, preview.hasPrefix(title),
              let first = body.split(whereSeparator: \.isNewline).first(where: { !$0.allSatisfy(\.isWhitespace) }),
              first.drop(while: { $0 == "#" || $0.isWhitespace }).trimmingCharacters(in: .whitespaces) == title else { return preview }
        let rest = preview.dropFirst(title.count).trimmingCharacters(in: .whitespaces)
        return rest.isEmpty ? nil : rest
    }

    /// Words of the text; Markdown's own marks are none.
    var words: Int {
        var count = 0, isIn = false
        for byte in body.utf8 {
            switch byte {
            case 9...13, 32: isIn = false
            case 48...57, 65...90, 97...122, 128...: if !isIn { isIn = true; count += 1 }
            default: break
            }
        }
        return count
    }
}
