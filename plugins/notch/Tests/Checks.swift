import AppKit
import IOKit.ps
import SwiftUI

@main struct Checks {
    static func focus() {
        let now = Date()
        var timer = Focus()
        precondition(timer.idle && timer.display == "25:00")
        timer.reset(to: 5)
        timer.toggle(at: now)
        precondition(timer.running && timer.display == "05:00")
        timer.tick(at: now.addingTimeInterval(24.25))
        precondition(timer.display == "04:36")
        timer.toggle(at: now.addingTimeInterval(25))
        precondition(!timer.running && !timer.idle && timer.display == "04:35")
        timer.tick(at: now.addingTimeInterval(600))
        precondition(timer.display == "04:35")
        timer.toggle(at: now.addingTimeInterval(610))
        precondition(timer.deadline == now.addingTimeInterval(885))
        precondition(timer.tick(at: now.addingTimeInterval(1200)))
        precondition(!timer.tick(at: now.addingTimeInterval(1201)))
        precondition(timer.finished && timer.display == "00:00" && timer.fraction == 0)
        timer.toggle(at: now)
        precondition(timer.running && timer.display == "05:00")
        timer.reset()
        precondition(timer.idle && !timer.running)
    }

    static func history() {
        let suite = "cast-notch-checks-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suite)!
        defer { defaults.removePersistentDomain(forName: suite) }
        let now = Date()
        func ago(_ days: Int) -> Date { Calendar.current.date(byAdding: .day, value: -days, to: now)! }
        var log = History(defaults: defaults)
        precondition(log.streak(at: now) == 0)
        for day in [1, 2, 4] { log.add(25, on: ago(day)) }
        precondition(log.streak(at: now) == 2)
        log.add(25, on: now)
        log.add(50, on: now)
        precondition(log.streak(at: now) == 3 && log.minutes(on: now) == 75)
        precondition(History(defaults: defaults).days == log.days)
    }

    @MainActor static func preferences(_ placement: Placement) {
        let suite = "cast-notch-checks-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suite)!
        defer { defaults.removePersistentDomain(forName: suite) }
        defaults.set(["activity", "gone", "focus"], forKey: "widgets")
        let model = Notch(placement: placement, battery: nil, preferences: Preferences(defaults: defaults))
        precondition(model.preferences.order == [.activity, .focus, .files, .codex, .battery, .clock])
        precondition(model.widgets == [.activity, .focus, .files])
        precondition(model.pins == [.clock] && model.glance == .pins)
        model.preferences.pin(.activity, at: .right)
        precondition(Preferences(defaults: defaults).left == .clock && Preferences(defaults: defaults).right == .activity)
        model.preferences.pin(nil, at: .left)
        model.preferences.pin(nil, at: .right)
        model.expanded = true
        let wide = model.frame.width
        // Without the timer only the lines are left, and each one adds its own height.
        model.preferences.set(.focus, shown: false)
        precondition(model.frame.width < wide && model.height(of: .overview) == 2 * Overview.line)
        model.preferences.set(.focus, shown: true)
        model.preferences.set(.files, shown: false)
        precondition(model.widgets == [.activity, .focus] && model.frame.width == wide)
        model.add([URL(fileURLWithPath: "/etc/hosts")])
        precondition(model.glance == .idle)
        model.preferences.pin(.activity, to: .left)
        model.preferences.pin(.focus, to: .right)
        precondition(model.glance == .pins && model.pins == [.activity, .focus])
        model.preferences.pin(.activity, to: .right)
        precondition(model.pins == [.activity] && model.preferences.pin(of: .focus) == nil)
        model.preferences.pin(.battery, to: .left)
        precondition(model.pins == [.activity])
        model.preferences.set(.activity, shown: false)
        precondition(model.pins == [.activity])
        model.toggle()
        precondition(model.glance == .focus && model.beside == [.activity])
        model.reset()
        model.preferences.set(.activity, shown: true)
        model.preferences.accent = .green
        model.preferences.delay = 0.5
        model.preferences.order.swapAt(0, 1)
        model.preferences.side = .right
        model.preferences.hover = false
        let saved = Preferences(defaults: defaults)
        precondition(saved.order.prefix(2) == [.focus, .activity] && saved.hidden == [.files, .clock])
        precondition(saved.side == .right && !saved.hover && saved.accent == .green && saved.delay == 0.5)
        precondition(saved.left == .battery && saved.right == .activity)
        model.preferences.pin(nil, at: .left)
        precondition(Preferences(defaults: defaults).left == nil)
        var pill = model.preferences
        pill[inPill: .clock] = true
        precondition(pill.left == .clock && pill.right == .activity)
        pill[inPill: .battery] = true
        precondition(pill.left == .clock && pill.right == .battery)
        pill[inPill: .clock] = false
        pill[inPill: .battery] = false
        precondition(Preferences(defaults: defaults).left == nil && Preferences(defaults: defaults).right == nil)
    }

