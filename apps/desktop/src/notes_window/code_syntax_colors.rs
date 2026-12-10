//! The colours of code in fenced blocks, shared by the editor, the preview and the completion list:
//! GitHub's palettes, for the light and the dark themes.

use cast_notes::{CodeLanguage, CodeTokenKind, code_tokens};
use gpui::{FontStyle, HighlightStyle, Hsla, rgb, rgb_to_hsla};
use std::ops::Range;

/// The colour of `kind` on a light or dark background.
pub(super) fn code_token_color(kind: CodeTokenKind, is_dark: bool) -> Hsla {
    use CodeTokenKind as K;
    let hex = match (kind, is_dark) {
        (K::Keyword, true) => 0xff7b72,
        (K::Keyword, false) => 0xcf222e,
        (K::Type, true) => 0xffa657,
        (K::Type, false) => 0x953800,
        (K::Function, true) => 0xd2a8ff,
        (K::Function, false) => 0x8250df,
        (K::String, true) => 0xa5d6ff,
        (K::String, false) => 0x0a3069,
        (K::Number | K::Constant | K::Property, true) => 0x79c0ff,
        (K::Number | K::Constant | K::Property, false) => 0x0550ae,
        (K::Comment, true) => 0x8b949e,
        (K::Comment, false) => 0x6e7781,
        (K::Tag, true) => 0x7ee787,
        (K::Tag, false) => 0x116329,
        (K::Inserted, true) => 0x3fb950,
        (K::Inserted, false) => 0x1a7f37,
        (K::Deleted, true) => 0xf85149,
        (K::Deleted, false) => 0xcf222e,
    };
    rgb_to_hsla(rgb(hex))
}

/// The text style of `kind`: its colour, comments in italics.
pub(super) fn code_token_style(kind: CodeTokenKind, is_dark: bool) -> HighlightStyle {
    HighlightStyle {
        color: Some(code_token_color(kind, is_dark)),
        font_style: (kind == CodeTokenKind::Comment).then_some(FontStyle::Italic),
        ..HighlightStyle::default()
    }
}

/// The highlights of `code` in the language `info` names (none for an unknown one).
pub(super) fn code_highlights(info: Option<&str>, code: &str, is_dark: bool) -> Vec<(Range<usize>, HighlightStyle)> {
    let Some(language) = info.and_then(CodeLanguage::from_info) else {
        return Vec::new();
    };
    code_tokens(language, code).into_iter().map(|token| (token.range, code_token_style(token.kind, is_dark))).collect()
}
