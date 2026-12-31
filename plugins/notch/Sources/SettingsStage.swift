import SwiftUI

/// The real pill and panel, drawn small on a stand-in desktop.
struct SettingsStage: View {
    @ObservedObject var model: Notch
    let pane: SettingsPane

    var body: some View {
        GeometryReader { area in
            let attached = model.placement.attached
            VStack(spacing: 0) {
                HStack(spacing: 7) {
                    Image(systemName: "apple.logo").font(.system(size: 11))
                    ForEach([26, 18, 22], id: \.self) { bar($0) }
                    Spacer()
                    ForEach([12, 12, 30], id: \.self) { bar($0) }
                }
                .foregroundStyle(.white.opacity(0.55)).padding(.horizontal, 12).frame(height: 24)
                .background(.black.opacity(0.18))
                copy(expanded: false, scale: 1.25, width: area.size.width)
                    .padding(.top, attached ? -24 : 8)
                Spacer()
                if pane == .behavior {
                    Image(systemName: model.preferences.hover ? "cursorarrow.motionlines" : "cursorarrow.click")
                        .font(.system(size: 42, weight: .light))
                    Spacer()
                } else {
                    let panel = model.frame(expanded: true, page: .overview)
                    copy(expanded: true, scale: min(1, (area.size.width - 24) / panel.width), width: area.size.width)
                    Spacer()
                }
                Text(caption).font(.reading)
                    .padding(.horizontal, 10).padding(.vertical, 6).background(.black.opacity(0.5), in: Capsule())
                    .padding(.bottom, 16)
            }
        }
        .background(LinearGradient(colors: [Color(red: 0.20, green: 0.27, blue: 0.47), Color(red: 0.36, green: 0.35, blue: 0.52),
                                            Color(red: 0.63, green: 0.45, blue: 0.47)], startPoint: .top, endPoint: .bottom))
        .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
        .foregroundStyle(.white)
        .allowsHitTesting(false)
        .accessibilityElement(children: .ignore).accessibilityLabel("Preview. \(caption)")
    }

    private func bar(_ width: CGFloat) -> some View { Capsule().frame(width: width, height: 4) }

    private func copy(expanded: Bool, scale: CGFloat, width: CGFloat) -> some View {
        let size = model.frame(expanded: expanded, page: .overview).size
        let anchor: Alignment = expanded ? .center : model.edge
        return NotchView(model: model, preview: expanded)
            .frame(width: size.width, height: size.height)
            .scaleEffect(scale)
            .frame(width: size.width * scale, height: size.height * scale)
            .padding(.horizontal, anchor == .center || model.placement.attached ? 0 : 10)
            .frame(width: width, alignment: anchor)
    }

    private var caption: String {
        let preferences = model.preferences
        switch pane {
        case .widgets: return "\(preferences.order.filter(preferences.shows).count) of \(Widget.allCases.count) widgets on"
        case .appearance: return model.placement.attached ? "Around the camera" : (preferences.side == .center ? "Pill in the center" : "Pill on the \(preferences.side.rawValue)")
        case .behavior: return preferences.hover ? String(format: "Opens after %.1fs of hover", preferences.delay) : "Opens on click"
        }
    }
}
