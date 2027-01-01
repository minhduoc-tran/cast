import SwiftUI

/// The window's line icons: 24×24 strokes, mostly Lucide's (https://lucide.dev, ISC) as drawn by
/// Rust/UI (https://rust-ui.com/icons, MIT). Kept as the few hundred bytes of SVG each one is.
struct Glyph: Hashable {
    let body: String
    init(_ body: String) { self.body = body }

    @MainActor private static var drawn: [Glyph: NSImage] = [:]

    /// A template image; it takes the colour it is drawn with.
    @MainActor var image: NSImage {
        if let image = Self.drawn[self] { return image }
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" "
            + "stroke=\"black\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\(body)</svg>"
        let image = NSImage(data: Data(svg.utf8)) ?? NSImage()
        image.isTemplate = true
        Self.drawn[self] = image
        return image
    }

    /// The icon in one colour at `size`, for menus and text.
    @MainActor func image(_ size: CGFloat, _ color: NSColor) -> NSImage {
        let source = image
        return NSImage(size: NSSize(width: size, height: size), flipped: false) { rect in
            source.draw(in: rect)
            color.set()
            rect.fill(using: .sourceAtop)
            return true
        }
    }
}

struct Icon: View {
    let glyph: Glyph
    let size: CGFloat
    let color: Color
    init(_ glyph: Glyph, _ size: CGFloat, _ color: Color) { self.glyph = glyph; self.size = size; self.color = color }
    var body: some View {
        Image(nsImage: glyph.image).resizable().renderingMode(.template).foregroundColor(color).frame(width: size, height: size)
    }
}

