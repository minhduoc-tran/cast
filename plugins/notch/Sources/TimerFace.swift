import SwiftUI

/// The ring is the start and pause button; the right side picks a duration or resets it.
struct TimerFace: View {
    @ObservedObject var model: Notch
    @State private var hovered = false

    var body: some View {
        let timer = model.focus
        HStack(spacing: 16) {
            Button { model.toggle() } label: {
                ZStack {
                    Circle().fill(Color.ink.opacity(hovered ? 0.14 : 0)).padding(10)
                    Ring(fraction: timer.fraction, size: 68, line: 6, tint: timer.running || timer.idle ? .accent : .muted)
                    Image(systemName: timer.running ? "pause.fill" : "play.fill")
                        .font(.system(size: 21, weight: .semibold)).offset(x: timer.running ? 0 : 2)
                }
                .frame(width: 68, height: 68)
                .contentShape(Circle())
            }
            .onHover { hovered = $0 }
            .help(timer.running ? "Pause" : "Start or resume")
            .accessibilityLabel(timer.running ? "Pause" : "Start or resume")
            VStack(alignment: .leading, spacing: 0) {
                Text(timer.display).font(.system(size: 36, weight: .semibold)).monospacedDigit().tracking(-0.8)
                    .foregroundStyle(timer.running || timer.idle ? Color.ink : .muted)
                caption(timer).font(.system(size: 12, weight: .medium)).foregroundStyle(Color.muted)
            }
            .fixedSize()
            Spacer(minLength: 0)
            if timer.idle {
                HStack(spacing: 2) { ForEach(Focus.presets, id: \.self, content: preset) }
            } else {
                IconButton(icon: "arrow.counterclockwise", label: "Reset timer") { model.reset() }
            }
        }
    }

    private func caption(_ timer: Focus) -> Text {
        if let end = timer.deadline { return Text("Until \(end, style: .time)") }
        return Text(timer.finished ? "Session complete" : timer.idle ? "Focus" : "Paused")
    }

    private func preset(_ minutes: Int) -> some View {
        let selected = minutes == model.focus.minutes
        return Button { model.reset(to: minutes) } label: {
            Text("\(minutes)").font(.system(size: 13, weight: .semibold)).monospacedDigit()
                .foregroundStyle(selected ? Color.ink : .muted)
                .frame(width: 34, height: 26)
                .background(Color.ink.opacity(selected ? 0.16 : 0), in: Capsule())
                .contentShape(Rectangle())
        }
        .help("\(minutes) minutes").accessibilityLabel("\(minutes) minutes")
    }
}
