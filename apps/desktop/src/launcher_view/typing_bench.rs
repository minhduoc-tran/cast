//! Typing benchmark. Built only with `--features scroll-bench` (gpui's frame
//! profiler on).
//!
//! `CAST_BENCH_TYPE=<label>`: types each of `QUERIES` into the real search
//! field one character every `FRAMES_PER_KEY` frames (~100 ms at 60 Hz, a
//! fast typist), clearing between words. Each keystroke goes through the
//! same path as typing: the field's `TextChanged` → search → render. Reports
//! the draw time of every frame, how late the frame after each keystroke
//! came, and CPU per keystroke; saves it as `$TMPDIR/cast-bench-<label>.txt`
//! and quits.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, Context, EntityInputHandler, Window};

use super::LauncherView;
use super::scroll_bench::cpu_time;

const QUERIES: [&str; 7] = ["safari", "readme", "cargo.toml", "brief shared", "@file readme", "cách nấu phở", "2+3*4"];
const FRAMES_PER_KEY: usize = 6;
const WARMUP_FRAMES: usize = 30;

#[derive(Default)]
struct Bench {
    frame: usize,
    step: usize,
    /// When the last keystroke was applied; cleared by the next frame.
    key_at: Option<Instant>,
    /// Keystroke → start of the next frame (its search and draw in between).
    key_to_next_frame_ms: Vec<f64>,
    last_frame_at: Option<Instant>,
    /// Frames that came > 20 ms after the previous one: (gap, field text, frames since the key).
    slow_frames: Vec<(f64, String, usize)>,
    cpu_start: Duration,
    draw_before: Option<gpui::profiler::FrameDurationSnapshot>,
}

/// Every prefix of every query, then an empty field, in typing order.
fn keystrokes() -> Vec<String> {
    let mut steps = Vec::new();
    for query in QUERIES {
        let chars: Vec<char> = query.chars().collect();
        steps.extend((1..=chars.len()).map(|end| chars[..end].iter().collect::<String>()));
        steps.push(String::new());
    }
    steps
}

impl LauncherView {
    pub fn start_typing_bench(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(label) = std::env::var("CAST_BENCH_TYPE") else {
            return;
        };
        let view = cx.entity();
        cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(Duration::from_millis(800)).await;
            let _ = cx.update(|window, cx| {
                let steps = Rc::new(keystrokes());
                next_frame(view, Rc::new(RefCell::new(Bench::default())), steps, label, window, cx)
            });
        })
        .detach();
    }
}

fn next_frame(
    view: gpui::Entity<LauncherView>,
    bench: Rc<RefCell<Bench>>,
    steps: Rc<Vec<String>>,
    label: String,
    window: &mut Window,
    _: &mut App,
) {
    window.on_next_frame(move |window, cx| {
        let mut b = bench.borrow_mut();
        if let Some(key_at) = b.key_at.take() {
            b.key_to_next_frame_ms.push(key_at.elapsed().as_secs_f64() * 1000.);
        }
        let now = Instant::now();
        if let Some(last) = b.last_frame_at.replace(now)
            && b.frame > WARMUP_FRAMES
        {
            let gap = (now - last).as_secs_f64() * 1000.;
            if gap > 20. {
                let this = view.read(cx);
                let files = this.engine.file_count();
                let preview = this.selected_file().and_then(|file| this.file_previews.get(file)).map(|preview| match preview {
                    crate::file_preview::FilePreview::Text { text, .. } => format!("text {} lines", text.lines().count()),
                    crate::file_preview::FilePreview::Nothing => "nothing".into(),
                    _ => "other".into(),
                });
                let text = format!("{:?} files={files} preview={preview:?}", steps.get(b.step.saturating_sub(1)).cloned().unwrap_or_default());
                let since_key = (b.frame - WARMUP_FRAMES) % FRAMES_PER_KEY;
                b.slow_frames.push((gap, text, since_key));
            }
        }
        if b.frame == WARMUP_FRAMES {
            b.cpu_start = cpu_time();
            b.draw_before = Some(window.frame_duration_snapshot());
        }
        let is_key_frame = b.frame >= WARMUP_FRAMES && (b.frame - WARMUP_FRAMES).is_multiple_of(FRAMES_PER_KEY);
        if is_key_frame {
            if b.step == steps.len() {
                report(&b, steps.len(), &label, window);
                cx.quit();
                return;
            }
            let text = steps[b.step].clone();
            b.step += 1;
            b.key_at = Some(Instant::now());
            // Commit the actual keystroke so the benchmark includes typing motion.
            // The input no longer contains the prefix once it becomes a chip.
            if let Some((start, _)) = text.char_indices().next_back() {
                let input = view.read(cx).query_input.clone();
                input.update(cx, |input, cx| input.replace_text_in_range(None, &text[start..], window, cx));
            } else {
                view.update(cx, |this, cx| this.clear_query(cx));
            }
        }
        b.frame += 1;
        drop(b);
        next_frame(view, bench, steps, label, window, cx);
    });
}

fn report(bench: &Bench, keys: usize, label: &str, window: &Window) {
    let cpu = cpu_time() - bench.cpu_start;
    let mut latencies = bench.key_to_next_frame_ms.clone();
    latencies.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pct = |p: f64| latencies[((latencies.len() - 1) as f64 * p).round() as usize];
    let mut draw = window.frame_duration_snapshot().draw_duration_histogram;
    let _ = draw.subtract(&bench.draw_before.as_ref().unwrap().draw_duration_histogram);
    let ms = |ns: u64| ns as f64 / 1e6;
    let text = format!(
        "label={label}\nkeystrokes={keys} (one per {FRAMES_PER_KEY} frames)\n\
         keystroke -> next frame ms: p50={:.2} p90={:.2} p99={:.2} max={:.2}  (>16.7ms: {}, >33ms: {})\n\
         draw ms (Window::draw): count={} p50={:.2} p90={:.2} p99={:.2} max={:.2} over16ms={}\n\
         cpu: total={:.0}ms  per keystroke={:.2}ms\n\
         slow frames (gap ms, field, frames after key): {:?}\n",
        pct(0.5),
        pct(0.9),
        pct(0.99),
        latencies.last().copied().unwrap_or(0.),
        latencies.iter().filter(|&&ms| ms > 16.7).count(),
        latencies.iter().filter(|&&ms| ms > 33.).count(),
        draw.len(),
        ms(draw.value_at_quantile(0.5)),
        ms(draw.value_at_quantile(0.9)),
        ms(draw.value_at_quantile(0.99)),
        ms(draw.max()),
        draw.count_between(16_700_000, u64::MAX),
        cpu.as_secs_f64() * 1000.,
        cpu.as_secs_f64() * 1000. / keys as f64,
        bench.slow_frames.iter().map(|(gap, text, since)| format!("{gap:.0} {text} +{since}")).collect::<Vec<_>>(),
    );
    print!("{text}");
    let _ = std::fs::write(std::env::temp_dir().join(format!("cast-bench-{label}.txt")), text);
}
