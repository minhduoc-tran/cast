import AppKit

/// Turns a note's blocks into the text the preview shows.
@MainActor
struct PreviewBuilder {
    let theme: Theme
    let strings: Strings
    let library: URL
    let diagrams: Diagrams
    private let out = NSMutableAttributedString()

    init(_ model: NotesModel, _ diagrams: Diagrams) {
        (theme, strings, library, self.diagrams) = (model.theme, model.strings, model.folder, diagrams)
    }

    /// Where a block is: inside which panels, how far in, how deep in lists.
    private struct Place {
        var panels: [NSTextBlock] = []
        var indent: CGFloat = 0
        var depth = 0
        var color: NSColor
        /// The space after its paragraphs.
        var gap: CGFloat
        /// What starts the next paragraph: a list item's bullet, number or checkbox.
        var struck = false
    }

    func build(_ blocks: [PreviewBlock]) -> NSAttributedString {
        add(blocks, Place(color: theme.text, gap: theme.size * 0.8))
        if blocks.isEmpty { out.append(NSAttributedString(string: strings.previewEmpty, attributes: [.font: theme.nsFont(theme.size), .foregroundColor: theme.muted])) }
        return out
    }

    private func add(_ blocks: [PreviewBlock], _ place: Place, lead: NSAttributedString? = nil) {
        var lead = lead
        for block in blocks {
            // A list item that starts with something else than text keeps its mark on a line of its own.
            if let mark = lead, block.type != .paragraph {
                paragraph(NSMutableAttributedString(attributedString: mark), place, lead: true)
                lead = nil
            }
            add(block, place, lead)
            lead = nil
        }
        if let lead { paragraph(NSMutableAttributedString(attributedString: lead), place, lead: true) }
    }

    private func add(_ block: PreviewBlock, _ place: Place, _ lead: NSAttributedString?) {
        switch block.type {
        case .paragraph: text(block.spans ?? [], place, lead)
        case .heading: heading(block, place)
        case .list: list(block, place)
        case .code: code(block.text ?? "", block, place)
        case .diagram: diagram(block.text ?? "", place)
        case .quote:
            var inner = place
            inner.panels.append(edge(theme.accent, place))
            inner.indent = 0
            inner.color = theme.muted
            inner.gap = theme.size * 0.5
            add(block.blocks ?? [], inner)
            space(place.gap)
        case .alert: alert(block, place)
        case .table: table(block, place)
        case .rule: cell(RuleCell(theme.border), place)
        }
    }

    // MARK: Text

    private func style(_ place: Place, lead: Bool = false, size: CGFloat? = nil) -> NSMutableParagraphStyle {
        let style = NSMutableParagraphStyle()
        style.textBlocks = place.panels
        style.lineSpacing = (size ?? theme.size) * 0.38
        style.paragraphSpacing = place.gap
        style.headIndent = place.indent
        style.firstLineHeadIndent = lead ? place.indent - 22 : place.indent
        style.tabStops = [NSTextTab(textAlignment: .left, location: place.indent)]
        return style
    }

    private func paragraph(_ text: NSMutableAttributedString, _ place: Place, lead: Bool = false, size: CGFloat? = nil, align: NSTextAlignment = .natural) {
        let style = style(place, lead: lead, size: size)
        style.alignment = align
        text.append(NSAttributedString(string: "\n", attributes: [.font: theme.nsFont(size ?? theme.size)]))
        text.addAttribute(.paragraphStyle, value: style, range: NSRange(location: 0, length: text.length))
        out.append(text)
    }

    /// The last paragraph of a panel ends with the space the block itself wants after it.
    private func space(_ gap: CGFloat) {
        guard out.length > 0, let style = (out.attribute(.paragraphStyle, at: out.length - 1, effectiveRange: nil) as? NSParagraphStyle)?.mutableCopy() as? NSMutableParagraphStyle else { return }
        style.paragraphSpacing = 0
        let last = (out.string as NSString).paragraphRange(for: NSRange(location: out.length - 1, length: 0))
        out.addAttribute(.paragraphStyle, value: style, range: last)
        gapLine(gap)
    }
    private func gapLine(_ height: CGFloat) {
        let style = NSMutableParagraphStyle()
        style.minimumLineHeight = height
        style.maximumLineHeight = height
        out.append(NSAttributedString(string: "\n", attributes: [.font: NSFont.systemFont(ofSize: 1), .paragraphStyle: style]))
    }