    static func limits(_ folder: URL) throws {
        func line(_ time: String, _ id: String, _ primary: String, _ secondary: String = "null") -> String {
            "{\"timestamp\":\"2026-12-30T\(time).000Z\",\"type\":\"event_msg\",\"payload\":{\"type\":\"token_count\"," +
                "\"rate_limits\":{\"limit_id\":\"\(id)\",\"primary\":\(primary),\"secondary\":\(secondary)}}}\n"
        }
        func slot(_ percent: Double, _ minutes: Int) -> String {
            "{\"used_percent\":\(percent),\"window_minutes\":\(minutes),\"resets_at\":1798613950}"
        }
        let day = folder.appendingPathComponent("sessions/2026/12/29")
        try FileManager.default.createDirectory(at: day, withIntermediateDirectories: true)
        let root = folder.appendingPathComponent("sessions")
        precondition(CodexLimits.read(in: root) == nil && CodexLimits.read(in: folder.appendingPathComponent("none")) == nil)
        // The reading sits behind a record without figures, a cut-off line and more text than the first look covers.
        let long = String(repeating: "x", count: 300_000) + "\n"
        try (line("01:00:00", "codex", slot(10, 300)) + line("06:00:00", "codex", slot(80, 300), slot(13, 10080)) +
             line("07:00:00", "premium", "null") + long + "{\"rate_limits\":{").write(
                to: day.appendingPathComponent("a.jsonl"), atomically: true, encoding: .utf8)
        try line("05:00:00", "codex", slot(40, 43200)).write(
            to: day.appendingPathComponent("b.jsonl"), atomically: true, encoding: .utf8)
        let found = CodexLimits.read(in: root)!
        precondition(found.windows.map(\.percent) == [80, 13] && found.windows.map(\.name) == ["5h", "Week"])
        let reset = Date(timeIntervalSince1970: 1798613950)
        precondition(found.windows[0].used(at: reset - 1) == 80 && found.windows[0].used(at: reset) == 0)
        precondition(CodexLimits.decode(Data(line("05:00:00", "codex", slot(40, 43200)).utf8))!.windows.map(\.name) == ["30d"])
    }

    @MainActor static func screen() -> Placement {
        let left = CGRect(x: -1512, y: 940, width: 661, height: 32)
        let right = CGRect(x: -661, y: 940, width: 661, height: 32)
        let frame = CGRect(x: -1512, y: -10, width: 1512, height: 982)
        let visible = CGRect(x: -1512, y: 0, width: 1512, height: 940)
        let camera = Placement(frame: frame, visible: visible, inset: 32, left: left, right: right)
        let open = camera.frame(expanded: true, glance: .idle, page: .overview, overview: CGSize(width: 868, height: 150))
        let compact = camera.frame(expanded: false, glance: .focus, page: .overview)
        precondition(camera.attached && camera.gap == 190)
        precondition(open.maxY == frame.maxY && compact.maxY == frame.maxY)
        precondition(open.midX == frame.midX && compact.midX == frame.midX)
        precondition(open.maxX - right.minX >= 158 && left.maxX - open.minX >= 158)
        precondition(compact.maxX - right.minX >= 60)
        let desktop = Placement(frame: frame, visible: visible, inset: 0, left: nil, right: nil)
        precondition(!desktop.attached && desktop.frame(expanded: false, glance: .idle, page: .overview, overview: CGSize(width: 868, height: 150)).maxY < visible.maxY)
        // At its longest a pinned widget must still end before the camera.
        let suite = "cast-notch-checks-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suite)!
        defer { defaults.removePersistentDomain(forName: suite) }
        let full = Notch(placement: camera, battery: Battery(percent: 100, plugged: false, charging: false),
                         preferences: Preferences(defaults: defaults))
        full.show(CodexLimits(windows: [.init(percent: 100, minutes: 300, resets: .distantFuture)], updated: Date()))
        for widget in Widget.allCases {
            let width = NSHostingView(rootView: PinView(model: full, widget: widget)).fittingSize.width
            precondition(width <= widget.pinWidth, "\(widget) needs \(width)")
            let pill = camera.frame(expanded: false, glance: .pins, page: .overview, pins: [widget])
            precondition(pill.minX + Placement.wingMargin + width < left.maxX && pill.maxX - Placement.wingMargin - width > right.minX)
            precondition(pill.minY == visible.maxY)
        }
        for (side, x) in [(Side.left, frame.minX + 12), (.right, frame.maxX - 12 - 58)] {
            precondition(desktop.frame(expanded: false, glance: .idle, page: .overview, side: side).minX == x)
            precondition(camera.frame(expanded: false, glance: .idle, page: .overview, side: side).midX == frame.midX)
        }
        return camera
    }

