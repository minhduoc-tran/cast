//! Tags and custom statuses store an index into an 8-colour palette (drawn by the UI);
//! which index a new one gets is decided here so every writer (the app, the MCP server) agrees.

/// How many colours the palette has.
pub const PALETTE_SIZE: usize = 8;

/// The first palette colour the fewest of `used` have.
pub fn next_palette_color(used: impl Iterator<Item = u8>) -> u8 {
    let mut uses = [0usize; PALETTE_SIZE];
    for color in used {
        uses[usize::from(color) % PALETTE_SIZE] += 1;
    }
    let least = uses.iter().copied().min().unwrap_or(0);
    uses.iter().position(|&used| used == least).unwrap_or(0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_first_least_used_colour_and_wraps_stored_indexes() {
        assert_eq!(next_palette_color([].into_iter()), 0);
        assert_eq!(next_palette_color([0, 1].into_iter()), 2);
        assert_eq!(next_palette_color(0..8), 0);
        assert_eq!(next_palette_color((0..8).chain([0])), 1);
        assert_eq!(next_palette_color([8].into_iter()), 1);
    }
}