    private func text(_ spans: [PreviewBlock.Span], _ place: Place, _ lead: NSAttributedString? = nil) {
        var line = NSMutableAttributedString(), lead = lead
        func flush() {
            guard line.length > 0 || lead != nil else { return }
            if let mark = lead { line.insert(mark, at: 0) }
            paragraph(line, place, lead: lead != nil)
            (line, lead) = (NSMutableAttributedString(), nil)
        }
        for span in spans {
            if span.style & 16 != 0, let link = span.link, let file = NoteImages.file(link, in: library), let picture = Pictures.load(file) {
                flush()
                cell(PictureCell(picture), place)
            } else { line.append(inline(span, place)) }
        }
        flush()
    }

    private func inline(_ span: PreviewBlock.Span, _ place: Place, size: CGFloat? = nil, bold: Bool = false) -> NSAttributedString {
        let isStruck = span.style & 4 != 0 || place.struck, isCode = span.style & 8 != 0
        var attributes: [NSAttributedString.Key: Any] = [
            .font: theme.nsFont(size ?? theme.size, bold: bold || span.style & 1 != 0, italic: span.style & 2 != 0),
            .foregroundColor: isCode || span.link != nil ? theme.accent : isStruck ? theme.muted : span.style & 1 != 0 ? theme.danger : place.color,
        ]
        if isStruck { attributes[.strikethroughStyle] = NSUnderlineStyle.single.rawValue; attributes[.strikethroughColor] = theme.muted }
        if isCode { attributes[.backgroundColor] = codeColor }
        if let link = span.link {
            attributes[.underlineStyle] = NSUnderlineStyle.single.rawValue
            if span.note != nil || Self.opens(link), let url = Self.url(link) { attributes[.link] = url }
        }
        return NSAttributedString(string: span.text, attributes: attributes)
    }

    /// macOS 13 takes no letters like "ế" in an address unless they are escaped.
    static func url(_ link: String) -> URL? {
        let link = link.trimmingCharacters(in: .whitespaces)
        let allowed = CharacterSet.urlFragmentAllowed.union(CharacterSet(charactersIn: "#%[]"))
        return URL(string: link) ?? link.addingPercentEncoding(withAllowedCharacters: allowed).flatMap { URL(string: $0) }
    }

    static func opens(_ link: String) -> Bool {
        let link = link.trimmingCharacters(in: .whitespaces).lowercased()
        return ["http://", "https://", "mailto:"].contains { link.hasPrefix($0) }
    }

    private var codeColor: NSColor { Self.codeColor(theme) }
    static func codeColor(_ theme: Theme) -> NSColor { theme.shade(0.06) }

    private func heading(_ block: PreviewBlock, _ place: Place) {
        let level = block.level ?? 1, scale: [CGFloat] = [1.8, 1.8, 1.5, 1.25, 1.1]
        let size = theme.size * (scale.indices.contains(level) ? scale[level] : 1)
        var inner = place
        if level <= 2 {
            let block = PanelBlock()
            block.look = .underline(theme.border)
            block.setWidth(6, type: .absoluteValueType, for: .padding, edge: .maxY)
            block.setContentWidth(100, type: .percentageValueType)
            inner.panels.append(block)
            inner.gap = 0
        }
        let line = NSMutableAttributedString()
        for span in block.spans ?? [] { line.append(inline(span, place, size: size, bold: true)) }
        if out.length > 0 { gapLine(theme.size * 0.4) }
        paragraph(line, inner, size: size)
        if level <= 2 { gapLine(place.gap) }
    }

    // MARK: Lists

