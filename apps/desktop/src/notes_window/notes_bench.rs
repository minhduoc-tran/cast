//! Notes window benchmark. Built only with `--features scroll-bench` (gpui's frame profiler on).
//!
//! `CAST_BENCH_NOTES=<mode>` (with `CAST_CONFIG_PATH` pointing at a scratch folder):
//! - `seed`: fills `notes-library.db` there (1,000 notes + one ~200 KB note) and quits.
//! - `open`: time to the first frame, then switches between the big note and others.
//! - `typing`: types 200 characters into the middle of the big note, in Split mode.
//! - `scroll`: scrolls the note list through the 1,000 notes.
//! - `hover`: on the big note, in Edit mode, hovers a sidebar row on and off (a re-render with nothing changed).
//! - `select`: on the big note, in Preview, presses and drags down the text; the report ends with what got selected.
//! - `confirm`: asks to move the big note to the Trash and leaves the alert up a while (nothing is answered).
//! - `idle`: opens the window and leaves it (measure with `ps` and `footprint`).
//!
//! Each step is one frame-spaced action; the report goes to `$TMPDIR/cast-bench-notes-<mode>.txt`.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, Entity, Window, px};

use super::notes_bench_report::{cpu_time, draw_and_cpu, spread};
use super::{EditorMode, NotesWindow};

const TYPED_CHARS: usize = 200;
const SWITCHES: usize = 60;
const SCROLL_FRAMES: usize = 400;
const SCROLL_STEP: f32 = 40.;
const HOVERS: usize = 60;
const SELECT_DRAGS: usize = 12;

#[derive(Default)]
struct Bench {
    mode: String,
    opened_at: Option<Instant>,
    first_frame_ms: f64,
    /// Step → start of the next frame, in ms; `big` is for switches to the 200 KB note.
    latencies: Vec<f64>,
    big_latencies: Vec<f64>,
    last_was_big: bool,
    steps_started: Option<Instant>,
    step: usize,
    caret: usize,
    /// A line for the end of the report.
    note: String,
    cpu_start: Duration,
    draw_before: Option<gpui::profiler::FrameDurationSnapshot>,
}

/// Starts the bench `mode` on the window `handle` (opened at `opened_at`).
pub fn run_bench(handle: gpui::WindowHandle<NotesWindow>, mode: String, opened_at: Instant, cx: &mut App) {
    let bench = Rc::new(RefCell::new(Bench { mode, opened_at: Some(opened_at), ..Default::default() }));
    let _ = handle.update(cx, |_, window, cx| {
        // The first frame of the window, if it has not drawn yet.
        let first = bench.clone();
        window.on_next_frame(move |_, _| {
            let mut b = first.borrow_mut();
            b.first_frame_ms = b.opened_at.take().map_or(0., |at| at.elapsed().as_secs_f64() * 1000.);
        });
        let view = cx.entity();
        let period = Duration::from_millis(if bench.borrow().mode == "scroll" { 16 } else { 100 });
        cx.spawn_in(window, async move |_, cx| drive(view, bench, period, cx).await).detach();
    });
}

/// One step every `period`, after a warm-up; each step's latency is the time to the next frame.
async fn drive(
    view: Entity<NotesWindow>,
    bench: Rc<RefCell<Bench>>,
    period: Duration,
    cx: &mut gpui::AsyncWindowContext,
) {
    let executor = cx.background_executor().clone();
    let timer = |ms: u64| executor.timer(Duration::from_millis(ms));
    timer(1500).await;
    let idle = bench.borrow().mode == "idle";
    if idle && std::env::var("CAST_BENCH_SELECT").is_err() {
        return;
    }
    let _ = cx.update(|window, cx| {
        let big = view.read(cx).notes.iter().max_by_key(|note| note.stored.body.len()).map(|note| note.stored.id);
        view.update(cx, |this, cx| {
            if let Some(id) = big.filter(|_| bench.borrow().mode != "scroll") {
                this.select(id, cx);
            }
            // `idle` can show the note rendered: CAST_BENCH_EDITOR_MODE=preview|split.
            let wanted = std::env::var("CAST_BENCH_EDITOR_MODE").unwrap_or_default();
            if bench.borrow().mode == "idle" && matches!(wanted.as_str(), "preview" | "split") {
                let mode = if wanted == "split" { EditorMode::Split } else { EditorMode::Preview };
                this.set_editor_mode(mode, window, cx);
            }
            if bench.borrow().mode == "select" {
                this.set_editor_mode(EditorMode::Preview, window, cx);
            }
            if bench.borrow().mode == "hover" {
                this.set_editor_mode(EditorMode::Edit, window, cx);
            }
            if bench.borrow().mode == "typing" {
                // Split, unless `CAST_BENCH_EDITOR_MODE=edit`.
                let edit_only = std::env::var("CAST_BENCH_EDITOR_MODE").is_ok_and(|mode| mode == "edit");
                this.set_editor_mode(if edit_only { EditorMode::Edit } else { EditorMode::Split }, window, cx);
            }
        });
    });
    timer(1500).await;
    if idle {
        return;
    }
    let _ = cx.update(|window, _| {
        let mut b = bench.borrow_mut();
        b.cpu_start = cpu_time();
        b.draw_before = Some(window.frame_duration_snapshot());
    });
    loop {
        timer(period.as_millis() as u64).await;
        // Closed loop: the next step comes once the frame this one asked for was drawn, so the
        // time per step is what typing at any speed would wait for (effects + draw).
        let started = Instant::now();
        let drawn_before = cx.update(|window, _| draws(window)).unwrap_or(0);
        let more = cx.update(|window, cx| {
            let mut b = bench.borrow_mut();
            let more = step(&mut b, &view, window, cx);
            if !more {
                finish(&b, window);
            }
            more
        });
        if !matches!(more, Ok(true)) {
            break;
        }
        while started.elapsed() < Duration::from_secs(3)
            && cx.update(|window, _| draws(window)).unwrap_or(0) <= drawn_before
        {
            timer(2).await;
        }
        let ms = started.elapsed().as_secs_f64() * 1000.;
        let mut b = bench.borrow_mut();
        b.steps_started.get_or_insert(started);
        if b.last_was_big { b.big_latencies.push(ms) } else { b.latencies.push(ms) }
    }
    let _ = cx.update(|_, cx| cx.quit());
}

