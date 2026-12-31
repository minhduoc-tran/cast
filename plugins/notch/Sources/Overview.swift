import SwiftUI

/// The timer leads and every other widget is a line beside it, on one surface.
struct Overview: View {
    @ObservedObject var model: Notch

    static let ring: CGFloat = 122, gap: CGFloat = 26, line: CGFloat = 30, list: CGFloat = 408

    var body: some View {
        let widgets = model.widgets
        if widgets.isEmpty {
            Button("Choose widgets in Settings") { model.settings() }
                .font(.system(size: 13, weight: .medium)).foregroundStyle(Color.muted)
        } else if widgets == [.focus] {
            TimerFace(model: model)
        } else {
            HStack(spacing: Self.gap) {
                if widgets.contains(.focus) { Dial(model: model) }
                VStack(spacing: 0) {
                    ForEach(widgets.filter { $0 != .focus }) { lines($0) }
                }
                .frame(maxWidth: .infinity)
            }
        }
    }

    /// The room it needs, from the number of lines.
    static func size(focus: Bool, lines: Int) -> CGSize {
        guard lines > 0 else { return CGSize(width: 0, height: 78) }
        let height = CGFloat(lines) * line
        return focus ? CGSize(width: ring + gap + list, height: max(ring, height)) : CGSize(width: list, height: height)
    }

    @ViewBuilder private func lines(_ widget: Widget) -> some View {
        switch widget {
        case .focus: EmptyView()
        case .files: FilesLine(model: model)
        case .codex:
            if let limits = model.limits {
                ForEach(limits.windows, id: \.minutes) { LimitLine(window: $0, updated: limits.updated) }
            }
        case .battery: if let battery = model.battery { BatteryLine(battery: battery) }
        case .activity: ActivityLine(history: model.history)
        case .clock: ClockLine()
        }
    }
}

/// The timer with its buttons inside the ring.
private struct Dial: View {
    @ObservedObject var model: Notch

    var body: some View {
        let timer = model.focus
        ZStack {
            Ring(fraction: timer.fraction, size: Overview.ring, line: 6, tint: timer.running || timer.idle ? .accent : .muted)
            VStack(spacing: 3) {
                Text(timer.finished ? "Done" : timer.display)
                    .font(.system(size: 25, weight: .semibold)).monospacedDigit().tracking(-0.5)
                    .foregroundStyle(timer.running || timer.idle ? Color.ink : .muted)
                HStack(spacing: 0) {
                    IconButton(icon: timer.running ? "pause.fill" : "play.fill",
                               label: timer.running ? "Pause" : "Start or resume", bright: true) { model.toggle() }
                    if timer.idle {
                        IconButton(icon: "chevron.up.chevron.down", label: "Change to \(next) minutes") { model.reset(to: next) }
                    } else {
                        IconButton(icon: "arrow.counterclockwise", label: "Reset timer") { model.reset() }
                    }
                }
            }
            .offset(y: 6)
        }
    }

    private var next: Int {
        let i = Focus.presets.firstIndex(of: model.focus.minutes) ?? 0
        return Focus.presets[(i + 1) % Focus.presets.count]
    }
}
