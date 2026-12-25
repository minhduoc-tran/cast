//! Hands the preview its diagrams: answers from the shared cache, notes which ones are missing,
//! and renders those on the background executor, redrawing the view when each is done.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use gpui::{Context, Global};

use super::diagram_cache::{Diagram, DiagramCache, DiagramKey, DiagramPalette, DiagramState};
use super::diagram_render::render_diagram;

/// The cache every note window shares, kept as an app global.
#[derive(Clone, Default)]
struct SharedDiagrams(Arc<Mutex<DiagramCache>>);

impl Global for SharedDiagrams {}

fn locked(cache: &Mutex<DiagramCache>) -> MutexGuard<'_, DiagramCache> {
    // A render never holds the lock, so a poisoned cache is still consistent.
    cache.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One preview pass's view of the diagram cache for one theme.
#[derive(Clone)]
pub(in crate::notes_window) struct DiagramLookup {
    cache: Arc<Mutex<DiagramCache>>,
    palette: DiagramPalette,
    /// Diagrams asked for that were not in the cache; they are marked pending already.
    missing: Rc<RefCell<Vec<(DiagramKey, String)>>>,
}

impl DiagramLookup {
    pub(in crate::notes_window) fn new(palette: DiagramPalette, cx: &mut gpui::App) -> Self {
        let cache = cx.default_global::<SharedDiagrams>().0.clone();
        Self { cache, palette, missing: Rc::default() }
    }

    /// Renders `source` now, on this thread, for a diagram whose node was just dropped: its new
    /// text then never shows as code while it renders, and the rendering of `replaces` stays up
    /// until the new one is decoded.
    pub(in crate::notes_window) fn render_now(&self, source: &str, replaces: &str, cx: &mut gpui::App) {
        let previous = match locked(&self.cache).get(DiagramKey::new(replaces, self.palette)) {
            Some(DiagramState::Ready(diagram)) => Some(diagram.image),
            _ => None,
        };
        let state = match render_diagram(source.trim(), self.palette) {
            Ok(diagram) => DiagramState::Ready(Diagram { previous, ..diagram }),
            Err(message) => DiagramState::Failed(message.into()),
        };
        if let Some(image) = locked(&self.cache).put(DiagramKey::new(source, self.palette), state) {
            image.remove_asset(cx);
        }
    }

    /// The state of the diagram in `source`; a first request marks it pending and queues it.
    pub(super) fn get(&self, source: &str) -> DiagramState {
        let key = DiagramKey::new(source, self.palette);
        let mut cache = locked(&self.cache);
        if let Some(state) = cache.get(key) {
            return state;
        }
        cache.put(key, DiagramState::Pending);
        self.missing.borrow_mut().push((key, source.trim().to_string()));
        DiagramState::Pending
    }

    /// Starts the renders of the diagrams that were missing; `view` redraws as each finishes.
    pub(in crate::notes_window) fn render_missing<T: 'static>(&self, cx: &mut Context<T>) {
        for (key, source) in self.missing.take() {
            let (cache, palette) = (self.cache.clone(), self.palette);
            cx.spawn(async move |view, cx| {
                let outcome = cx.background_executor().spawn(async move { render_diagram(&source, palette) }).await;
                let state = match outcome {
                    Ok(diagram) => DiagramState::Ready(diagram),
                    Err(message) => DiagramState::Failed(message.into()),
                };
                let dropped = locked(&cache).put(key, state);
                // Free what gpui decoded from a rendering the cache let go.
                cx.update(|app| {
                    if let Some(image) = dropped {
                        image.remove_asset(app);
                    }
                });
                let _ = view.update(cx, |_, cx| cx.notify());
            })
            .detach();
        }
    }
}
