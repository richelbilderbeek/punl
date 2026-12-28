//! The light of the sun, that shines on the 2D world of the game: things cast shadows.
//!
//! A point is in shadow when the line from it towards the sun hits a block,
//! or something with a body: a player, an enemy, a mob or an item.
//! What is in shadow is less bright, but never darker than a minimum brightness,
//! as if light is scattered by the sky.
//! The Ardean View shows what is in shadow less bright.
//! The 2D view shows the sunlight as a faint light in the sky, so that the shadows,
//! where there is no sunlight, are seen.
//!
//! A player casts a shadow on the ground, away from the sun:
//!
//! ![A player casts a shadow on the ground](https://richelbilderbeek.github.io/punl/images/lighting/shadow_on_the_ground.svg)
//!
//! A block casts a shadow on part of a sprite, and a sprite is in its own shadow
//! on its side away from the sun:
//!
//! ![A block casts a shadow on part of a sprite](https://richelbilderbeek.github.io/punl/images/lighting/sprite_in_shadow.svg)
//!
//! The pillars of a shrine block the light, and the opening between them lets it through:
//!
//! ![The lighting of the shrine](https://richelbilderbeek.github.io/punl/images/lighting/shrine_lighting.svg)

use crate::app_state::AppState;
use crate::ardean_view::{SIGHT_DISTANCE, tile_hit};
use crate::game::{CurrentLevel, LevelNumber, Player, ShowsInsides};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::Body;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// The brightness of what is in shadow, compared to what is in the light of the sun.
/// This is the minimum brightness: light scattered by the sky keeps what is in shadow visible
pub const SHADOW_BRIGHTNESS: f32 = 0.45;

/// How far a shadow can reach: the line towards the sun is followed this far
pub const SHADOW_DISTANCE: f32 = SIGHT_DISTANCE;

/// The sunlight in the 2D view is drawn behind everything
pub const SUNLIGHT_Z: f32 = -1.0;

/// The shadow in the 2D view is drawn in front of the sprites, behind the Ardean View,
/// so that the sprites in shadow are less bright too
pub const SHADOW_Z: f32 = 5.0;

/// How strong the sunlight in the 2D view is, mixed in linear light: a faint light,
/// as the sky of the 2D view is black
pub const SUNLIGHT_ALPHA: f32 = 0.03;

/// How far the light and shadows in the 2D view are drawn around the player, in blocks:
/// a bit more than half the width and half the height of what is shown
pub const SHADOW_REACH: Vec2 = Vec2::new(11.0, 10.0);

/// Something that casts a shadow: the center and half the size of its box
pub type Caster = (Vec2, Vec2);

/// The direction of the sun, from an angle counter-clockwise from the east
#[must_use]
pub fn sun_direction(sun_angle: f32) -> Vec2 {
    Vec2::from_angle(sun_angle)
}

/// The shadow that something casts, as in
/// [simple shadow casting in 2D](https://www.playchilla.com/simple-shadow-casting-in-2d):
/// the area behind the line between its two extreme points, as seen from the sun,
/// between the sunbeams through these points, away from the sun.
/// What is in front of that line, its top and its side toward the sun, is lit
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CastShadow {
    /// The corners of the area in shadow, in order: the two extreme points,
    /// then these moved away from the sun
    corners: [Vec2; 4],
    /// The lowest and highest heights of the area in shadow
    heights: (f32, f32),
}

impl CastShadow {
    /// The shadow of the outline of something, given by its points, with the sun in a direction
    #[must_use]
    pub fn of_points(points: &[Vec2], sun: Vec2) -> Self {
        // Across the sunbeams: the extreme points are furthest to either side of the beams.
        // Of points equally far, the one nearest to the sun is the extreme one
        let across = sun.perp();
        let key = |point: &&Vec2| (point.dot(across), point.dot(sun));
        let compare = |a: &&Vec2, b: &&Vec2| {
            let (a, b) = (key(a), key(b));
            a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
        };
        let first = *points
            .iter()
            .min_by(|a, b| {
                let (a, b) = (key(a), key(b));
                a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1))
            })
            .unwrap_or(&Vec2::ZERO);
        let second = *points.iter().max_by(compare).unwrap_or(&Vec2::ZERO);
        let away = -sun * SHADOW_DISTANCE;
        let corners = [first, second, second + away, first + away];
        let ys = corners.map(|corner| corner.y);
        Self {
            corners,
            heights: (
                ys.into_iter().fold(f32::INFINITY, f32::min),
                ys.into_iter().fold(f32::NEG_INFINITY, f32::max),
            ),
        }
    }

    /// The shadow of a box, given by its center and its half size
    #[must_use]
    pub fn of_box(center: Vec2, half_size: Vec2, sun: Vec2) -> Self {
        let corners = [
            center + Vec2::new(-half_size.x, -half_size.y),
            center + Vec2::new(half_size.x, -half_size.y),
            center + Vec2::new(half_size.x, half_size.y),
            center + Vec2::new(-half_size.x, half_size.y),
        ];
        Self::of_points(&corners, sun)
    }

    /// Is a point in this shadow? A point on the line between the extreme points is lit
    #[must_use]
    pub fn contains(&self, point: Vec2) -> bool {
        let sides: [f32; 4] = std::array::from_fn(|index| {
            let (from, to) = (self.corners[index], self.corners[(index + 1) % 4]);
            (to - from).perp_dot(point - from)
        });
        // Inside, the point is at the same side of all edges. Not in the shadow when on its
        // first edge, the line between the extreme points, which is lit
        let inside = sides.iter().all(|&side| side >= 0.0) || sides.iter().all(|&side| side <= 0.0);
        inside && sides[0] != 0.0
    }

    /// Where, at a height, this shadow is, from left to right: nowhere when the left is not
    /// left of the right
    #[must_use]
    fn row(&self, y: f32) -> (f32, f32) {
        let (mut from, mut to) = (f32::INFINITY, f32::NEG_INFINITY);
        for index in 0..4 {
            let (start, end) = (self.corners[index], self.corners[(index + 1) % 4]);
            if (start.y - y) * (end.y - y) > 0.0 || (start.y - end.y).abs() < f32::EPSILON {
                continue;
            }
            let x = start.x + (y - start.y) / (end.y - start.y) * (end.x - start.x);
            from = from.min(x);
            to = to.max(x);
        }
        (from, to)
    }

    /// The lowest and highest heights of this shadow
    fn heights(&self) -> (f32, f32) {
        self.heights
    }
}

