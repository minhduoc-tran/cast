import SwiftUI

struct ShelfView: View {
    @ObservedObject var model: Notch

    var body: some View {
        if model.shelf.items.isEmpty || model.targeted {
            VStack(spacing: 6) {
                Image(systemName: "tray.and.arrow.down.fill").font(.system(size: 24))
                    .foregroundStyle(model.targeted ? Color.accent : .muted)
                    .scaleEffect(model.targeted ? 1.15 : 1)
                Text(model.targeted ? "Release to add" : "Drop files or folders here")
                    .font(.system(size: 13, weight: .semibold))
            }
            .frame(maxWidth: .infinity)
        } else {
            HStack(spacing: 8) {
                ScrollView(.horizontal, showsIndicators: false) {
                    LazyHStack(spacing: 4) {
                        ForEach(model.shelf.items, id: \.self) { url in
                            FileItem(url: url) { model.remove(url) }
                        }
                    }
                }
                .frame(height: 78)
                IconButton(icon: "trash", label: "Clear shelf, keep the original files") { model.clear() }
            }
        }
    }
}

struct FileItem: View {
    let url: URL
    let remove: () -> Void
    @State private var hovered = false

    var body: some View {
        VStack(spacing: 4) {
            Image(nsImage: NSWorkspace.shared.icon(forFile: url.path))
                .resizable().frame(width: 44, height: 44)
            Text(url.lastPathComponent).font(.system(size: 11)).lineLimit(1).truncationMode(.middle)
                .foregroundStyle(hovered ? Color.ink : .muted)
        }
        .padding(.horizontal, 4)
        .frame(width: 74, height: 76)
        .background(Color.ink.opacity(hovered ? 0.09 : 0), in: RoundedRectangle(cornerRadius: 12))
        .contentShape(Rectangle())
        .onDrag { NSItemProvider(object: url as NSURL) }
        .onTapGesture { NSWorkspace.shared.activateFileViewerSelecting([url]) }
        .help("Show in Finder · \(url.path)")
        .overlay(alignment: .topTrailing) {
            Button(action: remove) {
                Image(systemName: "xmark.circle.fill").symbolRenderingMode(.palette)
                    .foregroundStyle(.white, Color(white: 0.35))
                    .font(.system(size: 14)).frame(width: 20, height: 20)
            }
            .opacity(hovered ? 1 : 0)
            .help("Remove from shelf").accessibilityLabel("Remove from shelf")
        }
        .onHover { hovered = $0 }
    }
}
