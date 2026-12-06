//! What the camera window draws. The video is a native view under GPUI (see
//! `macos_camera_preview`), so the card leaves its middle transparent and
//! draws only over it: the border, a message while there is no video, the
//! white flash of a photo, a close button, and a dark footer bar with the
//! camera's name and the keys. It is dark whatever the theme: it frames a
//! picture, like a viewfinder.
//!
//! While the camera starts, a shutter covers the card; once the video runs,
//! it opens (see `camera_shutter_geometry`), like a lens's iris.

use gpui::{AnyElement, Div, PathBuilder, SharedString, canvas, div, point, prelude::*, px, rgba, svg};

use crate::camera_shutter_geometry::shutter;
use crate::command_icons::CAMERA;
use crate::keycap_hint::render_key_hint;
use crate::launcher_layout::CARD_CORNER_RADIUS;
use crate::launcher_theme::LauncherTheme;

const TEXT: u32 = 0xffffffff;
const MUTED: u32 = 0xffffffbf;
const KEYCAP_BORDER: u32 = 0xffffff40;
const KEYCAP_BG: u32 = 0xffffff26;
pub const BAR_BG: u32 = 0x000000a6;
/// Behind the message when there is no video.
const NO_VIDEO_BG: u32 = 0x1c1c1eff;
const BORDER: u32 = 0xffffff33;
const FLASH: u32 = 0xffffffb3;
const BLADE: u32 = 0x232325ff;
const BLADE_EDGE: u32 = 0x0b0b0cff;
const BLADE_EDGE_WIDTH: f32 = 1.5;
/// A key hint in the footer: its keycaps and what it does.
pub type Hint = (&'static [&'static str], &'static str);

pub struct CameraPanelProps<'a> {
    pub camera_name: Option<&'a str>,
    /// `(n, of)` when there are several cameras.
    pub camera_position: Option<(usize, usize)>,
    /// The video is under the card.
    pub has_video: bool,
    /// Instead of the video: no access, no camera, starting…; then a second line.
    pub message: Option<(SharedString, Option<&'static str>)>,
    pub hints: Vec<Hint>,
    /// The shutter over the video: 0 closed, 1 open (then `None`).
    pub shutter: Option<f32>,
    pub is_flashing: bool,
    pub theme: &'a LauncherTheme,
}

/// Light keycaps and text on dark, at the theme's sizes and font.
pub fn over_video_colors(theme: &LauncherTheme) -> LauncherTheme {
    let mut colors = theme.clone();
    colors.text_primary = rgba(TEXT);
    colors.text_muted = rgba(MUTED);
    colors.panel_border = rgba(KEYCAP_BORDER);
    colors.badge_bg = rgba(KEYCAP_BG);
    colors
}

/// The card; `overlays` (the ⌘K list, the close button) go on top.
pub fn render_camera_panel(props: CameraPanelProps<'_>, overlays: Vec<AnyElement>) -> Div {
    let colors = over_video_colors(props.theme);
    let radius = px(CARD_CORNER_RADIUS);
    let message = props.message.clone().map(|(line, detail)| {
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .px_8()
            .text_center()
            .text_color(colors.text_primary)
            .child(line)
            .children(detail.map(|detail| div().text_size(colors.text_small()).text_color(colors.text_muted).child(detail)))
    });
    let flash = props.is_flashing.then(|| div().absolute().inset_0().rounded(radius).bg(rgba(FLASH)));
    let footer = render_footer(&props, &colors);

    div()
        .size_full()
        .relative()
        .flex()
        .flex_col()
        .rounded(radius)
        .border_1()
        .border_color(rgba(BORDER))
        .text_size(colors.text_body())
        .when(!props.has_video, |card| card.bg(rgba(NO_VIDEO_BG)))
        // The video shows through the empty space above the footer.
        .child(message.unwrap_or_else(|| div().flex_1()))
        .children(props.shutter.map(render_shutter))
        .children(flash)
        .child(footer)
        .children(overlays)
}

/// The camera's name on the left, the keys on the right.
fn render_footer(props: &CameraPanelProps<'_>, colors: &LauncherTheme) -> Div {
    let position = props.camera_position.map(|(n, of)| format!("{n}/{of}"));
    let name = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .overflow_hidden()
        .text_color(colors.text_primary)
        .child(svg().data(CAMERA).flex_none().size(colors.text_body()).text_color(colors.text_primary))
        .children(props.camera_name.map(str::to_owned))
        .children(position.map(|position| div().text_color(colors.text_muted).child(position)));
    let hints = props.hints.iter().map(|(keys, label)| render_key_hint(keys, label, colors));
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_3()
        .py_2()
        .rounded_b(px(CARD_CORNER_RADIUS))
        .bg(rgba(BAR_BG))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(colors.text_small())
        .text_color(colors.text_muted)
        .child(name)
        .child(div().flex().items_center().gap_3().children(hints))
}


/// The blades over the whole card, `opening` from 0 (closed) to 1.
fn render_shutter(opening: f32) -> AnyElement {
    let paint = move |bounds: gpui::Bounds<gpui::Pixels>, _: (), window: &mut gpui::Window, _: &mut gpui::App| {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let shapes = shutter(width, height, CARD_CORNER_RADIUS, opening, BLADE_EDGE_WIDTH);
        let origin = bounds.origin;
        let fills = shapes.blades.iter().map(|shape| (shape, BLADE)).chain(shapes.edges.iter().map(|shape| (shape, BLADE_EDGE)));
        for (shape, color) in fills.filter(|(shape, _)| shape.len() >= 3) {
            let mut path = PathBuilder::fill();
            let at = |(x, y): (f32, f32)| point(origin.x + px(x), origin.y + px(y));
            path.move_to(at(shape[0]));
            for &corner in &shape[1..] {
                path.line_to(at(corner));
            }
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, rgba(color));
            }
        }
    };
    div().absolute().inset_0().child(canvas(|_, _, _| (), paint).size_full()).into_any_element()
}