/// Is a point in the shadow of a block or of a caster? A caster is in its own shadow on its
/// side away from the sun, see `CastShadow`
#[must_use]
pub fn is_in_shadow(level: &Level, casters: &[Caster], point: Vec2, sun_angle: f32) -> bool {
    let direction = sun_direction(sun_angle);
    tile_hit(level, point, direction, SHADOW_DISTANCE).is_some()
        || casters.iter().any(|&(center, half_size)| {
            CastShadow::of_box(center, half_size, direction).contains(point)
        })
}

/// A color, as it is in shadow: less bright, at the minimum brightness
#[must_use]
pub fn in_shadow(color: Color) -> Color {
    let color = color.to_srgba();
    Color::srgba(
        color.red * SHADOW_BRIGHTNESS,
        color.green * SHADOW_BRIGHTNESS,
        color.blue * SHADOW_BRIGHTNESS,
        color.alpha,
    )
}

/// The color of the shadow in the 2D view, drawn over the sprites: black, as opaque as
/// needed to leave what is in shadow at the minimum brightness, as seen on the screen.
/// The colors are mixed in linear light, so the brightness on the screen is converted to that
#[must_use]
pub fn shadow_color() -> Color {
    let linear_brightness = Color::srgb(SHADOW_BRIGHTNESS, 0.0, 0.0).to_linear().red;
    Color::srgba(0.0, 0.0, 0.0, 1.0 - linear_brightness)
}

/// The color of the sunlight in the 2D view: a faint white light
#[must_use]
pub fn sunlight_color() -> Color {
    Color::WHITE.with_alpha(SUNLIGHT_ALPHA)
}

/// The height of a row of the shadows in the 2D view: so thin that the edges of the shadows
/// look like straight lines
pub const SHADOW_ROW: f32 = 0.5;

/// A part of a row of the 2D view that is in shadow: the height of the middle of the row,
/// and where the shadow starts and ends
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowRow {
    pub y: f32,
    pub from: f32,
    pub to: f32,
}

/// Something that casts a shadow in the 2D view: a block or a sprite
#[derive(Debug, Clone, PartialEq)]
struct ShadowCaster {
    shadow: CastShadow,
    /// What the shadow does not fall on, as the lowest and highest corners of boxes:
    /// for a sprite, the sprites it overlaps, such as an item it holds;
    /// for a block, its top, so that the surface of the ground is lit as a whole
    not_on: Vec<(Vec2, Vec2)>,
}

/// The height of the top of a block that its own shadow does not fall on:
/// enough for the line on top of it
const BLOCK_TOP: f32 = 2.0;

/// Parts of a row, with a part cut out of them
fn cut(parts: Vec<(f32, f32)>, from: f32, to: f32) -> Vec<(f32, f32)> {
    parts
        .into_iter()
        .flat_map(|(start, end)| [(start, end.min(from)), (start.max(to), end)])
        .filter(|(start, end)| end > start)
        .collect()
}

/// Where, at a height, the shadow of a caster is, without what it does not fall on
fn caster_row(caster: &ShadowCaster, y: f32, parts: &mut Vec<(f32, f32)>) {
    let part = caster.shadow.row(y);
    let cuts = caster
        .not_on
        .iter()
        .filter(|(not_low, not_high)| y > not_low.y && y < not_high.y);
    // Mostly, nothing is cut out, which is checked first, as it is faster
    if cuts.clone().next().is_none() {
        parts.push(part);
    } else {
        parts.extend(cuts.fold(vec![part], |parts, (not_low, not_high)| {
            cut(parts, not_low.x, not_high.x)
        }));
    }
}

/// Parts of a row, joined where they overlap, so that nothing is in shadow twice
fn joined(mut parts: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    parts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut result: Vec<(f32, f32)> = Vec::new();
    for (from, to) in parts {
        match result.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => result.push((from, to)),
        }
    }
    result
}

/// The blocks around a center that cast a shadow: the blocks at the surface,
/// which have an empty tile above or next to them. The blocks below these are in their shadow.
/// Blocks further away, toward the sun, can cast a shadow into what is shown too
fn surface_blocks(
    level: &Level,
    center: Vec2,
    reach: Vec2,
    toward_the_sun: Vec2,
) -> Vec<ShadowCaster> {
    let first = ((center - reach + toward_the_sun.min(Vec2::ZERO)) / TILE_SIZE).floor();
    let last = ((center + reach + toward_the_sun.max(Vec2::ZERO)) / TILE_SIZE).ceil();
    let mut blocks = Vec::new();
    for world_row in first.y as i32..last.y as i32 {
        for column in first.x as i32..last.x as i32 {
            let tile_at = |column: i32, world_row: i32| {
                level.tile(column, level.height() as i32 - 1 - world_row)
            };
            if tile_at(column, world_row) == Tile::Empty {
                continue;
            }
            let at_the_surface = [(0, 1), (-1, 0), (1, 0)]
                .iter()
                .any(|&(dx, dy)| tile_at(column + dx, world_row + dy) == Tile::Empty);
            if at_the_surface {
                let low = Vec2::new(column as f32, world_row as f32) * TILE_SIZE;
                let high = low + TILE_SIZE;
                blocks.push(ShadowCaster {
                    shadow: CastShadow::of_box(
                        (low + high) / 2.0,
                        Vec2::splat(TILE_SIZE / 2.0),
                        toward_the_sun.normalize(),
                    ),
                    not_on: vec![(Vec2::new(low.x, high.y - BLOCK_TOP), high)],
                });
            }
        }
    }
    blocks
}

/// The shadows of the 2D view around a center, as parts of thin rows, so that the edges of
/// the shadows are straight lines. The blocks at the surface and the casters cast shadows
/// away from the sun, and a caster is in its own shadow on its side away from the sun
#[must_use]
pub fn shadow_rows(
    level: &Level,
    casters: &[Caster],
    center: Vec2,
    sun_angle: f32,
) -> Vec<ShadowRow> {
    shadow_rows_with_pillars(level, casters, &[], center, sun_angle)
}

/// The number of slices in which the outline of a character is cut, from top to bottom
const CHARACTER_SLICES: usize = 16;

