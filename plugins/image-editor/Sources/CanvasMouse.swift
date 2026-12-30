import AppKit

enum CanvasDrag {
    /// A new annotation, not in the state until it has a size.
    case draw(Annotation)
    case move(Annotation, from: CGPoint)
    case group([UUID: Annotation], from: CGPoint)
    case marquee(from: CGPoint, adding: Set<UUID>)
    case resize(Annotation, handle: Int)
    case rotate(RotationDrag)
    case erase(from: CGPoint)
    case cropMove(CGRect, from: CGPoint)
    case cropResize(CGRect, handle: Int)
}

/// Dragging draws, moves, resizes and crops. All points are in picture pixels.
extension CanvasView {
    override func selectAll(_ sender: Any?) {
        guard let state = model.state, drag == nil else { return }
        model.choose(.select)
        model.entered = nil
        model.selectedIDs = Set(state.annotations.lazy.filter { !$0.hidden }.map(\.id))
    }

    override func mouseDown(with event: NSEvent) {
        finishInterruptedDrag()
        press(event)
        updateCursor()
    }

    private func press(_ event: NSEvent) {
        let wasTyping = typing != nil
        let spot = convert(event.locationInWindow, from: nil)
        let onGrip = onTypingGrip(spot)
        commitTyping()
        window?.makeFirstResponder(self)
        guard let state = model.state, let scale = viewport?.scale else { return }
        let point = picturePoint(spot)
        let unit = state.picture.unit, slop = 6 / scale

        if let draft = model.cropDraft {
            if let handle = nearest(boxHandles.map(draft.at), to: spot, within: 14) { drag = .cropResize(draft, handle: handle) }
            else if draft.contains(point) && draft != state.picture.bounds { drag = .cropMove(draft, from: point) }
            else {
                // A new selection, from here.
                let start = CGPoint(x: min(max(point.x, 0), state.picture.size.width), y: min(max(point.y, 0), state.picture.size.height))
                drag = .cropResize(CGRect(origin: start, size: .zero), handle: 4)
            }
            return
        }
        let target: CanvasDrag?
        if let selected = model.selected, selected.kind == .text, onGrip {
            target = .move(selected, from: point)
        } else {
            target = manipulation(at: spot, flags: event.modifierFlags)
        }
        if let target {
            if case .move(let found, _) = target {
                if model.tool == .select && event.modifierFlags.contains(.shift) {
                    model.toggleSelection(found.id)
                    return
                }
                let opened = event.clickCount == 2 && model.enter(found)
                if !opened && !model.selectedIDs.contains(found.id) { model.select(found.id) }
                if model.selectedIDs.count > 1 {
                    let group = state.group(model.selectedIDs)
                    model.begin()
                    drag = .group(Dictionary(uniqueKeysWithValues: group.map { ($0.id, $0) }), from: point)
                    return
                }
                if !opened && found.kind == .text && event.clickCount == 2 { return startTyping(found) }
            }
            model.begin()
            drag = target
            return
        }
        switch model.tool {
        case .crop: break
        case .erase:
            startEraserTrail(at: spot)
            model.begin()
            model.erase(at: point, slop: slop)
            drag = .erase(from: point)
        case .select:
            if !event.modifierFlags.contains(.shift) { model.selection = nil }
            model.begin()
            drag = .marquee(from: point, adding: model.selectedIDs)
        case .draw(.text):
            if let found = model.hit(point, slop: 0), found.kind == .text {
                model.selection = found.id
                if event.clickCount == 2 { return startTyping(found) }
                // Dragging moves it. Without a drag, `mouseUp` opens it for typing.
                model.begin()
                drag = .move(found, from: point)
                return
            }
            // The first click elsewhere only ends the typing, with the text selected and ready to move.
            if wasTyping && model.selection != nil { return }
            model.selection = nil
            var new = model.make(.text, at: point)
            // The click marks the middle of the first line.
            new.points[0].y -= new.bounds(unit: unit).height / 2
            startTyping(state.moved(new, by: .zero))
        case .draw(.number):
            let new = state.moved(model.make(.number, at: point), by: .zero)
            model.begin()
            model.update { $0.annotations.append(new) }
            model.selection = new.id
            drag = .move(new, from: point)
        case .draw(let kind):
            model.selection = nil
            var new = model.make(kind, at: state.area(for: [kind]).nearest(to: point))
            if kind.isLine {
                attach(&new, end: 0, near: point, event)
                new.points[1] = new.points[0]
            }
            model.begin()
            if kind.isFreehand { model.update { $0.annotations.append(new) } }
            drag = .draw(new)
        }
    }