    private func list(_ block: PreviewBlock, _ place: Place) {
        let items = block.items ?? []
        for (index, item) in items.enumerated() {
            var inner = place
            inner.indent += 22
            inner.depth += 1
            inner.gap = theme.size * 0.3
            inner.struck = item.task?.checked == true
            let mark = NSMutableAttributedString()
            if let task = item.task {
                let box = NSTextAttachment()
                box.attachmentCell = CheckboxCell(task.checked, side: theme.size, accent: theme.accent, tick: theme.solidPanel)
                mark.append(NSAttributedString(attachment: box))
                mark.addAttributes([.castTask: task.at, .font: theme.nsFont(theme.size)], range: NSRange(location: 0, length: 1))
            } else {
                let text = block.start.map { "\($0 + index)." } ?? (place.depth % 2 == 0 ? "•" : "◦")
                mark.append(NSAttributedString(string: text, attributes: [.font: theme.nsFont(theme.size), .foregroundColor: theme.muted]))
            }
            mark.append(NSAttributedString(string: "\t", attributes: [.font: theme.nsFont(theme.size)]))
            add(item.blocks, inner, lead: mark)
        }
        if place.depth == 0 { gapLine(max(1, place.gap - theme.size * 0.3)) }
    }

    // MARK: Panels

    private func edge(_ color: NSColor, _ place: Place) -> PanelBlock {
        let block = PanelBlock()
        block.look = .edge(color)
        block.setWidth(16, type: .absoluteValueType, for: .padding, edge: .minX)
        block.setWidth(2, type: .absoluteValueType, for: .padding, edge: .minY)
        block.setWidth(2, type: .absoluteValueType, for: .padding, edge: .maxY)
        block.setWidth(place.indent, type: .absoluteValueType, for: .margin, edge: .minX)
        block.setContentWidth(100, type: .percentageValueType)
        return block
    }

    private func alert(_ block: PreviewBlock, _ place: Place) {
        let kind = block.kind ?? 0, color = theme.alertColor(kind)
        var inner = place
        inner.panels.append(edge(color, place))
        inner.indent = 0
        inner.gap = theme.size * 0.5
        let icon = NSTextAttachment()
        icon.image = Glyph.alerts[kind].image(16, color)
        icon.bounds = NSRect(x: 0, y: -3, width: 16, height: 16)
        let title = NSMutableAttributedString(attachment: icon)
        title.append(NSAttributedString(string: "  " + strings.alertTitles[kind], attributes: [.font: theme.nsFont(theme.size, bold: true), .foregroundColor: color]))
        paragraph(title, inner)
        add(block.blocks ?? [], inner)
        space(place.gap)
    }

    private func code(_ text: String, _ info: PreviewBlock?, _ place: Place) {
        let font = theme.nsFont(theme.small, mono: true)
        let lines = text.components(separatedBy: "\n"), first = info?.firstLine ?? 1
        let isNumbered = lines.count > 1 || info?.firstLine != nil
        let digit = ("0" as NSString).size(withAttributes: [.font: font]).width
        let gutter = isNumbered ? digit * CGFloat(String(first + lines.count - 1).count) + 14 : 0
        let top = info.flatMap { header($0) }

        let block = PanelBlock()
        block.look = .code(codeColor, header: top == nil ? nil : NSColor(white: 0, alpha: theme.isDark ? 0.18 : 0.04), line: theme.border)
        block.setContentWidth(100, type: .percentageValueType)
        block.setWidth(10, type: .absoluteValueType, for: .padding)
        block.setWidth(place.indent, type: .absoluteValueType, for: .margin, edge: .minX)
        var inner = place
        inner.panels.append(block)
        let whole = out.length
        if let header = top {
            block.setWidth(5, type: .absoluteValueType, for: .padding, edge: .minY)
            let height = ceil(theme.nsFont(theme.tiny).boundingRectForFont.height)
            block.headerHeight = height + 10
            let style = NSMutableParagraphStyle()
            style.textBlocks = inner.panels
            style.minimumLineHeight = height
            style.maximumLineHeight = height
            style.paragraphSpacing = 13
            style.lineBreakMode = .byTruncatingTail
            header.addAttribute(.paragraphStyle, value: style, range: NSRange(location: 0, length: header.length))
            out.append(header)
        }

        let start = out.length
        let body = NSMutableAttributedString(string: text + "\n", attributes: [.font: font, .foregroundColor: place.color])
        for token in info?.tokens ?? [] {
            let range = NSRange(location: token[0], length: token[1])
            body.addAttribute(.foregroundColor, value: theme.tokenColor(token[2]), range: range)
            if token[2] == 5 { body.addAttribute(.font, value: theme.nsFont(theme.small, italic: true, mono: true), range: range) }
        }
        let style = NSMutableParagraphStyle()
        style.textBlocks = inner.panels
        style.lineSpacing = theme.small * 0.38
        style.firstLineHeadIndent = gutter
        style.headIndent = gutter
        style.tabStops = []
        style.defaultTabInterval = digit * 4
        body.addAttribute(.paragraphStyle, value: style, range: NSRange(location: 0, length: body.length))
        out.append(body)
        out.addAttribute(.castCode, value: text, range: NSRange(location: whole, length: out.length - whole))
        if isNumbered {
            var at = start
            for (index, line) in lines.enumerated() {
                let length = (line as NSString).length + 1
                out.addAttribute(.castLine, value: first + index, range: NSRange(location: at, length: length))
                at += length
            }
        }
        gapLine(place.gap)
    }

