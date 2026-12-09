//! Tags on screen: the 8-colour palette (a tag stores an index into it),
//! the colour a new tag gets, and the coloured chip and dot.

use cast_storage::StoredTag;
use gpui::{Rgba, SharedString, div, prelude::*, px, rgb};

use crate::launcher_theme::LauncherTheme;

pub const TAG_COLORS: [u32; 8] = [0xef4444, 0xf97316, 0xd99a06, 0x16a34a, 0x14b8a6, 0x3b82f6, 0x8b5cf6, 0xec4899];

/// The palette's colour at `index` (a stored index past the end wraps).
pub fn tag_color(index: u8) -> Rgba {
    rgb(TAG_COLORS[usize::from(index) % TAG_COLORS.len()])
}

/// The first palette colour the fewest tags use.
pub fn next_tag_color(tags: &[StoredTag]) -> u8 {
    next_palette_color(tags.iter().map(|tag| tag.color))
}

/// The first palette colour the fewest of `used` have.
pub fn next_palette_color(used: impl Iterator<Item = u8>) -> u8 {
    let mut uses = [0usize; TAG_COLORS.len()];
    for color in used {
        uses[usize::from(color) % TAG_COLORS.len()] += 1;
    }
    let least = uses.iter().copied().min().unwrap_or(0);
    uses.iter().position(|&used| used == least).unwrap_or(0) as u8
}

/// A row of the tag picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagPick {
    Existing(i64),
    /// A new tag of this name.
    Create(String),
}

/// What the picker lists for the typed `query`: the tags whose name holds
/// it (ignoring case), then "Create" unless a tag is named exactly so.
pub fn tag_picks(tags: &[StoredTag], query: &str) -> Vec<TagPick> {
    let query = query.trim();
    let folded = query.to_lowercase();
    let mut picks: Vec<TagPick> =
        tags.iter()
            .filter(|tag| tag.name.to_lowercase().contains(&folded))
            .map(|tag| TagPick::Existing(tag.id))
            .collect();
    if !query.is_empty() && !tags.iter().any(|tag| tag.name.to_lowercase() == folded) {
        picks.push(TagPick::Create(query.to_owned()));
    }
    picks
}

/// A round swatch of `size` px.
pub fn tag_dot(color: Rgba, size: f32) -> gpui::Div {
    div().flex_none().size(px(size)).rounded_full().bg(color)
}

/// A coloured pill with the tag's name; `×` slot is added by the caller.
pub fn tag_chip(name: &str, color: Rgba, theme: &LauncherTheme) -> gpui::Div {
    div()
        .flex_none()
        .max_w(px(120.))
        .px(px(7.))
        .py(px(1.))
        .flex()
        .items_center()
        .gap(px(3.))
        .rounded_full()
        .bg(color)
        .text_size(theme.text_small())
        .text_color(rgb(0xffffff))
        .child(div().min_w_0().truncate().child(SharedString::from(name.to_owned())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(id: i64, color: u8) -> StoredTag {
        StoredTag { id, name: format!("t{id}"), color }
    }

    #[test]
    fn a_new_tag_takes_the_first_least_used_colour() {
        assert_eq!(next_tag_color(&[]), 0);
        assert_eq!(next_tag_color(&[tag(1, 0), tag(2, 1)]), 2);
        // Every colour used once: the cycle starts over.
        let all: Vec<_> = (0..8).map(|i| tag(i64::from(i), i)).collect();
        assert_eq!(next_tag_color(&all), 0);
        let mut again = all;
        again.push(tag(9, 0));
        assert_eq!(next_tag_color(&again), 1);
    }

    #[test]
    fn the_picker_filters_and_offers_to_create_unless_the_name_exists() {
        let tags = [tag(1, 0), tag(2, 1)];
        assert_eq!(tag_picks(&tags, ""), [TagPick::Existing(1), TagPick::Existing(2)]);
        assert_eq!(tag_picks(&tags, " T2 "), [TagPick::Existing(2)]);
        assert_eq!(tag_picks(&tags, "t"), [TagPick::Existing(1), TagPick::Existing(2), TagPick::Create("t".into())]);
        assert_eq!(tag_picks(&tags, "new"), [TagPick::Create("new".into())]);
    }

    #[test]
    fn a_stored_index_past_the_palette_wraps() {
        assert_eq!(tag_color(9).color.red, tag_color(1).color.red);
        assert_eq!(next_tag_color(&[tag(1, 8)]), 1);
    }
}
