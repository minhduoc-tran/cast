import SwiftUI

struct DialogView: View {
    @ObservedObject var workspace: Workspace
    let dialog: Dialog
    @State private var curl = ""
    private var title: String {
        switch dialog {
        case .project: return "New Project"
        case .renameProject: return "Rename Project"
        case .folder(let old): return old.isEmpty ? "New Folder" : "Rename or Move Folder"
        case .save: return "Save Request"
        case .curl: return "Paste cURL"
        case .environments: return "Environments"
        case .runner: return "Run Requests"
        }
    }
    private var width: CGFloat {
        switch dialog {
        case .environments, .curl: return 560
        case .runner: return 620
        default: return 380
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: Gap.block) {
            Text(title).font(.system(size: 15, weight: .semibold)).padding(.horizontal, Gap.edge)
            switch dialog {
            case .environments: EnvironmentEditor(workspace: workspace)
            case .runner: Runner(workspace: workspace)
            case .curl:
                CodeView(text: $curl, placeholder: "curl https://api.example.com/users -H 'Accept: application/json'").frame(height: 220)
                DialogFooter(action: "Open", disabled: curl.trimmed.isEmpty, cancel: close) {
                    do { workspace.newTab(.http, draft: try Curl.parse(curl)); close() }
                    catch { workspace.notice = error.localizedDescription }
                }
            default: form
            }
        }
        .padding(.vertical, Gap.edge).frame(width: width).background(Color.desk)
    }

    private func close() { workspace.sheet = nil }

    @ViewBuilder private var form: some View {
        VStack(alignment: .leading, spacing: Gap.item) {
            TextField("Name", text: $workspace.name)
            if case .save = dialog {
                HStack(spacing: Gap.small) {
                    TextField("Folder, such as Accounts/Users", text: $workspace.folder)
                    if !workspace.project.paths.isEmpty {
                        Menu {
                            Button("No Folder") { workspace.folder = "" }
                            Divider()
                            ForEach(workspace.project.paths, id: \.self) { path in Button(path) { workspace.folder = path } }
                        } label: { Image(systemName: "folder") }.menuStyle(.borderlessButton).frame(width: 40).help("Choose a folder")
                    }
                }
                note("Tokens and login headers are left out. Keep other secrets in {{variables}}.")
            }
            if case .folder = dialog { note("A slash makes a folder in a folder, such as Accounts/Users.") }
        }
        .textFieldStyle(.roundedBorder).controlSize(.large).padding(.horizontal, Gap.edge)
        DialogFooter(action: "Save", disabled: workspace.name.folderPath.isEmpty, cancel: close) {
            switch dialog {
            case .project: workspace.createProject(workspace.name)
            case .renameProject:
                let name = workspace.name.trimmed
                if workspace.update({ $0.name = name }) { close() }
            case .folder(let old): workspace.changeFolder(from: old, to: workspace.name)
            case .save: workspace.save()
            default: break
            }
        }
    }

    private func note(_ text: String) -> some View {
        Text(text).font(.system(size: 12)).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
    }
}

struct DialogFooter: View {
    let action: String
    var disabled = false
    let cancel: () -> Void
    let perform: () -> Void

    var body: some View {
        HStack {
            Spacer()
            Button("Cancel", action: cancel).keyboardShortcut(.cancelAction)
            Button(action, action: perform).keyboardShortcut(.defaultAction).disabled(disabled)
        }
        .padding(.horizontal, Gap.edge)
    }
}
