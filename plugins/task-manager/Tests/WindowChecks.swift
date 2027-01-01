import AppKit
import SwiftUI

/// The window's model and the Gantt view, on a workspace of their own. Never the user's.
@MainActor func checkWindow(_ root: URL) throws {
    // Days
    precondition(Day.number("1970-01-01") == 0 && Day.number("2024-02-29") == 19782 && Day.number("2025-02-29") == nil && Day.number("") == nil)
    for day in stride(from: -130_000, to: 200_000, by: 37) { precondition(Day.number(Day.text(day)) == day) }
    precondition(Day.weekday(Day.number("2027-01-01")!) == 4 && Day.weekday(Day.number("1969-12-28")!) == 6)
    precondition(Day.number(Day.date(20000)) == 20000)

    let store = Store(root: root.appendingPathComponent("window")), model = try TasksModel(store: store), undo = model.undo
    // Without an event loop each change would join one group.
    undo.groupsByEvent = false
    func act(_ work: () -> Void) { undo.beginUndoGrouping(); work(); undo.endUndoGrouping() }
    func order(_ stage: String) -> [String] { model.roots(stage).map(\.title) }
    let today = model.today

    // Making tasks, and taking that back
    model.beginProject(); model.projectDraft?.name = " Website "; act(model.commitProject)
    guard case .project(let site) = model.scope else { fatalError("the new project is not shown") }
    act { model.beginProject(under: site); model.projectDraft?.name = "Shop"; model.commitProject() }
    guard case .project(let shop) = model.scope else { fatalError() }
    act { model.create("In the shop") }
    model.scope = .project(site)
    model.beginTask("doing"); model.draft?.text = "A"; act(model.commitDraft)
    precondition(model.draft == Draft(stage: "doing"), "the field stays for the next one")
    act(model.commitDraft)
    precondition(model.draft == nil, "an empty name ends it")
    act { model.create("B") }; act { model.create("C") }
    precondition(order("doing") == ["A"] && order("todo") == ["In the shop", "B", "C"])
    model.filters.isDirect = true
    precondition(order("todo") == ["B", "C"])
    model.filters.isDirect = false
    undo.undo(); precondition(order("todo") == ["In the shop", "B"]); undo.redo(); precondition(order("todo") == ["In the shop", "B", "C"])
    func id(_ title: String) -> String { model.db.tasks.first { $0.title == title }!.id }
    let a = id("A"), b = id("B"), c = id("C")

    // Dragging: into another column above a task, several at once, onto a project
    act { model.dragged = [a]; model.drop(on: .stage("todo", before: c)) }
    precondition(order("todo") == ["In the shop", "B", "A", "C"] && order("doing").isEmpty)
    undo.undo(); precondition(order("todo") == ["In the shop", "B", "C"] && order("doing") == ["A"])
    act { model.dragged = [b, c]; model.drop(on: .stage("doing", before: a)) }
    precondition(order("doing") == ["B", "C", "A"])
    undo.undo(); precondition(order("todo") == ["In the shop", "B", "C"])
    act { model.dragged = [c]; model.drop(on: .stage("todo", before: b)) }
    precondition(order("todo") == ["In the shop", "C", "B"]); undo.undo()
    act { model.dragged = [b]; model.drop(on: .project(shop)) }
    precondition(model.tasks[b]!.project == shop); undo.undo(); precondition(model.tasks[b]!.project == site)
    model.dragged = [b]; precondition(!model.canDrop(.project(site)) && model.canDrop(.archive)); model.dragged = []

    // Subtasks are under their parent, and move and go with it
    act { model.create("A1", parent: a) }; act { model.create("A2", parent: a) }
    let a1 = id("A1")
    precondition(order("doing") == ["A"] && order("todo") == ["In the shop", "B", "C"])
    precondition(model.tree(model.roots("doing")).map(\.item.title) == ["A", "A1", "A2"])
    precondition(model.tops([a1, a]) == [a])
    act { model.toggleDone([a1]) }; precondition(model.tasks[a1]!.status == "done")
    act { model.archive([a]) }; precondition(model.tasks[a1] == nil); undo.undo(); precondition(model.tasks[a1] != nil)

    // Arrow keys and picking
    model.mode = .board; model.pick(b); model.step(0, 1); precondition(model.picked?.title == "C")
    model.step(1, 0); precondition(model.picked?.title == "A"); model.step(1, 0); precondition(model.picked?.title == "A")
    model.mode = .list; model.step(0, 1); precondition(model.picked?.title == "A1")
    model.step(-1, 0); precondition(model.picked?.title == "A"); model.step(-1, 0); precondition(model.folded == [a])
    model.step(1, 0); precondition(model.folded.isEmpty)
    model.pick(b); model.pick(c, .shift); precondition(model.selection == [b, c])
    act { model.change(model.targets(b), ["priority": "high"]) }
    precondition(model.common([b, c], \.priority) == "high"); undo.undo(); precondition(model.common([b, c], \.priority) == "normal")
    model.pick(a, .command); precondition(model.selection == [a, b, c]); model.pick(a, .command)

    // Dates, and what each of the day lists has
    act { model.setDates(b, start: .some(today + 3), due: .some(today + 1)) }
    precondition(model.tasks[b]!.start == Day.text(today + 3) && model.tasks[b]!.due == Day.text(today + 3))
    act { model.setDates(b, due: .some(today - 1)) }
    precondition(model.tasks[b]!.start == Day.text(today - 1) && model.scopeCounts[.late] == 1 && model.scopeCounts[.today] == 1)
    act { model.setDates(c, due: .some(today + 7)) }; precondition(model.scopeCounts[.soon] == 1)
    act { model.toggleDone([b]) }; precondition(model.scopeCounts[.late] == 0); undo.undo()
    model.scope = .today; act { model.create("Now") }; precondition(model.tasks[id("Now")]!.due == Day.text(today)); undo.undo()
    act { model.setDates(b, start: .some(nil), due: .some(nil)) }

    // Finding, and orders
    model.scope = .all
    act { model.change([c], ["tags": ["iOS"], "assignee": "Lan"]) }
    model.query = "lan"; precondition(model.shown.map(\.title) == ["C"]); model.query = ""
    model.filters.tag = "iOS"; precondition(model.shown.map(\.title) == ["C"]); model.filters = Filters()
    act { model.change([b], ["priority": "urgent"]) }
    model.order = .priority; precondition(model.shown.first?.title == "B"); model.order = .due; precondition(model.shown.first?.title == "C"); model.order = .manual

    // Columns: added, named, moved, deleted, and each of it taken back
    func columns() -> [String] { model.db.stages.map(\.title) }
    let first = columns(), was = model.db.tasks.map(\.status)
    act { model.beginStage(after: "doing"); model.stageDraft?.name = " Test "; model.commitStage() }
    precondition(columns() == [first[0], first[1], "Test", first[2], first[3]] && model.stageDraft == nil)
    let test = model.db.stages[2].id
    precondition(model.mark(test).part > model.mark("doing").part && model.mark("todo").part == 0)
    act { model.change([b, c], ["status": test]) }; precondition(order(test).sorted() == ["B", "C"])
    act { model.toggleDone(stage: test) }; precondition(model.isDone(model.tasks[b]!))
    act { model.toggleDone([b]) }; precondition(model.tasks[b]!.status == "todo"); undo.undo(); precondition(model.tasks[b]!.status == test)
    undo.undo(); precondition(!model.isDone(model.tasks[b]!))
    act { model.rename(stage: test); model.stageDraft?.name = "QA"; model.commitStage() }; precondition(columns()[2] == "QA")
    model.problem = nil; model.rename(stage: test); model.stageDraft?.name = first[0]; model.commitStage()
    precondition(model.problem != nil && columns()[2] == "QA", "two columns of one name"); model.problem = nil
    act { _ = model.drag(stage: test); precondition(model.actual(.stage("todo", before: "")) == .column("todo") && !model.canDrop(.project(shop)) && !model.canDrop(.column(test))); model.drop(on: .column("todo")) }
    precondition(columns()[0] == "QA" && model.db.openStage == test && model.draggedStage == nil); undo.undo(); precondition(columns()[2] == "QA")
    act { _ = model.drag(stage: test); model.drop(on: .column("done")) }; precondition(columns().last == "QA"); undo.undo()
    model.beginTask(test)
    act { model.delete(stage: test, movingTo: "review") }
    precondition(columns() == first && model.tasks[b]!.status == "review" && model.draft == nil)
    undo.undo(); precondition(columns()[2] == "QA" && order(test).sorted() == ["B", "C"]); undo.redo(); precondition(model.tasks[c]!.status == "review"); undo.undo()
    for _ in 0..<3 { undo.undo() }
    precondition(columns() == first && model.db.tasks.map(\.status) == was)
    for stage in first.indices { precondition(!model.menu(ofStage: model.db.stages[stage].id).isEmpty) }

    // Waiting for each other never goes round
    act { model.wait(c, for: b) }
    precondition(model.tasks[c]!.dependencies == [b] && !model.canWait(b, for: c) && !model.canWait(c, for: c))

    // What an assistant writes shows up, and a typed text is not lost
    _ = try store.transaction(write: true) { try $0.saveTask(["title": "From MCP", "project": site], create: true).id }
    model.refresh(); precondition(model.shown.contains { $0.title == "From MCP" })
    model.pick(b); undo.beginUndoGrouping(); model.soon("x") { model.change([b], ["description": "typed"]) }; model.selection = []; undo.endUndoGrouping()
    precondition(model.tasks[b]!.description == "typed")
    _ = model.run("update_task", ["id": "nothing"]); precondition(model.problem != nil)

    // The Gantt view: bars where their days are, moved, resized, made and joined by dragging
    model.scope = .project(site)
    act { model.setDates(b, start: .some(today), due: .some(today + 2)) }; act { model.setDates(c, start: .some(nil), due: .some(nil)) }; act { model.change([c], ["dependencies": [String]()]) }
    act { model.setDates(a1, start: .some(today - 2), due: .some(today + 1)) }
    model.mode = .gantt
    let canvas = GanttCanvas(model)
    canvas.frame = NSRect(x: 0, y: 0, width: 1000, height: 500)
    canvas.refresh()
    func row(_ id: String) -> Int { canvas.rows.firstIndex { $0.item.id == id }! }
    func pull(_ id: String, _ grip: GanttCanvas.Grip, from: NSPoint, by dx: CGFloat, to y: CGFloat? = nil) {
        precondition(canvas.grip(row(id), from) == grip, "taken by \(String(describing: canvas.grip(row(id), from))), not \(grip)")
        act {
            canvas.drag = .init(grip: grip, id: id, from: canvas.day(from.x), point: from)
            canvas.pull(to: NSPoint(x: from.x + dx, y: y ?? from.y)); canvas.release(); canvas.refresh()
        }
    }
    precondition(canvas.spans[a]!.isSummary && canvas.spans[a]!.start == today - 2)
    var bar = canvas.bar(row(b))!
    pull(b, .move, from: NSPoint(x: bar.midX, y: bar.midY), by: 65)
    precondition(model.tasks[b]!.start == Day.text(today + 2) && model.tasks[b]!.due == Day.text(today + 4))
    undo.undo(); canvas.refresh(); precondition(model.tasks[b]!.start == Day.text(today))
    bar = canvas.bar(row(b))!
    pull(b, .due, from: NSPoint(x: bar.maxX - 2, y: bar.midY), by: 33)
    precondition(model.tasks[b]!.start == Day.text(today) && model.tasks[b]!.due == Day.text(today + 3))
    bar = canvas.bar(row(b))!
    pull(b, .start, from: NSPoint(x: bar.minX + 2, y: bar.midY), by: 400)
    precondition(model.tasks[b]!.start == Day.text(today + 3), "the start stops at the end")
    pull(c, .create, from: NSPoint(x: canvas.x(Double(today + 1)) + 4, y: canvas.y(row(c)) + 10), by: 64)
    precondition(model.tasks[c]!.start == Day.text(today + 1) && model.tasks[c]!.due == Day.text(today + 3))
    bar = canvas.bar(row(c))!
    let dot = canvas.handle(bar)
    pull(c, .link, from: NSPoint(x: dot.midX, y: dot.midY), by: 20, to: canvas.y(row(b)) + 10)
    precondition(model.tasks[b]!.dependencies == [c])
    canvas.zoom(to: 12, around: 600); precondition(model.ganttUnit == 12)

    // Many tasks
    _ = try store.transaction(write: true) { db in
        for n in 0..<2000 { _ = try db.saveTask(["title": "Task \(n)", "project": shop, "status": db.stages[n % 4].id, "start": Day.text(today + n % 90), "due": Day.text(today + n % 90 + 4)], create: true) }
        return true
    }
    model.refresh(); model.scope = .all
    func time(_ name: String, under limit: Double, _ work: () -> Void) {
        let start = CACurrentMediaTime(); work()
        let took = (CACurrentMediaTime() - start) * 1000
        print(String(format: "  %@ with 2000 tasks: %.0f ms", name, took))
        precondition(took < limit, name)
    }
    time("a change", under: 1500) { act { model.toggleDone([b]) } }
    time("finding", under: 800) { model.query = "task 19" }
    model.query = ""
    canvas.refresh()
    let picture = canvas.bitmapImageRepForCachingDisplay(in: canvas.bounds)!
    time("drawing Gantt", under: 400) { canvas.cacheDisplay(in: canvas.bounds, to: picture) }
    print("Window checks passed")
}
