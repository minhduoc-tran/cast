import SwiftUI

struct ResponseView: View {
    @ObservedObject var session: Session
    private var output: Response { session.response }
    private var shown: String {
        switch session.outputTab {
        case "Tests": return session.results.joined(separator: "\n")
        case "Headers": return output.headers
        case "Raw": return output.content
        default: return prettyJSON(output.content) ?? output.content
        }
    }

    var body: some View {
        let empty = output.status.isEmpty && output.messages.isEmpty
        VStack(spacing: 0) {
            if empty {
                // The line under the tabs goes on through here.
                Color.clear.frame(height: Gap.row).ruled()
                Text(session.busy ? "Waiting…" : session.request.kind == .websocket ? "⌘Return to connect" : "⌘Return to send")
                    .font(.system(size: 12)).foregroundStyle(.tertiary).frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                HStack(spacing: Gap.item) {
                    PanelTabs(items: ["Body", "Raw", "Headers"] + (session.results.isEmpty ? [] : ["Tests"]), selected: $session.outputTab).fixedSize()
                    // The code matters most where there is little room.
                    ViewThatFits(in: .horizontal) {
                        status(output.status, time: true, size: true)
                        status(output.status, time: true, size: false)
                        status(output.status, time: false, size: false)
                        status(output.status.components(separatedBy: " ")[0], time: false, size: false)
                    }
                    .frame(maxWidth: .infinity, alignment: .trailing)
                    if session.request.kind == .websocket {
                        BarButton(symbol: "trash", help: "Clear messages") { session.response.messages = []; session.response.size = 0 }
                    }
                    BarButton(symbol: "doc.on.doc", help: "Copy") {
                        NSPasteboard.general.clearContents()
                        NSPasteboard.general.setString(session.outputTab == "Body" ? output.content : shown, forType: .string)
                    }.padding(.leading, session.request.kind == .websocket ? -Gap.item : -Gap.small)
                }
                .padding(.leading, Gap.edge).padding(.trailing, Gap.icon).frame(height: Gap.row).ruled()
                CodeView(text: .constant(shown), readOnly: true, followTail: session.request.kind == .websocket)
            }
        }
    }

    private func status(_ text: String, time: Bool, size: Bool) -> some View {
        let bytes = output.size == 0 ? "0 B" : ByteCountFormatter.string(fromByteCount: Int64(output.size), countStyle: .file)
        return HStack(spacing: Gap.item) {
            Text(text).fontWeight(.semibold).foregroundStyle(Color(nsColor: output.failed ? .apiRed : .apiGreen))
            if time { Text("\(output.millis) ms").foregroundStyle(.secondary) }
            if size { Text(bytes).foregroundStyle(.secondary) }
        }
        .lineLimit(1).font(.system(size: 12).monospacedDigit())
        .help("\(output.status), \(output.millis) ms, \(bytes)" + (session.sentEnvironment.isEmpty ? "" : ", sent with \(session.sentEnvironment)"))
    }
}
