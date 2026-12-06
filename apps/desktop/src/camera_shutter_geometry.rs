//! The shapes of the camera window's shutter: eight blades in a pinwheel
//! around an octagonal opening, as in a lens's iris. Closed (`opening` 0),
//! the blades' edges all meet in the middle; opening, the octagon grows and
//! turns until it is past the card's corners.
//!
//! Each octagon side carries on, past its corner, as the edge of the next
//! blade: so a blade is the area between one side and the two edges that
//! start at its ends. Everything is clipped to the card (a rounded
//! rectangle, here as a convex polygon), since GPUI clips to rectangles only.

use std::f32::consts::{PI, TAU};

const BLADES: usize = 8;
/// How far the blade edges reach: past any corner of the card.
const FAR: f32 = 10_000.;
/// The turn of the whole iris as it opens.
const OPEN_TURN: f32 = PI / 5.;
/// Segments per rounded corner of the clip polygon.
const CORNER_SEGMENTS: usize = 6;

pub type Point = (f32, f32);

pub struct Shutter {
    /// The blades, each a polygon (clipped; may be empty).
    pub blades: Vec<Vec<Point>>,
    /// The blade edges, as thin polygons (clipped).
    pub edges: Vec<Vec<Point>>,
}

/// The shutter over a `width` × `height` card with `radius` corners,
/// `opening` from 0 (closed) to 1 (gone past the edges); `edge_width` is
/// the thickness of the lines between blades.
pub fn shutter(width: f32, height: f32, radius: f32, opening: f32, edge_width: f32) -> Shutter {
    let opening = opening.clamp(0., 1.);
    let center = (width / 2., height / 2.);
    // At 1, the octagon's inner circle reaches the card's corners.
    let inradius = opening * (center.0.hypot(center.1) + edge_width);
    let circumradius = inradius / (PI / BLADES as f32).cos();
    let turn = opening * OPEN_TURN;
    let corners: Vec<Point> = (0..BLADES)
        .map(|k| {
            let angle = turn + k as f32 * TAU / BLADES as f32;
            (center.0 + circumradius * angle.cos(), center.1 + circumradius * angle.sin())
        })
        .collect();
    // Side k runs from corner k to corner k+1; past corner k+1 it is a blade edge.
    let side_direction = |k: usize| {
        let (from, to) = (corners[k], corners[(k + 1) % BLADES]);
        let direction = (to.0 - from.0, to.1 - from.1);
        let length = direction.0.hypot(direction.1);
        // Closed, the sides have no length: their direction is still the
        // tangent at that corner.
        if length > 1e-3 {
            (direction.0 / length, direction.1 / length)
        } else {
            let angle = turn + (k as f32 + 0.5) * TAU / BLADES as f32 + PI / 2.;
            (angle.cos(), angle.sin())
        }
    };
    let far = |from: Point, direction: Point| (from.0 + FAR * direction.0, from.1 + FAR * direction.1);

    let card = rounded_rect(width, height, radius);
    let mut blades = Vec::with_capacity(BLADES);
    let mut edges = Vec::with_capacity(BLADES);
    for k in 0..BLADES {
        let previous = (k + BLADES - 1) % BLADES;
        let (start, end) = (corners[k], corners[(k + 1) % BLADES]);
        let blade = [start, end, far(end, side_direction(k)), far(start, side_direction(previous))];
        blades.push(clip(&blade, &card));
        edges.push(clip(&thick_line(end, far(end, side_direction(k)), edge_width), &card));
    }
    Shutter { blades, edges }
}

/// The card's outline, corners rounded, clockwise (y down).
fn rounded_rect(width: f32, height: f32, radius: f32) -> Vec<Point> {
    let radius = radius.min(width / 2.).min(height / 2.);
    let centers = [
        (width - radius, radius, -PI / 2.),
        (width - radius, height - radius, 0.),
        (radius, height - radius, PI / 2.),
        (radius, radius, PI),
    ];
    centers
        .iter()
        .flat_map(|&(x, y, start)| {
            (0..=CORNER_SEGMENTS).map(move |step| {
                let angle = start + step as f32 / CORNER_SEGMENTS as f32 * PI / 2.;
                (x + radius * angle.cos(), y + radius * angle.sin())
            })
        })
        .collect()
}

