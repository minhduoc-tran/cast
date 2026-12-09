//! The benchmark's numbers as text (`--features scroll-bench`).

use std::time::Duration;

use gpui::Window;

/// CPU time this process has used (user + system).
pub fn cpu_time() -> Duration {
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    let tv = |t: libc::timeval| Duration::from_secs(t.tv_sec as u64) + Duration::from_micros(t.tv_usec as u64);
    tv(usage.ru_utime) + tv(usage.ru_stime)
}

/// The `p`th percentile of `values` (sorted here); 0 when empty.
pub fn percentile(values: &[f64], p: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sorted.get(((sorted.len().max(1) - 1) as f64 * p).round() as usize).copied().unwrap_or(0.)
}

/// "p50 / p90 / p99 / max" of `values`, in ms.
pub fn spread(label: &str, values: &[f64]) -> String {
    let max = values.iter().copied().fold(0., f64::max);
    let [p50, p90, p99] = [0.5, 0.9, 0.99].map(|p| percentile(values, p));
    format!("{label}: n={} p50={p50:.2} p90={p90:.2} p99={p99:.2} max={max:.2}\n", values.len())
}

/// Draw times since `before`, and the CPU used since `cpu_start`.
pub fn draw_and_cpu(window: &Window, before: &gpui::profiler::FrameDurationSnapshot, cpu_start: Duration) -> String {
    let mut draw = window.frame_duration_snapshot().draw_duration_histogram;
    let _ = draw.subtract(&before.draw_duration_histogram);
    let ms = |ns: u64| ns as f64 / 1e6;
    let cpu = cpu_time() - cpu_start;
    format!(
        "draw ms: count={} p50={:.2} p90={:.2} p99={:.2} max={:.2} over16ms={}\ncpu total ms={:.0}\n",
        draw.len(),
        ms(draw.value_at_quantile(0.5)),
        ms(draw.value_at_quantile(0.9)),
        ms(draw.value_at_quantile(0.99)),
        ms(draw.max()),
        draw.count_between(16_700_000, u64::MAX),
        cpu.as_secs_f64() * 1000.,
    )
}
