import SwiftUI

/// The collapsed pill: a mark on the left, its value on the right, the camera between them if there is one.
struct GlanceView: View {
    @ObservedObject var model: Notch
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        let attached = model.placement.attached
        if model.glance == .idle {
            if attached {
                Color.clear
            } else {
                HStack(spacing: 7) {
                    Ring(fraction: 0.67, size: 12, line: 2.5)
                    Capsule().fill(Color.ink.opacity(0.85)).frame(width: 15, height: 3.5)
                }
            }
        } else if model.glance == .pins {
            let pins = model.pins
            HStack(spacing: 12) {
                if let left = model.preferences.left, pins.contains(left) { PinView(model: model, widget: left) }
                if attached { Spacer(minLength: 0) }
                if let right = model.preferences.right, pins.contains(right) { PinView(model: model, widget: right) }
            }
            .padding(.horizontal, attached ? Placement.wingMargin : 0)
        } else {
            let beside = model.beside.first
            HStack(spacing: 0) {
                mark.frame(width: 18, height: 18)
                if attached && beside == nil { Spacer(minLength: 0) } else { Spacer().frame(width: 8) }
                value.font(.system(size: 13, weight: .semibold)).monospacedDigit().fixedSize()
                if let beside {
                    Spacer(minLength: 0)
                    PinView(model: model, widget: beside)
                }
            }
            .frame(maxWidth: beside == nil && !attached ? nil : .infinity, maxHeight: .infinity)
            .padding(.leading, attached ? 20 : beside == nil ? 0 : 11)
            .padding(.trailing, attached ? Placement.wingMargin : beside == nil ? 0 : 11)
            .frame(maxWidth: .infinity)
            .background { if model.glance == .focus && !attached {
                PillEdge(fraction: model.focus.finished ? 1 : model.focus.fraction, running: model.focus.running || model.focus.finished)
            } }
        }
    }

    @ViewBuilder private var mark: some View {
        switch model.glance {
        case .power:
            Image(systemName: model.battery?.plugged == true ? "bolt.fill" : "powerplug.fill")
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(model.battery?.plugged == true ? Color.charge : .ink)
        case .files:
            if let first = model.shelf.items.first {
                Image(nsImage: NSWorkspace.shared.icon(forFile: first.path)).resizable()
            }
        default:
            if model.focus.finished {
                Image(systemName: "checkmark.circle.fill").font(.system(size: 15, weight: .semibold))
                    .foregroundStyle(Color.accent)
            } else if model.focus.running {
                if model.placement.attached {
                    Ring(fraction: model.focus.fraction, size: 16, line: 3)
                } else {
                    Pulse(second: Int(model.focus.display.suffix(2)) ?? 0, moves: !reduceMotion)
                        .frame(width: 16, height: 14)
                }
            } else {
                Image(systemName: "pause.fill").font(.system(size: 12, weight: .semibold)).foregroundStyle(Color.muted)
            }
        }
    }

    private var value: some View {
        switch model.glance {
        case .power: return Text("\(model.battery?.percent ?? 0)%")
        case .files: return Text("\(model.shelf.items.count)")
        default:
            return Text(model.focus.finished ? "Done" : model.focus.display)
                .foregroundColor(model.focus.running || model.focus.finished ? Color.ink : .muted)
        }
    }
}

/// One pinned widget: its mark and its most useful number.
struct PinView: View {
    @ObservedObject var model: Notch
    let widget: Widget

    var body: some View {
        HStack(spacing: 4) {
            switch widget {
            case .codex:
                let used = model.limits?.windows.map { $0.used(at: Date()) }.max() ?? 0
                Ring(fraction: used / 100, size: 14, line: 2.5, tint: used >= 80 ? .warn : .accent)
                Text("\(Int(used.rounded()))%")
            case .battery:
                let plugged = model.battery?.plugged == true
                Image(systemName: plugged ? "bolt.fill" : model.battery?.symbol ?? "battery.0").font(.system(size: 11))
                    .foregroundStyle(plugged ? Color.charge : .muted)
                Text("\(model.battery?.percent ?? 0)%")
            case .focus:
                Image(systemName: "timer").foregroundStyle(Color.accent)
                Text("\(model.focus.minutes)m")
            case .files:
                Image(systemName: "tray").foregroundStyle(Color.accent)
                Text("\(model.shelf.items.count)")
            case .activity:
                Image(systemName: "flame.fill").foregroundStyle(Color.accent)
                Text("\(model.history.streak(at: Date()))d")
            case .clock:
                TimelineView(.everyMinute) { Text($0.date, format: .dateTime.hour(.defaultDigits(amPM: .omitted)).minute()) }
            }
        }
        .font(.system(size: 12, weight: .semibold)).monospacedDigit().fixedSize()
    }
}