    /// The cursor and mouse-down must agree, including before a shape is selected.
    func manipulation(at spot: CGPoint, flags: NSEvent.ModifierFlags) -> CanvasDrag? {
        guard let state = model.state, let scale = viewport?.scale else { return nil }
        let point = picturePoint(spot), unit = state.picture.unit, slop = 6 / scale
        if case .draw(let kind) = model.tool, kind.isShape || kind.isLine, flags.contains(.option) {
            return nil  // Start a nested shape even inside a selected one.
        }
        if let handle = rotationHandle(), hypot(handle.knob.x - spot.x, handle.knob.y - spot.y) <= 12 {
            let marks = state.group(model.selectedIDs)
            return .rotate(RotationDrag(handle: handle, start: spot, originals: Dictionary(uniqueKeysWithValues: marks.map { ($0.id, $0) })))
        }
        // With the arrow tool a shape's side dots start a connection, even
        // after the shape was moved. A selected line still owns its handles.
        let drawingLine = model.tool == .draw(.arrow) || model.tool == .draw(.line)
        if let selected = model.selected, !drawingLine || selected.kind.isLine,
           let handle = nearest(selected.handles(unit: unit), to: spot, within: 9) {
            return .resize(selected, handle: handle)
        }
        switch model.tool {
        case .select:
            return model.hit(point, slop: slop).map { .move($0, from: point) }
        case .draw(let kind) where kind.isShape || kind.isLine:
            guard let hit = model.hit(point, slop: slop),
                  hit.kind.isShape || hit.id == model.selection || hit.isConnector else { return nil }
            if drawingLine && !hit.kind.isLine && state.link(near: point, reach: 20 / scale) != nil { return nil }
            return .move(hit, from: point)
        default:
            guard let selected = model.selected,
                  selected.contains(point, unit: unit, slop: slop, loose: false) else { return nil }
            return .move(selected, from: point)
        }
    }

    override func mouseDragged(with event: NSEvent) {
        guard let drag, let state = model.state, let scale = viewport?.scale else { return }
        let spot = convert(event.locationInWindow, from: nil)
        let point = picturePoint(spot)
        let even = event.modifierFlags.contains(.shift), unit = state.picture.unit
        switch drag {
        case .draw(var new):
            let area = state.area(for: [new.kind]), point = area.nearest(to: point)
            if new.kind.isFreehand {
                // Outside, the pen lifts at the edge instead of drawing along it.
                let outside = !area.contains(picturePoint(spot))
                let left = new.points.last.map { !area.insetBy(dx: 0.01, dy: 0.01).contains($0) } ?? false
                if outside && left && !even && new.points.count > 1 { return }
                if even { new.points = [new.points[0], area.nearest(to: snapped(point, around: new.points[0]))] }
                else if let last = new.points.last, hypot(point.x - last.x, point.y - last.y) > 1.5 / scale { new.points.append(point) }
                self.drag = .draw(new)
            } else {
                new = new.resized(handle: new.kind.isLine ? 1 : 4, to: point, even: even, unit: unit, within: area)
                if new.kind.isLine { attach(&new, end: 1, near: point, event) }
            }
            put(new)
        case .erase(let from):
            eraserTrail?.follow(to: spot)
            // Every few pixels on the way: a quick swipe must not jump over a thin line.
            let steps = max(1, Int(hypot(point.x - from.x, point.y - from.y) * scale / 5))
            for step in 1...steps {
                let part = CGFloat(step) / CGFloat(steps)
                model.erase(at: CGPoint(x: from.x + (point.x - from.x) * part, y: from.y + (point.y - from.y) * part), slop: 6 / scale)
            }
            self.drag = .erase(from: point)
        case .marquee(let from, let initial):
            let rect = CGRect(x: from.x, y: from.y, width: point.x - from.x, height: point.y - from.y).standardized
            marquee = rect
            let ids = initial.union(state.complete(state.enclosed(by: rect), within: model.entered))
            if ids != model.selectedIDs { model.selectedIDs = ids }
            needsDisplay = true
        case .group(let originals, let from):
            let delta = state.allowed(CGSize(width: point.x - from.x, height: point.y - from.y), for: Array(originals.values))
            model.update { $0.moveGroup(originals, by: delta) }
        case .rotate(var rotation):
            let old = rotation
            rotation.turn(to: spot, even: even, free: event.modifierFlags.contains(.command))
            if rotation.snapped && (!old.snapped || rotation.delta != old.delta) {
                // A tick of the trackpad, as in Keynote.
                NSHapticFeedbackManager.defaultPerformer.perform(.alignment, performanceTime: .now)
            }
            let next = rotation.apply(to: state, around: picturePoint(rotation.handle.pivot))
            self.drag = .rotate(rotation)
            model.update { $0 = next }
        case .move(let old, let from):
            put(state.moved(old, by: CGSize(width: point.x - from.x, height: point.y - from.y)))
        case .resize(let old, let handle):
            let area = state.area(for: [old.kind]), point = area.nearest(to: point)
            var new = old.resized(handle: handle, to: point, even: even, unit: unit, within: area)
            if new.kind.isLine && handle < 2 { attach(&new, end: handle, near: point, event) }
            // A turned box or a growing text can also pass the edge with its other corners.
            put(new.kind.isLine ? new : state.moved(new, by: .zero))
        case .cropMove(let old, let from):
            let limits = state.picture.bounds
            model.cropDraft = CGRect(x: min(max(old.minX + point.x - from.x, 0), limits.width - old.width),
                                     y: min(max(old.minY + point.y - from.y, 0), limits.height - old.height),
                                     width: old.width, height: old.height)
        case .cropResize(let old, let handle):
            let next = old.resized(handle: handle, to: point, ratio: model.cropRatio ?? (even ? 1 : nil), within: state.picture.bounds)
            if next.width >= 8, next.height >= 8 { model.cropDraft = next }
        }
    }