impl NotesWindow {
    fn bench_scroll_list(&self, offset: f32) {
        let row = (offset / super::note_list_row::ROW_HEIGHT) as usize;
        self.list_scroll.scroll_to_item(row, gpui::ScrollStrategy::Top);
    }
}

/// Frames drawn so far.
fn draws(window: &Window) -> u64 {
    window.frame_duration_snapshot().draw_duration_histogram.len()
}

/// One action of the mode; `false` once there are none left.
fn step(b: &mut Bench, view: &Entity<NotesWindow>, window: &mut Window, cx: &mut App) -> bool {
    let k = b.step;
    b.step += 1;
    match b.mode.as_str() {
        "typing" if k < TYPED_CHARS => {
            let input = view.read(cx).open_note.as_ref().map(|open| open.input.clone());
            let Some(input) = input else { return false };
            input.update(cx, |input, cx| {
                if k == 0 {
                    let text = input.as_str();
                    let mut at = text.len() / 2;
                    at += text[at..].find('\n').map_or(0, |line_end| line_end + 1);
                    b.caret = at;
                }
                let ch = if k % 11 == 10 { " " } else { "abcdefghij".get(k % 10..k % 10 + 1).unwrap_or("x") };
                input.edit_range_and_place_caret(b.caret..b.caret, ch, b.caret + 1, cx);
                b.caret += 1;
            });
            true
        }
        "open" if k < SWITCHES => {
            let (ids, big) = {
                let this = view.read(cx);
                let big = this.notes.iter().max_by_key(|note| note.stored.body.len()).map(|note| note.stored.id);
                (this.visible_ids(), big.unwrap_or(0))
            };
            // Even steps go to the big note, odd ones to a small one.
            b.last_was_big = k.is_multiple_of(2);
            let target = if b.last_was_big { big } else { ids[(k * 7) % ids.len()] };
            view.update(cx, |this, cx| this.select(target, cx));
            true
        }
        "scroll" if k < SCROLL_FRAMES => {
            view.read(cx).bench_scroll_list(k as f32 * SCROLL_STEP);
            view.update(cx, |_, cx| cx.notify());
            true
        }
        "select" if k < SELECT_DRAGS => {
            // From a third of the way into the preview column, down 30 px a step.
            let size = window.viewport_size();
            let at = gpui::point(size.width - px(360.) + px(k as f32 * 9.), px(140. + 30. * k as f32));
            view.update(cx, |this, cx| {
                let Some(open) = &this.open_note else { return };
                if k == 0 {
                    open.preview_selection.press(at, false, 1);
                } else {
                    open.preview_selection.drag(at);
                }
                if k + 1 == SELECT_DRAGS {
                    open.preview_selection.release();
                    let text = open.preview_selection.selected_text().unwrap_or_default();
                    let start = text.chars().take(80).collect::<String>();
                    b.note = format!("selected {} bytes, starts: {start:?}\n", text.len());
                }
                cx.notify();
            });
            true
        }
        "confirm" if k < 40 => {
            if k == 0 {
                let id = view.read(cx).selected_id();
                view.update(cx, |this, cx| {
                    if let Some(id) = id {
                        this.ask_to_delete(super::delete_confirm_dialog::DeleteRequest::NoteToTrash(id), window, cx);
                    }
                });
            }
            true
        }
        "hover" if k < HOVERS => {
            let row = k.is_multiple_of(2).then_some(super::notes_nav_sidebar::NavRowKey::Tag(-1));
            view.update(cx, |this, cx| {
                this.hovered_nav_row = row;
                cx.notify();
            });
            true
        }
        _ => false,
    }
}

fn finish(b: &Bench, window: &Window) {
    let mut text = format!("mode={} steps={}\nfirst frame ms: {:.1}\n", b.mode, b.step, b.first_frame_ms);
    text += &spread("step -> drawn ms (typing/scroll/small switch)", &b.latencies);
    text += &spread("step -> drawn ms (big note switch)", &b.big_latencies);
    let wall = b.steps_started.map_or(0., |at| at.elapsed().as_secs_f64());
    text += &format!("wall s for the steps: {wall:.1}\n");
    if let Some(before) = &b.draw_before {
        text += &draw_and_cpu(window, before, b.cpu_start);
    }
    text += &b.note;
    print!("{text}");
    let _ = std::fs::write(std::env::temp_dir().join(format!("cast-bench-notes-{}.txt", b.mode)), text);
}