/// A segment as a quad `width` thick.
fn thick_line(from: Point, to: Point, width: f32) -> [Point; 4] {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = dx.hypot(dy).max(1e-6);
    let (nx, ny) = (-dy / length * width / 2., dx / length * width / 2.);
    [(from.0 + nx, from.1 + ny), (to.0 + nx, to.1 + ny), (to.0 - nx, to.1 - ny), (from.0 - nx, from.1 - ny)]
}

/// `subject` clipped to the convex polygon `clip` (Sutherland–Hodgman).
fn clip(subject: &[Point], clip: &[Point]) -> Vec<Point> {
    let mut output = subject.to_vec();
    let area: f32 = (0..clip.len()).map(|i| cross(clip[i], clip[(i + 1) % clip.len()])).sum();
    let orientation = area.signum();
    for i in 0..clip.len() {
        let (a, b) = (clip[i], clip[(i + 1) % clip.len()]);
        let inside = |p: Point| orientation * ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)) >= 0.;
        let input = std::mem::take(&mut output);
        for j in 0..input.len() {
            let (current, next) = (input[j], input[(j + 1) % input.len()]);
            match (inside(current), inside(next)) {
                (true, true) => output.push(next),
                (true, false) => output.push(intersection(current, next, a, b)),
                (false, true) => {
                    output.push(intersection(current, next, a, b));
                    output.push(next);
                }
                (false, false) => {}
            }
        }
        if output.is_empty() {
            break;
        }
    }
    output
}

fn cross(a: Point, b: Point) -> f32 {
    a.0 * b.1 - a.1 * b.0
}

/// Where segment `p`–`q` crosses the line through `a` and `b`.
fn intersection(p: Point, q: Point, a: Point, b: Point) -> Point {
    let (r, s) = ((q.0 - p.0, q.1 - p.1), (b.0 - a.0, b.1 - a.1));
    let denominator = cross(r, s);
    if denominator.abs() < 1e-9 {
        return p;
    }
    let t = cross((a.0 - p.0, a.1 - p.1), s) / denominator;
    (p.0 + t * r.0, p.1 + t * r.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn polygon_area(points: &[Point]) -> f32 {
        (0..points.len()).map(|i| cross(points[i], points[(i + 1) % points.len()])).sum::<f32>().abs() / 2.
    }

    #[test]
    fn closed_the_blades_cover_the_card() {
        let shutter = shutter(760., 428., 12., 0., 1.5);
        let covered: f32 = shutter.blades.iter().map(|blade| polygon_area(blade)).sum();
        let card = polygon_area(&rounded_rect(760., 428., 12.));
        assert!((covered - card).abs() / card < 0.01, "{covered} vs {card}");
    }

    #[test]
    fn half_open_leaves_an_octagon_and_fully_open_nothing() {
        let card = polygon_area(&rounded_rect(760., 428., 12.));
        let half: f32 = shutter(760., 428., 12., 0.4, 1.5).blades.iter().map(|blade| polygon_area(blade)).sum();
        assert!(half < card * 0.9 && half > card * 0.1, "{half} of {card}");
        let open = shutter(760., 428., 12., 1., 1.5);
        assert!(open.blades.iter().chain(&open.edges).all(Vec::is_empty));
    }

    #[test]
    fn everything_stays_inside_the_card() {
        let shutter = shutter(400., 225., 12., 0.3, 1.5);
        for point in shutter.blades.iter().chain(&shutter.edges).flatten() {
            assert!((-0.01..=400.01).contains(&point.0) && (-0.01..=225.01).contains(&point.1), "{point:?}");
        }
    }
}
