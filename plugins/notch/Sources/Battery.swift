import IOKit.ps
import Foundation

struct Battery: Equatable {
    let percent: Int
    let plugged: Bool
    let charging: Bool
    /// Until empty or full. Unknown for a while after the power source changes.
    var minutes: Int?

    var symbol: String {
        if charging { return "battery.100.bolt" }
        return "battery.\(min(4, (percent + 12) / 25) * 25)"
    }

    static func read() -> Battery? {
        guard let info = IOPSCopyPowerSourcesInfo()?.takeRetainedValue(),
              let sources = IOPSCopyPowerSourcesList(info)?.takeRetainedValue() as? [CFTypeRef] else { return nil }
        for source in sources {
            guard let values = IOPSGetPowerSourceDescription(info, source)?.takeUnretainedValue() as? [String: Any],
                  let battery = decode(values) else { continue }
            return battery
        }
        return nil
    }

    static func decode(_ values: [String: Any]) -> Battery? {
        guard values[kIOPSTypeKey] as? String == kIOPSInternalBatteryType,
              let current = values[kIOPSCurrentCapacityKey] as? Int,
              let maxCapacity = values[kIOPSMaxCapacityKey] as? Int, maxCapacity > 0 else { return nil }
        let charging = values[kIOPSIsChargingKey] as? Bool == true
        let left = values[charging ? kIOPSTimeToFullChargeKey : kIOPSTimeToEmptyKey] as? Int ?? 0
        return Battery(percent: Int((min(1, max(0, Double(current) / Double(maxCapacity))) * 100).rounded()),
                       plugged: values[kIOPSPowerSourceStateKey] as? String == kIOPSACPowerValue,
                       charging: charging, minutes: left > 0 ? left : nil)
    }
}

/// Only the main run loop delivers callbacks. No background polling.
@MainActor
final class PowerMonitor {
    private var source: CFRunLoopSource?
    private let changed: (Battery?) -> Void

    init(changed: @escaping (Battery?) -> Void) {
        self.changed = changed
        source = IOPSNotificationCreateRunLoopSource({ pointer in
            guard let pointer else { return }
            MainActor.assumeIsolated {
                let monitor = Unmanaged<PowerMonitor>.fromOpaque(pointer).takeUnretainedValue()
                monitor.changed(Battery.read())
            }
        }, Unmanaged.passUnretained(self).toOpaque())?.takeRetainedValue()
        if let source { CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes) }
    }

    deinit {
        if let source { CFRunLoopSourceInvalidate(source) }
    }
}