/// The left and right edges of the outline of a character, per slice from top to bottom,
/// as fractions of its width from its center. The outline of the player, as an nsana looks
/// the same. A slice without a part of the outline is empty
fn character_spans() -> &'static [Option<(f32, f32)>] {
    static SPANS: std::sync::OnceLock<Vec<Option<(f32, f32)>>> = std::sync::OnceLock::new();
    SPANS.get_or_init(|| {
        let segments =
            crate::outline::outline_segments(include_str!("../assets/sprites/player_1.svg"));
        let points = segments
            .iter()
            .flat_map(|segment| [segment.start, segment.end]);
        let low = points.clone().fold(Vec2::INFINITY, Vec2::min);
        let high = points.fold(Vec2::NEG_INFINITY, Vec2::max);
        let size = high - low;
        (0..CHARACTER_SLICES)
            .map(|slice| {
                let top = high.y - slice as f32 * size.y / CHARACTER_SLICES as f32;
                let bottom = top - size.y / CHARACTER_SLICES as f32;
                // The parts of the lines of the outline in the slice
                let xs: Vec<f32> = segments
                    .iter()
                    .flat_map(|segment| {
                        let (start, end) = (segment.start, segment.end);
                        let at = |y: f32| {
                            let fraction = (y - start.y) / (end.y - start.y);
                            start.x + fraction * (end.x - start.x)
                        };
                        let mut xs = vec![];
                        for point in [start, end] {
                            if (bottom..=top).contains(&point.y) {
                                xs.push(point.x);
                            }
                        }
                        for y in [bottom, top] {
                            if (start.y - y) * (end.y - y) < 0.0 {
                                xs.push(at(y));
                            }
                        }
                        xs
                    })
                    .collect();
                let left = xs.iter().copied().fold(f32::INFINITY, f32::min);
                let right = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                let middle = f32::midpoint(low.x, high.x);
                (left <= right).then_some(((left - middle) / size.x, (right - middle) / size.x))
            })
            .collect()
    })
}

/// A character, as slices of its outline, that cast its shadow. The character is given by
/// its center and its half size
#[must_use]
pub fn character_slices(center: Vec2, half_size: Vec2) -> Vec<Caster> {
    let size = 2.0 * half_size;
    let slice_height = size.y / CHARACTER_SLICES as f32;
    character_spans()
        .iter()
        .enumerate()
        .filter_map(|(slice, span)| {
            span.map(|(left, right)| {
                let y = center.y + half_size.y - (slice as f32 + 0.5) * slice_height;
                let x = center.x + f32::midpoint(left, right) * size.x;
                // A bit taller, so that the slices overlap and leave no gaps of light
                let half = Vec2::new((right - left) * size.x / 2.0, slice_height / 2.0 + 0.01);
                (Vec2::new(x, y), half)
            })
        })
        .collect()
}

/// The shadows of the 2D view, as `shadow_rows_with_pillars`, with characters, which cast their
/// shadows by their outlines, see `character_slices`. A character is in its own shadow as a
/// sprite, on its side away from the sun
#[must_use]
pub fn shadow_rows_with_characters(
    level: &Level,
    casters: &[Caster],
    pillars: &[Caster],
    characters: &[Caster],
    center: Vec2,
    sun_angle: f32,
) -> Vec<ShadowRow> {
    shadow_rows_of(level, casters, pillars, characters, center, sun_angle)
}

/// The number of slices in which the pillars of a shrine are cut, from top to bottom
const SHRINE_SLICES: usize = 16;

/// How far the inner edge of the pillars of a shrine is from its center, per slice, as a
/// fraction of its width: the opening between the pillars is as wide as that, at most,
/// so that the pillars block the light as they are drawn
fn shrine_inner_edges() -> &'static [f32] {
    static EDGES: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    EDGES.get_or_init(|| {
        let segments = crate::outline::outline_segments(crate::mobs::MobKind::Shrine.svg());
        // The left side of the opening, at a height, as its distance from the center
        let edge_at = |y: f32| {
            segments
                .iter()
                .filter(|segment| (segment.start.y - y) * (segment.end.y - y) <= 0.0)
                .filter(|segment| (segment.start.y - segment.end.y).abs() > f32::EPSILON)
                .map(|segment| {
                    let fraction = (y - segment.start.y) / (segment.end.y - segment.start.y);
                    segment.start.x + fraction * (segment.end.x - segment.start.x)
                })
                .filter(|&x| x < 0.0 && x > -0.45)
                .fold(f32::MIN, f32::max)
        };
        // The outline is drawn between these heights: above it, the edge of the lip is used
        let highest = 0.47;
        (0..SHRINE_SLICES)
            .map(|slice| {
                let top = 0.5 - slice as f32 / SHRINE_SLICES as f32;
                let bottom = top - 1.0 / SHRINE_SLICES as f32;
                // The most inward edge in the slice, as the pillars block light from there
                [top, f32::midpoint(top, bottom), bottom]
                    .into_iter()
                    .map(|y| -edge_at(y.clamp(-highest, highest)))
                    .fold(f32::MAX, f32::min)
            })
            .collect()
    })
}

/// The pillars of a shrine, that block the sunlight, as boxes: the opening between them
/// lets the light through. The shrine is given by its center and its size
#[must_use]
pub fn shrine_pillars(center: Vec2, size: Vec2) -> Vec<Caster> {
    let slice_height = size.y / SHRINE_SLICES as f32;
    shrine_inner_edges()
        .iter()
        .enumerate()
        .flat_map(|(slice, &edge)| {
            // A bit taller, so that the slices overlap and the pillar does not shade itself
            let half_size = Vec2::new((0.5 - edge) * size.x / 2.0, slice_height / 2.0 + 0.01);
            let y = center.y + size.y / 2.0 - (slice as f32 + 0.5) * slice_height;
            let from_center = (0.5 + edge) * size.x / 2.0;
            [-from_center, from_center]
                .into_iter()
                .map(move |x| (Vec2::new(center.x + x, y), half_size))
        })
        .collect()
}

/// The shadows of the 2D view, as `shadow_rows`, with the pillars of shrines that block the
/// sunlight as they are drawn. The sides of the pillars are in the light
#[must_use]
pub fn shadow_rows_with_pillars(
    level: &Level,
    casters: &[Caster],
    pillars: &[Caster],
    center: Vec2,
    sun_angle: f32,
) -> Vec<ShadowRow> {
    shadow_rows_of(level, casters, pillars, &[], center, sun_angle)
}

