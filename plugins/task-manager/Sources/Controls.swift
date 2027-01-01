import SwiftUI

extension Look {
    func font(_ size: CGFloat = 13, _ weight: Font.Weight = .regular) -> Font { .system(size: size, weight: weight) }
    /// What a field says while it is empty.
    func hint(_ text: String) -> Text { Text(text).foregroundColor(faint.ui) }
}

struct Line: View {
    @EnvironmentObject var model: TasksModel
    var isVertical = false
    var body: some View { Rectangle().fill(model.look.line.ui).frame(width: isVertical ? 1 : nil, height: isVertical ? nil : 1) }
}

/// An icon that lights up under the pointer.
struct GlyphButton: View {
    @EnvironmentObject var model: TasksModel
    let glyph: Glyph
    var size: CGFloat = 16, padding: CGFloat = 6
    var color: NSColor?
    let tip: String
    let action: () -> Void
    @State private var isHovered = false

    var body: some View {
        Button(action: action) {
            Icon(glyph, size, color ?? model.look.muted).padding(padding)
                .background(RoundedRectangle(cornerRadius: 6).fill(model.look.shade(isHovered ? 0.08 : 0).ui))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain).focusable(false).pointer(.press).onHover { isHovered = $0 }.help(tip)
    }
}

/// What a menu opens from: plain text that lights up under the pointer.
struct Lit<Label: View>: View {
    @EnvironmentObject var model: TasksModel
    var fills = false
    /// Stays lit while what it opened is there.
    var isOpen = false
    /// Takes the click on the label, with the view to open something from. It has to be under `onHover`: an AppKit view
    /// on top would keep the pointer from it.
    var press: ((NSView) -> Void)?
    @ViewBuilder let label: Label
    @State private var isHovered = false
    var body: some View {
        HStack(spacing: 7) {
            label
            if fills { Spacer(minLength: 0); Icon(.chevronDown, 11, model.look.muted).opacity(isHovered || isOpen ? 1 : 0) }
        }
            .padding(.horizontal, 6).frame(minHeight: 24)
            .background(RoundedRectangle(cornerRadius: 6).fill(model.look.shade(isHovered || isOpen ? 0.07 : 0).ui))
            .overlay { if let press { Opener(press: press) } }
            .contentShape(Rectangle()).onHover { isHovered = $0 }.pointer(.press)
    }
}

/// A SwiftUI menu with a label of any look: `Menu` itself draws only text and one picture.
struct Drop<Label: View>: View {
    let entries: () -> [Entry]
    @ViewBuilder let label: Label
    var body: some View {
        Lit(press: { NSMenu(entries()).popUp(positioning: nil, at: NSPoint(x: 0, y: $0.bounds.maxY + 4), in: $0) }) { label }
    }
}

private struct Opener: NSViewRepresentable {
    let press: (NSView) -> Void
    final class Area: NSView {
        var press: (NSView) -> Void = { _ in }
        override var isFlipped: Bool { true }
        override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
        override func mouseDown(with event: NSEvent) { press(self) }
    }
    func makeNSView(context: Context) -> Area { Area() }
    func updateNSView(_ view: Area, context: Context) { view.press = press }
}

/// The mark of a task's status; a click ticks the task off, or takes that back.
struct StageButton: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    var size: CGFloat = 14
    @State private var isHovered = false
    var body: some View {
        Button { model.toggleDone([task.id]) } label: {
            Image(nsImage: model.mark(isHovered && !model.isDone(task) ? model.db.doneStage : task.status).image(size, model.look))
                .opacity(isHovered && !model.isDone(task) ? 0.55 : 1)
                .padding(4).contentShape(Rectangle())
        }
        .buttonStyle(.plain).focusable(false).pointer(.press).onHover { isHovered = $0 }.padding(-4)
        .help(model.isDone(task) ? L("Mark as not done", "Đánh dấu chưa xong") : L("Mark as done", "Đánh dấu xong") + "  ␣")
    }
}