    @MainActor static func power(_ placement: Placement) {
        let suite = "cast-notch-checks-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suite)!
        defer { defaults.removePersistentDomain(forName: suite) }
        let values: [String: Any] = [kIOPSTypeKey: kIOPSInternalBatteryType, kIOPSCurrentCapacityKey: 8,
                                     kIOPSMaxCapacityKey: 10, kIOPSPowerSourceStateKey: kIOPSACPowerValue,
                                     kIOPSIsChargingKey: true]
        let plugged = Battery.decode(values)
        precondition(plugged == Battery(percent: 80, plugged: true, charging: true))
        precondition(Battery.decode([:]) == nil)
        let model = Notch(placement: placement, battery: nil, preferences: Preferences(defaults: defaults))
        model.power(plugged)
        precondition(model.glance == .pins && model.pins == [.clock, .battery])
        model.power(Battery(percent: 80, plugged: false, charging: false))
        precondition(model.glance == .power)
    }

    @MainActor static func panel(_ folder: URL) throws {
        let file = folder.appendingPathComponent("sample.txt")
        try "sample".write(to: file, atomically: true, encoding: .utf8)
        let suite = "cast-notch-checks-\(UUID().uuidString)"
        defer { UserDefaults.standard.removePersistentDomain(forName: suite) }
        let c = PanelController(placement: Placement(NSScreen.screens[0]), preferences: Preferences(defaults: UserDefaults(suiteName: suite)!))
        let model = c.model
        defer { c.panel.orderOut(nil) }
        func wait(forTick: Bool = false, line: UInt = #line) {
            // A busy runner can start the resize task after the first run loop turn.
            // Wait for the actual end state, including the first timer tick if requested.
            let deadline = Date().addingTimeInterval(3)
            repeat {
                RunLoop.main.run(until: Date().addingTimeInterval(0.03))
            } while (c.panel.frame != model.frame || (forTick && model.focus.fraction == 1)) && Date() < deadline
            precondition(c.panel.frame == model.frame, "Expected \(model.frame), got \(c.panel.frame)", line: line)
        }
        c.show(.focus)
        wait()
        precondition(c.panel.styleMask.contains(.nonactivatingPanel))
        precondition(c.panel.contentView!.registeredDraggedTypes.contains(.fileURL))
        c.dragIn()
        precondition(model.targeted && model.page == .overview)
        c.dragOut()
        precondition(!model.targeted && model.page == .focus)
        c.close()
        wait()
        let pasteboard = NSPasteboard.withUniqueName()
        defer { pasteboard.releaseGlobally() }
        precondition(pasteboard.writeObjects([file as NSURL, folder as NSURL]))
        let dropped = NotchHost.files(on: pasteboard)
        precondition(dropped == [file, folder])
        c.dragIn()
        c.dragOut(dropped + [file, URL(string: "https://example.org")!])
        precondition(model.shelf.items == [file, folder] && model.page == .overview)
        model.add([folder])
        precondition(model.shelf.items.count == 2)
        c.close()
        wait()
        precondition(model.glance == .files)
        c.show(.focus)
        model.toggle()
        c.close()
        wait(forTick: true)
        precondition(model.glance == .focus && model.focus.fraction < 1)
        c.show()
        precondition(model.page == .overview)
        model.select(.shelf)
        wait()
        model.select(.overview)
        wait()
        model.reset()
        model.remove(file)
        precondition(model.shelf.items == [folder])
        model.clear()
        precondition(model.glance == .pins && FileManager.default.fileExists(atPath: file.path))
    }

    @MainActor static func main() throws {
        _ = NSApplication.shared
        focus()
        history()
        try limits(URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true))
        let placement = screen()
        power(placement)
        preferences(placement)
        try panel(URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true))
        print("Passed focus, history, preferences, Codex limits, camera and floating geometry, power changes, shelf and panel transitions")
    }
}
