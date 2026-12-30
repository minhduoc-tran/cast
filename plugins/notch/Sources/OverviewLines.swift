import SwiftUI

/// One widget on one line. The columns match from line to line.
private struct Line<Middle: View>: View {
    let icon: String
    let title: String
    var tint: Color = .muted
    let value: String
    var alert = false
    let note: String
    @ViewBuilder let middle: Middle

    var body: some View {
        HStack(spacing: 10) {
            LineTitle(icon: icon, title: title, tint: tint)
            middle.frame(maxWidth: .infinity, alignment: .leading)
            Text(value).font(.reading).foregroundStyle(alert ? .orange : .white).frame(width: 36, alignment: .trailing)
            Text(note).font(.system(size: 11, weight: .medium)).foregroundStyle(Color.muted)
                .minimumScaleFactor(0.85).frame(width: 84, alignment: .leading)
        }
        .lineLimit(1)
        .frame(height: Overview.line)
        .contentShape(Rectangle())
    }
}

private struct LineTitle: View {
    let icon: String
    let title: String
    var tint: Color = .muted

    var body: some View {
        HStack(spacing: 10) {
            Image(systemName: icon).font(.system(size: 12)).foregroundStyle(tint).frame(width: 18)
            Text(title).font(.system(size: 12, weight: .medium)).frame(width: 74, alignment: .leading)
        }
    }
}

struct LimitLine: View {
    let window: CodexLimits.Window
    let updated: Date

    var body: some View {
        let now = Date(), used = window.used(at: now)
        Line(icon: window.minutes < 1440 ? "gauge.with.dots.needle.50percent" : "calendar",
             title: "Codex \(window.name.lowercased())", value: "\(Int(used.rounded()))%", alert: used >= 80,
             note: now >= window.resets ? "was reset" : "resets \(Self.short(window.resets, now))") {
            Bar(fraction: used / 100, tint: used >= 80 ? .orange : .accent)
        }
        .help("Used, as Codex last wrote it on this Mac: \(Self.short(updated, now)). Changes when you use Codex.")
    }

    /// The time for today, the day otherwise.
    private static func short(_ date: Date, _ now: Date) -> String {
        Calendar.current.isDate(date, inSameDayAs: now) ? date.formatted(date: .omitted, time: .shortened)
            : date.formatted(.dateTime.day().month(.abbreviated))
    }
}

struct BatteryLine: View {
    let battery: Battery

    var body: some View {
        let low = !battery.plugged && battery.percent <= 20
        Line(icon: battery.symbol, title: "Battery", tint: battery.plugged ? .charge : low ? .orange : .muted,
             value: "\(battery.percent)%", alert: low, note: note) {
            Bar(fraction: Double(battery.percent) / 100, tint: battery.plugged ? .charge : low ? .orange : .white)
        }
    }

    private var note: String {
        let state = battery.charging ? "Charging" : battery.plugged ? (battery.percent >= 100 ? "Full" : "Plugged in") : "On battery"
        guard let minutes = battery.minutes else { return state }
        let time = String(format: "%d:%02d", minutes / 60, minutes % 60)
        return battery.charging ? "\(time) to full" : "\(time) left"
    }
}

/// The last two weeks, today at the end.
struct ActivityLine: View {
    let history: History

    var body: some View {
        let today = Calendar.current.startOfDay(for: Date()), streak = history.streak(at: today)
        Line(icon: "square.grid.3x3.fill", title: "Today", value: "\(history.minutes(on: today))m",
             note: streak == 0 ? "No streak" : "\(streak) day streak") {
            HStack(spacing: 3) {
                ForEach((0..<14).reversed(), id: \.self) { ago in
                    RoundedRectangle(cornerRadius: 2)
                        .fill(shade(Calendar.current.date(byAdding: .day, value: -ago, to: today)!)).frame(height: 8)
                }
            }
        }
        .help("Minutes of finished focus sessions, over the last 14 days")
    }

    private func shade(_ date: Date) -> Color {
        switch history.minutes(on: date) {
        case 0: return .white.opacity(0.14)
        case ..<30: return .accent.opacity(0.4)
        case ..<60: return .accent.opacity(0.6)
        case ..<120: return .accent.opacity(0.8)
        default: return .accent
        }
    }
}

struct ClockLine: View {
    var body: some View {
        TimelineView(.everyMinute) { now in
            Line(icon: "clock", title: "Clock",
                 value: now.date.formatted(.dateTime.hour(.twoDigits(amPM: .omitted)).minute()),
                 note: now.date.formatted(.dateTime.day().month(.abbreviated))) {
                Text(now.date, format: .dateTime.weekday(.wide)).font(.system(size: 12)).foregroundStyle(Color.muted)
            }
        }
    }
}

struct FilesLine: View {
    @ObservedObject var model: Notch

    var body: some View {
        let items = model.shelf.items
        HStack(spacing: 10) {
            LineTitle(icon: items.isEmpty ? "tray" : "tray.full", title: "Files", tint: model.targeted ? .accent : .muted)
            if items.isEmpty || model.targeted {
                Text(model.targeted ? "Release to add" : "Drop files or folders here")
                    .font(.system(size: 12, weight: model.targeted ? .semibold : .regular))
                    .foregroundStyle(model.targeted ? Color.accent : .muted)
                Spacer(minLength: 0)
            } else {
                ScrollView(.horizontal, showsIndicators: false) {
                    LazyHStack(spacing: 8) { ForEach(items, id: \.self) { SmallFile(url: $0) } }
                }
                Text("\(items.count)").font(.reading).frame(width: 36, alignment: .trailing)
                Button { model.clear() } label: {
                    Text("Clear").font(.system(size: 11, weight: .medium)).foregroundStyle(Color.muted).contentShape(Rectangle())
                }
                .focusable(false).help("Keep the original files").frame(width: 84, alignment: .leading)
            }
        }
        .lineLimit(1)
        .frame(height: Overview.line)
    }
}

/// Drag it out or click to find it. The Files page shows names and removes one at a time.
private struct SmallFile: View {
    let url: URL

    var body: some View {
        Image(nsImage: NSWorkspace.shared.icon(forFile: url.path)).resizable().frame(width: 26, height: 26)
            .contentShape(Rectangle())
            .onDrag { NSItemProvider(object: url as NSURL) }
            .onTapGesture { NSWorkspace.shared.activateFileViewerSelecting([url]) }
            .help("\(url.lastPathComponent) · Drag out, or click to show in Finder")
            .accessibilityLabel(url.lastPathComponent)
    }
}