struct TagChip: View {
    let name: String
    var remove: (() -> Void)?
    @State private var isHovered = false
    var body: some View {
        HStack(spacing: 4) {
            Text(name).lineLimit(1)
            if let remove, isHovered {
                Button(action: remove) { Icon(.close, 9, .white).contentShape(Rectangle()) }
                    .buttonStyle(.plain).focusable(false).pointer(.press).help(L("Remove tag", "Gỡ thẻ"))
            }
        }
        .font(.system(size: 11, weight: .medium)).foregroundColor(.white)
        .padding(.horizontal, 7).frame(height: 17).background(Capsule().fill(Look.tag(name).ui))
        .frame(maxWidth: 130, alignment: .leading).fixedSize().onHover { isHovered = $0 }
    }
}

/// As many of a task's tags as there is room for, and how many more it has. Never wider than that: the name goes first.
struct TagRow: View {
    @EnvironmentObject var model: TasksModel
    let tags: [String]
    var body: some View {
        ViewThatFits(in: .horizontal) { row(3); row(2); row(1) }
    }
    private func row(_ count: Int) -> some View {
        HStack(spacing: 5) {
            ForEach(tags.prefix(count), id: \.self) { TagChip(name: $0) }
            if tags.count > count { Text("+\(tags.count - count)").font(model.look.font(11)).foregroundColor(model.look.muted.ui).fixedSize() }
        }
        .help(tags.joined(separator: ", "))
    }
}

/// The day a task is due: blue today, red once it has passed.
struct DueLabel: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    var body: some View {
        if let day = Day.number(task.due) {
            let color = model.isDone(task) || day > model.today ? model.look.muted : day == model.today ? model.look.accent : model.look.danger
            Text(Day.short(day, today: model.today)).font(model.look.font(12)).foregroundColor(color.ui).lineLimit(1).fixedSize()
        }
    }
}

/// How many of a task's subtasks are done.
struct SubtaskLabel: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    var body: some View {
        if let under = model.children[task.id] {
            HStack(spacing: 3) {
                Icon(.subtasks, 12, model.look.muted)
                Text("\(under.filter { model.isDone($0) }.count)/\(under.count)").monospacedDigit()
            }
            .font(model.look.font(12)).foregroundColor(model.look.muted.ui).fixedSize().help(L("Subtasks done", "Việc con đã xong"))
        }
    }
}

/// Only what stands out: high and urgent.
struct PriorityFlag: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    var body: some View {
        if task.priority == "high" || task.priority == "urgent" {
            Icon(.flag, 13, model.look.priority(task.priority)).help(L("Priority: ", "Ưu tiên: ") + Names.priority(task.priority))
        }
    }
}

/// A one-line field that takes the keys when it appears. Return and Esc are its two ends.
struct QuickField: View {
    @EnvironmentObject var model: TasksModel
    let placeholder: String
    @Binding var text: String
    var takesKeys = true
    let submit: () -> Void, cancel: () -> Void
    /// The keys went elsewhere.
    var leave: (() -> Void)?
    @FocusState private var isFocused: Bool
    var body: some View {
        TextField("", text: $text, prompt: model.look.hint(placeholder)).textFieldStyle(.plain).font(model.look.font()).focused($isFocused)
            .onSubmit { submit(); isFocused = true }
            .onExitCommand { cancel(); model.leaveField() }
            .pointer(.text)
            .onChange(of: isFocused) { has in
                guard !has, let leave else { return }
                // Return lets go of the field for a moment too.
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.15) { if !isFocused { leave() } }
            }
            .onAppear { if takesKeys { DispatchQueue.main.async { isFocused = true } } }
    }
}

/// What a row says with its background: picked, under the pointer, or nothing.
struct RowBack: View {
    @EnvironmentObject var model: TasksModel
    let isPicked: Bool, isHovered: Bool
    var body: some View {
        ZStack(alignment: .leading) {
            Rectangle().fill((isPicked ? model.look.lit : model.look.shade(isHovered ? 0.03 : 0)).ui)
            if isPicked { Rectangle().fill(model.look.accent.ui).frame(width: 3) }
        }
    }
}
