import SwiftUI

/// Only the hovered control contributes an anchor. Draw above the whole
/// editor so a tip can cross the AppKit canvas without moving any controls.
private struct HoverTip {
    let title: String
    let key: String?
    let bounds: Anchor<CGRect>
}

private enum TipPreference: PreferenceKey {
    static var defaultValue: HoverTip? { nil }
    static func reduce(value: inout HoverTip?, nextValue: () -> HoverTip?) {
        if let next = nextValue() { value = next }
    }
}

private struct TipSource: ViewModifier {
    let title: String
    let key: String?
    @State private var hovering = false

    func body(content: Content) -> some View {
        content.onHover { hovering = $0 }
            .anchorPreference(key: TipPreference.self, value: .bounds) { bounds in
                hovering ? HoverTip(title: title, key: key, bounds: bounds) : nil
            }
            .accessibilityHint(key.map { "\(title), shortcut \($0)" } ?? title)
    }
}

private struct TipBubble: View {
    let tip: HoverTip
    @State private var visible = false
    @Environment(\.controlActiveState) private var active

    var body: some View {
        HStack(spacing: 8) {
            Text(tip.title).font(.system(size: 12, weight: .medium))
            if let key = tip.key { KeyCap(key: key) }
        }
        .foregroundStyle(.white).padding(.horizontal, 10).padding(.vertical, 6)
        .background(RoundedRectangle(cornerRadius: 7, style: .continuous).fill(Color(white: 0.15)))
        .shadow(color: .black.opacity(0.15), radius: 4, y: 2)
        .fixedSize()
        .opacity(visible && active != .inactive ? 1 : 0)
        .task {
            try? await Task.sleep(nanoseconds: 260_000_000)
            if !Task.isCancelled && NSEvent.pressedMouseButtons == 0 { visible = true }
        }
    }
}

/// Prefer the bottom of a control, except near the bottom of the window.
struct TipLayout: SwiftUI.Layout {
    let target: CGRect

    static func origin(target: CGRect, size: CGSize, in bounds: CGRect) -> CGPoint {
        let x = max(bounds.minX + 8, min(target.midX - size.width / 2, bounds.maxX - size.width - 8))
        let below = target.maxY + 6
        return CGPoint(x: x, y: below + size.height + 8 <= bounds.maxY ? below : target.minY - size.height - 6)
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        proposal.replacingUnspecifiedDimensions()
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        guard let bubble = subviews.first else { return }
        let rect = target.offsetBy(dx: bounds.minX, dy: bounds.minY)
        bubble.place(at: Self.origin(target: rect, size: bubble.sizeThatFits(.unspecified), in: bounds), proposal: .unspecified)
    }
}

extension View {
    func editorTip(_ title: String, key: String? = nil) -> some View {
        modifier(TipSource(title: title, key: key))
    }

    func editorTips() -> some View {
        overlayPreferenceValue(TipPreference.self) { tip in
            if let tip {
                GeometryReader { proxy in
                    TipLayout(target: proxy[tip.bounds]) {
                        TipBubble(tip: tip).id(tip.title)
                    }
                }
                .allowsHitTesting(false).accessibilityHidden(true)
            }
        }
    }
}
