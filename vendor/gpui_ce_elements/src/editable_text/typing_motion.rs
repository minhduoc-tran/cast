// Modified for cast. Animate only committed keyboard edits. The logical caret,
// selection and IME geometry always point at the final text.
use super::EditableTextState;
use gpui::{PaintQuad, Pixels, Point, TextRun, px};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
use web_time::Instant;

pub(super) struct TypingMotion {
    started: Instant,
    inserted: Range<usize>,
    previous: Point<Pixels>,
}

#[derive(Clone, PartialEq)]
pub(super) struct GlyphFade {
    range: Range<usize>,
    opacity: f32,
}

impl GlyphFade {
    pub fn runs(&self, base: &TextRun) -> Vec<TextRun> {
        let mut runs = Vec::with_capacity(3);
        if self.range.start > 0 {
            runs.push(TextRun {
                len: self.range.start,
                ..base.clone()
            });
        }
        let mut glyph = TextRun {
            len: self.range.len(),
            ..base.clone()
        };
        glyph.color.alpha *= self.opacity;
        runs.push(glyph);
        if self.range.end < base.len {
            runs.push(TextRun {
                len: base.len - self.range.end,
                ..base.clone()
            });
        }
        runs
    }
}

impl EditableTextState {
    pub(super) fn typing_frame(&mut self, enabled: bool) -> f32 {
        let Some(motion) = &self.typing_motion else { return 0. };
        let remaining = if enabled { motion.remaining(self) } else { 0. };
        if remaining == 0. {
            self.typing_motion = None;
        }
        remaining
    }
}

impl TypingMotion {
    pub fn before_edit(state: &EditableTextState, range: &Range<usize>, text: &str) -> Option<Self> {
        let caret = state.caret_byte_offset()?;
        if state.is_composing() || state.layout_is_stale() || caret != range.end {
            return None;
        }
        // Only one inserted cluster or a single backspace. No selection,
        // replacements, line breaks or bulk edits.
        if range.is_empty() == text.is_empty() {
            return None;
        }
        let changed = if text.is_empty() {
            state.as_str().get(range.clone())?
        } else {
            text
        };
        if changed.len() > 64 || changed.contains(['\r', '\n']) || changed.graphemes(true).count() != 1 {
            return None;
        }
        let layout = &state.layout_data;
        let previous = layout
            .document
            .as_ref()?
            .visual_position_for_caret(state.visible_caret(), layout.line_height)?;
        Some(Self {
            started: Instant::now(),
            inserted: range.start..range.start + text.len(),
            previous,
        })
    }

    fn remaining(&self, state: &EditableTextState) -> f32 {
        if state.is_composing() || state.caret_byte_offset() != Some(self.inserted.end) {
            return 0.;
        }
        (1. - self.started.elapsed().as_secs_f32() / 0.105).max(0.).powi(2)
    }

    pub fn fade(&self, text: &str, remaining: f32) -> Option<GlyphFade> {
        // Never split a combined character or re-shape a large pasted field.
        if text.len() > 512 || self.inserted.is_empty() {
            return None;
        }
        let (start, glyph) = text.grapheme_indices(true).find(|(i, _)| *i == self.inserted.start)?;
        (start + glyph.len() == self.inserted.end).then(|| GlyphFade {
            range: self.inserted.clone(),
            opacity: 1. - 0.65 * remaining,
        })
    }

    pub fn glide(&self, quad: &mut PaintQuad, target: Point<Pixels>, remaining: f32) {
        let dx = self.previous.x - target.x;
        if self.previous.y == target.y && dx.abs() <= px(36.) {
            quad.bounds.origin.x += dx.clamp(px(-5.), px(5.)) * remaining;
        }
    }
}
