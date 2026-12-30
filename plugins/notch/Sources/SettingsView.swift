import SwiftUI

enum SettingsPane: String, CaseIterable, Identifiable {
    case widgets, appearance, behavior
    var id: String { rawValue }
    var name: String { rawValue.capitalized }

    var icon: String {
        switch self {
        case .widgets: return "square.grid.2x2"
        case .appearance: return "paintbrush"
        case .behavior: return "cursorarrow.motionlines"
        }
    }

    var summary: String {
        switch self {
        case .widgets: return "What the panel shows, and what stays in the pill."
        case .appearance: return "Color, edge and place of the pill."
        case .behavior: return "How the pill opens and what you hear."
        }
    }
}

/// Sections, their controls, and a preview that follows every change.
struct SettingsView: View {
    @ObservedObject var model: Notch
    @State var pane: SettingsPane = .widgets

    static let size = CGSize(width: 980, height: 580)

    var body: some View {
        HStack(spacing: 0) {
            sidebar.frame(width: 176)
            VStack(alignment: .leading, spacing: 0) {
                Text(pane.name).font(.system(size: 20, weight: .semibold))
                Text(pane.summary).foregroundStyle(Color.muted).padding(.top, 3).padding(.bottom, 18)
                switch pane {
                case .widgets: WidgetsPane(model: model)
                case .appearance: AppearancePane(preferences: $model.preferences)
                case .behavior: BehaviorPane(preferences: $model.preferences)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .padding(.top, 44).padding(.horizontal, 12)
            SettingsStage(model: model, pane: pane).frame(width: 372).padding(12)
        }
        .font(.system(size: 13))
        .foregroundStyle(.white)
        .tint(model.preferences.accent.color)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Color(white: 0.075))
        .environment(\.colorScheme, .dark)
        .ignoresSafeArea()
    }

    private var sidebar: some View {
        VStack(alignment: .leading, spacing: 2) {
            ForEach(SettingsPane.allCases) { item in
                Button { pane = item } label: {
                    HStack(spacing: 9) {
                        Image(systemName: item.icon).font(.system(size: 13)).frame(width: 18)
                        Text(item.name)
                        Spacer(minLength: 0)
                    }
                    .foregroundStyle(pane == item ? .white : .muted)
                    .padding(.horizontal, 10).frame(height: 30)
                    .background(.white.opacity(pane == item ? 0.1 : 0), in: RoundedRectangle(cornerRadius: 8))
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain).focusable(false).accessibilityAddTraits(pane == item ? .isSelected : [])
            }
            Spacer()
            HStack(spacing: 9) {
                Image(nsImage: NSApp.applicationIconImage).resizable().frame(width: 30, height: 30)
                VStack(alignment: .leading, spacing: 1) {
                    Text("Cast Notch").font(.system(size: 12, weight: .medium))
                    Text(Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "")
                        .font(.reading).foregroundStyle(Color.muted)
                }
            }
            .padding(.horizontal, 6)
        }
        .padding(.top, 48).padding(.horizontal, 12).padding(.bottom, 16)
    }
}

/// The app has no menu bar, so the window handles Esc and Command-W itself.
final class SettingsWindow: NSWindow {
    var closed: () -> Void = {}

    init(model: Notch) {
        super.init(contentRect: CGRect(origin: .zero, size: SettingsView.size),
                   styleMask: [.titled, .closable, .miniaturizable, .fullSizeContentView], backing: .buffered, defer: false)
        title = "Cast Notch Settings"
        titleVisibility = .hidden
        titlebarAppearsTransparent = true
        appearance = NSAppearance(named: .darkAqua)
        isReleasedWhenClosed = false
        let host = NSHostingView(rootView: SettingsView(model: model))
        // Otherwise the hidden title bar's height is added to the window.
        host.sizingOptions = []
        contentView = host
        setContentSize(SettingsView.size)
        center()
    }

    override func close() {
        super.close()
        closed()
    }

    override func cancelOperation(_ sender: Any?) { close() }
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        if event.modifierFlags.intersection(.deviceIndependentFlagsMask) == .command,
           event.charactersIgnoringModifiers == "w" { close(); return true }
        return super.performKeyEquivalent(with: event)
    }
}