    override func mouseUp(with event: NSEvent) {
        guard let drag else { return }
        self.drag = nil
        marquee = nil
        snap = nil
        needsDisplay = true
        if case .move(let old, _) = drag, old.kind == .text, model.tool == .draw(.text), let scale = viewport?.scale,
           let now = model.state?.annotations.first(where: { $0.id == old.id })?.points[0],
           hypot(now.x - old.points[0].x, now.y - old.points[0].y) * scale < 3 {
            put(old)
            model.end()
            return startTyping(old)
        }
        if case .draw(let new) = drag, let scale = viewport?.scale, let unit = model.state?.picture.unit {
            let box = model.state?.annotations.first { $0.id == new.id }?.bounds(unit: unit) ?? .zero
            if max(box.width, box.height) * scale < 4 {
                let missed = model.state?.area(for: [new.kind]).contains(picturePoint(convert(event.locationInWindow, from: nil))) == false
                // A click, not a drag: it chooses what is already there. Only a pen leaves a dot on an empty spot.
                let below = model.state?.annotations.last {
                    $0.id != new.id && !$0.hidden && $0.contains(new.points[0], unit: unit, slop: 8 / scale, loose: false)
                }
                if below != nil || !new.kind.isFreehand || missed { model.update { $0.annotations.removeAll { $0.id == new.id } } }
                model.select(below?.id)
            } else if !new.kind.isFreehand {
                model.selection = new.id
                model.didDraw(new.kind)
            }
        }
        model.end()
        updateCursor()
    }

    /// Ties an end of a line to the side it is dragged to. ⌘ leaves it free.
    private func attach(_ line: inout Annotation, end: Int, near point: CGPoint, _ event: NSEvent) {
        guard let state = model.state, let scale = viewport?.scale else { return }
        snap = event.modifierFlags.contains(.command) ? nil : state.link(near: point, excluding: line.links[1 - end]?.target, reach: 20 / scale)
        line.links[end] = snap
        if let snap, let target = state.annotations.first(where: { $0.id == snap.target }) {
            line.points[end] = target.anchor(snap.side, unit: state.picture.unit)
        }
    }

    private func put(_ annotation: Annotation) {
        model.update { state in
            if let i = state.annotations.firstIndex(where: { $0.id == annotation.id }) { state.annotations[i] = annotation }
            else { state.annotations.append(annotation) }
        }
    }

    func nearest(_ points: [CGPoint], to spot: CGPoint, within reach: CGFloat) -> Int? {
        let distances = points.map(viewPoint).map { hypot($0.x - spot.x, $0.y - spot.y) }
        return distances.indices.filter { distances[$0] <= reach }.min { distances[$0] < distances[$1] }
    }

    // MARK: Zoom

    override func magnify(with event: NSEvent) {
        zoom(by: 1 + event.magnification, around: convert(event.locationInWindow, from: nil))
    }

    override func scrollWheel(with event: NSEvent) {
        if event.modifierFlags.contains(.command) {
            zoom(by: 1 + event.scrollingDeltaY * 0.01, around: convert(event.locationInWindow, from: nil))
        } else if model.zoom > 1 {
            let step: CGFloat = event.hasPreciseScrollingDeltas ? 1 : 10
            pan(by: CGSize(width: event.scrollingDeltaX * step, height: event.scrollingDeltaY * step))
        }
    }

    /// Keeps the point under the pointer in place.
    private func zoom(by factor: CGFloat, around spot: CGPoint) {
        guard drag == nil, viewport != nil else { return }
        let point = picturePoint(spot)
        model.setZoom(model.zoom * max(factor, 0.5))
        guard model.zoom > 1 else { return }
        let now = viewPoint(point)
        pan(by: CGSize(width: spot.x - now.x, height: spot.y - now.y))
    }

    private func pan(by delta: CGSize) {
        guard let (scene, scale, _) = viewport else { return }
        // Its edge can reach the middle of the view, not leave it.
        let x = scene.canvas.width * scale / 2, y = scene.canvas.height * scale / 2
        model.pan = CGSize(width: min(max(model.pan.width + delta.width, -x), x), height: min(max(model.pan.height + delta.height, -y), y))
    }
}
