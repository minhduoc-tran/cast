import SwiftUI

extension Color {
    /// Where one works. The list of requests beside it is a shade darker.
    static let desk = dynamic(light: 1, dark: 0.145)
    static let side = dynamic(light: 0.955, dark: 0.11)
    static let hairline = Color.primary.opacity(0.1)
    /// Behind what one types in or has picked.
    static let field = Color.primary.opacity(0.055)

    private static func dynamic(light: CGFloat, dark: CGFloat) -> Color {
        Color(nsColor: NSColor(name: nil) { look in
            NSColor(white: look.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? dark : light, alpha: 1)
        })
    }
}

/// The only distances there are. Everything starts and ends on the same two lines of its pane.
enum Gap {
    static let edge: CGFloat = 20
    /// Icon buttons and menus have air of their own. With these their glyph or word stands on the edge.
    static let icon: CGFloat = edge - 7
    static let menu: CGFloat = edge - 3
    static let small: CGFloat = 6
    static let item: CGFloat = 12
    static let block: CGFloat = 16
    static let row: CGFloat = 28
    /// From the edge of a filled row to its text.
    static let inner: CGFloat = 8
    static let field: CGFloat = 32
    static let bar: CGFloat = 44
    static let top: CGFloat = 52
}

extension NSColor {
    static let apiGreen = shade(light: 0x1a7f4b, dark: 0x6fcf97)
    static let apiAmber = shade(light: 0xb06000, dark: 0xe8b05c)
    static let apiRed = shade(light: 0xc5362b, dark: 0xff8277)
    static let apiViolet = shade(light: 0x7a4bc2, dark: 0xb79bf0)
    static let apiBlue = shade(light: 0x2563c9, dark: 0x7fb0ff)

    private static func shade(light: Int, dark: Int) -> NSColor {
        NSColor(name: nil) { look in
            let hex = look.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? dark : light
            return NSColor(srgbRed: CGFloat(hex >> 16 & 255) / 255, green: CGFloat(hex >> 8 & 255) / 255, blue: CGFloat(hex & 255) / 255, alpha: 1)
        }
    }
}

extension String {
    /// Menus and tabs take the room their text asks for, so a long name has to be cut before.
    func short(_ limit: Int) -> String { count > limit ? prefix(limit - 1).trimmingCharacters(in: .whitespaces) + "…" : self }
}

extension Request {
    /// Short enough for one narrow column.
    var tag: String {
        switch kind {
        case .http: return ["DELETE": "DEL", "OPTIONS": "OPT"][method] ?? method
        case .graphql: return "GQL"
        case .websocket: return "WS"
        case .grpc: return "RPC"
        }
    }
    var tint: Color {
        switch (kind, method) {
        case (.http, "GET"), (.http, "HEAD"), (.http, "OPTIONS"): return Color(nsColor: .apiGreen)
        case (.http, "DELETE"): return Color(nsColor: .apiRed)
        case (.http, _): return Color(nsColor: .apiAmber)
        default: return Color(nsColor: .apiViolet)
        }
    }
    var tagView: some View {
        Text(tag).font(.system(size: 10, weight: .semibold, design: .monospaced)).foregroundStyle(tint).lineLimit(1).fixedSize()
    }
}

extension View {
    /// A line along one side, from edge to edge or set in as far as the text.
    func ruled(_ side: Alignment = .bottom, inset: CGFloat = 0) -> some View {
        overlay(alignment: side) {
            Color.hairline.frame(width: side == .trailing ? 1 : nil, height: side == .trailing ? nil : 1).padding(.horizontal, inset).allowsHitTesting(false)
        }
    }
    func filled(_ color: Color = .field) -> some View { background(RoundedRectangle(cornerRadius: 7, style: .continuous).fill(color)) }

    /// With keyboard navigation on, macOS would open the window with a blue ring around its first button.
    @ViewBuilder func withoutFocusRings() -> some View {
        if #available(macOS 14, *) { focusEffectDisabled() } else { self }
    }
}

struct BarButton: View {
    let symbol: String
    let help: String
    var on = false
    let action: () -> Void
    @State private var hovering = false
    @Environment(\.isEnabled) private var enabled

