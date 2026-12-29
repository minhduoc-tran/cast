import SwiftUI

/// Below the picture: the style of what is drawn or selected, or the choices of the crop tool.
struct StyleBar: View {
    @ObservedObject var model: EditorModel

    var body: some View {
        if model.cropDraft != nil { bar { crop } }
        else if model.selectedIDs.count > 1 {
            bar {
                Text("\(model.selectedIDs.count) selected").font(.system(size: 12, weight: .medium)).foregroundStyle(.secondary)
                BarButton(symbol: "plus.square.on.square", help: "Duplicate  ⌘D", action: model.duplicateSelected)
                BarButton(symbol: "trash", help: "Delete  ⌫", action: model.deleteSelected)
            }
        }
        else if model.tool == .erase { bar { eraser } }
        // Pixels and spotlights have no style, but can be deleted too.
        else if model.styledKind != nil || model.selection != nil {
            bar {
                if let kind = model.styledKind { style(kind) }
                if model.selection != nil { BarButton(symbol: "trash", help: "Delete  ⌫", action: model.deleteSelected) }
            }
        }
    }

    private func bar<Content: View>(@ViewBuilder _ content: () -> Content) -> some View {
        HStack(spacing: 18, content: content)
            .fixedSize()
    }

    @ViewBuilder private func style(_ kind: Kind) -> some View {
        HStack(spacing: 6) {
            ForEach(Ink.presets.indices, id: \.self) { i in
                let ink = Ink.presets[i]
                Button { model.setInk(ink) } label: {
                    Circle().fill(Color(cgColor: ink.cgColor))
                        .overlay(Circle().strokeBorder(.primary.opacity(0.18), lineWidth: 0.5))
                        .frame(width: 18, height: 18)
                        .padding(3)
                        .overlay(Circle().strokeBorder(Color.accentColor, lineWidth: model.shownInk == ink ? 2 : 0))
                        .contentShape(Circle())
                }
                .buttonStyle(.plain)
            }
            otherColor
        }
        HStack(spacing: 1) {
            ForEach(0..<5, id: \.self) { level in
                let on = model.shownLevel == level
                Button { model.setLevel(level) } label: {
                    Group {
                        if kind == .text { Text("A").font(.system(size: 10 + CGFloat(level) * 2.5, weight: .semibold)) }
                        else { Circle().frame(width: 4 + CGFloat(level) * 3, height: 4 + CGFloat(level) * 3) }
                    }
                    .foregroundStyle(on ? Color.accentColor : .primary.opacity(0.65))
                    .frame(width: 26, height: 26)
                    .background(RoundedRectangle(cornerRadius: 7).fill(on ? Color.accentColor.opacity(0.16) : .clear))
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .help("Size \(level + 1)")
            }
        }
        HStack(spacing: 1) {
            if kind.canSketch {
                BarButton(symbol: "hand.draw", help: "Drawn by hand", on: model.shownSketch) { model.setSketch(!model.shownSketch) }
            }
            if kind.canFill {
                if kind.isShape {
                    let on = model.shownFilled && model.shownHatched
                    BarButton(symbol: "", help: "Hatched", on: on, art: Self.hatchArt) { model.setFill(!on, hatched: !on) }
                }
                let on = model.shownFilled && !model.shownHatched
                BarButton(symbol: kind == .text ? "a.square.fill" : "square.fill", help: kind == .text ? "Background" : "Fill", on: on) { model.setFill(!on) }
            }
        }
        if kind.canDash {
            HStack(spacing: 1) {
                ForEach(Dash.allCases, id: \.self) { dash in
                    BarButton(symbol: "", help: "\(dash.rawValue.capitalized) line", on: model.shownDash == dash, art: Self.art(dash)) { model.setDash(dash) }
                }
            }
        }
    }

    @ViewBuilder private var eraser: some View {
        let empty = model.state?.annotations.isEmpty != false
        Text(empty ? "Nothing to erase" : "Click or drag over a drawing").font(.system(size: 12)).foregroundStyle(.secondary)
        if !empty { Button("Erase All", action: model.eraseAll) }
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

    private var otherColor: some View {
        let own = Ink.presets.contains(model.shownInk) ? nil : model.shownInk
        return Button { InkPanel.shared.show(model.shownInk, changed: model.setInk) } label: {
            Circle().fill(AngularGradient(colors: [.red, .yellow, .green, .cyan, .blue, .purple, .red], center: .center))
                .overlay { if let own { Circle().fill(Color(cgColor: own.cgColor)).padding(3) } }
                .frame(width: 18, height: 18)
                .padding(3)
                .overlay(Circle().strokeBorder(Color.accentColor, lineWidth: own != nil ? 2 : 0))
                .contentShape(Circle())
        }
        .buttonStyle(.plain).help("Other color")
    }

    private static let ratios: [(String, CGFloat?)] = [
        ("Free", nil), ("1:1", 1), ("4:3", 4 / 3), ("16:9", 16 / 9), ("3:4", 3 / 4), ("9:16", 9 / 16),
    ]

    @ViewBuilder private var crop: some View {
        HStack(spacing: 2) {
            ForEach(Self.ratios, id: \.0) { name, value in
                let on = model.cropRatio == value
                Button { model.setCropRatio(value) } label: {
                    Text(name).font(.system(size: 12, weight: on ? .semibold : .regular))
                        .foregroundStyle(on ? Color.accentColor : .primary.opacity(0.75))
                        .padding(.horizontal, 9).frame(height: 28).contentShape(Rectangle())
                }
                .buttonStyle(.plain)
            }
        }
        if let draft = model.cropDraft {
            Text(verbatim: "\(Int(draft.width.rounded())) × \(Int(draft.height.rounded()))")
                .font(.system(size: 11).monospacedDigit()).foregroundStyle(.secondary).frame(minWidth: 76)
        }
        Button("Reset") { model.setCropRatio(nil); model.cropDraft = model.state?.picture.bounds }
        Button("Cancel", action: model.cancelCrop)
        Button("Crop", action: model.applyCrop).buttonStyle(.borderedProminent)
    }
}
