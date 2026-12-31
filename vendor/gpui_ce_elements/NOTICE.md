# Notice

This directory is a modified copy of `gpui_ce_elements` 0.3.0 from crates.io
(https://crates.io/crates/gpui_ce_elements), licensed under the Apache License 2.0 (see `LICENSE`).

## Modified for cast

- `Cargo.toml`: crates.io manifest without the `[[example]]`, `[[test]]` sections and the `gpui_parley`
  dev-dependency; adds a `gpui` dev-dependencies (`gpui` with `test-support`, `gpui_parley`) for the unit tests in `src`.
- `src/editable_text.rs`: declares the new modules, re-exports their types.
- `src/editable_text/{state,element}.rs`: the upstream `mod tests` is disabled (`cfg(any())`): it needs
  `gpui-ce-fonts` 0.3.0, which is not on crates.io.
- `src/editable_text/state.rs`: new `highlights` field.
- `src/editable_text/layout.rs`: `highlight_generation` joins the layout cache key.
- `src/editable_text/element.rs`: highlighted text runs, `EditableTextElement::text_panels` (panels behind code blocks, with line numbers).
- `src/editable_text/layout.rs`: `wraps`/`stale`/`relayouts` in the layout state and `flag_stale_wrap`; `element.rs` calls it
  from prepaint (a document shaped at a width other than the final node width is reshaped on a redraw, max 2 tries)
  and skips the layout cache while stale.
- `src/editable_text/history.rs`: `record_standalone` (an undo entry that never merges with its neighbours).
- `src/editable_text/state.rs`: `edit_range`, `edit_range_and_place_caret` (programmatic edit, one undo step).
- `src/editable_text/element.rs`: text runs' background colours are painted.
- `src/editable_text/state.rs`: `set_typing_rule` (typed text may become another edit, e.g. a closed bracket).
- `src/editable_text/{state,element}.rs`: defer caret scrolling after edits until the new text is laid out.
- `src/editable_text/typing_motion.rs` and hooks in `state.rs`, `element.rs`, and `layout.rs`: ease
  the drawn caret after keyboard edits and fade the new grapheme in short single-line fields.
  Selection and input-method geometry stay at their actual positions. Disabled with Reduce Motion.
- New files: `src/editable_text/highlights.rs` (`EditableTextState::set_highlighter`: colours, a second font, panels; cached),
  `src/editable_text/line_number_gutter.rs` (code panels and their line numbers), `src/editable_text/caret_access.rs`
  (`caret_byte_offset`, `is_composing`, `caret_bounds`),
  `src/editable_text/programmatic_edit.rs` (caret shift math for `edit_range`).

The `examples/` and `tests/` directories are not copied.
