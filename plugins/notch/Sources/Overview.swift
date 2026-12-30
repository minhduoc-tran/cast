import SwiftUI

/// Every widget at a glance, side by side.
struct Overview: View {
    @ObservedObject var model: Notch

    var body: some View {
        let widgets = model.widgets
        if widgets.isEmpty {
            Button("Choose widgets in Settings") { model.settings() }
                .font(.system(size: 13, weight: .medium)).foregroundStyle(Color.muted)
        } else {
            HStack(spacing: Self.gap) {
                ForEach(widgets) { card($0).frame(minWidth: $0.width, maxWidth: .infinity) }
            }
        }
    }

    static let gap: CGFloat = 10

    @ViewBuilder private func card(_ widget: Widget) -> some View {
        switch widget {
        case .files: FilesCard(model: model)
        case .focus: FocusCard(model: model)
        case .codex: if let limits = model.limits { LimitsCard(limits: limits) }
        case .battery: if let battery = model.battery { BatteryCard(battery: battery) }
        case .activity: ActivityCard(history: model.history)
        case .clock: ClockCard()
        }
    }
}

struct Card<Content: View>: View {
    let title: String
    var lit = false
    @ViewBuilder let content: Content

    var body: some View {
        let shape = RoundedRectangle(cornerRadius: 16, style: .continuous)
        content
            .padding(.top, 25)
            .overlay(alignment: .topLeading) { Text(title).foregroundStyle(Color(white: 0.72)) }
            .font(.system(size: 12, weight: .medium))
            .padding(14)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(lit ? Color.accent.opacity(0.16) : .white.opacity(0.055), in: shape)
            .overlay(shape.strokeBorder(lit ? Color.accent : .white.opacity(0.08), lineWidth: 1))
    }
}

extension View {
    /// A value on the title's line.
    func corner(_ value: some View) -> some View {
        overlay(alignment: .topTrailing) { value.font(.reading).offset(y: -25) }
    }
}

private struct FocusCard: View {
    @ObservedObject var model: Notch

    var body: some View {
        let timer = model.focus
        Card(title: "Focus") {
            VStack(spacing: 8) {
                ZStack {
                    Ring(fraction: timer.fraction, size: 84, line: 6, tint: timer.running || timer.idle ? .accent : .muted)
                    Text(timer.finished ? "Done" : timer.display)
                        .font(.system(size: 17, weight: .semibold, design: .monospaced))
                }
                HStack(spacing: 2) {
                    IconButton(icon: timer.running ? "pause.fill" : "play.fill",
                               label: timer.running ? "Pause" : "Start or resume", selected: true) { model.toggle() }
                    if !timer.idle {
                        IconButton(icon: "arrow.counterclockwise", label: "Reset timer") { model.reset() }
                    }
                }
            }
            .frame(maxWidth: .infinity)
            .corner(Button { model.reset(to: next) } label: {
                Text("\(timer.minutes)m").foregroundStyle(Color.muted).contentShape(Rectangle())
            }
            .disabled(!timer.idle)
            .help("Change to \(next) minutes").accessibilityLabel("\(timer.minutes) minutes, change to \(next)"))
        }
    }

    private var next: Int {
        let i = Focus.presets.firstIndex(of: model.focus.minutes) ?? 0
        return Focus.presets[(i + 1) % Focus.presets.count]
    }
}

private struct FilesCard: View {
    @ObservedObject var model: Notch