    /// The file the code comes from and its language.
    private func header(_ info: PreviewBlock) -> NSMutableAttributedString? {
        guard info.title != nil || info.language != nil else { return nil }
        let line = NSMutableAttributedString()
        if let title = info.title {
            line.append(NSAttributedString(string: title, attributes: [.font: theme.nsFont(theme.tiny, mono: true), .foregroundColor: theme.text]))
            if info.language != nil { line.append(NSAttributedString(string: "    ", attributes: [.font: theme.nsFont(theme.tiny)])) }
        }
        if let language = info.language { line.append(NSAttributedString(string: language, attributes: [.font: theme.nsFont(theme.tiny), .foregroundColor: theme.muted])) }
        line.append(NSAttributedString(string: "\n", attributes: [.font: theme.nsFont(theme.tiny)]))
        return line
    }

    private func table(_ block: PreviewBlock, _ place: Place) {
        let rows = block.rows ?? [], columns = rows.map(\.count).max() ?? 0
        guard columns > 0 else { return }
        let table = NSTextTable()
        table.numberOfColumns = columns
        table.layoutAlgorithm = .automaticLayoutAlgorithm
        table.collapsesBorders = true
        table.setContentWidth(100, type: .percentageValueType)
        for (row, cells) in rows.enumerated() {
            for column in 0..<columns {
                let cell = NSTextTableBlock(table: table, startingRow: row, rowSpan: 1, startingColumn: column, columnSpan: 1)
                cell.setBorderColor(theme.border)
                cell.setWidth(1, type: .absoluteValueType, for: .border)
                cell.setWidth(8, type: .absoluteValueType, for: .padding)
                cell.setWidth(5, type: .absoluteValueType, for: .padding, edge: .minY)
                cell.setWidth(5, type: .absoluteValueType, for: .padding, edge: .maxY)
                if row == 0 { cell.backgroundColor = theme.badge }
                var inner = place
                inner.panels.append(cell)
                inner.indent = 0
                inner.gap = 0
                let line = NSMutableAttributedString()
                for span in column < cells.count ? cells[column] : [] { line.append(inline(span, place, bold: row == 0)) }
                let align = block.aligns.flatMap { $0.indices.contains(column) ? $0[column] : nil }
                paragraph(line, inner, align: align == "right" ? .right : align == "center" ? .center : .left)
            }
        }
        gapLine(place.gap)
    }

    // MARK: Pictures

    private func cell(_ cell: NSTextAttachmentCell, _ place: Place, centered: Bool = false) {
        let attachment = NSTextAttachment()
        attachment.attachmentCell = cell
        paragraph(NSMutableAttributedString(attachment: attachment), place, align: centered ? .center : .natural)
    }

    private func diagram(_ source: String, _ place: Place) {
        switch diagrams.state(source, theme) {
        case .ready(let diagram): cell(DiagramCell(diagram, source: source, accent: theme.accent), place, centered: true)
        case .pending: code(source, nil, place)
        case .failed(let message):
            code(source, nil, place)
            paragraph(NSMutableAttributedString(string: "Mermaid: " + message, attributes: [.font: theme.nsFont(theme.small), .foregroundColor: theme.danger]), place)
        }
    }
}

/// The pictures of the note last shown, so typing does not read them again.
@MainActor
enum Pictures {
    private static let cache = NSCache<NSURL, NSImage>()
    static func load(_ file: URL) -> NSImage? {
        if let known = cache.object(forKey: file as NSURL) { return known }
        guard let picture = NSImage(contentsOf: file) else { return nil }
        cache.countLimit = 24
        cache.setObject(picture, forKey: file as NSURL)
        return picture
    }
}