/// The shadows of the 2D view: see `shadow_rows_with_pillars` and `shadow_rows_with_characters`
fn shadow_rows_of(
    level: &Level,
    casters: &[Caster],
    pillars: &[Caster],
    characters: &[Caster],
    center: Vec2,
    sun_angle: f32,
) -> Vec<ShadowRow> {
    let direction = sun_direction(sun_angle);
    let reach = SHADOW_REACH * TILE_SIZE;
    // Blocks further away, toward the sun, can cast a shadow into what is shown too
    let toward_the_sun = direction * SHADOW_DISTANCE;
    let boxes: Vec<(Vec2, Vec2)> = casters
        .iter()
        .map(|&(center, half_size)| (center - half_size, center + half_size))
        .collect();
    let overlaps = |a: (Vec2, Vec2), b: (Vec2, Vec2)| a.0.cmplt(b.1).all() && b.0.cmplt(a.1).all();
    let shadow_casters: Vec<ShadowCaster> = surface_blocks(level, center, reach, toward_the_sun)
        .into_iter()
        // The pillars of a shrine are slices, that do not cast a shadow on each other
        .chain(pillars.iter().map(|&(center, half_size)| {
            let own = (center - half_size, center + half_size);
            ShadowCaster {
                shadow: CastShadow::of_box(center, half_size, direction),
                not_on: pillars
                    .iter()
                    .map(|&(center, half_size)| (center - half_size, center + half_size))
                    .filter(|&other| overlaps(own, other))
                    .collect(),
            }
        }))
        // A sprite is in its own shadow on its side away from the sun, and its shadow does
        // not fall on the sprites it overlaps, such as an item it holds
        .chain(
            casters
                .iter()
                .zip(&boxes)
                .map(|(&(center, half_size), &own)| ShadowCaster {
                    shadow: CastShadow::of_box(center, half_size, direction),
                    not_on: boxes
                        .iter()
                        .copied()
                        .filter(|&other| other != own && overlaps(own, other))
                        .collect(),
                }),
        )
        // A character casts its shadow by its outline: the extreme points of the slices
        // of its outline
        .chain(characters.iter().map(|&(center, half_size)| {
            let points: Vec<Vec2> = character_slices(center, half_size)
                .into_iter()
                .flat_map(|(center, half_size)| {
                    [
                        center - half_size,
                        center + half_size,
                        center + Vec2::new(half_size.x, -half_size.y),
                        center + Vec2::new(-half_size.x, half_size.y),
                    ]
                })
                .collect();
            ShadowCaster {
                shadow: CastShadow::of_points(&points, direction),
                not_on: vec![],
            }
        }))
        .collect();
    let bottom = ((center.y - reach.y) / SHADOW_ROW).floor() as i32;
    let top = ((center.y + reach.y) / SHADOW_ROW).ceil() as i32;
    let mut rows = Vec::new();
    for row in bottom..top {
        let y = (row as f32 + 0.5) * SHADOW_ROW;
        let mut parts = Vec::new();
        for caster in shadow_casters.iter().filter(|caster| {
            let (lowest, highest) = caster.shadow.heights();
            y > lowest && y < highest
        }) {
            caster_row(caster, y, &mut parts);
        }
        let parts = parts
            .into_iter()
            .map(|(from, to)| (from.max(center.x - reach.x), to.min(center.x + reach.x)))
            .filter(|(from, to)| to > from)
            .collect();
        rows.extend(
            joined(parts)
                .into_iter()
                .map(|(from, to)| ShadowRow { y, from, to }),
        );
    }
    rows
}

/// Is a point in one of the shadows of the 2D view?
#[must_use]
pub fn is_in_2d_shadow(rows: &[ShadowRow], point: Vec2) -> bool {
    rows.iter().any(|row| {
        (point.y - row.y).abs() <= SHADOW_ROW / 2.0 && point.x >= row.from && point.x <= row.to
    })
}

/// A mesh of the parts of rows that are in shadow
#[must_use]
pub fn rows_mesh(rows: &[ShadowRow]) -> Mesh {
    let half = SHADOW_ROW / 2.0;
    let mut positions = Vec::with_capacity(rows.len() * 4);
    let mut indices = Vec::with_capacity(rows.len() * 6);
    for (index, row) in rows.iter().enumerate() {
        let first = (index * 4) as u32;
        for (x, y) in [
            (row.from, row.y - half),
            (row.to, row.y - half),
            (row.to, row.y + half),
            (row.from, row.y + half),
        ] {
            positions.push([x, y, 0.0]);
        }
        indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
}

/// The sunlight in the 2D view: a faint white light behind everything.
/// Where there is a shadow, it is darker
#[derive(Component)]
pub struct Sunlight;

/// The shadows in the 2D view, drawn over the sprites,
/// so that all sprites are less bright where they are in shadow
#[derive(Component)]
pub struct ShadowOverlay;

/// Shows the light and the shadows in the 2D view
pub struct LightPlugin;

impl Plugin for LightPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_sunlight)
            .add_systems(Update, update_sunlight.run_if(in_state(AppState::Playing)));
    }
}

/// The sunlight and the shadows in the 2D view, which are only shown with the 2D view
fn spawn_sunlight(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let size = 2.0 * SHADOW_REACH * TILE_SIZE;
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Sunlight,
        Visibility::Hidden,
        Mesh2d(meshes.add(Rectangle::new(size.x, size.y))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(sunlight_color()))),
        Transform::from_xyz(0.0, 0.0, SUNLIGHT_Z),
    ));
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        ShadowOverlay,
        Visibility::Hidden,
        Mesh2d(meshes.add(rows_mesh(&[]))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(shadow_color()))),
        Transform::from_xyz(0.0, 0.0, SHADOW_Z),
    ));
}