    var body: some View {
        let items = model.shelf.items
        Card(title: "Files", lit: model.targeted) {
            VStack(spacing: 0) {
                if items.isEmpty || model.targeted {
                    VStack(spacing: 8) {
                        Image(systemName: "tray.and.arrow.down.fill").font(.system(size: 24))
                            .foregroundStyle(model.targeted ? Color.accent : .muted)
                        Text(model.targeted ? "Release to add" : "Drop files or folders here")
                            .foregroundStyle(model.targeted ? .white : .muted)
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else {
                    ScrollView(.horizontal, showsIndicators: false) {
                        LazyHStack(spacing: 0) {
                            ForEach(items, id: \.self) { url in FileItem(url: url) { model.remove(url) } }
                        }
                    }
                    .frame(height: 78)
                    .padding(.horizontal, -8)
                    Spacer(minLength: 0)
                    HStack {
                        Text("Drag out to use").foregroundStyle(Color.muted)
                        Spacer()
                        Button("Clear") { model.clear() }.help("Keep the original files")
                    }
                }
            }
            .corner(Text(items.isEmpty ? "" : "\(items.count)").foregroundStyle(Color.muted))
        }
    }
}

private struct BatteryCard: View {
    let battery: Battery

    var body: some View {
        let tint: Color = battery.plugged ? .charge : battery.percent <= 20 ? .orange : .white
        Card(title: "Battery") {
            VStack(alignment: .leading, spacing: 2) {
                Spacer(minLength: 0)
                HStack(alignment: .firstTextBaseline, spacing: 1) {
                    Text("\(battery.percent)").font(.system(size: 38, weight: .semibold)).monospacedDigit().tracking(-1)
                    Text("%").font(.system(size: 17, weight: .semibold)).foregroundStyle(Color.muted)
                }
                Text(caption).foregroundStyle(Color.muted)
                Spacer(minLength: 0)
                Bar(fraction: Double(battery.percent) / 100, tint: tint)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .corner(Image(systemName: battery.plugged ? "bolt.fill" : battery.symbol).foregroundStyle(tint).frame(height: 14))
        }
    }

    private var caption: String {
        let state = battery.charging ? "Charging" : battery.plugged ? (battery.percent >= 100 ? "Full" : "Plugged in") : "On battery"
        guard let minutes = battery.minutes else { return state }
        let time = String(format: "%d:%02d", minutes / 60, minutes % 60)
        return battery.charging ? "\(time) to full" : "\(time) left"
    }
}

private struct ClockCard: View {
    var body: some View {
        Card(title: "Clock") {
            TimelineView(.everyMinute) { now in
                VStack(alignment: .leading, spacing: 2) {
                    Text(now.date, format: .dateTime.hour(.defaultDigits(amPM: .omitted)).minute())
                        .font(.system(size: 38, weight: .semibold)).monospacedDigit().tracking(-1)
                    Text(now.date, format: .dateTime.weekday(.wide)).foregroundStyle(Color.muted)
                    Text(now.date, format: .dateTime.day().month(.wide)).foregroundStyle(Color.muted)
                }
                .lineLimit(1).fixedSize()
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
            }
        }
    }
}

/// One column per week, today in the last one.
private struct ActivityCard: View {
    let history: History
    private let weeks = 11, cell: CGFloat = 9.5, gap: CGFloat = 2.5

    var body: some View {
        let calendar = Calendar.current
        let today = calendar.startOfDay(for: Date())
        let row = (calendar.component(.weekday, from: today) - calendar.firstWeekday + 7) % 7
        Card(title: "Activity") {
            VStack(spacing: 0) {
                HStack(spacing: gap) {
                    ForEach(0..<weeks, id: \.self) { week in
                        VStack(spacing: gap) {
                            ForEach(0..<7, id: \.self) { day in
                                let ago = (weeks - 1 - week) * 7 + row - day
                                RoundedRectangle(cornerRadius: 2.5)
                                    .fill(ago < 0 ? .clear : shade(calendar.date(byAdding: .day, value: -ago, to: today)!))
                                    .frame(width: cell, height: cell)
                            }
                        }
                    }
                }
                Spacer(minLength: 0)
                HStack {
                    Text("Streak").foregroundStyle(Color.muted)
                    Spacer()
                    Text("\(history.streak(at: today))d").font(.reading)
                }
            }
            .frame(maxWidth: .infinity)
            .corner(Text("\(history.minutes(on: today))m").foregroundStyle(Color.accent))
            .help("Minutes of finished focus sessions, by day")
        }
    }

    private func shade(_ date: Date) -> Color {
        switch history.minutes(on: date) {
        case 0: return .white.opacity(0.08)
        case ..<30: return .accent.opacity(0.4)
        case ..<60: return .accent.opacity(0.6)
        case ..<120: return .accent.opacity(0.8)
        default: return .accent
        }
    }
}
