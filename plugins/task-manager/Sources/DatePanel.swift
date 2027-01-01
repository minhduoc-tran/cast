import SwiftUI

/// One calendar for both days of a task, with the days between them marked. Several tasks: only when they are due.
struct DatePanel: View {
    @EnvironmentObject var model: TasksModel
    let ids: [String]
    @State private var isStart = false
    /// The month shown, counted from year 0.
    @State private var month = 0
    /// Where the arrow keys are.
    @State private var cursor: Int?
    @State private var hovered: Int?
    private static let cell = CGSize(width: 34, height: 30)

    private var start: Int? { ids.count == 1 ? model.tasks[ids[0]].flatMap { Day.number($0.start) } : nil }
    private var due: Int? { model.common(ids, \.due).flatMap(Day.number) }

    var body: some View {
        let look = model.look
        VStack(spacing: 0) {
            if ids.count == 1 {
                HStack(spacing: 0) { side(true, L("Start", "Bắt đầu"), start); side(false, L("Due", "Hạn"), due) }
                Line()
            }
            HStack(spacing: 2) {
                Text("\(Day.month(month % 12 + 1)), \(String(month / 12))").font(look.font(13, .semibold))
                Spacer(minLength: 0)
                GlyphButton(glyph: .chevronLeft, size: 14, tip: L("Month before", "Tháng trước")) { month -= 1 }
                GlyphButton(glyph: .chevronRight, size: 14, tip: L("Month after", "Tháng sau")) { month += 1 }
            }
            .padding(.leading, 22).padding(.trailing, 14).padding(.top, 8).frame(height: 40)
            days.padding(.horizontal, 14).padding(.bottom, 8)
            Line()
            HStack(spacing: 0) {
                quick(L("Today", "Hôm nay"), model.today)
                quick(L("Tomorrow", "Ngày mai"), model.today + 1)
                quick(L("Monday", "Thứ Hai"), model.today + 7 - Day.weekday(model.today))
                Spacer(minLength: 0)
                if (isStart ? start : due) != nil || ids.count > 1 {
                    Button { set(nil); Popup.current?.close() } label: { Lit { Text(L("Clear", "Bỏ ngày")).foregroundColor(look.muted.ui) } }.buttonStyle(.plain).focusable(false)
                }
            }
            .font(look.font(12)).padding(.horizontal, 10).frame(height: 38)
        }
        .frame(width: Self.cell.width * 7 + 28)
        .onAppear { show(due ?? start ?? model.today); Popup.current?.keys = key }
    }

    /// One of the two days; the line under it says which one a click sets.
    private func side(_ isStart: Bool, _ name: String, _ day: Int?) -> some View {
        let look = model.look, isOn = self.isStart == isStart
        return VStack(alignment: .leading, spacing: 2) {
            Text(name).font(look.font(11)).foregroundColor((isOn ? look.accent : look.muted).ui)
            Text(day.map { Day.short($0, today: model.today) } ?? L("Not set", "Chưa đặt")).font(look.font(13, .medium)).foregroundColor((day == nil ? look.faint : look.text).ui)
        }
        .frame(maxWidth: .infinity, alignment: .leading).padding(.leading, isStart ? 22 : 14).frame(height: 50)
        .overlay(alignment: .bottom) { if isOn { Rectangle().fill(look.accent.ui).frame(height: 2) } }
        .contentShape(Rectangle()).pointer(.press)
        .onTapGesture { self.isStart = isStart; if let day { show(day) } }
    }

    private var days: some View {
        let p = (year: month / 12, month: month % 12 + 1), look = model.look
        let first = Day.number(String(format: "%04d-%02d-01", p.year, p.month)) ?? 0, from = first - Day.weekday(first)
        let names = Look.isVietnamese ? ["T2", "T3", "T4", "T5", "T6", "T7", "CN"] : ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
        return VStack(spacing: 2) {
            HStack(spacing: 0) { ForEach(names, id: \.self) { Text($0).font(look.font(11)).foregroundColor(look.faint.ui).frame(width: Self.cell.width, height: 22) } }
            ForEach(0..<6, id: \.self) { week in
                HStack(spacing: 0) { ForEach(0..<7, id: \.self) { day in cell(from + week * 7 + day, p.month) } }
            }
        }
    }

    private func cell(_ day: Int, _ month: Int) -> some View {
        let look = model.look, isEnd = day == start || day == due, isOut = Day.parts(day).month != month
        let isIn = start.flatMap { a in due.map { a < $0 && day >= a && day <= $0 } } ?? false
        let color = isEnd ? .white : day == model.today ? look.accent : isOut ? look.faint : look.text
        return Text("\(Day.parts(day).day)").font(look.font(12.5, isEnd || day == model.today ? .semibold : .regular)).monospacedDigit().foregroundColor(color.ui)
            .frame(width: Self.cell.width, height: Self.cell.height)
            .background {
                ZStack {
                    // The band runs from the middle of one end to the middle of the other.
                    if isIn {
                        HStack(spacing: 0) {
                            Rectangle().fill((day == start ? .clear : look.lit).ui)
                            Rectangle().fill((day == due ? .clear : look.lit).ui)
                        }
                        .frame(height: 28)
                    }
                    Circle().fill((isEnd ? look.accent : look.shade(hovered == day || cursor == day ? 0.08 : 0)).ui).frame(width: 28, height: 28)
                    if isEnd, cursor == day { Circle().strokeBorder(look.accent.ui, lineWidth: 1).frame(width: 32, height: 32) }
                }
            }
            .contentShape(Rectangle()).pointer(.press)
            .onHover { if $0 { hovered = day } else if hovered == day { hovered = nil } }
            .onTapGesture { pick(day) }
    }

    private func quick(_ name: String, _ day: Int) -> some View {
        Button { pick(day) } label: { Lit { Text(name) } }.buttonStyle(.plain).focusable(false).help(Day.short(day, today: model.today - 9))
    }

    private func show(_ day: Int) { let p = Day.parts(day); month = p.year * 12 + p.month - 1 }

    private func set(_ day: Int?) {
        if ids.count > 1 { model.setDue(ids, day) } else if isStart { model.setDates(ids[0], start: .some(day)) } else { model.setDates(ids[0], due: .some(day)) }
    }
    /// After the start comes the day it is due; with that it is done.
    private func pick(_ day: Int) {
        set(day)
        if isStart { isStart = false; cursor = nil; show(day) } else { Popup.current?.close() }
    }

    private func key(_ event: NSEvent) -> Bool {
        let steps: [UInt16: Int] = [123: -1, 124: 1, 125: 7, 126: -7]
        if let step = steps[event.keyCode] {
            let day = (cursor ?? (isStart ? start : due) ?? model.today) + step
            cursor = day
            show(day)
        } else if event.keyCode == 48, ids.count == 1 {
            isStart.toggle()
            cursor = nil
        } else if [36, 76].contains(event.keyCode), let cursor {
            pick(cursor)
        } else { return false }
        return true
    }
}
