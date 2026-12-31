import AppKit

/// The line at the top of a text view's window, so that it can stay there when lines are broken
/// again or the text is set anew. Heights will not do: those of lines not laid out yet are guesses.
@MainActor
struct TextPlace {
    private let view: NSTextView, text: NSString
    private let index: Int, offset: CGFloat

    /// `nil` at the top, where there is nothing to keep.
    init?(_ view: NSTextView) {
        guard let layout = view.layoutManager, let container = view.textContainer, let clip = view.enclosingScrollView?.contentView,
              clip.bounds.minY > view.textContainerInset.height, view.string.utf16.count > 0 else { return nil }
        let top = clip.bounds.minY - view.textContainerInset.height
        let glyph = layout.glyphIndex(for: NSPoint(x: 0, y: top), in: container)
        self.view = view
        text = (view.string as NSString).copy() as! NSString
        index = layout.characterIndexForGlyph(at: glyph)
        offset = top - layout.lineFragmentRect(forGlyphAt: glyph, effectiveRange: nil).minY
    }

    func restore() {
        guard let layout = view.layoutManager, let scroll = view.enclosingScrollView, view.string.utf16.count > 0 else { return }
        let glyph = layout.glyphIndexForCharacter(at: index(in: view.string as NSString))
        let y = layout.lineFragmentRect(forGlyphAt: glyph, effectiveRange: nil).minY + offset + view.textContainerInset.height
        scroll.contentView.scroll(to: scroll.contentView.constrainBoundsRect(NSRect(origin: NSPoint(x: 0, y: y), size: scroll.contentView.bounds.size)).origin)
        scroll.reflectScrolledClipView(scroll.contentView)
    }

    /// Where the character is in `new`: moved along when what changed is before it.
    private func index(in new: NSString) -> Int {
        let isSame = index <= new.length && text.substring(to: index) == new.substring(to: index)
        return min(max(isSame ? index : index + new.length - text.length, 0), new.length - 1)
    }
}
