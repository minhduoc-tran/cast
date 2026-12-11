//! What the AI clean-up review window draws (see `ai_cleanup_window`): a title (drag it to move the window), then
//! the found items grouped by kind, each a row with a tick, its path or command, its size and age; then the total
//! and the buttons. While scanning or cleaning, a line saying so instead of the list.

use cast_system::{AiJunkKind, AiJunkTarget};
use gpui::{
    AnyElement, Context, Div, FontWeight, MouseButton, SharedString, Stateful, Window, div, prelude::*, px, rgb_to_hsla, svg,
};

use crate::ai_cleanup_strings::AiCleanupStrings;
use crate::ai_cleanup_window::{AiCleanupWindow, Stage};
use crate::command_hud_text::human_size;
use crate::command_icons::BACK;
use crate::launcher_layout::CARD_CORNER_RADIUS;

/// The list's child index of item `index`: each kind's header row comes before its items.
pub(crate) fn row_child_index(kinds: &[AiJunkKind], index: usize) -> usize {
    let headers = (0..=index.min(kinds.len().saturating_sub(1))).filter(|&ix| ix == 0 || kinds[ix - 1] != kinds[ix]);
    index + headers.count()
}

/// Where a row's path is shortened from: the home folder (`~`) and the user's temporary folder (`$TMPDIR`).
struct LabelRoots {
    home: Option<String>,
    user_temp: Option<String>,
}

impl LabelRoots {
    fn from_env() -> Self {
        let var = |name| std::env::var(name).ok().map(|path: String| path.trim_end_matches('/').to_owned());
        Self { home: var("HOME"), user_temp: var("TMPDIR") }
    }
}

/// How a row names its item: a path as the user knows it (`~/…`, `/tmp/…`, `$TMPDIR/…`), a process by pid and
/// command.
fn item_label(target: &AiJunkTarget, roots: &LabelRoots) -> String {
    let home = roots.home.as_deref();
    match target {
        AiJunkTarget::Path(path) => {
            let path = path.to_string_lossy();
            if let Some(rest) = path.strip_prefix("/private/tmp") {
                return format!("/tmp{rest}");
            }
            // `/private/var/folders/…/T` is `$TMPDIR` (`/var/folders/…/T`) resolved.
            let unresolved = path.strip_prefix("/private").unwrap_or(&path);
            if let Some(rest) = roots.user_temp.as_deref().and_then(|temp| unresolved.strip_prefix(temp)) {
                return format!("$TMPDIR{rest}");
            }
            match home.and_then(|home| path.strip_prefix(home)) {
                Some(rest) => format!("~{rest}"),
                None => path.into_owned(),
            }
        }
        AiJunkTarget::Process { pid, command } => format!("PID {pid} · {command}"),
    }
}

impl Render for AiCleanupWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let strings = AiCleanupStrings::for_language(self.language);
        // ‹ back to the launcher, like Esc (not while cleaning: that can't be stopped halfway).
        let busy = matches!(self.stage, Stage::Cleaning);
        let back = div()
            .id("ai-cleanup-back")
            .flex_none()
            .size(px(26.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(theme.badge_bg)
            .when(busy, |back| back.opacity(0.4))
            .when(!busy, |back| back.cursor_pointer().hover(|back| back.bg(theme.row_selected_bg)))
            .child(svg().data(BACK).size(px(14.)).text_color(theme.text_primary))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                if !matches!(this.stage, Stage::Cleaning) {
                    this.cancel(window, cx);
                }
            }));
        let title = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(back)
            .child(div().text_size(theme.text_large()).font_weight(FontWeight::SEMIBOLD).child(strings.title));
        let header = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .pb(px(12.))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            .child(title)
            .child(div().text_size(theme.text_small()).text_color(theme.text_muted).child(self.subtitle(strings)));
        let body = match &self.stage {
            Stage::Review if !self.items.is_empty() => self.render_rows(cx),
            Stage::Review => self.render_message(strings.nothing_found, Some(strings.nothing_found_detail)),
            Stage::Ready => self.render_message(strings.ready, Some(strings.ready_detail)),
            Stage::Scanning => self.render_message(strings.scanning, None),
            Stage::Cleaning => self.render_message(strings.cleaning, None),
            Stage::Failed(error) => self.render_message(strings.failed, Some(error)),
        };

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .size_full()
            .p(px(20.))
            .flex()
            .flex_col()
            .rounded(px(CARD_CORNER_RADIUS * 1.5))
            .border_1()
            .border_color(theme.panel_border)
            .bg(theme.solid(theme.panel_bg))
            .text_color(theme.text_primary)
            .text_size(theme.text_body())
            .when_some(theme.font_family.clone(), |root, family| root.font_family(family))
            .child(header)
            .child(div().flex_1().min_h_0().flex().flex_col().child(body))
            .child(self.render_footer(strings, cx))
    }
}

