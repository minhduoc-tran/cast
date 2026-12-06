//! The detail panel's body for an arithmetic query: what was typed, then the
//! answer large and read out in words ("Hai trăm hai mươi nghìn"), on a
//! tinted card like a calculator's display. Below it, what Enter pastes when
//! that differs from what is shown (`1,500` → `1500`).

use cast_calc::{WordsLanguage, number_words};
use cast_config::Language;
use cast_engine::Calculation;
use gpui::{FontWeight, SharedString, div, prelude::*, px};

use crate::launcher_theme::LauncherTheme;
use crate::result_detail_panel::render_property_row;
use crate::ui_strings::UiStrings;

/// The answer is the point of the panel: 2.3× the body text while it fits
/// (about 15 characters), shrinking for longer ones down to 1.2×.
fn answer_size(theme: &LauncherTheme, answer: &str) -> gpui::Pixels {
    const FITS_AT_FULL_SIZE: f32 = 15.;
    let shrink = (FITS_AT_FULL_SIZE / answer.chars().count() as f32).min(1.);
    px((theme.font_size * (2.3 * shrink).max(1.2)).round())
}

pub fn render_calculation_detail(
    calc: &Calculation,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
) -> impl IntoElement {
    let caption = |text: &'static str| {
        div().text_size(theme.text_tiny()).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(text)
    };
    let answer_size = answer_size(theme, &calc.display);
    let language = match strings.language {
        Language::Vi => WordsLanguage::Vi,
        Language::En => WordsLanguage::En,
    };
    let words = number_words(&calc.raw, language).map(|words| {
        div().text_size(theme.text_small()).text_color(theme.text_muted).child(SharedString::from(words))
    });
    let display = div()
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .rounded_lg()
        .bg(theme.badge_bg)
        .child(caption(strings.calc_expression))
        .child(
            div()
                .text_size(theme.text_large())
                .text_color(theme.text_muted)
                .child(SharedString::from(calc.expression.clone())),
        )
        .child(div().h(px(1.)).my_2().bg(theme.panel_border))
        .child(caption(strings.calc_answer))
        .child(
            div()
                .text_size(answer_size)
                .line_height(answer_size + px(6.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(SharedString::from(calc.display.clone())),
        )
        .children(words);

    div().flex().flex_col().gap_3().child(display).when(calc.raw != calc.display, |body| {
        body.child(render_property_row(strings.calc_pastes_as, calc.raw.clone().into(), theme))
    })
}
