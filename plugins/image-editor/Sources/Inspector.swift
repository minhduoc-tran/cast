import SwiftUI

/// The frame around the picture. Shows only what applies: without a backdrop there is no spacing to set.
struct Inspector: View {
    let width: CGFloat
    @ObservedObject var model: EditorModel
    let actions: EditorActions

    private var layout: Layout { model.state?.layout ?? Layout() }
    private var framed: Bool { layout.backdrop != .none }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ViewThatFits(in: .vertical) {
                content
                ScrollView(showsIndicators: false) { content }
            }
            Spacer(minLength: 0)
            if let state = model.state {
                let canvas = Scene(state).canvas
                HStack(spacing: 8) {
                    Text(state.picture.name).lineLimit(1).truncationMode(.middle)
                    Spacer(minLength: 0)
                    Text(verbatim: "\(Int(canvas.width)) × \(Int(canvas.height))").monospacedDigit().fixedSize()
                }
                .font(.system(size: 11)).foregroundStyle(.tertiary)
                .padding(.leading, 4).padding(.trailing, 20).frame(height: 54)
            }
        }
        .frame(width: width)
    }

    private var content: some View {
        VStack(alignment: .leading, spacing: 24) {
            section("Background") { backdrops }
            HStack(spacing: 2) {
                Text("Rotate").font(.system(size: 12))
                Spacer()
                BarButton(symbol: "rotate.left", help: "Rotate picture left", key: "⌘[") { model.turn(.left) }
                BarButton(symbol: "rotate.right", help: "Rotate picture right", key: "⌘]") { model.turn(.right) }
                BarButton(symbol: "arrow.left.and.right", help: "Mirror") { model.turn(.mirror) }
            }
            .padding(.trailing, -6).padding(.vertical, -6)
            VStack(spacing: 4) {
                slider("Corners", \.corners, 0...80)
                if framed {
                    slider("Padding", \.padding, 0...240)
                    slider("Shadow", \.shadow, 0...100)
                }
            }
            if framed {
                section("Shape") { ratios }
                section("Position") { positions }
            }
        }
        // Room on the left for the ring around a chosen swatch.
        .padding(.leading, 4).padding(.trailing, 20).padding(.vertical, 10)
    }

    private func section<Content: View>(_ title: String, @ViewBuilder _ content: () -> Content) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(title).font(.system(size: 12)).foregroundStyle(.secondary)
            content()
        }
    }

    // MARK: Backdrop

    private var backdrops: some View {
        LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 8), count: 6), spacing: 8) {
            swatch(on: !framed, help: "Remove background", action: { set(.none) }) { symbolTile("nosign") }
            swatch(on: isImage, help: "Choose an image…", action: actions.pickBackdrop) {
                if case .image(let image) = layout.backdrop {
                    Color.clear.overlay(Image(decorative: image, scale: 1).resizable().scaledToFill())
                } else { symbolTile("photo") }
            }
            colorSwatch
            ForEach(Renderer.gradientSwatches.indices, id: \.self) { i in
                swatch(on: layout.backdrop == .gradient(i), help: "Gradient \(i + 1)", action: { set(.gradient(i)) }) {
                    Image(decorative: Renderer.gradientSwatches[i], scale: 2).resizable()
                }
            }
        }
    }

    private func symbolTile(_ symbol: String) -> some View {
        Color.primary.opacity(0.06).overlay(Image(systemName: symbol).font(.system(size: 13, weight: .medium)).foregroundStyle(.secondary))
    }

    private var isImage: Bool { if case .image = layout.backdrop { return true } else { return false } }

    private var colorSwatch: some View {
        let color: Ink? = { if case .color(let ink) = layout.backdrop { return ink } else { return nil } }()
        return swatch(on: color != nil, help: "Choose background color", action: {
            set(.color(color ?? Ink(0xf2f2f4)))
            InkPanel.shared.show(color ?? Ink(0xf2f2f4)) { ink in
                if case .color = model.state?.layout.backdrop { model.edit(gesture: "backdrop") { $0.layout.backdrop = .color(ink) } }
            }
        }) {
            if let color { Color(cgColor: color.cgColor) } else { symbolTile("eyedropper") }
        }
    }

    private func swatch<Content: View>(on: Bool, help: String, action: @escaping () -> Void, @ViewBuilder content: () -> Content) -> some View {
        Button(action: action) {
            content()
                .aspectRatio(1, contentMode: .fit)
                .clipShape(RoundedRectangle(cornerRadius: 9, style: .continuous))
                .overlay(RoundedRectangle(cornerRadius: 9, style: .continuous).strokeBorder(.primary.opacity(0.1), lineWidth: 0.5))
                .overlay(RoundedRectangle(cornerRadius: 11.5, style: .continuous).strokeBorder(Color.accentColor, lineWidth: on ? 2 : 0).padding(-3))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain).editorTip(help).accessibilityLabel(help)
    }

    private func set(_ backdrop: Backdrop) {
        withAnimation(.easeOut(duration: 0.16)) { model.edit { $0.setBackdrop(backdrop) } }
    }

    // MARK: Spacing and shape

    private func slider(_ title: String, _ value: WritableKeyPath<Layout, CGFloat>, _ range: ClosedRange<CGFloat>) -> some View {
        HStack(spacing: 8) {
            Text(title).frame(width: 54, alignment: .leading)
            Slider(value: Binding(get: { layout[keyPath: value] }, set: { new in model.update { $0.layout[keyPath: value] = new } }), in: range) { dragging in
                if dragging { model.begin() } else { model.end() }
            }
            .controlSize(.small).editorTip(title)
            // In pixels of the result.
            Text(verbatim: "\(Int((layout[keyPath: value] * (model.state?.picture.unit ?? 1)).rounded()))")
                .foregroundStyle(.secondary).monospacedDigit().frame(width: 28, alignment: .trailing)
        }
        .font(.system(size: 12)).frame(height: 26)
    }

    /// Each choice is drawn in its own shape.
    private var ratios: some View {
        LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 6), count: 4), spacing: 6) {
            ForEach(Ratio.allCases, id: \.self) { ratio in
                let on = layout.ratio == ratio, value = ratio.value ?? 1.25, box = CGRect(x: 0, y: 0, width: 24, height: 18).fitting(ratio: value)
                Button { model.edit { $0.layout.ratio = ratio } } label: {
                    VStack(spacing: 5) {
                        RoundedRectangle(cornerRadius: 3)
                            .strokeBorder(on ? Color.accentColor : .primary.opacity(0.5),
                                          style: StrokeStyle(lineWidth: 1.5, dash: ratio == .auto ? [3, 2] : []))
                            .frame(width: box.width, height: box.height).frame(height: 18)
                        Text(ratio.rawValue).font(.system(size: 10.5, weight: on ? .semibold : .regular))
                            .foregroundStyle(on ? Color.accentColor : .secondary)
                    }
                    .frame(maxWidth: .infinity).frame(height: 40)
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain).editorTip("Aspect ratio · \(ratio.rawValue)").accessibilityAddTraits(on ? .isSelected : [])
            }
        }
    }

    /// A small copy of the result: click where the picture should sit.
    private var positions: some View {
        let align = layout.align
        return ZStack {
            VStack(spacing: 0) {
                ForEach(0..<3, id: \.self) { row in
                    HStack(spacing: 0) {
                        ForEach(0..<3, id: \.self) { column in
                            let at = CGPoint(x: Double(column) / 2, y: Double(row) / 2)
                            let label = ["Top", "Middle", "Bottom"][row] + " " + ["left", "center", "right"][column]
                            Button { withAnimation(.easeOut(duration: 0.14)) { model.edit { $0.layout.align = at } } } label: {
                                Circle().fill(.primary.opacity(0.2)).frame(width: 4, height: 4)
                                    .frame(maxWidth: .infinity, maxHeight: .infinity).contentShape(Rectangle())
                            }
                            .buttonStyle(.plain)
                            .editorTip(label).accessibilityLabel(label)
                        }
                    }
                }
            }
            RoundedRectangle(cornerRadius: 3).fill(Color.accentColor)
                .frame(width: 40, height: 24)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: Alignment(
                    horizontal: align.x == 0 ? .leading : align.x == 1 ? .trailing : .center,
                    vertical: align.y == 0 ? .top : align.y == 1 ? .bottom : .center))
                .padding(4)
                .allowsHitTesting(false)
        }
        .frame(width: 112, height: 72)
        .overlay(RoundedRectangle(cornerRadius: 5).strokeBorder(.primary.opacity(0.2)).allowsHitTesting(false))
    }
}
