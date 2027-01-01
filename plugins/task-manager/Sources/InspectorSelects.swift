import SwiftUI

/// The fields that the panel of one task and that of several have in common.
struct StageSelect: View {
    @EnvironmentObject var model: TasksModel
    let ids: [String]
    var body: some View {
        Select {
            if let now = model.common(ids, \.status) { ChoiceMark(mark: .stage(model.mark(now))); Text(model.stageName(now)).lineLimit(1) } else { Mixed(glyph: .status) }
        } content: { ChoiceList { _ in model.stageChoices(ids) } }
    }
}

struct PrioritySelect: View {
    @EnvironmentObject var model: TasksModel
    let ids: [String]
    var body: some View {
        Select {
            if let now = model.common(ids, \.priority) { ChoiceMark(mark: .glyph(.flag, model.look.priority(now))); Text(Names.priority(now)) } else { Mixed(glyph: .flag) }
        } content: { ChoiceList { _ in model.priorityChoices(ids) } }
    }
}

struct PersonSelect: View {
    @EnvironmentObject var model: TasksModel
    let ids: [String]
    var body: some View {
        Select {
            if let now = model.common(ids, \.assignee) {
                ChoiceMark(mark: now.isEmpty ? .glyph(.person, model.look.muted) : .person(now))
                Text(now.isEmpty ? L("No one", "Chưa giao") : now).foregroundColor((now.isEmpty ? model.look.faint : model.look.text).ui).lineLimit(1)
            } else { Mixed(glyph: .person) }
        } content: {
            ChoiceList(hint: L("Find or add a name", "Tìm hoặc thêm tên"), add: { model.change(ids, ["assignee": $0]) }) { model.personChoices(ids, $0) }
        }
    }
}

struct ProjectSelect<Label: View>: View {
    @EnvironmentObject var model: TasksModel
    let ids: [String], fills: Bool
    @ViewBuilder let label: Label
    var body: some View {
        Select(fills: fills) { label } content: {
            ChoiceList(hint: model.projects.count > 7 ? L("Find a project", "Tìm dự án") : nil, empty: L("No such project", "Không có dự án này")) { model.projectChoices(ids, $0) }
        }
    }
}

/// The tasks do not have the same value.
private struct Mixed: View {
    @EnvironmentObject var model: TasksModel
    let glyph: Glyph
    var body: some View {
        Icon(glyph, 14, model.look.muted).frame(width: 18)
        Text(L("Mixed", "Khác nhau")).foregroundColor(model.look.muted.ui)
    }
}
