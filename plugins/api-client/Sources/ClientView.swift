import SwiftUI

/// Saved requests on the left, the open request in the middle, its response on the right.
struct ClientView: View {
    @ObservedObject var workspace: Workspace
    @AppStorage("sidebarHidden") private var sidebarHidden = false
    @State private var fullScreen = false

    var body: some View {
        HStack(spacing: 0) {
            if !sidebarHidden { LibraryView(workspace: workspace, fullScreen: fullScreen, hide: toggleSidebar).frame(width: 236).background(Color.side).ruled(.trailing) }
            VStack(spacing: 0) {
                topBar
                RequestView(session: workspace.current, workspace: workspace).id(workspace.current.id)
            }
        }
        .background(Color.desk)
        .withoutFocusRings()
        .ignoresSafeArea()
        .frame(minWidth: 1000, minHeight: 600)
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.willEnterFullScreenNotification)) { _ in fullScreen = true }
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.willExitFullScreenNotification)) { _ in fullScreen = false }
        .sheet(item: $workspace.sheet) { dialog in
            DialogView(workspace: workspace, dialog: dialog)
                .alert("API Client", isPresented: notice(true)) { Button("OK") {} } message: { Text(workspace.notice ?? "") }
        }
        .alert("API Client", isPresented: notice(false)) { Button("OK") {} } message: { Text(workspace.notice ?? "") }
    }

    private func toggleSidebar() { sidebarHidden.toggle() }

    /// Level with the traffic lights.
    private var topBar: some View {
        HStack(spacing: Gap.small) {
            if sidebarHidden { BarButton(symbol: "sidebar.left", help: "Show requests", action: toggleSidebar) }
            TabStrip(workspace: workspace)
                // As wide as its tabs, so that the rest moves the window.
                .fixedSize(horizontal: workspace.tabs.count < 4, vertical: true)
            BarButton(symbol: "plus", help: "New request  ⌘T") { workspace.newTab(.http) }
            Spacer(minLength: Gap.item)
            SaveButton(tab: workspace.current, workspace: workspace).id(workspace.current.id)
            environmentMenu
            moreMenu
        }
        .padding(.leading, !sidebarHidden ? Gap.edge - Gap.inner : fullScreen ? Gap.icon : 90).padding(.trailing, Gap.icon)
        .frame(height: Gap.top)
        .background(WindowDragArea())
    }

    private var environmentMenu: some View {
        Menu {
            ForEach(workspace.project.environments) { env in
                Toggle(env.name, isOn: Binding(get: { env.id == workspace.project.environment.id }, set: { _ in workspace.switchEnvironment(env.id) }))
            }
            Divider()
            Button("Edit Environments…") { workspace.sheet = .environments }
        } label: { Text(workspace.project.environment.name.short(24)).font(.system(size: 12, weight: .medium)) }
        .menuStyle(.borderlessButton).fixedSize().focusable(false).help("Environment  ⇧⌘E")
    }

    private var moreMenu: some View {
        let session = workspace.current
        return Menu {
            Button("Save") { workspace.quickSave() }
            Button("Save As…") { workspace.beginSave(copy: true) }
            if session.entryID != nil { Button("Rename or Move…") { workspace.beginSave() } }
            Divider()
            Menu("Timeout") {
                ForEach([5, 15, 30, 60, 120, 300], id: \.self) { seconds in
                    Toggle("\(seconds) seconds", isOn: Binding(get: { session.request.timeout == seconds }, set: { _ in session.request.timeout = seconds }))
                }
            }.disabled(session.busy)
            Divider()
            if session.request.kind == .http {
                Button("Copy as cURL") {
                    NSPasteboard.general.clearContents()
                    NSPasteboard.general.setString(Curl.format(session.request), forType: .string)
                }
            }
            Button("Paste cURL…") { workspace.sheet = .curl }
        } label: { Image(systemName: "ellipsis").font(.system(size: 13, weight: .medium)) }
        .menuStyle(.borderlessButton).menuIndicator(.hidden).frame(width: 28, height: 28).focusable(false).help("More")
    }

    private func notice(_ sheet: Bool) -> Binding<Bool> {
        Binding(get: { workspace.notice != nil && (workspace.sheet != nil) == sheet },
                set: { if !$0 { workspace.notice = nil } })
    }
}

/// Only there when something is not saved yet.
private struct SaveButton: View {
    @ObservedObject var tab: Session
    let workspace: Workspace
    var body: some View {
        if tab.dirty { TextButton(title: "Save", help: "⌘S") { workspace.quickSave() }.padding(.trailing, Gap.small) }
    }
}