/// The sunlight around the main character, with the shadows cast by the blocks and by all
/// that has a body: the moving creatures, and the items
fn update_sunlight(
    level: Option<Res<CurrentLevel>>,
    level_number: Option<Res<LevelNumber>>,
    players: Query<&Body, With<Player>>,
    creatures: Query<(&Body, Option<&crate::mobs::Mob>, Has<crate::nsana::Nsana>), Without<Player>>,
    shows_insides: Option<Res<ShowsInsides>>,
    developer_mode: Option<Res<crate::developer::DeveloperMode>>,
    flashbang: Option<Res<crate::flashbang::FlashbangShown>>,
    mut sunlights: Query<(&mut Transform, &mut Visibility), With<Sunlight>>,
    mut overlays: Query<(&Mesh2d, &mut Visibility), (With<ShadowOverlay>, Without<Sunlight>)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (Some(level), Some(main)) = (level, players.iter().next()) else {
        return;
    };
    // Only drawn when the 2D view is shown
    let shown = shows_insides.is_some_and(|shows| shows.0);
    let sun = crate::ardean_view::sun_angle(level_number.map_or(1, |number| number.0), false);
    let is_shrine = |mob: Option<&crate::mobs::Mob>| {
        mob.is_some_and(|mob| mob.0 == crate::mobs::MobKind::Shrine)
    };
    // A shrine blocks the light with its pillars only.
    // The characters, the players and the nsana, cast their shadows by their outlines
    let casters: Vec<Caster> = creatures
        .iter()
        .filter(|&(_, mob, nsana)| !is_shrine(mob) && !nsana)
        .map(|(body, _, _)| (body.position, body.size / 2.0))
        .collect();
    let characters: Vec<Caster> = players
        .iter()
        .map(|body| (body.position, body.size / 2.0))
        .chain(
            creatures
                .iter()
                .filter(|&(_, _, nsana)| nsana)
                .map(|(body, _, _)| (body.position, body.size / 2.0)),
        )
        .collect();
    let pillars: Vec<Caster> = creatures
        .iter()
        .filter(|&(_, mob, _)| is_shrine(mob))
        .flat_map(|(body, _, _)| shrine_pillars(body.position, body.size))
        .collect();
    // A flashbang shows no light nor shadows: its background stays perfectly dark
    let flashbang = flashbang.is_some_and(|shown| shown.0);
    let visible = if shown && !flashbang {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for (mut transform, mut visibility) in &mut sunlights {
        *visibility = visible;
        transform.translation.x = main.position.x;
        // Below the level is ground, where the sun does not shine
        transform.translation.y = main.position.y.max(SHADOW_REACH.y * TILE_SIZE);
    }
    // The shadows are only shown in developer mode
    let shadows_shown = shown && !flashbang && developer_mode.is_some_and(|mode| mode.0);
    for (_, mut visibility) in &mut overlays {
        *visibility = if shadows_shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if !shadows_shown {
        return;
    }
    let rows = shadow_rows_with_characters(
        &level.0,
        &casters,
        &pillars,
        &characters,
        main.position,
        sun,
    );
    for (mesh, _) in &overlays {
        meshes.insert(&mesh.0, rows_mesh(&rows)).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ardean_view::{NOTHING_COLOR, sun_angle, view_colors, view_colors_in_light};
    use std::fmt::Write;

    /// A level of 40x40 empty tiles, with a floor at its bottom row
    fn level_with_a_floor() -> Level {
        let mut level = Level::new(40, 40);
        for column in 0..40 {
            level.set_tile(column, 39, Tile::Ground);
        }
        level
    }

    /// The top of the floor, at a column
    fn on_the_floor(column: f32) -> Vec2 {
        Vec2::new(column * TILE_SIZE, TILE_SIZE + 0.25)
    }

    /// Tests R27.1: The sun shines on the 2D world of the game, and things cast shadows
    #[test]
    fn the_sun_shines_and_things_cast_shadows() {
        let mut level = level_with_a_floor();
        // With the sun high above, the floor is in the light
        let noon = sun_angle(5, false);
        assert!(!is_in_shadow(&level, &[], on_the_floor(20.5), noon));
        // A block above the floor casts a shadow on it
        level.set_tile(20, 30, Tile::Ground);
        assert!(is_in_shadow(&level, &[], on_the_floor(20.5), noon));
        assert!(!is_in_shadow(&level, &[], on_the_floor(25.5), noon));
        // In the morning, the sun is in the east: the shadow is at the west of the block
        let morning = sun_angle(1, false);
        let shadow: Vec<usize> = (0..40)
            .filter(|&column| is_in_shadow(&level, &[], on_the_floor(column as f32 + 0.5), morning))
            .collect();
        assert_ne!(shadow.len(), 0);
        assert!(shadow.iter().all(|&column| column < 20), "{shadow:?}");
    }

    /// Tests R27.16: In the 2D view, the light is white where the sun shines, not yellow or brown
    #[test]
    fn sunlight_is_white() {
        let light = sunlight_color().to_srgba();
        for channel in [light.red, light.green, light.blue] {
            assert!((channel - 1.0).abs() < 0.001, "{light:?}");
        }
        assert!(light.alpha > 0.0);
    }

    /// Tests R27.4: There is a minimum brightness, as if light is scattered by the sky, so that
    /// what is in shadow stays visible
    #[test]
    fn what_is_in_shadow_stays_visible() {
        let white = in_shadow(Color::WHITE).to_srgba();
        assert!((white.red - SHADOW_BRIGHTNESS).abs() < 0.001);
        assert!(white.red >= 0.4);
        assert!(sunlight_color().alpha() > 0.0);
        // Being in shadow twice does not make it darker: a point is in shadow or not
        let mut level = level_with_a_floor();
        level.set_tile(20, 30, Tile::Ground);
        level.set_tile(20, 25, Tile::Ground);
        let rows = shadow_rows(
            &level,
            &[],
            Vec2::new(20.5, 5.0) * TILE_SIZE,
            sun_angle(5, false),
        );
        assert_ne!(rows.len(), 0);
        for (a, b) in rows.iter().zip(rows.iter().skip(1)) {
            if (a.y - b.y).abs() < 0.001 {
                assert!(a.to < b.from, "{a:?} {b:?}");
            }
        }
    }

    /// Tests R27.5: In the Ardean View, what is in shadow is shown less bright
    #[test]
    fn the_ardean_view_shows_what_is_in_shadow_less_bright() {
        let mut level = level_with_a_floor();
        let origin = Vec2::new(20.5 * TILE_SIZE, 3.5 * TILE_SIZE);
        let noon = sun_angle(5, false);
        let lit = view_colors_in_light(&level, &[], &[], origin, SIGHT_DISTANCE, noon);
        // The floor, right below, is in the light
        let below = 270;
        assert_eq!(
            lit[below],
            view_colors(&level, &[], origin, SIGHT_DISTANCE)[below]
        );
        // A block above casts a shadow on the floor below
        level.set_tile(20, 30, Tile::Ground);
        let shaded = view_colors_in_light(&level, &[], &[], origin, SIGHT_DISTANCE, noon);
        assert_eq!(shaded[below], in_shadow(lit[below]));
        assert_ne!(shaded[below], NOTHING_COLOR);
    }

    /// Tests R27.6: In the 2D view, the shadows are shown, when in [developer mode](#20-developer-mode)
    #[test]
    fn the_2d_view_shows_the_shadows() {
        use crate::test_utils::*;
        // Only in developer mode
        let overlay_shown = |developer_mode: bool| {
            let mut app = test_app();
            go_to(&mut app, AppState::Playing);
            app.insert_resource(crate::developer::DeveloperMode(developer_mode));
            app.insert_resource(crate::developer::TwoDView(true));
            app.update();
            app.update();
            let mut overlays = app
                .world_mut()
                .query_filtered::<&Visibility, With<ShadowOverlay>>();
            *overlays.single(app.world()).unwrap() != Visibility::Hidden
        };
        assert!(overlay_shown(true));
        assert!(!overlay_shown(false));
        // The shadows are seen in the faint sunlight of the sky: the shadow of a block, and
        // the sky next to it
        let mut level = level_with_a_floor();
        level.set_tile(20, 30, Tile::Ground);
        let center = Vec2::new(20.5, 5.0) * TILE_SIZE;
        let rows = shadow_rows(&level, &[], center, sun_angle(5, false));
        assert!(is_in_2d_shadow(&rows, Vec2::new(20.5, 5.0) * TILE_SIZE));
        assert!(!is_in_2d_shadow(&rows, Vec2::new(25.5, 5.0) * TILE_SIZE));
        assert!(sunlight_color().alpha() > 0.0);
        // In the game, the sunlight is only shown with the 2D view
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        app.insert_resource(crate::developer::TwoDView(false));
        app.update();
        app.update();
        let mut shown = app
            .world_mut()
            .query_filtered::<&Visibility, With<Sunlight>>();
        assert_eq!(*shown.single(app.world()).unwrap(), Visibility::Hidden);
        app.insert_resource(crate::developer::TwoDView(true));
        app.update();
        app.update();
        let mut sunlights = app
            .world_mut()
            .query_filtered::<&Visibility, With<Sunlight>>();
        assert_ne!(*sunlights.single(app.world()).unwrap(), Visibility::Hidden);
    }

    /// Tests R27.7: Both the blocks and the moving creatures (the player, the enemies and the
    /// mobs) cast shadows, in the Ardean View and in the 2D view
    #[test]
    fn blocks_and_creatures_cast_shadows() {
        let level = level_with_a_floor();
        let noon = sun_angle(5, false);
        let creature: Caster = (
            Vec2::new(20.5, 5.0) * TILE_SIZE,
            Vec2::splat(TILE_SIZE / 2.0),
        );
        // In the 2D view
        assert!(is_in_shadow(&level, &[creature], on_the_floor(20.5), noon));
        let center = Vec2::new(20.5, 5.0) * TILE_SIZE;
        let below = Vec2::new(20.5, 3.0) * TILE_SIZE;
        assert!(!is_in_2d_shadow(
            &shadow_rows(&level, &[], center, noon),
            below
        ));
        assert!(is_in_2d_shadow(
            &shadow_rows(&level, &[creature], center, noon),
            below
        ));
        // In the Ardean View
        let origin = Vec2::new(20.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        let lit = view_colors_in_light(&level, &[], &[], origin, SIGHT_DISTANCE, noon);
        let shaded = view_colors_in_light(&level, &[], &[creature], origin, SIGHT_DISTANCE, noon);
        assert_eq!(shaded[270], in_shadow(lit[270]));
    }

    /// Tests R27.9: In the 2D view, what is in shadow darkens all sprites, as the shadow is
    /// drawn over them
    #[test]
    fn the_2d_view_shows_sprites_in_shadow_less_bright() {
        use crate::test_utils::*;
        // The shadow is in front of the sprites, and leaves the minimum brightness
        // The players are drawn at a depth of 2
        let player_depth = 2.0;
        assert!(SHADOW_Z.total_cmp(&player_depth).is_gt());
        assert!(
            SHADOW_Z
                .total_cmp(&crate::ardean_view::ARDEAN_VIEW_Z)
                .is_lt()
        );
        // What is left of white, shown on the screen, is the minimum brightness
        let left = Color::linear_rgb(1.0 - shadow_color().alpha(), 0.0, 0.0);
        assert!((left.to_srgba().red - SHADOW_BRIGHTNESS).abs() < 0.001);
        // A sprite in a tile, such as a plant enemy in its hole, can be in shadow too
        let mut level = Level::new(40, 40);
        for column in 0..40 {
            level.set_tile(column, 39, Tile::Ground);
        }
        level.set_tile(20, 30, Tile::Ground);
        let in_the_floor = Vec2::new(20.25, 0.75) * TILE_SIZE;
        let center = Vec2::new(20.5, 5.0) * TILE_SIZE;
        let rows = shadow_rows(&level, &[], center, crate::ardean_view::sun_angle(5, false));
        assert!(is_in_2d_shadow(&rows, in_the_floor));
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        app.insert_resource(crate::developer::TwoDView(true));
        app.update();
        app.update();
        let mut overlays = app
            .world_mut()
            .query_filtered::<(&Mesh2d, &Visibility), With<ShadowOverlay>>();
        let (mesh, visibility) = overlays.single(app.world()).unwrap();
        assert_ne!(*visibility, Visibility::Hidden);
        let vertices = app
            .world()
            .resource::<Assets<Mesh>>()
            .get(&mesh.0)
            .unwrap()
            .count_vertices();
        assert!(vertices > 0);
    }

    /// Which of the points on top of a floor at the bottom of a level, one per pixel, are in
    /// shadow in the 2D view, as their numbers
    fn shaded_floor(casters: &[Caster], sun: f32) -> Vec<i32> {
        let level = level_with_a_floor();
        let center = Vec2::new(20.0, 3.0) * TILE_SIZE;
        let rows = shadow_rows(&level, casters, center, sun);
        (0..40 * TILE_SIZE as i32)
            .filter(|&x| is_in_2d_shadow(&rows, Vec2::new(x as f32 + 0.5, TILE_SIZE - 0.1)))
            .collect()
    }

    /// Tests R27.10: Something is in the light of the sun when nothing is between it and the sun,
    /// else it is in shadow. The surface of the ground is lit as a whole: what is on top of a
    /// block is in the light or in shadow as the point just above it
    /// Tests R27.11: The ground is bright in the light and dark in the shadow, never dashed: on
    /// flat ground, a shadow is one dark part, and the ground at both sides of it is bright
    #[test]
    fn the_ground_is_lit_as_a_whole() {
        for sun in [
            sun_angle(1, false),
            sun_angle(5, false),
            sun_angle(9, false),
        ] {
            // Nothing casts a shadow: the whole surface of the ground is in the light
            assert_eq!(shaded_floor(&[], sun), Vec::<i32>::new(), "{sun}");
            // A player casts one shadow, with bright ground at both sides
            let player: Caster = (Vec2::new(20.5, 2.0) * TILE_SIZE, Vec2::new(8.0, 16.0));
            let shadow = shaded_floor(&[player], sun);
            assert_ne!(shadow.len(), 0);
            let first = shadow[0];
            let expected: Vec<i32> = (first..first + shadow.len() as i32).collect();
            assert_eq!(shadow, expected, "{sun}");
        }
    }

    /// Tests R27.12: As in [simple shadow casting in 2D](https://www.playchilla.com/simple-shadow-casting-in-2d),
    /// something casts a shadow behind the line between its two extreme points, as seen from the
    /// sun: between the sunbeams through these points, away from the sun. A sprite is lit in
    /// front of that line, on its top and its side toward the sun, and is in its own shadow
    /// behind it, in the Ardean View and in the 2D view, from
    /// [#150](https://github.com/richelbilderbeek/punl/issues/150)
    #[test]
    fn a_sprite_is_in_its_own_shadow_behind_the_line_between_its_extreme_points() {
        let level = Level::new(40, 40);
        let plant: Caster = (Vec2::new(20.5, 20.0) * TILE_SIZE, Vec2::new(8.0, 16.0));
        let left = plant.0 + Vec2::new(-4.0, 0.0);
        let right = plant.0 + Vec2::new(4.0, 0.0);
        // In the morning, the sun is in the east: the left side is in shadow
        let morning = sun_angle(1, false);
        assert!(is_in_shadow(&level, &[plant], left, morning));
        assert!(!is_in_shadow(&level, &[plant], right, morning));
        // In the evening, the sun is in the west: the right side is in shadow
        let evening = sun_angle(9, false);
        assert!(!is_in_shadow(&level, &[plant], left, evening));
        assert!(is_in_shadow(&level, &[plant], right, evening));
        // In the 2D view
        let rows = shadow_rows(&level, &[plant], plant.0, morning);
        assert!(is_in_2d_shadow(&rows, left));
        assert!(!is_in_2d_shadow(&rows, right));
        // The extreme points, as seen from the morning sun, are its top-left and bottom-right
        // corners: the shadow is behind the line between these, away from the sun
        let shadow = CastShadow::of_box(plant.0, plant.1, sun_direction(morning));
        assert_eq!(shadow.corners[0], plant.0 + Vec2::new(8.0, -16.0));
        assert_eq!(shadow.corners[1], plant.0 + Vec2::new(-8.0, 16.0));
        // Below the plant, away from the sun, is its shadow, and above it is light
        assert!(shadow.contains(plant.0 + Vec2::new(-20.0, -20.0)));
        assert!(!shadow.contains(plant.0 + Vec2::new(20.0, 20.0)));
        // Something without points casts no shadow
        assert!(!CastShadow::of_points(&[], sun_direction(morning)).contains(Vec2::ONE));
    }

    /// Tests R27.15: A character with the sun high in the east is lit on its top and its east
    /// side, and is dark on its west side, from
    /// [#150](https://github.com/richelbilderbeek/punl/issues/150)
    #[test]
    fn a_character_is_lit_on_its_top_and_its_side_toward_the_sun() {
        let level = Level::new(40, 40);
        // In level 3, the sun is high in the east
        let sun = sun_angle(3, false);
        let character: Caster = (Vec2::new(20.5, 20.0) * TILE_SIZE, Vec2::new(6.4, 16.0));
        let rows = shadow_rows(&level, &[character], character.0, sun);
        let top = character.0 + Vec2::new(0.0, 15.0);
        let east = character.0 + Vec2::new(5.5, 0.0);
        let west = character.0 + Vec2::new(-5.5, 0.0);
        for (point, dark) in [(top, false), (east, false), (west, true)] {
            assert_eq!(
                is_in_shadow(&level, &[character], point, sun),
                dark,
                "{point}"
            );
            assert_eq!(is_in_2d_shadow(&rows, point), dark, "{point}");
        }
    }

    /// Tests R27.17: In the 2D view, a character, such as the player or an nsana, casts its
    /// shadow by its outline, not by the box around it: next to its head, where the box is
    /// empty, no shadow is cast, so its shadow on the ground is shorter, from
    /// [#150](https://github.com/richelbilderbeek/punl/issues/150)
    #[test]
    fn a_character_casts_its_shadow_by_its_outline() {
        let level = level_with_a_floor();
        let size = crate::game::PLAYER_SIZE;
        let character: Caster = (
            Vec2::new(20.5 * TILE_SIZE, TILE_SIZE + size.y / 2.0),
            size / 2.0,
        );
        let sun = sun_angle(3, false);
        // Where the shadow on the ground starts, just above the ground, at the west
        let ground = TILE_SIZE + 0.5;
        let start = |rows: &[ShadowRow]| {
            rows.iter()
                .filter(|row| (row.y - ground).abs() < SHADOW_ROW)
                .map(|row| row.from)
                .fold(f32::INFINITY, f32::min)
        };
        let by_box = start(&shadow_rows(&level, &[character], character.0, sun));
        let by_outline = start(&shadow_rows_with_characters(
            &level,
            &[],
            &[],
            &[character],
            character.0,
            sun,
        ));
        assert!(by_outline > by_box + 1.0, "{by_outline} {by_box}");
        // The shadow still starts west of the feet of the character
        assert!(by_outline < character.0.x - size.x / 2.0);
        // Next to its head, where its box is empty, it is lit
        let next_to_its_head = character.0 + Vec2::new(-size.x / 2.0 + 0.5, size.y / 2.0 - 1.0);
        let rows = shadow_rows_with_characters(&level, &[], &[], &[character], character.0, sun);
        assert!(!is_in_2d_shadow(&rows, next_to_its_head));
    }

    /// Tests R27.14: The pillars of a shrine block the sunlight, and the opening between them
    /// lets it through: with the sun above it, the bottom of the opening is lit, and the inside
    /// of the pillars, below their lips, is in shadow. The lighting is drawn in an image
    #[test]
    fn the_opening_of_a_shrine_lets_the_light_through() {
        let level = level_with_a_floor();
        let size = Vec2::splat(3.0 * TILE_SIZE);
        let shrine = Vec2::new(20.5 * TILE_SIZE, TILE_SIZE + size.y / 2.0);
        let noon = sun_angle(5, false);
        let pillars = shrine_pillars(shrine, size);
        let rows = shadow_rows_with_pillars(&level, &[], &pillars, shrine, noon);
        // A point of the sprite, in pixels from its left top, as in the SVG
        let at = |x: f32, y: f32| shrine + Vec2::new(x - 24.0, 24.0 - y);
        // The bottom of the opening is lit, between the lips
        for x in [20.0, 24.0, 28.0] {
            assert!(!is_in_2d_shadow(&rows, at(x, 42.0)), "{x}");
        }
        // The opening is lit below the opening at the top
        assert!(!is_in_2d_shadow(&rows, at(24.0, 10.0)));
        // The inside of the pillars, below their lips, is in shadow
        for (x, y) in [(10.0, 20.0), (38.0, 20.0), (8.0, 14.0), (40.0, 14.0)] {
            assert!(is_in_2d_shadow(&rows, at(x, y)), "{x} {y}");
        }
        // The top of the pillars is in the light
        for x in [3.0, 8.0, 40.0, 45.0] {
            assert!(!is_in_2d_shadow(&rows, at(x, 0.5)), "{x}");
        }
        // Without the opening, the whole shrine would shade it
        let solid = shadow_rows(&level, &[(shrine, size / 2.0)], shrine, noon);
        assert!(is_in_2d_shadow(&solid, at(24.0, 42.0)));
        // The image
        let mut svg = String::new();
        let scale = 6.0;
        let (width, height) = (size.x * scale, size.y * scale);
        let _ = writeln!(
            svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">"
        );
        let _ = writeln!(
            svg,
            "<rect width=\"{width}\" height=\"{height}\" fill=\"#ffffff\"/>"
        );
        for row in &rows {
            let (x1, x2) = (
                (row.from - (shrine.x - size.x / 2.0)).max(0.0) * scale,
                (row.to - (shrine.x - size.x / 2.0)).min(size.x) * scale,
            );
            let y = (shrine.y + size.y / 2.0 - row.y - SHADOW_ROW / 2.0) * scale;
            if x2 > x1 && y >= 0.0 && y < height {
                let _ = writeln!(
                    svg,
                    "<rect x=\"{x1:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#737373\"/>",
                    x2 - x1,
                    SHADOW_ROW * scale
                );
            }
        }
        for segment in crate::outline::outline_segments(crate::mobs::MobKind::Shrine.svg()) {
            let to = |point: Vec2| ((point.x + 0.5) * width, (0.5 - point.y) * height);
            let (start, end) = (to(segment.start), to(segment.end));
            let _ = writeln!(
                svg,
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#000000\" stroke-width=\"3\"/>",
                start.0, start.1, end.0, end.1
            );
        }
        // The rays of the sun, that fall through the opening at the top
        for x in [13.0, 35.0] {
            let _ = writeln!(
                svg,
                "<line x1=\"{0}\" y1=\"0\" x2=\"{0}\" y2=\"{height}\" stroke=\"#e6b800\" stroke-width=\"3\" stroke-dasharray=\"12 8\"/>",
                x * scale
            );
        }
        svg.push_str("</svg>");
        std::fs::write("docs/images/lighting/shrine_lighting.svg", svg).unwrap();
    }

    /// Tests R27.13: In the 2D view, the edges of the shadows are straight lines, not blocky
    #[test]
    fn the_edges_of_the_shadows_are_straight_lines() {
        // One block high in the sky, in the morning: its shadow goes down to the west
        let mut level = Level::new(40, 40);
        level.set_tile(20, 10, Tile::Ground);
        let block = Vec2::new(20.5, 29.5) * TILE_SIZE;
        let center = block - Vec2::new(4.0, 4.0) * TILE_SIZE;
        let sun = sun_angle(1, false);
        let rows = shadow_rows(&level, &[], center, sun);
        // Below the block, the shadow of each row starts further to the west,
        // along a straight line with the slope of the rays of the sun
        let below: Vec<&ShadowRow> = rows
            .iter()
            .filter(|row| row.y < block.y - TILE_SIZE && row.y > block.y - 4.0 * TILE_SIZE)
            .collect();
        assert!(below.len() > 50);
        let slope = sun_direction(sun).x / sun_direction(sun).y;
        for (a, b) in below.iter().zip(below.iter().skip(1)) {
            let expected = (b.y - a.y) * slope;
            assert!(((b.from - a.from) - expected).abs() < 0.01, "{a:?} {b:?}");
        }
    }

    /// Tests R27.8: With the light effects, a frame still takes less than the maximum time of a
    /// frame, 16.7 milliseconds (see R23.6.4)
    #[test]
    fn the_light_effects_are_fast_enough() {
        let level = crate::level::Level::load(crate::level::level_path(9)).unwrap();
        let center = Vec2::new(100.0, 5.0) * TILE_SIZE;
        let casters: Vec<Caster> = (0..20)
            .map(|index| {
                (
                    Vec2::new(90.0 + index as f32, 5.0) * TILE_SIZE,
                    Vec2::splat(8.0),
                )
            })
            .collect();
        let sun = sun_angle(9, false);
        // The fastest of a few runs, spread over a few seconds, so that other tests that run at
        // the same time, on the same computer, do not make it seem slower
        let milliseconds = (0..30)
            .map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(100));
                let start = std::time::Instant::now();
                let _ = view_colors_in_light(&level, &[], &casters, center, SIGHT_DISTANCE, sun);
                let _ = shadow_rows(&level, &casters, center, sun);
                start.elapsed().as_secs_f32() * 1000.0
            })
            .fold(f32::INFINITY, f32::min);
        // Measured without optimizations, the game itself is faster
        assert!(milliseconds < 16.7, "{milliseconds} ms");
    }

    /// Tests R27.18: In the 2D view, the sun does not shine below the level, where a deep
    /// house can be
    #[test]
    fn the_sun_does_not_shine_below_the_level() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.insert_resource(CurrentLevel(Level::new(10, 15)));
        world.insert_resource(Assets::<Mesh>::default());
        world.spawn((
            Player { on_ground: true },
            Body::new(Vec2::new(80.0, 16.0), Vec2::new(16.0, 32.0)),
        ));
        let sunlight = world
            .spawn((Sunlight, Transform::default(), Visibility::Hidden))
            .id();
        world.run_system_once(update_sunlight).unwrap();
        let center = world.get::<Transform>(sunlight).unwrap().translation.y;
        assert!(center - SHADOW_REACH.y * TILE_SIZE >= 0.0);
    }

    /// Tests R27.19: Whenever a flashbang is used, the shadows are not shown, from
    /// [#160](https://github.com/richelbilderbeek/punl/issues/160)
    #[test]
    fn a_flashbang_shows_no_shadows() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.insert_resource(CurrentLevel(Level::new(10, 15)));
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(ShowsInsides(true));
        world.insert_resource(crate::developer::DeveloperMode(true));
        world.spawn((
            Player { on_ground: true },
            Body::new(Vec2::new(80.0, 16.0), Vec2::new(16.0, 32.0)),
        ));
        let sunlight = world
            .spawn((Sunlight, Transform::default(), Visibility::Hidden))
            .id();
        let mesh = world.resource_mut::<Assets<Mesh>>().add(rows_mesh(&[]));
        let overlay = world
            .spawn((ShadowOverlay, Mesh2d(mesh), Visibility::Hidden))
            .id();
        // Without a flashbang, the light and the shadows are shown
        world.run_system_once(update_sunlight).unwrap();
        assert_eq!(
            world.get::<Visibility>(sunlight),
            Some(&Visibility::Inherited)
        );
        assert_eq!(
            world.get::<Visibility>(overlay),
            Some(&Visibility::Inherited)
        );
        // With a flashbang, neither is
        world.insert_resource(crate::flashbang::FlashbangShown(true));
        world.run_system_once(update_sunlight).unwrap();
        assert_eq!(world.get::<Visibility>(sunlight), Some(&Visibility::Hidden));
        assert_eq!(world.get::<Visibility>(overlay), Some(&Visibility::Hidden));
    }
}
