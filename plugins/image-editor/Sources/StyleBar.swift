import SwiftUI

/// File details and the viewport controls stay anchored as the selection changes.
struct StyleBar: View {
    @ObservedObject var model: EditorModel
    static let side: CGFloat = 173

    var body: some View {
        HStack(spacing: 0) {
            // The same room on both sides keeps the controls in the middle.
            Group { if let state = model.state { fileInfo(state) } }.frame(width: Self.side, alignment: .leading)
            controls.frame(maxWidth: .infinity)
            HStack(spacing: 0) {
                if !model.selectedIDs.isEmpty && model.cropDraft == nil {
                    BarButton(symbol: "plus.square.on.square", help: "Duplicate", key: "⌘D", action: model.duplicateSelected)
                    BarButton(symbol: "trash", help: "Delete", key: "⌫", action: model.deleteSelected)
                    Rule().padding(.horizontal, 5)
                }
                zoom
            }
            .frame(width: Self.side, alignment: .trailing)
        }
        .padding(.horizontal, 20)
        .padding(.bottom, 4)
    }

    private func fileInfo(_ state: EditState) -> some View {
        let size = Scene(state).canvas
        return VStack(alignment: .leading, spacing: 2) {
            Text(state.picture.name).font(.system(size: 12, weight: .medium))
                .lineLimit(1).truncationMode(.middle).foregroundStyle(.primary.opacity(0.82))
            Text(verbatim: "\(Int(size.width)) × \(Int(size.height)) px")
                .font(.system(size: 11).monospacedDigit()).foregroundStyle(.secondary)
        }
        .padding(.trailing, 12)
        .editorTip(state.picture.name)
    }

    private var zoom: some View {
        HStack(spacing: 0) {
            zoomButton("minus", label: "Zoom out", key: "⌘−", factor: 1 / 1.5)
                .disabled(model.zoom <= 1)
            Button(action: model.resetZoom) {
                Text(verbatim: model.zoom == 1 ? "Fit" : String(format: "%.3g×", model.zoom))
                    .font(.system(size: 12, weight: .medium).monospacedDigit())
                    .frame(width: 46, height: 28).contentShape(Rectangle())
            }
            .buttonStyle(.plain).editorTip("Zoom to fit", key: "⌘0")
            zoomButton("plus", label: "Zoom in", key: "⌘=", factor: 1.5)
                .disabled(model.zoom >= 16)
        }
    }

    private func zoomButton(_ symbol: String, label: String, key: String, factor: CGFloat) -> some View {
        Button { model.scaleZoom(by: factor) } label: {
            Image(systemName: symbol).font(.system(size: 12, weight: .medium))
                .frame(width: 26, height: 28).contentShape(Rectangle())
        }
        .buttonStyle(.plain).accessibilityLabel(label).editorTip(label, key: key)
    }

    @ViewBuilder private var controls: some View {
        if let draft = model.cropDraft {
            HStack(spacing: 8) { crop(draft) }.font(.system(size: 12, weight: .medium))
        } else if model.tool == .erase {
            let empty = model.state?.annotations.isEmpty != false
            HStack(spacing: 8) {
                hint(empty ? "Nothing to erase" : "Drag over drawings to erase")
                Rule()
                Button("Erase All", action: model.eraseAll)
                    .buttonStyle(.plain).foregroundStyle(.red).padding(.horizontal, 6)
                    .disabled(empty).opacity(empty ? 0.4 : 1).editorTip("Erase all drawings")
            }
            .font(.system(size: 12, weight: .medium))
        } else if !model.styledKinds.isEmpty {
            ViewThatFits(in: .horizontal) {
                StyleControls(model: model, shortcuts: model.shortcuts, kinds: model.styledKinds, compact: false)
                StyleControls(model: model, shortcuts: model.shortcuts, kinds: model.styledKinds, compact: true)
            }
        } else if model.selectedIDs.count > 1 {
            let units = model.selectedUnits.count
            hint(units == 1 ? "Group of \(model.selectedIDs.count)   ·   double-click to edit inside   ·   ⇧⌘G ungroup"
                : "\(units) selected   ·   ⇧ click to add or remove   ·   ⌘G group")
        } else if let mark = model.selected {
            let pixelate = mark.kind == .pixelate
            hint(pixelate ? "Pixelated area" : "Spotlight")
        } else if model.tool == .select {
            hint("Drag to select   ·   ⇧ click to add   ·   ⌘A select all")
        } else {
            let pixelate = model.tool == .draw(.pixelate)
            hint(pixelate ? "Drag to pixelate an area" : "Drag to highlight an area")
        }
    }

    private func hint(_ title: String) -> some View {
        Text(title).font(.system(size: 12)).foregroundStyle(.secondary)
    }

    private static let ratios: [(String, CGFloat?)] = [
        ("Free", nil), ("1:1", 1), ("4:3", 4 / 3), ("16:9", 16 / 9), ("3:4", 3 / 4), ("9:16", 9 / 16),
    ]

    @ViewBuilder private func crop(_ draft: CGRect) -> some View {
        HStack(spacing: 0) {
            ForEach(Self.ratios, id: \.0) { name, value in
                let on = model.cropRatio == value
                Button { model.setCropRatio(value) } label: {
                    Text(name).foregroundStyle(on ? Color.accentColor : .primary.opacity(0.8))
                        .frame(width: 44, height: 28)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain).editorTip(value == nil ? "Free crop" : "Crop to \(name)")
                .accessibilityAddTraits(on ? .isSelected : [])
            }
        }
        Rule()
        Text(verbatim: "\(Int(draft.width.rounded())) × \(Int(draft.height.rounded()))")
            .font(.system(size: 11).monospacedDigit()).foregroundStyle(.secondary).frame(width: 94)
        BarButton(symbol: "arrow.counterclockwise", help: "Reset crop") {
            model.setCropRatio(nil)
            model.cropDraft = model.state?.picture.bounds
        }
        Rule()
        Button("Cancel", action: model.cancelCrop).buttonStyle(.plain).padding(.horizontal, 6).editorTip("Cancel crop", key: "Esc")
        Button(action: model.applyCrop) {
            Text("Crop").foregroundStyle(.white).frame(width: 58, height: 28)
                .background(RoundedRectangle(cornerRadius: 8).fill(Color.accentColor))
        }
        .buttonStyle(.plain).editorTip("Apply crop", key: "Return")
    }
}

/// Sets groups of controls apart on the bare surface.
struct Rule: View {
    var body: some View { Rectangle().fill(.primary.opacity(0.14)).frame(width: 1, height: 18) }
}
