//! Starts the notes window benchmark (see `notes_window::notes_bench`). Built only with
//! `--features scroll-bench`.

use std::time::{Duration, Instant};

use gpui::{Context, Window};

use super::LauncherView;
use crate::notes_window::{run_bench, seed_library};

impl LauncherView {
    pub fn start_notes_bench(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(mode) = std::env::var("CAST_BENCH_NOTES") else {
            return;
        };
        if mode == "seed" {
            let path = self
                .settings_path
                .as_deref()
                .and_then(|file| file.parent())
                .map(|dir| dir.join("notes-library.db"));
            match path.map(|path| seed_library(&path)) {
                Some(Ok(())) => println!("seeded"),
                Some(Err(error)) => eprintln!("seed failed: {error}"),
                None => eprintln!("seed failed: no config folder"),
            }
            return cx.quit();
        }
        let opened_at = Instant::now();
        self.open_notes_window(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            let handle = loop {
                cx.background_executor().timer(Duration::from_millis(10)).await;
                if let Ok(Some(handle)) = this.read_with(cx, |this, _| this.notes_window) {
                    break handle;
                }
            };
            let _ = cx.update(|_, cx| run_bench(handle, mode, opened_at, cx));
        })
        .detach();
    }
}
