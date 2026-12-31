//! The right panel of an extension's update row: what changed, the version,
//! the download's size. Cast's own update fills the whole card with the same
//! parts (see `launcher_view::cast_update_render`).

use cast_config::Language;
use cast_engine::UpdateOffer;
use gpui::{AnyElement, FontWeight, SharedString, div, prelude::*, px};

use crate::app_update_strings::AppUpdateStrings;
use crate::launcher_theme::LauncherTheme;
use crate::result_detail_panel::render_property_row;
use crate::ui_strings::UiStrings;

/// How big a step the new version is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Impact {
    Patch,
    Minor,
    Major,
}

/// What the release says, else read from the version numbers.
pub fn impact(update: &UpdateOffer) -> Impact {
    // A Cast release says it in its notes: `<!-- cast:minor -->`.
    let in_notes = update.notes.lines().find_map(|line| line.trim().strip_prefix("<!-- cast:")?.strip_suffix(" -->"));
    match in_notes.unwrap_or(&update.impact) {
        "major" => return Impact::Major,
        "minor" => return Impact::Minor,
        "patch" => return Impact::Patch,
        _ => {}
    }
    let part = |version: &str, index| version.split('.').nth(index).and_then(|n| n.parse::<u64>().ok()).unwrap_or(0);
    let grew = |index| part(&update.version, index) > part(&update.installed, index);
    if grew(0) {
        Impact::Major
    } else if part(&update.version, 0) == part(&update.installed, 0) && grew(1) {
        Impact::Minor
    } else {
        Impact::Patch
    }
}

/// The notes in the UI language if there are any, else in the other: an
/// extension's come apart, a Cast release's under `## English` / `## Tiếng Việt`.
fn notes_in(update: &UpdateOffer, language: Language) -> &str {
    let is_vi = language == Language::Vi;
    if !update.notes_vi.is_empty() && (is_vi || update.notes.is_empty()) {
        return &update.notes_vi;
    }
    let section = |heading: &str| {
        let (_, rest) = update.notes.split_once(heading)?;
        rest.split("\n## ").next().map(str::trim).filter(|text| !text.is_empty())
    };
    let (preferred, other) = if is_vi { ("## Tiếng Việt", "## English") } else { ("## English", "## Tiếng Việt") };
    section(preferred).or_else(|| section(other)).unwrap_or(&update.notes)
}

/// One bullet per line, without Markdown marks and GitHub's boilerplate.
fn bullets(notes: &str) -> Vec<String> {
    const MAX_BULLETS: usize = 24;
    const MAX_CHARS: usize = 420;
    notes
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with(['#', '<']) && !line.contains("Full Changelog"))
        .map(|line| {
            let line = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")).unwrap_or(line);
            let line = line.split(" by @").next().unwrap_or(line);
            line.trim().replace("**", "").replace('`', "").chars().take(MAX_CHARS).collect::<String>()
        })
        .filter(|line| !line.is_empty() && !line.starts_with("https://"))
        .take(MAX_BULLETS)
        .collect()
}

pub fn size_text(bytes: u64) -> Option<String> {
    match bytes {
        0 => None,
        1..1_000_000 => Some(format!("{} KB", bytes.div_ceil(1000))),
        _ => Some(format!("{:.1} MB", bytes as f64 / 1_000_000.)),
    }
}

/// "Details ↗": the release on GitHub.
pub fn render_page_link(
    update: &UpdateOffer,
    theme: &LauncherTheme,
    update_strings: &'static AppUpdateStrings,
) -> impl IntoElement {
    let url = update.page_url.clone();
    let hover = theme.text_primary;
    div()
        .id("update-page")
        .flex_none()
        .cursor_pointer()
        .text_color(theme.text_muted)
        .hover(move |link| link.text_color(hover))
        .child(update_strings.release_page)
        .on_click(move |_, _, _| {
            if let Err(error) = crate::app_launcher::open_url(&url) {
                eprintln!("cast: open release page: {error}");
            }
        })
}

/// What changed, a bullet each; takes the height left and scrolls.
pub fn render_notes(
    update: &UpdateOffer,
    theme: &LauncherTheme,
    language: Language,
    update_strings: &'static AppUpdateStrings,
) -> impl IntoElement {
    let lines = bullets(notes_in(update, language));
    // The id keeps each update's own scroll position.
    div()
        .id(SharedString::from(format!("update-notes-{}-{}", update.id, update.version)))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(6.))
        .when(lines.is_empty(), |notes| notes.text_color(theme.text_muted).child(update_strings.no_notes))
        .children(lines.into_iter().map(|line| {
            div()
                .flex_none()
                .flex()
                .gap_2()
                .child(div().flex_none().text_color(theme.text_muted).child("•"))
                .child(div().flex_1().min_w_0().child(line))
        }))
}

pub fn render_update_detail(
    update: &UpdateOffer,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
    update_strings: &'static AppUpdateStrings,
) -> AnyElement {
    let title = div()
        .flex()
        .items_baseline()
        .justify_between()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(update_strings.whats_new))
        .child(render_page_link(update, theme, update_strings));
    let version = format!("{} → {}", update.installed, update.version);
    let properties = div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_3()
        .child(render_property_row(strings.detail_version, version.into(), theme))
        .children(size_text(update.size).map(|size| render_property_row(update_strings.detail_size, size.into(), theme)))
        .child(render_property_row(update_strings.detail_then, update_strings.then_extension_closes.into(), theme));

    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap_3()
        .text_size(theme.text_small())
        .child(title)
        .child(render_notes(update, theme, strings.language, update_strings))
        .child(properties)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(installed: &str, version: &str, notes: &str) -> UpdateOffer {
        UpdateOffer {
            installed: installed.into(),
            version: version.into(),
            notes: notes.into(),
            ..Default::default()
        }
    }

    #[test]
    fn impact_uses_the_version_numbers_unless_the_release_says_it() {
        assert_eq!(impact(&update("1.9.0", "1.10.0", "")), Impact::Minor);
        assert_eq!(impact(&update("1.9.0", "2.0.0", "")), Impact::Major);
        assert_eq!(impact(&update("1.9.0", "1.9.1", "")), Impact::Patch);
        assert_eq!(impact(&update("0.1.55", "0.1.56", "<!-- cast:major -->\n- New")), Impact::Major);
        let plugin = UpdateOffer { impact: "minor".into(), ..update("1.0.0", "1.0.1", "") };
        assert_eq!(impact(&plugin), Impact::Minor);
    }

    #[test]
    fn notes_follow_the_language_and_skip_github_boilerplate() {
        let release = update("1", "2", "<!-- cast:minor -->\n## English\n- **Fix** search\n## Tiếng Việt\n- Sửa tìm kiếm");
        assert_eq!(bullets(notes_in(&release, Language::Vi)), ["Sửa tìm kiếm"]);
        assert_eq!(bullets(notes_in(&release, Language::En)), ["Fix search"]);
        let plugin = UpdateOffer { notes_vi: "Một\nHai".into(), ..update("1", "2", "") };
        assert_eq!(bullets(notes_in(&plugin, Language::En)), ["Một", "Hai"]);
        assert!(bullets("## What's Changed\n**Full Changelog**: https://github.com/compare").is_empty());
    }

    #[test]
    fn an_unknown_size_has_no_row() {
        assert_eq!(size_text(0), None);
        assert_eq!(size_text(980_000).unwrap(), "980 KB");
        assert_eq!(size_text(2_300_012).unwrap(), "2.3 MB");
    }
}
