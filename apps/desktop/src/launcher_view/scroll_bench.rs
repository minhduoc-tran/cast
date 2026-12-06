//! Emoji grid scroll benchmark. Built only with `--features scroll-bench`
//! (turns on gpui's frame profiler); see the README.
//!
//! `CAST_BENCH_SCROLL=<label>`: opens the picker, then for `FRAMES` frames
//! sends one synthetic trackpad scroll event (`CAST_BENCH_STEP` px, default
//! 8) per frame through `Window::dispatch_event`, i.e. the same path as a
//! real trackpad: down over rows never drawn, then back up over the same
//! rows. Prints the report, saves it as `$TMPDIR/cast-bench-<label>.txt`,
//! and quits. `CAST_BENCH_WARM=<n>` overrides the emojis pre-rasterized per
//! frame (0 turns it off).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, Context, PlatformInput, ScrollDelta, ScrollWheelEvent, TouchPhase, WeakEntity, Window, point, px};

use hdrhistogram as hdr;

use super::LauncherView;

const WARMUP_FRAMES: usize = 30;
const FRAMES: usize = 480;
/// Pixels per frame (env `CAST_BENCH_STEP`, default 8: ~500 px/s at 60 Hz).
fn step() -> f32 {
    std::env::var("CAST_BENCH_STEP").ok().and_then(|v| v.parse().ok()).unwrap_or(8.)
}

#[derive(Default)]
struct Bench {
    frame: usize,
    ticks: Vec<Instant>,
    positions: Vec<String>,
    cpu_start: Duration,
    draw_before: Option<gpui::profiler::FrameDurationSnapshot>,
    draw_mid: Option<gpui::profiler::FrameDurationSnapshot>,
}

pub(super) fn cpu_time() -> Duration {
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    let tv = |t: libc::timeval| Duration::from_secs(t.tv_sec as u64) + Duration::from_micros(t.tv_usec as u64);
    tv(usage.ru_utime) + tv(usage.ru_stime)
}

impl LauncherView {
    pub fn start_scroll_bench(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(label) = std::env::var("CAST_BENCH_SCROLL") else {
            return;
        };
        self.open_emoji_picker(window, cx);
        let view = cx.weak_entity();
        cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(Duration::from_millis(800)).await;
            let _ =
                cx.update(|window, cx| next_frame(view, Rc::new(RefCell::new(Bench::default())), label, window, cx));
        })
        .detach();
    }
}

fn next_frame(
    view: WeakEntity<LauncherView>,
    bench: Rc<RefCell<Bench>>,
    label: String,
    window: &mut Window,
    _: &mut App,
) {
    window.on_next_frame(move |window, cx| {
        let frame = bench.borrow().frame;
        if frame == WARMUP_FRAMES {
            let mut b = bench.borrow_mut();
            b.cpu_start = cpu_time();
            b.draw_before = Some(window.frame_duration_snapshot());
        }
        if frame == WARMUP_FRAMES + FRAMES / 2 {
            bench.borrow_mut().draw_mid = Some(window.frame_duration_snapshot());
        }
        if frame >= WARMUP_FRAMES {
            let position = view.upgrade().map(|v| v.read(cx).bench_scroll_position()).unwrap_or_default();
            let mut b = bench.borrow_mut();
            b.ticks.push(Instant::now());
            b.positions.push(position);
        }
        if frame == WARMUP_FRAMES + FRAMES {
            report(&bench.borrow(), &label, window);
            cx.quit();
            return;
        }
        let event = ScrollWheelEvent {
            position: point(px(380.), px(300.)),
            // First half down (rows never drawn yet), second half back up
            // over the same rows (their glyphs already rasterized).
            delta: ScrollDelta::Pixels(point(
                px(0.),
                px(if frame < WARMUP_FRAMES + FRAMES / 2 { -step() } else { step() }),
            )),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::ScrollWheel(event), cx);
        bench.borrow_mut().frame += 1;
        next_frame(view, bench, label, window, cx);
    });
}

fn report(bench: &Bench, label: &str, window: &Window) {
    let cpu = cpu_time() - bench.cpu_start;
    let mut intervals: Vec<f64> =
        bench.ticks.windows(2).map(|pair| (pair[1] - pair[0]).as_secs_f64() * 1000.).collect();
    intervals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pct = |v: &[f64], p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    let median = pct(&intervals, 0.5);
    let late = intervals.iter().filter(|&&ms| ms > median * 1.5).count();
    let moved = bench.positions.windows(2).filter(|pair| pair[0] != pair[1]).count();

    let end = window.frame_duration_snapshot().draw_duration_histogram;
    let before = &bench.draw_before.as_ref().unwrap().draw_duration_histogram;
    let mid = &bench.draw_mid.as_ref().unwrap().draw_duration_histogram;
    let mut draw = end.clone();
    let _ = draw.subtract(before);
    let mut down = mid.clone();
    let _ = down.subtract(before);
    let mut up = end.clone();
    let _ = up.subtract(mid);
    let ms = |ns: u64| ns as f64 / 1e6;
    let summary = |h: &hdr::Histogram<u64>| {
        format!(
            "count={} p50={:.2} p90={:.2} p95={:.2} p99={:.2} max={:.2} over16ms={}",
            h.len(),
            ms(h.value_at_quantile(0.5)),
            ms(h.value_at_quantile(0.9)),
            ms(h.value_at_quantile(0.95)),
            ms(h.value_at_quantile(0.99)),
            ms(h.max()),
            h.count_between(16_700_000, u64::MAX),
        )
    };
    let text = format!(
        "label={label}\n\
         frames={frames} step={step}px/frame\n\
         frame interval ms: p50={p50:.2} p95={p95:.2} p99={p99:.2} max={max:.2}  (late >1.5x median: {late})\n\
         draw ms (Window::draw): count={dc} p50={d50:.2} p95={d95:.2} p99={d99:.2} max={dmax:.2}\n\
         draw down (new rows): {sd}\n\
         draw up (same rows again): {su}\n\
         cpu: total={cpu:.0}ms  per frame={cpf:.2}ms\n\
         content moved on {moved}/{steps} frames; positions sample: {sample:?}\n",
        frames = intervals.len() + 1,
        step = step(),
        p50 = median,
        p95 = pct(&intervals, 0.95),
        p99 = pct(&intervals, 0.99),
        max = intervals.last().copied().unwrap_or(0.),
        dc = draw.len(),
        d50 = ms(draw.value_at_quantile(0.5)),
        d95 = ms(draw.value_at_quantile(0.95)),
        d99 = ms(draw.value_at_quantile(0.99)),
        dmax = ms(draw.max()),
        sd = summary(&down),
        su = summary(&up),
        cpu = cpu.as_secs_f64() * 1000.,
        cpf = cpu.as_secs_f64() * 1000. / (intervals.len() + 1) as f64,
        steps = bench.positions.len().saturating_sub(1),
        sample = &bench.positions[..bench.positions.len().min(12)],
    );
    print!("{text}");
    let _ = std::fs::write(std::env::temp_dir().join(format!("cast-bench-{label}.txt")), text);
}

impl LauncherView {
    /// Where the grid is scrolled to (changes whenever the content moves).
    fn bench_scroll_position(&self) -> String {
        self.emoji_picker.as_ref().map_or(String::new(), |picker| {
            let top = picker.lines.logical_scroll_top();
            format!("{}+{:.0}", top.item_ix, f32::from(top.offset_in_item))
        })
    }
}
