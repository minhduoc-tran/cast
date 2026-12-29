import SwiftUI

extension Color {
    /// The whole window: tools, picture and settings lie on one surface, without boxes or lines between them.
    static let desk = dynamic(light: 0.945, dark: 0.125)

    private static func dynamic(light: CGFloat, dark: CGFloat) -> Color {
        Color(nsColor: NSColor(name: nil) { look in
            NSColor(white: look.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? dark : light, alpha: 1)
        })
    }
}

extension View {
    /// With keyboard navigation on, macOS would open the window with a blue ring around its first button.
    @ViewBuilder func withoutFocusRings() -> some View {
        if #available(macOS 14, *) { focusEffectDisabled() } else { self }
    }
}

struct BarButton: View {
    let symbol: String
    let help: String
    var key: String? = nil
    var on = false
    /// Drawn instead of the symbol, for what has none.
    var art: Path?
    /// Without the tinted box behind it when on: the color alone tells.
    var bare = false
    let action: () -> Void
    @State private var hovering = false
    @Environment(\.isEnabled) private var enabled

    var body: some View {
        Button(action: action) {
            Group {
                if let art { art.stroke(style: StrokeStyle(lineWidth: 1.8, lineCap: .round)).frame(width: 18, height: 14) }
                else { Image(systemName: symbol).font(.system(size: 14, weight: .medium)) }
            }
                .foregroundStyle(on ? Color.accentColor : .primary.opacity(enabled ? 0.75 : 0.25))
                .frame(width: 32, height: 30)
                .background(RoundedRectangle(cornerRadius: 7, style: .continuous)
                    .fill(on && !bare ? Color.accentColor.opacity(0.14) : .primary.opacity(hovering && enabled ? 0.08 : 0)))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { hovering = $0 }
        .editorTip(help, key: key)
        .accessibilityLabel(help)
        .accessibilityAddTraits(on ? .isSelected : [])
    }
}

/// Copy and Save. Says so in place once it is done.
struct ResultButton: View {
    let title: String
    let done: String
    let notice: String?
    var main = false
    let action: () -> Void
    @State private var hovering = false

    var body: some View {
        let shape = RoundedRectangle(cornerRadius: 7, style: .continuous)
        Button(action: action) {
            Text(notice == done ? done : title).font(.system(size: 13, weight: .medium))
                .foregroundStyle(main ? Color.white : .primary)
                .frame(width: 66, height: 28)
                .background(shape.fill(main ? Color.accentColor.opacity(hovering ? 0.85 : 1) : .primary.opacity(hovering ? 0.08 : 0)))
                .contentShape(shape)
        }
        .buttonStyle(.plain)
        .onHover { hovering = $0 }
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
