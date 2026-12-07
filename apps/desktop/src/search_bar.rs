//! The search bar card: magnifier icon + query input, and a settings button on
//! the right. While settings are open the input is replaced by their title.

use gpui::{AnyElement, App, ClickEvent, Entity, FontWeight, MouseButton, SharedString, Window, div, prelude::*, px, rgb_to_hsla, svg};
use gpui_ce_elements::editable_text::{EditableTextState, text_input};

use crate::clipboard_strings::ClipboardStrings;
use crate::alias_strings::AliasStrings;
use crate::command_icons::{CLIPBOARD, FILE_SEARCH, SMILEY, TAG};
use crate::emoji_strings::EmojiStrings;
use crate::file_search_strings::FileSearchStrings;
use crate::launcher_layout::{CARD_CORNER_RADIUS, SEARCH_BAR_HEIGHT};
use crate::launcher_theme::LauncherTheme;
use crate::ui_strings::UiStrings;

/// A magnifier: the search bar, and the notes window's search field.
pub const SEARCH_ICON_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill-rule="evenodd" d="M10.5 3a7.5 7.5 0 0 1 5.96 12.05l4.25 4.24-1.42 1.42-4.24-4.25A7.5 7.5 0 1 1 10.5 3Zm0 2a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11Z"/></svg>"#;
/// Three slider tracks with knobs: the "settings" glyph.
const SETTINGS_ICON_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M3 5h9v2H3zm13 0h5v2h-5zM12 3h4v6h-4zM3 11h3v2H3zm7 0h11v2H10zM6 9h4v6H6zM3 17h11v2H3zm15 0h3v2h-3zM14 15h4v6h-4z"/></svg>"#;
const ICON_SIZE: f32 = 20.;

/// A prefix in use (`@app`), or the app an alias is being typed for,
/// drawn before the input as a tag of its own.
pub struct ScopeChip {
    pub glyph: &'static [u8],
    pub label: SharedString,
    /// Shown in the empty input after it: what the prefix keeps.
    pub placeholder: &'static str,
}

pub struct SearchBarProps<'a> {
    pub query_input: &'a Entity<EditableTextState>,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
    /// Settings (or the welcome card) open: this title in place of the input.
    pub settings_title: Option<&'static str>,
    pub is_clipboard_mode: bool,
    pub is_emoji_mode: bool,
    pub is_file_mode: bool,
    pub is_alias_mode: bool,
    pub chip: Option<ScopeChip>,
    /// Before the settings button: the running apps (see `running_app_strip`).
    pub trailing: Option<AnyElement>,
}

pub fn render_search_bar(
    props: SearchBarProps<'_>,
    on_toggle_settings: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let SearchBarProps {
        query_input,
        theme,
        strings,
        settings_title,
        is_clipboard_mode,
        is_emoji_mode,
        is_file_mode,
        is_alias_mode,
        chip,
        trailing,
    } = props;
    let is_settings_open = settings_title.is_some();
    let (leading_icon, placeholder) = if is_settings_open {
        (SETTINGS_ICON_SVG, strings.search_placeholder)
    } else if is_emoji_mode {
        (SMILEY, EmojiStrings::for_language(strings.language).placeholder)
    } else if is_clipboard_mode {
        (CLIPBOARD, ClipboardStrings::for_language(strings.language).placeholder)
    } else if is_file_mode {
        (FILE_SEARCH, FileSearchStrings::for_language(strings.language).placeholder)
    } else if let Some(chip) = &chip {
        let icon = if is_alias_mode { TAG } else { SEARCH_ICON_SVG };
        (icon, chip.placeholder)
    } else if is_alias_mode {
        (TAG, AliasStrings::for_language(strings.language).manager_placeholder)
    } else {
        (SEARCH_ICON_SVG, strings.search_placeholder)
    };
    // A name being typed (an alias, a bookmark's) says so in every mode.
    let placeholder = match &chip {
        Some(chip) if !is_settings_open => chip.placeholder,
        _ => placeholder,
    };
    let chip = chip.filter(|_| !is_settings_open).map(|chip| render_scope_chip(chip, theme));

    let middle = if is_settings_open {
        div()
            .flex_1()
            .text_size(theme.text_large())
            .font_weight(FontWeight::SEMIBOLD)
            .children(settings_title)
            .into_any_element()
    } else {
        text_input("query")
            .state(query_input.downgrade())
            .placeholder(placeholder)
            .placeholder_color(theme.text_muted)
            .caret_color(rgb_to_hsla(theme.accent))
            .flex_1()
            .min_h_auto()
            .max_h_auto()
            .whitespace_nowrap()
            .text_size(theme.text_large())
            .into_any_element()
    };

    let settings_button = div()
        .id("toggle-settings")
        .flex_none()
        .p_1()
        .rounded_md()
        .cursor_pointer()
        .when(is_settings_open, |button| button.bg(theme.row_selected_bg))
        .hover(|button| button.bg(theme.row_selected_bg))
        .on_click(on_toggle_settings)
        .child(
            svg()
                .data(SETTINGS_ICON_SVG)
                .w(px(18.))
                .h(px(18.))
                .text_color(if is_settings_open { theme.accent } else { theme.text_muted }),
        );

    div()
        .flex()
        .items_center()
        .gap_3()
        .flex_none()
        .h(px(SEARCH_BAR_HEIGHT))
        .px_4()
        .rounded(px(CARD_CORNER_RADIUS))
        .border_1()
        .border_color(theme.panel_border)
        .bg(theme.panel_bg)
        // A click on the card is not a click "outside" (which hides the launcher).
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            svg()
                .data(leading_icon)
                .flex_none()
                .w(px(ICON_SIZE))
                .h(px(ICON_SIZE))
                .text_color(theme.text_muted),
        )
        .children(chip)
        .child(middle)
        .children(trailing)
        .child(settings_button)
}

/// The badge look of the detail card's kind tag, at the input's height.
fn render_scope_chip(chip: ScopeChip, theme: &LauncherTheme) -> impl IntoElement {
    let glyph_size = theme.text_body();
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(5.))
        .px(px(8.))
        .py(px(3.))
        .rounded(px(6.))
        .bg(theme.badge_bg)
        .text_color(theme.accent)
        .text_size(theme.text_body())
        .font_weight(FontWeight::SEMIBOLD)
        .child(svg().data(chip.glyph).flex_none().size(glyph_size).text_color(theme.accent))
        .child(chip.label)
}
