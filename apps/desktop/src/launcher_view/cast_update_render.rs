//! A newer Cast, over the whole card under the empty bar: what it brings and
//! one button to get it. Enter installs; the reminders at the bottom are the
//! row's ⌘K menu (`FileAction`), so ⌘K then ↑↓ and Enter picks one.

use cast_engine::{SearchHit, UpdateOffer};
use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px, rgb};
use std::sync::Arc;

use super::LauncherView;
use crate::app_update_strings::with_version;
use crate::file_actions::FileAction;
use crate::keycap_hint::{render_enter_icon, render_key_hint};
use crate::launcher_theme::LauncherTheme;
use crate::plugin_install::InstallProgress;
use crate::result_icon::render_hit_icon;
use crate::update_detail_view::{impact, render_notes, render_page_link, size_text};

impl LauncherView {
    pub(super) fn render_cast_update(
        &mut self,
        update: &Arc<UpdateOffer>,
        theme: &LauncherTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let language = self.settings.language;
        let strings = self.update_strings();
        let hit = SearchHit::Update(update.clone());
        let missing = self.icon_cache.start_missing([&hit]);
        self.load_missing_icons(missing, cx);

        let mut facts = vec![format!("{} → {}", update.installed, update.version)];
        facts.extend(size_text(update.size));
        let badge = div()
            .px(px(6.))
            .rounded(px(4.))
            .bg(theme.badge_bg)
            .text_size(theme.text_tiny())
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.accent)
            .child(strings.impact(impact(update)));
        let is_updating = self.app_update.is_installing;
        let label = InstallProgress::default().updating_cast(is_updating).update_label(update, language);
        let button = div()
            .id("cast-update-now")
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px(px(18.))
            .py(px(8.))
            .rounded_full()
            .bg(rgb(0x1768d9))
            .text_color(rgb(0xffffff))
            .font_weight(FontWeight::SEMIBOLD)
            .child(label)
            .map(|button| {
                if is_updating {
                    return button.opacity(0.7);
                }
                let picked = update.clone();
                button
                    .cursor_pointer()
                    .hover(|button| button.bg(rgb(0x1255b6)))
                    .child(render_enter_icon(theme.text_body(), rgb(0xffffff)).opacity(0.75))
                    .on_click(cx.listener(move |this, _, window, cx| this.install_update(&picked, window, cx)))
            });
        let icon_size = (theme.font_size * 4.6).round();
        let header = div()
            .flex_none()
            .flex()
            .items_center()
            .gap_4()
            .child(render_hit_icon(&hit, &self.icon_cache, icon_size))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(theme.text_large() + px(4.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(with_version(strings.cast_ready, &update.version)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(theme.text_small())
                            .text_color(theme.text_muted)
                            .child(facts.join("  ·  "))
                            .child(badge),
                    ),
            )
            .child(button);

        let whats_new = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(strings.whats_new))
                    .child(div().text_size(theme.text_small()).child(render_page_link(update, theme, strings))),
            )
            .child(render_notes(update, theme, language, strings));

        // The ⌘K menu's selection, while it is open; Update is its first row.
        let selected = self.file_action_menu.as_ref().map(|menu| menu.selected);
        let reminders = FileAction::rows_for(&hit).iter().enumerate().skip(1).map(|(index, &action)| {
            let hover = theme.row_selected_bg;
            div()
                .id(("cast-update-remind", index))
                .px_2()
                .py(px(3.))
                .rounded_md()
                .cursor_pointer()
                .when(selected == Some(index), |chip| chip.bg(hover))
                .hover(move |chip| chip.bg(hover))
                .child(action.delay_label(language))
                .on_click(cx.listener(move |this, _, window, cx| this.run_file_action(action, window, cx)))
        });
        let footer = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .pt_3()
            .border_t_1()
            .border_color(theme.panel_border)
            .text_size(theme.text_small())
            .child(div().min_w_0().truncate().text_color(theme.text_muted).child(strings.then_cast_reopens))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(div().mr_1().child(render_key_hint(&["⌘", "K"], strings.remind_in, theme)))
                    .children(reminders),
            );

        theme
            .launcher_panel()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_5()
            .text_size(theme.text_body())
            .child(header)
            .child(whats_new)
            .child(footer)
            .into_any_element()
    }
}