impl AiCleanupWindow {
    /// Under the title: what to do, or how much was found.
    fn subtitle(&self, strings: &AiCleanupStrings) -> String {
        match self.stage {
            Stage::Review if !self.items.is_empty() => {
                let total: u64 = self.items.iter().map(|item| item.bytes).sum();
                let count = self.items.len();
                format!("{count} {} · {} — {}", strings.items_word(count), human_size(total), strings.review_hint)
            }
            _ => String::new(),
        }
    }

    fn render_message(&self, text: &str, detail: Option<&str>) -> AnyElement {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .child(div().font_weight(FontWeight::MEDIUM).child(SharedString::from(text.to_owned())))
            .when_some(detail, |message, detail| {
                message.child(
                    div()
                        .max_w(px(440.))
                        .text_center()
                        .text_size(self.theme.text_small())
                        .text_color(self.theme.text_muted)
                        .child(detail.to_owned()),
                )
            })
            .into_any_element()
    }

    fn render_rows(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = &self.theme;
        let strings = AiCleanupStrings::for_language(self.language);
        let roots = LabelRoots::from_env();
        let mut list = div().id("ai-cleanup-rows").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll);
        for (index, item) in self.items.iter().enumerate() {
            if index == 0 || self.items[index - 1].kind != item.kind {
                let header = div()
                    .pt(px(if index == 0 { 0. } else { 12. }))
                    .pb(px(4.))
                    .px(px(8.))
                    .text_size(theme.text_small())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(strings.kind(item.kind));
                list = list.child(header);
            }
            let size = if item.bytes > 0 { human_size(item.bytes) } else { String::new() };
            // An open browser: its cache can go once it quits.
            let blocked = item.open_app.is_some();
            let age = match item.open_app {
                Some(app) => strings.close_first(app),
                None => strings.age(item.kind, item.idle_for),
            };
            let row = div()
                .id(("ai-cleanup-row", index))
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(8.))
                .py(px(5.))
                .rounded(px(6.))
                .when(blocked, |row| row.opacity(0.6))
                .when(!blocked, |row| row.cursor_pointer().hover(|row| row.bg(theme.row_selected_bg)))
                .when(index == self.highlighted, |row| row.bg(theme.row_selected_bg))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle(index, cx)))
                .child(self.tick(self.ticked[index]))
                .child(div().flex_1().min_w_0().truncate().child(item_label(&item.target, &roots)))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .gap(px(10.))
                        .text_size(theme.text_small())
                        .text_color(theme.text_muted)
                        .child(div().min_w(px(56.)).flex().justify_end().child(size))
                        .child(div().min_w(px(96.)).flex().justify_end().child(age)),
                );
            list = list.child(row);
        }
        list.into_any_element()
    }

    /// A square, filled with a tick when the item will go.
    fn tick(&self, ticked: bool) -> Div {
        let accent = rgb_to_hsla(self.theme.accent);
        let square = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .size(px(16.))
            .rounded(px(4.))
            .border_1()
            .border_color(accent)
            .text_size(px(12.));
        if ticked { square.bg(accent).text_color(gpui::white()).child("✓") } else { square }
    }

    fn render_footer(&self, strings: &AiCleanupStrings, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let footer = div().flex_none().pt(px(14.)).flex().items_center().gap(px(8.));
        let reviewing = matches!(self.stage, Stage::Review) && !self.items.is_empty();
        if !reviewing {
            let ready = matches!(self.stage, Stage::Ready);
            let close = button("ai-cleanup-close", (if ready { strings.cancel } else { strings.close }).to_owned())
                .bg(theme.badge_bg)
                .hover(|button| button.bg(theme.row_selected_bg))
                .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx)));
            let accent = rgb_to_hsla(theme.accent);
            let mut accent_hover = accent;
            accent_hover.alpha *= 0.85;
            // Scan, or scan again after nothing was found or the scan failed.
            let scan = button("ai-cleanup-scan", (if ready { strings.scan } else { strings.scan_again }).to_owned())
                .bg(accent)
                .text_color(gpui::white())
                .hover(move |button| button.bg(accent_hover))
                .on_click(cx.listener(|this, _, _, cx| this.scan(cx)));
            let idle = matches!(self.stage, Stage::Ready | Stage::Review | Stage::Failed(_));
            return footer.child(div().flex_1()).when(idle, |footer| footer.child(close).child(scan));
        }
        let all_ticked = self.all_ticked();
        let toggle_all = button("ai-cleanup-toggle-all", (if all_ticked { strings.select_none } else { strings.select_all }).to_owned())
            .hover(|button| button.bg(theme.row_selected_bg))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_all(cx)));
        // Gives way to the buttons (a wide font would push Clean out of the window): it shrinks and ends in "…".
        let hint =
            div().flex_1().min_w_0().truncate().text_size(theme.text_tiny()).text_color(theme.text_muted).child(strings.keys_hint);
        let cancel = button("ai-cleanup-cancel", strings.cancel.to_owned())
            .bg(theme.badge_bg)
            .hover(|button| button.bg(theme.row_selected_bg))
            .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx)));
        let count = self.ticked_count();
        let bytes: u64 = self.chosen_items().map(|item| item.bytes).sum();
        let label = strings.clean_button(count, (bytes > 0).then(|| human_size(bytes)));
        let danger = rgb_to_hsla(theme.danger);
        let mut danger_hover = danger;
        danger_hover.alpha *= 0.85;
        let clean = button("ai-cleanup-clean", label)
            .bg(danger)
            .text_color(gpui::white())
            .when(count == 0, |button| button.opacity(0.5))
            .when(count > 0, |button| button.hover(move |button| button.bg(danger_hover)))
            .on_click(cx.listener(|this, _, window, cx| this.clean(window, cx)));
        footer.child(toggle_all).child(hint).child(cancel).child(clean)
    }
}

