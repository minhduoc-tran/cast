import SwiftUI

struct LimitsCard: View {
    let limits: CodexLimits

    var body: some View {
        let now = Date()
        Card(title: "Codex") {
            VStack(alignment: .leading, spacing: 13) {
                ForEach(limits.windows, id: \.minutes) { row($0, now) }
                Spacer(minLength: 0)
                Text("Updated \(Self.short(limits.updated, now))").font(.system(size: 11)).foregroundStyle(Color.muted)
            }
            .padding(.top, 5)
            .frame(maxWidth: .infinity, alignment: .leading)
            .corner(Text("used").foregroundStyle(Color.muted))
        }
        .help("Read from the session files Codex keeps on this Mac. Changes when you use Codex.")
    }

    private func row(_ window: CodexLimits.Window, _ now: Date) -> some View {
        let used = window.used(at: now)
        let tint: Color = used >= 80 ? .orange : .accent
        return VStack(spacing: 5) {
            HStack(spacing: 5) {
                Text(window.name)
                Text(now >= window.resets ? "was reset" : "resets \(Self.short(window.resets, now))")
                    .font(.system(size: 11)).foregroundStyle(Color.muted)
                Spacer(minLength: 0)
                Text("\(Int(used.rounded()))%").font(.reading).foregroundStyle(used >= 80 ? .orange : .white)
            }
            .lineLimit(1)
            Bar(fraction: used / 100, tint: tint)
        }
    }

    /// The time for today, the day otherwise.
    private static func short(_ date: Date, _ now: Date) -> String {
        Calendar.current.isDate(date, inSameDayAs: now) ? date.formatted(date: .omitted, time: .shortened)
            : date.formatted(.dateTime.day().month(.abbreviated))
    }
}