    var body: some View {
        Button(action: action) {
            Image(systemName: symbol).font(.system(size: 13, weight: .medium))
                .foregroundStyle(on ? Color.accentColor : .primary.opacity(enabled ? 0.65 : 0.25))
                .frame(width: 28, height: 28)
                .background(RoundedRectangle(cornerRadius: 7, style: .continuous).fill(.primary.opacity(hovering && enabled ? 0.07 : 0)))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain).onHover { hovering = $0 }
        .help(help).accessibilityLabel(help).accessibilityAddTraits(on ? .isSelected : [])
    }
}

/// A word that acts, without a box around it.
struct TextButton: View {
    let title: String
    var help = ""
    var color = Color.primary.opacity(0.7)
    let action: () -> Void
    @State private var hovering = false
    @Environment(\.isEnabled) private var enabled

    var body: some View {
        Button(action: action) {
            Text(title).font(.system(size: 12, weight: .medium)).lineLimit(1)
                .foregroundStyle(hovering ? Color.accentColor : color).opacity(enabled ? 1 : 0.4)
                .frame(height: Gap.row).contentShape(Rectangle())
        }
        .buttonStyle(.plain).onHover { hovering = $0 && enabled }.help(help)
    }
}

/// The parts of a request or a response. The open one stands on the line below them.
struct PanelTabs: View {
    let items: [String]
    var counts: [String: Int] = [:]
    @Binding var selected: String

    var body: some View {
        ViewThatFits(in: .horizontal) {
            row(spacing: Gap.block, counts)
            row(spacing: Gap.item, [:])
        }
    }

    private func row(spacing: CGFloat, _ counts: [String: Int]) -> some View {
        HStack(spacing: spacing) {
            ForEach(items, id: \.self) { name in
                let on = selected == name
                Button { selected = name } label: {
                    HStack(spacing: 4) {
                        Text(name).foregroundStyle(on ? Color.primary : .secondary)
                        if let count = counts[name], count > 0 { Text("\(count)").font(.system(size: 10).monospacedDigit()).foregroundStyle(.tertiary) }
                    }
                    .font(.system(size: 12, weight: .medium)).fixedSize()
                    .frame(height: Gap.row).contentShape(Rectangle())
                    .overlay(alignment: .bottom) { if on { Color.accentColor.frame(height: 2) } }
                }
                .buttonStyle(.plain).accessibilityAddTraits(on ? .isSelected : [])
            }
        }
    }
}

/// Empty space at the top moves the window, as a title bar does.
struct WindowDragArea: NSViewRepresentable {
    final class Area: NSView {
        override func mouseDown(with event: NSEvent) {
            if event.clickCount == 2 { window?.performZoom(nil) } else { window?.performDrag(with: event) }
        }
    }
    func makeNSView(context: Context) -> Area { Area() }
    func updateNSView(_ view: Area, context: Context) {}
}

/// Indents JSON as it was sent: names keep their order and numbers all their digits.
func prettyJSON(_ text: String) -> String? {
    guard text.utf8.count < 512 * 1024,
          (try? JSONSerialization.jsonObject(with: Data(text.utf8))) != nil else { return nil }
    var out: [UInt8] = [], depth = 0, quoted = false, escaped = false, opened = false
    out.reserveCapacity(text.utf8.count * 2)
    func line() { out.append(10); out.append(contentsOf: repeatElement(32, count: depth * 2)) }
    for c in text.utf8 {
        if quoted {
            out.append(c)
            if escaped { escaped = false } else if c == UInt8(ascii: "\\") { escaped = true } else if c == UInt8(ascii: "\"") { quoted = false }
            continue
        }
        if c == 32 || (9...13).contains(c) { continue }
        let closing = c == UInt8(ascii: "}") || c == UInt8(ascii: "]")
        // Nothing between the brackets: they stay together.
        if opened && !closing { line() }
        if closing {
            depth -= 1
            if !opened { line() }
        }
        opened = false
        out.append(c)
        switch c {
        case UInt8(ascii: "\""): quoted = true
        case UInt8(ascii: "{"), UInt8(ascii: "["): depth += 1; opened = true
        case UInt8(ascii: ","): line()
        case UInt8(ascii: ":"): out.append(32)
        default: break
        }
    }
    return String(decoding: out, as: UTF8.self)
}
