//! Settings → Extensions: every extension Cast ships, with its version and
//! buttons to install, update, open or uninstall it (a second click confirms).

use std::path::Path;
use std::sync::Arc;

use cast_engine::PluginOffer;
use cast_indexing::AppEntry;
use gpui::{ClickEvent, Context, FontWeight, RenderImage, div, img, prelude::*, px};

use crate::extension_strings::ExtensionStrings;
use crate::launcher_view::LauncherView;
use crate::plugin_install::{InstallProgress, InstallState, available_update};
use crate::result_detail_panel::detail_icon_size;
use crate::settings_panel::{SettingsPanelProps, choice_chip};

pub struct ExtensionRow {
    pub offer: PluginOffer,
    pub installed: Option<AppEntry>,
    pub icon: Option<Arc<RenderImage>>,
}

/// The extensions as Settings shows them.
pub struct ExtensionsStatus<'a> {
    pub rows: Vec<ExtensionRow>,
    pub progress: InstallProgress,
    /// The app whose Uninstall was clicked once.
    pub armed: Option<&'a Path>,
}

pub fn render_extensions_settings_tab(props: &SettingsPanelProps<'_>, cx: &mut Context<LauncherView>) -> impl IntoElement {
    let theme = props.theme;
    let language = props.settings.language;
    let strings = ExtensionStrings::for_language(language);
    let ExtensionsStatus { rows, progress, armed } = &props.extensions;
    let small_muted = || div().text_size(theme.text_small()).text_color(theme.text_muted);
    if rows.is_empty() {
        return small_muted().child(strings.none_available);
    }

    let icon_size = px(detail_icon_size(theme));
    let list = rows.iter().enumerate().map(|(index, row)| {
        let offer = row.offer;
        let state = progress.of(offer);
        let icon = match &row.icon {
            Some(icon) => img(icon.clone()).flex_none().size(icon_size).into_any_element(),
            None => div().flex_none().size(icon_size).into_any_element(),
        };
        let update = row.installed.as_ref().and_then(available_update);
        let status = match &row.installed {
            Some(app) => {
                let version = app.version.as_deref().unwrap_or("—");
                let newer = update.map(|newer| format!(" → {newer}")).unwrap_or_default();
                format!("{} · {version}{newer}", strings.installed)
            }
            None => strings.not_installed.to_owned(),
        };
        let buttons = div().flex_none().flex().items_center().gap_2().when(progress.is_busy(), |buttons| buttons.opacity(0.6));
        let buttons = match &row.installed {
            Some(app) => {
                let is_armed = *armed == Some(app.path.as_path());
                let label = match state {
                    InstallState::Removing => state.label(language),
                    _ if is_armed => strings.confirm_click,
                    _ => strings.uninstall,
                };
                let is_updating = state == InstallState::Updating;
                let update_label = if is_updating { state.label(language) } else { strings.update };
                buttons
                    .when(update.is_some(), |buttons| {
                        buttons.child(
                            choice_chip(("extension-update", index), false, theme)
                                .text_color(theme.accent)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(update_label)
                                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                    this.update_extension(offer, window, cx)
                                })),
                        )
                    })
                    .child(
                        choice_chip(("extension-open", index), false, theme)
                            .child(strings.open)
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_extension(offer, window, cx))),
                    )
                    .child(
                        choice_chip(("extension-uninstall", index), false, theme)
                            .text_color(theme.danger)
                            .when(is_armed, |chip| chip.border_color(theme.danger).font_weight(FontWeight::SEMIBOLD))
                            .child(label)
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.click_uninstall_extension(offer, window, cx)
                            })),
                    )
            }
            None => buttons.child(
                choice_chip(("extension-install", index), false, theme)
                    .text_color(theme.accent)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(state.label(language))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.install_plugin(offer, window, cx))),
            ),
        };
        div()
            .flex()
            .items_center()
            .gap_4()
            .child(icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(offer.name))
                    .child(small_muted().child(strings.description(offer)))
                    .child(small_muted().child(status)),
            )
            .child(buttons)
    });
    div().flex().flex_col().gap_4().children(list).child(small_muted().child(strings.uninstall_note))
}
