import SwiftUI

/// Color, size, fill and line of the selected drawing, or of the next one.
struct StyleControls: View {
    @ObservedObject var model: EditorModel
    let kind: Kind

    var body: some View {
        HStack(spacing: 10) {
            swatches
            Rule()
            sizes
            if kind.canSketch || kind.canFill {
                Rule()
                HStack(spacing: 0) {
                    if kind.canSketch {
                        BarButton(symbol: "hand.draw", help: "Drawn by hand", on: model.shownSketch, bare: true) { model.setSketch(!model.shownSketch) }
                    }
                    if kind.isShape {
                        let hatched = model.shownFilled && model.shownHatched
                        BarButton(symbol: "", help: "Hatched", on: hatched, art: Self.hatchArt, bare: true) { model.setFill(!hatched, hatched: !hatched) }
                    }
                    if kind.canFill {
                        let filled = model.shownFilled && !model.shownHatched
                        BarButton(symbol: kind == .text ? "a.square.fill" : "square.fill", help: kind == .text ? "Background" : "Fill", on: filled, bare: true) {
                            model.setFill(!filled)
                        }
                    }
                }
            }
            if kind.canDash {
                Rule()
                HStack(spacing: 0) {
                    ForEach(Dash.allCases, id: \.self) { dash in
                        BarButton(symbol: "", help: "\(dash.rawValue.capitalized) line", on: model.shownDash == dash, art: Self.art(dash), bare: true) {
                            model.setDash(dash)
                        }
                    }
                }
            }
        }
    }

    private var swatches: some View {
        let current = model.shownInk
        let custom = !Ink.presets.contains(current)
        return HStack(spacing: 0) {
            ForEach(Ink.presets.indices, id: \.self) { i in
                let ink = Ink.presets[i]
                let title = ["Red", "Orange", "Yellow", "Green", "Blue", "Purple", "White", "Black"][i]
                Button { model.setInk(ink) } label: {
                    swatch(ink, selected: current == ink)
                }
                .buttonStyle(SwatchPress()).editorTip(title).accessibilityLabel(title)
                .accessibilityAddTraits(current == ink ? .isSelected : [])
            }
            Button { InkPanel.shared.show(model.shownInk, changed: model.setInk) } label: {
                ZStack {
                    Circle().strokeBorder(AngularGradient(colors: [.red, .yellow, .green, .cyan, .blue, .purple, .red], center: .center), lineWidth: 2.5)
                        .frame(width: custom ? 23 : 19, height: custom ? 23 : 19)
                    if custom { swatch(current, selected: true) }
                    else { Image(systemName: "plus").font(.system(size: 9, weight: .bold)).foregroundStyle(.secondary) }
                }
                .frame(width: 25, height: 30).contentShape(Rectangle())
            }
            .buttonStyle(SwatchPress()).editorTip("Custom color").accessibilityLabel("Custom color")
            .accessibilityAddTraits(custom ? .isSelected : [])
        }
    }

    private func swatch(_ ink: Ink, selected: Bool) -> some View {
        Circle().fill(Color(cgColor: ink.cgColor))
            .overlay(Circle().strokeBorder(.primary.opacity(0.3), lineWidth: 0.5))
            .frame(width: 18, height: 18)
            .overlay {
                if selected {
                    Image(systemName: "checkmark").font(.system(size: 10, weight: .bold))
                        .foregroundStyle(Color(cgColor: ink.contrast.cgColor))
                }
            }
            .frame(width: 25, height: 30).contentShape(Rectangle())
    }

    private var sizes: some View {
        let current = model.shownLevel
        return HStack(spacing: 0) {
            ForEach(0..<5, id: \.self) { level in
                let on = current == level
                let title = "Size \(Int(kind.sizes[level])) pt"
                Button { model.setLevel(level) } label: {
                    Group {
                        if kind == .text { Text("A").font(.system(size: 10 + CGFloat(level) * 2, weight: .semibold)) }
                        else if kind == .number { Circle().frame(width: 4 + CGFloat(level) * 3, height: 4 + CGFloat(level) * 3) }
                        else { Capsule().frame(width: 15, height: [1.5, 2.5, 4, 6, 8][level]) }
                    }
                    .foregroundStyle(on ? Color.accentColor : .primary.opacity(0.7))
                    .frame(width: 26, height: 30)
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain).editorTip(title).accessibilityLabel(title)
                .accessibilityAddTraits(on ? .isSelected : [])
            }
        }
    }

    private static let hatchArt = Path { path in
        path.addRoundedRect(in: CGRect(x: 2, y: 0, width: 14, height: 14), cornerSize: CGSize(width: 3, height: 3))
        for (a, b) in [((2.5, 6.0), (8.0, 0.5)), ((3.0, 13.0), (15.0, 1.0)), ((10.0, 13.5), (15.5, 8.0))] {
            path.move(to: CGPoint(x: a.0, y: a.1))
            path.addLine(to: CGPoint(x: b.0, y: b.1))
        }
    }

    private static func art(_ dash: Dash) -> Path {
        let parts: [(CGFloat, CGFloat)]
        switch dash {
        case .solid: parts = [(1, 17)]
        case .dashed: parts = [(1, 4), (8, 11), (15, 17)]
        case .dotted: parts = [(1, 1), (6, 6), (11, 11), (16, 16)]
        }
        return Path { path in
            for (from, to) in parts {
                path.move(to: CGPoint(x: from, y: 7))
                path.addLine(to: CGPoint(x: to + 0.01, y: 7))
            }
        }
    }
}

private struct SwatchPress: ButtonStyle {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var hovered = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(reduceMotion ? 1 : configuration.isPressed ? 0.94 : hovered ? 1.12 : 1)
            .animation(.easeOut(duration: 0.12), value: hovered)
            .onHover { hovered = $0 }
    }
}
