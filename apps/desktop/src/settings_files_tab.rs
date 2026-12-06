//! Settings → Files, like look's scan settings: the home folder (always
//! scanned), the extra folders and the skipped ones (each a chip with a
//! remove button, plus "Add…" for the system folder picker), the scan
//! depth, and how the last scan went.

use std::path::PathBuf;

use cast_config::FILE_SCAN_DEPTHS;
use cast_indexing::default_roots;
use gpui::{ClickEvent, Context, Div, FontWeight, SharedString, div, prelude::*};

use crate::file_search_strings::FileSearchStrings;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::settings_panel::{SettingsPanelProps, choice_chip, setting_row};

const LABEL_WIDTH: f32 = 180.;

/// Which folder list a chip or button belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderList {
    Extra,
    Skipped,
}

/// The file index as Settings shows it.
pub struct FileScanStatus<'a> {
    pub file_count: usize,
    pub is_scanning: bool,
    pub has_scanned: bool,
    pub unreadable_roots: &'a [PathBuf],
    /// Folders in the settings that no longer exist.
    pub missing_folders: &'a [String],
}

pub fn render_files_settings_tab(props: &SettingsPanelProps<'_>, cx: &mut Context<LauncherView>) -> impl IntoElement {
    let theme = props.theme;
    let strings = FileSearchStrings::for_language(props.settings.language);
    let files = &props.settings.files;
    let status = &props.file_scan;

    // Written out (`/Users/name`), not as `~`: that is the folder meant.
    let always = div().flex().flex_wrap().gap_2().children(default_roots().into_iter().map(|folder| {
        static_chip(theme).text_size(theme.text_small()).child(folder.display().to_string())
    }));
    let extra: Vec<&str> = files.extra_folders.iter().map(|folder| folder.path.as_str()).collect();
    let skipped: Vec<&str> = files.skipped_folders.iter().map(|folder| folder.path.as_str()).collect();

    let depth = files.scan_depth();
    let step = |id: &'static str, label: &'static str, to: usize, enabled: bool| {
        choice_chip(id, false, theme)
            .when(!enabled, |chip| chip.opacity(0.4))
            .child(label)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_file_scan_depth(to, cx)))
    };
    let depth_control = div()
        .flex()
        .items_center()
        .gap_2()
        .child(step("file-depth-less", "−", depth.saturating_sub(1), depth > *FILE_SCAN_DEPTHS.start()))
        .child(div().min_w_6().text_center().font_weight(FontWeight::SEMIBOLD).child(depth.to_string()))
        .child(step("file-depth-more", "+", depth + 1, depth < *FILE_SCAN_DEPTHS.end()))
        .child(div().text_size(theme.text_small()).text_color(theme.text_muted).child(strings.settings_depth_unit));

    let status_line: SharedString = if status.is_scanning {
        strings.scanning.into()
    } else if status.has_scanned {
        strings.indexed(status.file_count).into()
    } else {
        strings.settings_not_scanned.into()
    };
    let warnings = status.unreadable_roots.iter().map(|root| {
        div().text_size(theme.text_small()).text_color(theme.danger).child(strings.no_access(root))
    });

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(setting_row(strings.settings_always, LABEL_WIDTH, always, theme))
        .child(setting_row(
            strings.settings_extra,
            LABEL_WIDTH,
            render_folder_list(FolderList::Extra, &extra, status.missing_folders, theme, strings, cx),
            theme,
        ))
        .child(setting_row(
            strings.settings_skipped,
            LABEL_WIDTH,
            render_folder_list(FolderList::Skipped, &skipped, status.missing_folders, theme, strings, cx),
            theme,
        ))
        .child(setting_row(strings.settings_depth, LABEL_WIDTH, depth_control, theme))
        .child(div().text_size(theme.text_small()).text_color(theme.text_muted).child(status_line))
        .children(warnings)
}

/// One chip per folder (red when it no longer exists), each with a remove
/// button, then the "Add…" chip.
fn render_folder_list(
    list: FolderList,
    folders: &[&str],
    missing: &[String],
    theme: &LauncherTheme,
    strings: &'static FileSearchStrings,
    cx: &mut Context<LauncherView>,
) -> Div {
    let id_base = match list {
        FolderList::Extra => "extra-folder",
        FolderList::Skipped => "skipped-folder",
    };
    let chips = folders.iter().enumerate().map(|(index, folder)| {
        let is_missing = missing.iter().any(|gone| gone == folder);
        let label = if is_missing { format!("{folder} ({})", strings.settings_missing) } else { (*folder).to_owned() };
        let remove = div()
            .id((id_base, index))
            .px_1()
            .rounded_sm()
            .cursor_pointer()
            .text_color(theme.text_muted)
            .hover(|button| button.bg(theme.row_selected_bg).text_color(theme.danger))
            .child("×")
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.remove_scan_folder(list, index, cx)));
        static_chip(theme)
            .text_size(theme.text_small())
            .when(is_missing, |chip| chip.border_color(theme.danger).text_color(theme.danger))
            .child(label)
            .child(remove)
    });
    let add = choice_chip((id_base, usize::MAX), false, theme)
        .text_size(theme.text_small())
        .text_color(theme.accent)
        .child(strings.settings_add)
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.pick_scan_folder(list, window, cx)));
    let none = folders.is_empty().then(|| {
        div().text_size(theme.text_small()).text_color(theme.text_muted).child(strings.settings_none)
    });
    div().flex().flex_wrap().items_center().gap_2().children(chips).children(none).child(add)
}

/// A chip's look without being a button.
fn static_chip(theme: &LauncherTheme) -> Div {
    div().flex().items_center().gap_1().px_3().py_1().rounded_md().border_1().border_color(theme.panel_border)
}