extension Glyph {
    static let addColumn = Glyph(#"<rect x="3" y="3" width="7" height="18" rx="1.5"/><path d="M18 8v8M14 12h8"/>"#)
    static let addRow = Glyph(#"<rect x="3" y="3" width="18" height="7" rx="1.5"/><path d="M12 14v8M8 18h8"/>"#)
    static let alignCenter = Glyph(#"<path d="M21 6H3M17 12H7M19 18H5"/>"#)
    static let alignLeft = Glyph(#"<path d="M21 6H3M15 12H3M17 18H3"/>"#)
    static let alignRight = Glyph(#"<path d="M21 6H3M21 12H9M21 18H7"/>"#)
    static let copy = Glyph(#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#)
    static let deleteColumn = Glyph(#"<rect x="3" y="3" width="7" height="18" rx="1.5"/><path d="m15 9 6 6M21 9l-6 6"/>"#)
    static let deleteRow = Glyph(#"<rect x="3" y="3" width="18" height="7" rx="1.5"/><path d="m9 15 6 6M15 15l-6 6"/>"#)
    static let active = Glyph(#"<path d="M7 4l13 8-13 8z"/>"#)
    static let allNotes = Glyph(#"<rect x="6" y="3" width="13" height="15" rx="2"/><path d="M3 7v11a3 3 0 0 0 3 3h10"/>"#)
    static let arrowLeft = Glyph(#"<path d="M19 12H5M11 6l-6 6 6 6"/>"#)
    static let arrowRight = Glyph(#"<path d="M5 12h14M13 6l6 6-6 6"/>"#)
    static let arrowUp = Glyph(#"<path d="M12 19V5M6 11l6-6 6 6"/>"#)
    static let check = Glyph(#"<path d="M20 6 9 17l-5-5"/>"#)
    static let chevronDown = Glyph(#"<path d="M6 9l6 6 6-6"/>"#)
    static let chevronRight = Glyph(#"<path d="M9 6l6 6-6 6"/>"#)
    static let chevronUp = Glyph(#"<path d="M6 15l6-6 6 6"/>"#)
    static let close = Glyph(#"<path d="M6 6l12 12M18 6L6 18"/>"#)
    static let collapse = Glyph(#"<path d="M4 14h6v6M20 10h-6V4M14 10l7-7M3 21l7-7"/>"#)
    static let completed = Glyph(#"<path d="M5 12l5 5 9-10"/>"#)
    static let compose = Glyph(#"<path d="M12 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-6M17.5 3.5a2.1 2.1 0 0 1 3 3L12 15l-4 1 1-4z"/>"#)
    static let document = Glyph(#"<path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8zM14 3v5h5"/>"#)
    static let expand = Glyph(#"<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>"#)
    static let eye = Glyph(#"<path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7z"/><circle cx="12" cy="12" r="3"/>"#)
    static let file = Glyph(#"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/>"#)
    static let inbox = Glyph(#"<path d="M3 13l3-8h12l3 8v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM3 13h5l1 3h6l1-3h5"/>"#)
    static let notebook = Glyph(#"<path d="M5 4a2 2 0 0 1 2-2h12v18H7a2 2 0 0 0-2 2zM5 4v18M9 7h6"/>"#)
    static let noStatus = Glyph(#"<circle cx="12" cy="12" r="8"/>"#)
    static let onHold = Glyph(#"<path d="M8 5v14M16 5v14"/>"#)
    static let pencil = Glyph(#"<path d="M4 20l1-5L16 4l4 4L9 19zM14 6l4 4"/>"#)
    static let pin = Glyph(#"<path d="M9 3h6l-1 6 3 3v2H7v-2l3-3zM12 14v7"/>"#)
    static let plus = Glyph(#"<path d="M12 5v14M5 12h14"/>"#)
    static let replace = Glyph(#"<path d="M16 3l4 4-4 4M20 7H4M8 21l-4-4 4-4M4 17h16"/>"#)
    static let restore = Glyph(#"<path d="M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5"/>"#)
    static let search = Glyph(#"<circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/>"#)
    static let sidebar = Glyph(#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/>"#)
    static let splitView = Glyph(#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M12 5v14"/>"#)
    static let tag = Glyph(#"<path d="M3 4h9l9 9-8 8-9-9z"/><path d="M7.5 8.5h.01"/>"#)
    static let trash = Glyph(#"<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1l1-13M9 7V4h6v3"/>"#)

    /// A status's: none, then the four built-in ones.
    static func status(_ id: Int) -> Glyph {
        let marks = [noStatus, active, onHold, completed, close]
        return marks.indices.contains(id) ? marks[id] : noStatus
    }

    /// Note, tip, important, warning, caution.
    static let alerts = [
        Glyph(#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4M12 8h.01"/>"#),
        Glyph(#"<path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5M9 18h6M10 22h4"/>"#),
        Glyph(#"<path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2zM12 7v2M12 13h.01"/>"#),
        Glyph(#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4M12 17h.01"/>"#),
        Glyph(#"<path d="M12 16h.01M12 8v4M15.312 2a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586l-4.688-4.688A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2z"/>"#),
    ]

    /// The "/" menu's entries, in the order of `quickInsertNames`.
    static let inserts = [
        Glyph(#"<path d="M3 6v12M11 6v12M3 12h8M16 10l3-2v10"/>"#), // heading1
        Glyph(#"<path d="M3 6v12M11 6v12M3 12h8M15 10a2.5 2.5 0 0 1 5 0c0 3-5 5-5 8h5"/>"#), // heading2
        Glyph(#"<path d="M3 6v12M11 6v12M3 12h8M15 8h5l-3 4a3 3 0 1 1-2.5 4.5"/>"#), // heading3
        Glyph(#"<path d="M3 6v12M11 6v12M3 12h8M15 8v6h5M19 8v10"/>"#), // heading4
        Glyph(#"<path d="M9 6h12M9 12h12M9 18h12M4 6h.01M4 12h.01M4 18h.01"/>"#), // bullet
        Glyph(#"<path d="M10 6h11M10 12h11M10 18h11M4 5l2-1v6M3.5 15h3l-3 4h3"/>"#), // numbered
        Glyph(#"<rect x="4" y="4" width="16" height="16" rx="3"/><path d="M8 12l3 3 5-6"/>"#), // todo
        Glyph(#"<path d="M4 18v-5a5 5 0 0 1 4-5M4 13h4v5H4zM14 18v-5a5 5 0 0 1 4-5M14 13h4v5h-4z"/>"#), // quote
        Glyph(#"<path d="M3 12h18M7 6h10M7 18h10"/>"#), // divider
        Glyph(#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 10h18M3 15h18M10 4v16"/>"#), // table
        Glyph(#"<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>"#), // link
        document,
        Glyph(#"<rect x="3" y="3" width="18" height="18" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>"#), // image
        Glyph(#"<path d="M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8"/>"#), // bold
        Glyph(#"<path d="M19 4h-9M14 20H5M15 4 9 20"/>"#), // italic
        Glyph(#"<path d="M16 4H9a3 3 0 0 0-2.83 4M14 12a4 4 0 0 1 0 8H6M4 12h16"/>"#), // strike
        Glyph(#"<path d="m16 18 6-6-6-6M8 6l-6 6 6 6"/>"#), // inline code
        Glyph(#"<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>"#), // date
        Glyph(#"<path d="M8 7l-5 5 5 5M16 7l5 5-5 5M14 5l-4 14"/>"#), // code
        Glyph(#"<rect x="9" y="3" width="6" height="5" rx="1"/><rect x="2" y="16" width="6" height="5" rx="1"/><rect x="16" y="16" width="6" height="5" rx="1"/><path d="M12 8v3M12 11l-7 5M12 11l7 5"/>"#), // mermaid
    ]
    static let code = inserts[18]
}