fn button(id: &'static str, label: String) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .min_w(px(88.))
        .h(px(30.))
        .px(px(14.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.))
        .cursor_pointer()
        .font_weight(FontWeight::MEDIUM)
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_header_shifts_the_rows_after_it() {
        use AiJunkKind::*;
        let kinds = [TmpScratch, TmpScratch, Cache, Process];
        assert_eq!(row_child_index(&kinds, 0), 1);
        assert_eq!(row_child_index(&kinds, 1), 2);
        assert_eq!(row_child_index(&kinds, 2), 4);
        assert_eq!(row_child_index(&kinds, 3), 6);
    }

    #[test]
    fn paths_read_as_the_user_knows_them() {
        let path = |path: &str| AiJunkTarget::Path(path.into());
        let roots = LabelRoots { home: Some("/Users/me".into()), user_temp: Some("/var/folders/7m/x/T".into()) };
        assert_eq!(item_label(&path("/private/tmp/cast-perf"), &roots), "/tmp/cast-perf");
        assert_eq!(item_label(&path("/Users/me/.npm/_npx/ab"), &roots), "~/.npm/_npx/ab");
        assert_eq!(item_label(&path("/private/var/folders/7m/x/T/playwright-a"), &roots), "$TMPDIR/playwright-a");
        let process = AiJunkTarget::Process { pid: 7, command: "npx mcp".into() };
        assert_eq!(item_label(&process, &LabelRoots { home: None, user_temp: None }), "PID 7 · npx mcp");
    }
}
