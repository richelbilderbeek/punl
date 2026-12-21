//! The outlines of the enemies, as drawn in their images.
//!
//! The image of an enemy is one outline, of which every line is a path of its own,
//! with class 'segment' and its own color: the steeper the line, the darker.
//! These are made by `scripts/create_placeholder_images.py`.
//! The Ardean View sees these lines, at any angle.

use bevy::prelude::*;

/// A line of an outline, in its color.
/// The image goes from -0.5 to 0.5 along its longest side, with y going up,
/// so that the outline keeps its shape
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    pub start: Vec2,
    pub end: Vec2,
    pub color: Color,
}

impl Segment {
    /// How steep the line is: 0.0 for horizontal, 1.0 for vertical
    #[must_use]
    pub fn steepness(&self) -> f32 {
        let delta = (self.end - self.start).abs();
        delta.y.atan2(delta.x) / std::f32::consts::FRAC_PI_2
    }
}

/// The value of an attribute of an SVG element, such as the width of the image
fn attribute<'a>(element: &'a str, name: &str) -> Option<&'a str> {
    element
        .split(&format!(" {name}=\""))
        .nth(1)?
        .split('"')
        .next()
}

/// The numbers in SVG path data such as 'M1 2 L3 4'
fn numbers(path: &str) -> Vec<f32> {
    path.replace(['M', 'L'], " ")
        .split_whitespace()
        .filter_map(|number| number.parse().ok())
        .collect()
}

/// The lines of the outline in an SVG image, in their colors
#[must_use]
pub fn outline_segments(svg: &str) -> Vec<Segment> {
    let width: f32 = attribute(svg, "width")
        .and_then(|width| width.parse().ok())
        .unwrap_or(1.0);
    let height: f32 = attribute(svg, "height")
        .and_then(|height| height.parse().ok())
        .unwrap_or(1.0);
    let longest = width.max(height);
    let to_image =
        |x: f32, y: f32| Vec2::new((x - width / 2.0) / longest, (height / 2.0 - y) / longest);
    svg.split("<path class=\"segment\"")
        .skip(1)
        .filter_map(|element| {
            let color = Srgba::hex(attribute(element, "stroke")?).ok()?;
            let numbers = numbers(attribute(element, "d")?);
            Some(Segment {
                start: to_image(numbers[0], numbers[1]),
                end: to_image(numbers[2], numbers[3]),
                color: color.into(),
            })
        })
        .collect()
}

/// Where a line of sight first hits an outline: the distance and the color of the line hit.
/// The outline is drawn around a center, with its longest side `size` long
#[must_use]
pub fn outline_hit(
    segments: &[Segment],
    origin: Vec2,
    direction: Vec2,
    center: Vec2,
    size: f32,
) -> Option<(f32, Color)> {
    let direction = direction.normalize();
    segments
        .iter()
        .filter_map(|segment| {
            let start = center + segment.start * size;
            let along = (segment.end - segment.start) * size;
            let denominator = direction.perp_dot(along);
            if denominator == 0.0 {
                return None;
            }
            let to_start = start - origin;
            let distance = to_start.perp_dot(along) / denominator;
            let fraction = to_start.perp_dot(direction) / denominator;
            (distance >= 0.0 && (0.0..=1.0).contains(&fraction))
                .then_some((distance, segment.color))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="2" viewBox="0 0 4 2"><g><path class="segment" stroke="#ff0000" d="M0 0 L4 0"/><path class="segment" stroke="#00ff00" d="M4 0 L4 2"/><path class="track" stroke="#ffffff" d="M0 0 L4 2"/></g></svg>"##;

    #[test]
    fn the_segments_of_an_outline_keep_their_shape_and_colors() {
        let segments = outline_segments(SQUARE);
        assert_eq!(segments.len(), 2);
        // The longest side goes from -0.5 to 0.5, and y goes up
        assert_eq!(segments[0].start, Vec2::new(-0.5, 0.25));
        assert_eq!(segments[0].end, Vec2::new(0.5, 0.25));
        assert_eq!(segments[1].end, Vec2::new(0.5, -0.25));
        assert_eq!(segments[0].color, Color::srgb(1.0, 0.0, 0.0));
        assert_eq!(segments[0].steepness(), 0.0);
        assert_eq!(segments[1].steepness(), 1.0);
        // Without a size, an image is one unit big
        assert_eq!(outline_segments("<svg>").len(), 0);
    }

    #[test]
    fn a_line_of_sight_hits_the_nearest_line_of_an_outline() {
        let segments = outline_segments(SQUARE);
        let center = Vec2::new(10.0, 0.0);
        // From the left, at the height of the top line, along it: it hits the right line
        let hit = outline_hit(&segments, Vec2::ZERO, Vec2::X, center, 4.0).unwrap();
        assert_eq!(hit, (12.0, Color::srgb(0.0, 1.0, 0.0)));
        // From below, it hits the top line
        let hit = outline_hit(&segments, Vec2::new(10.0, -5.0), Vec2::Y, center, 4.0).unwrap();
        assert_eq!(hit, (6.0, Color::srgb(1.0, 0.0, 0.0)));
        // Looking away, or past it, hits nothing
        assert_eq!(
            outline_hit(&segments, Vec2::ZERO, Vec2::NEG_X, center, 4.0),
            None
        );
        assert_eq!(
            outline_hit(&segments, Vec2::new(0.0, 3.0), Vec2::X, center, 4.0),
            None
        );
    }
}
