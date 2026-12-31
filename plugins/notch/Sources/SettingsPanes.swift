import SwiftUI

private extension View {
    func group() -> some View {
        background(Color.ink.opacity(0.05), in: RoundedRectangle(cornerRadius: 12, style: .continuous))
    }
}

private struct Row<Control: View>: View {
    let title: String
    let summary: String
    @ViewBuilder let control: Control

    var body: some View {
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title)
                Text(summary).font(.system(size: 11)).foregroundStyle(Color.muted)
            }
            Spacer(minLength: 0)
            control
        }
        .padding(.horizontal, 14).frame(height: 54)
    }
}

private struct Rule: View {
    var body: some View { Color.ink.opacity(0.07).frame(height: 1).padding(.leading, 14) }
}

struct WidgetsPane: View {
    @ObservedObject var model: Notch

    var body: some View {
        HStack(spacing: 8) {
            Text("In the pill")
            Spacer(minLength: 0)
            Toggle("Time", isOn: $model.preferences[inPill: .clock])
            Toggle("Battery", isOn: $model.preferences[inPill: .battery]).padding(.leading, 12)
        }
        .toggleStyle(.switch).controlSize(.small)
        .padding(.horizontal, 14).frame(height: 44)
        .group()
        .padding(.bottom, 12)
        List {
            ForEach(model.preferences.order) { widget in
                row(widget).listRowInsets(EdgeInsets()).listRowSeparator(.hidden).listRowBackground(Color.clear)
            }
            .onMove { model.preferences.order.move(fromOffsets: $0, toOffset: $1) }
        }
        .listStyle(.plain).scrollContentBackground(.hidden).scrollDisabled(true)
        .environment(\.defaultMinListRowHeight, 54)
        .frame(height: 54 * CGFloat(Widget.allCases.count))
        .group()
        Text("Drag a row to change the order. Pins stay in the pill, also for a widget that is off. A running timer takes one side.")
            .font(.system(size: 11)).foregroundStyle(Color.muted).fixedSize(horizontal: false, vertical: true)
            .padding(.top, 10)
    }

    private func row(_ widget: Widget) -> some View {
        let shown = model.preferences.shows(widget)
        // An empty panel would leave nothing to look at.
        let last = shown && model.preferences.hidden.count == Widget.allCases.count - 1
        return HStack(spacing: 12) {
            Image(systemName: widget.icon).font(.system(size: 13, weight: .medium)).frame(width: 30, height: 30)
                .background(Color.ink.opacity(0.08), in: RoundedRectangle(cornerRadius: 8, style: .continuous))
            VStack(alignment: .leading, spacing: 2) {
                Text(widget.name)
                Text(widget.summary).font(.system(size: 11)).foregroundStyle(Color.muted).lineLimit(1)
            }
            Spacer(minLength: 0)
            pin(widget)
            Toggle(widget.name, isOn: Binding(get: { shown }, set: { model.preferences.set(widget, shown: $0) }))
                .toggleStyle(.switch).controlSize(.small).labelsHidden().disabled(last)
        }
        .padding(.horizontal, 5).frame(height: 54)
        .overlay(alignment: .bottom) { if widget != model.preferences.order.last { Rule().padding(.leading, 40) } }
        .contentShape(Rectangle())
    }

    private func pin(_ widget: Widget) -> some View {
        let side = model.preferences.pin(of: widget)
        return Menu {
            Picker("Pin", selection: Binding(get: { side }, set: { model.preferences.pin(widget, to: $0) })) {
                Text("Pin left").tag(Side?.some(.left))
                Text("Pin right").tag(Side?.some(.right))
                Text("Not pinned").tag(Side?.none)
            }
            .pickerStyle(.inline).labelsHidden()
        } label: {
            HStack(spacing: 4) {
                Image(systemName: side == nil ? "pin" : "pin.fill").font(.system(size: 10))
                Text(side == nil ? "Pin" : side == .left ? "Left" : "Right").font(.system(size: 11, weight: .medium))
            }
            .foregroundStyle(side == nil ? Color.muted : model.preferences.accent.color)
            .padding(.horizontal, 8).frame(height: 22)
            .background(Color.ink.opacity(0.07), in: Capsule())
        }
        .menuStyle(.button).buttonStyle(.plain).menuIndicator(.hidden).fixedSize()
        .help("Keep in the pill").accessibilityLabel("Pin \(widget.name)")
    }
}

struct AppearancePane: View {
    @Binding var preferences: Preferences

    var body: some View {
        VStack(spacing: 0) {
            Row(title: "Color", summary: "Rings, bars and the pill's light") {
                HStack(spacing: 10) {
                    ForEach(Accent.allCases, id: \.self) { accent in
                        Button { preferences.accent = accent } label: {
                            Circle().fill(accent.color).frame(width: 18, height: 18).padding(3)
                                .overlay(Circle().strokeBorder(Color.ink.opacity(preferences.accent == accent ? 0.9 : 0), lineWidth: 1.5))
                        }
                        .buttonStyle(.plain).focusable(false).help(accent.rawValue.capitalized)
                        .accessibilityLabel(accent.rawValue.capitalized)
                        .accessibilityAddTraits(preferences.accent == accent ? .isSelected : [])
                    }
                }
            }
            Rule()
            Row(title: "Edge", summary: "A thin line around the pill and panel") {
                Toggle("Edge", isOn: $preferences.edge).toggleStyle(.switch).controlSize(.small).labelsHidden()
            }
            Rule()
            Row(title: "Position", summary: "When there is no notch") {
                Picker("Position", selection: $preferences.side) {
                    ForEach(Side.allCases, id: \.self) { Text($0.rawValue.capitalized) }
                }
                .pickerStyle(.segmented).labelsHidden().fixedSize()
            }
        }
        .group()
    }
}

struct BehaviorPane: View {
    @Binding var preferences: Preferences

    var body: some View {
        VStack(spacing: 0) {
            Row(title: "Open on hover", summary: "Off: click the pill to open it") {
                Toggle("Open on hover", isOn: $preferences.hover).toggleStyle(.switch).controlSize(.small).labelsHidden()
            }
            Rule()
            Row(title: "Hover delay", summary: "Wait before it opens") {
                Slider(value: $preferences.delay, in: 0.1...1).labelsHidden().focusable(false).frame(width: 110)
                Text(String(format: "%.1fs", preferences.delay)).font(.reading).foregroundStyle(Color.muted)
                    .frame(width: 30, alignment: .trailing)
            }
            .disabled(!preferences.hover).opacity(preferences.hover ? 1 : 0.5)
            Rule()
            Row(title: "Sound", summary: "Play Glass when a focus session ends") {
                Toggle("Sound", isOn: $preferences.sound).toggleStyle(.switch).controlSize(.small).labelsHidden()
            }
        }
        .group()
    }
}
