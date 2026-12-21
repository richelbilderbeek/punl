//! The Ardean View: how the character perceives the world.
//! It is inspired by the book 'The Planiverse' by A. K. Dewdney,
//! in which two-dimensional beings see their world in one dimension.
//!
//! The Ardean View is a circle around the character, as big as fits on the screen.
//! At each angle, the circle shows the color of the outline of the first block
//! that the character sees in that direction. The character cannot look behind anything.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/screenshots/2026-12-21_screens/ardean_view.png" alt="The Ardean View" width="384">

use crate::MainCamera;
use crate::app_state::AppState;
use crate::game::{
    CurrentLevel, ExtraLife, FireFlower, MagicMushroom, Player, Star, VIEW_HEIGHT, WalkEnemy,
};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::Body;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// The number of segments of the circle: one per degree
pub const SEGMENTS: usize = 360;
/// The thickness of the circle, in pixels on the screen
pub const THICKNESS_PIXELS: f32 = 20.0;
/// The height of the window, in pixels, as set in `main.rs`
pub const WINDOW_HEIGHT_PIXELS: f32 = 720.0;
/// The color of a segment in a direction in which the character sees nothing
pub const NOTHING_COLOR: Color = Color::srgb(0.15, 0.15, 0.15);
/// How far the character can see, in pixels, whatever the zoom: 10 blocks
pub const SIGHT_DISTANCE: f32 = 10.0 * TILE_SIZE;
/// The Ardean View is drawn over everything else
pub const ARDEAN_VIEW_Z: f32 = 10.0;

/// The tileset, from which the colors of the tiles are read
const TILESET_SVG: &str = include_str!("../assets/levels/tileset.svg");

/// The side of a tile that is seen: its horizontal or its vertical outline
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Horizontal,
    Vertical,
}

/// Something the Ardean View sees, besides tiles
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thing {
    WalkEnemy,
    MagicMushroom,
    Star,
    FireFlower,
    /// What a solid player shoots
    FireBall,
    ExtraLife,
    PlantEnemy,
    Enemy(crate::enemies::EnemyKind),
    /// An enemy that hides in its shell, or slides as a shell
    Shell(crate::enemies::EnemyKind),
    Thrown(crate::enemies::Thrown),
}

/// The shells of enemies that hide in their shell
const SHELL_ENEMY_SHELL_SVG: &str = include_str!("../assets/sprites/shell_enemy_shell.svg");
const BEETLE_ENEMY_SHELL_SVG: &str = include_str!("../assets/sprites/beetle_enemy_shell.svg");

/// The image of an enemy or item, of which the Ardean View sees the outline, if it is one
fn outline_svg(thing: Thing) -> Option<&'static str> {
    match thing {
        Thing::PlantEnemy | Thing::Enemy(crate::enemies::EnemyKind::FireBar) => None,
        _ => Some(thing_svg(thing)),
    }
}

/// The outlines of the enemies, read from their images only once
static OUTLINES: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<usize, &'static [crate::outline::Segment]>>,
> = std::sync::LazyLock::new(Default::default);

/// The lines of the outline of an enemy, as the Ardean View sees these.
/// Plants and fire bars are seen as boxes instead
///
/// # Panics
///
/// When another thread panicked while reading the outlines
pub fn thing_outline(thing: Thing) -> Option<&'static [crate::outline::Segment]> {
    let svg = outline_svg(thing)?;
    let mut outlines = OUTLINES.lock().unwrap();
    Some(
        *outlines
            .entry(svg.as_ptr() as usize)
            .or_insert_with(|| Box::leak(crate::outline::outline_segments(svg).into_boxed_slice())),
    )
}

/// The color of the outline of a side of a thing, as in its image.
/// For an enemy, its flattest line is its horizontal side, its steepest line its vertical side
#[must_use]
pub fn thing_color(thing: Thing, side: Side) -> Option<Color> {
    // Plants and fire bars are seen as boxes, but are drawn as outlines too
    let segments = crate::outline::outline_segments(thing_svg(thing));
    let steepness = |segment: &&crate::outline::Segment| segment.steepness();
    let segment = match side {
        Side::Horizontal => segments
            .iter()
            .min_by(|a, b| steepness(a).total_cmp(&steepness(b))),
        Side::Vertical => segments
            .iter()
            .max_by(|a, b| steepness(a).total_cmp(&steepness(b))),
    };
    segment.map(|segment| segment.color)
}

/// The image of a thing
fn thing_svg(thing: Thing) -> &'static str {
    match thing {
        Thing::WalkEnemy => WALK_ENEMY_SVG,
        Thing::MagicMushroom => MAGIC_MUSHROOM_SVG,
        Thing::Star => STAR_SVG,
        Thing::FireFlower => FIRE_FLOWER_SVG,
        Thing::FireBall => FIRE_BALL_SVG,
        Thing::ExtraLife => EXTRA_LIFE_SVG,
        Thing::PlantEnemy => PLANT_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Shell) => SHELL_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Beetle) => BEETLE_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::FlyingShell) => FLYING_SHELL_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Spike) => SPIKE_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Fish) => FISH_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Squid) => SQUID_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Bullet) => BULLET_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::LavaBall) => LAVA_BALL_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::FireBar) => FIRE_BAR_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Hammer) => HAMMER_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Cloud) => CLOUD_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Boss) => BOSS_ENEMY_SVG,
        Thing::Thrown(crate::enemies::Thrown::Hammer) => HAMMER_SVG,
        Thing::Thrown(crate::enemies::Thrown::BossFire) => BOSS_FIRE_SVG,
        Thing::Shell(crate::enemies::EnemyKind::Beetle) => BEETLE_ENEMY_SHELL_SVG,
        Thing::Shell(_) => SHELL_ENEMY_SHELL_SVG,
    }
}

/// Marks the Ardean View
#[derive(Component)]
pub struct ArdeanView;

pub struct ArdeanViewPlugin;

impl Plugin for ArdeanViewPlugin {
    fn build(&self, app: &mut App) {
        for state in crate::game::SCENES {
            app.add_systems(OnEnter(state), spawn_ardean_view(state));
        }
        app.add_systems(
            PostUpdate,
            update_ardean_view
                .run_if(crate::game::in_a_scene)
                .run_if(resource_exists::<CurrentLevel>),
        );
    }
}

/// The `walk_enemy`, from which the colors of enemies are read
const WALK_ENEMY_SVG: &str = include_str!("../assets/sprites/walk_enemy.svg");

/// The Magic Mushroom item, from which the color of Magic Mushrooms is read
const MAGIC_MUSHROOM_SVG: &str = include_str!("../assets/sprites/magic_mushroom.svg");

/// The walking enemies, from which their colors are read
const SHELL_ENEMY_SVG: &str = include_str!("../assets/sprites/shell_enemy.svg");
const BEETLE_ENEMY_SVG: &str = include_str!("../assets/sprites/beetle_enemy.svg");
const FLYING_SHELL_ENEMY_SVG: &str = include_str!("../assets/sprites/flying_shell_enemy.svg");
const SPIKE_ENEMY_SVG: &str = include_str!("../assets/sprites/spike_enemy.svg");
const FISH_ENEMY_SVG: &str = include_str!("../assets/sprites/fish_enemy.svg");
const SQUID_ENEMY_SVG: &str = include_str!("../assets/sprites/squid_enemy.svg");
const BULLET_ENEMY_SVG: &str = include_str!("../assets/sprites/bullet_enemy.svg");
const LAVA_BALL_ENEMY_SVG: &str = include_str!("../assets/sprites/lava_ball_enemy.svg");
const FIRE_BAR_ENEMY_SVG: &str = include_str!("../assets/sprites/fire_bar_enemy.svg");
const HAMMER_ENEMY_SVG: &str = include_str!("../assets/sprites/hammer_enemy.svg");
const CLOUD_ENEMY_SVG: &str = include_str!("../assets/sprites/cloud_enemy.svg");
const BOSS_ENEMY_SVG: &str = include_str!("../assets/sprites/boss_enemy.svg");
const HAMMER_SVG: &str = include_str!("../assets/sprites/hammer.svg");
const BOSS_FIRE_SVG: &str = include_str!("../assets/sprites/boss_fire.svg");

/// The `plant_enemy`, from which the colors of plants are read
const PLANT_ENEMY_SVG: &str = include_str!("../assets/sprites/plant_enemy.svg");

/// The extra life item, from which the colors of extra lives are read
const EXTRA_LIFE_SVG: &str = include_str!("../assets/sprites/extra_life.svg");

/// The fire flower item, from which the colors of fire flowers are read
const FIRE_FLOWER_SVG: &str = include_str!("../assets/sprites/fire_flower.svg");
const FIRE_BALL_SVG: &str = include_str!("../assets/sprites/fire_ball.svg");

/// The star item, from which the colors of stars are read
const STAR_SVG: &str = include_str!("../assets/sprites/star.svg");

/// The color of a side of an outline, from the SVG group that draws it.
/// The vertical outline has the color of the group, the horizontal outline its own color.
/// A group without a horizontal outline has the same color on all sides
fn outline_color(group: &str, side: Side) -> Option<Color> {
    let horizontal = group.split(r#"class="horizontal" stroke=""#).nth(1);
    let source = if side == Side::Horizontal {
        horizontal.unwrap_or(group)
    } else {
        group
    };
    let hex = source
        .split("stroke=\"")
        .nth(usize::from(source == group))?
        .split('"')
        .next()?;
    Srgba::hex(hex).ok().map(Color::from)
}

/// The color of the outline of a side of a tile, as in the tileset
#[must_use]
pub fn tile_color(tile: Tile, side: Side) -> Option<Color> {
    let index = tile.atlas_index()?;
    let group = TILESET_SVG
        .split("<g ")
        .nth(index + 1)?
        .split("</g>")
        .next()?;
    outline_color(group, side)
}

/// The first tile that is not empty, seen from an origin in a direction,
/// within a distance. All positions are in world coordinates.
/// This walks from tile to tile along the line of sight,
/// so nothing behind the first tile can be seen
#[must_use]
pub fn first_tile_seen(
    level: &Level,
    origin: Vec2,
    direction: Vec2,
    max_distance: f32,
) -> Option<(Tile, Side)> {
    tile_hit(level, origin, direction, max_distance).map(|(tile, side, _)| (tile, side))
}

/// The first tile that is not empty, seen from an origin in a direction,
/// with the side seen and the distance to it
#[must_use]
pub fn tile_hit(
    level: &Level,
    origin: Vec2,
    direction: Vec2,
    max_distance: f32,
) -> Option<(Tile, Side, f32)> {
    let direction = direction.normalize();
    let mut column = (origin.x / TILE_SIZE).floor() as i32;
    let mut world_row = (origin.y / TILE_SIZE).floor() as i32;
    let step_column = if direction.x > 0.0 { 1 } else { -1 };
    let step_row = if direction.y > 0.0 { 1 } else { -1 };
    // The distances along the line of sight to the next tile border, and between tile borders
    let next_border = |position: f32, cell: i32, step: i32, speed: f32| {
        let border = (cell + i32::from(step > 0)) as f32 * TILE_SIZE;
        if speed == 0.0 {
            f32::INFINITY
        } else {
            (border - position) / speed
        }
    };
    let mut distance_x = next_border(origin.x, column, step_column, direction.x);
    let mut distance_y = next_border(origin.y, world_row, step_row, direction.y);
    let delta_x = if direction.x == 0.0 {
        f32::INFINITY
    } else {
        TILE_SIZE / direction.x.abs()
    };
    let delta_y = if direction.y == 0.0 {
        f32::INFINITY
    } else {
        TILE_SIZE / direction.y.abs()
    };
    loop {
        let distance = distance_x.min(distance_y);
        if distance > max_distance {
            return None;
        }
        // Crossing a vertical tile border means seeing a vertical outline
        let side = if distance_x < distance_y {
            column += step_column;
            distance_x += delta_x;
            Side::Vertical
        } else {
            world_row += step_row;
            distance_y += delta_y;
            Side::Horizontal
        };
        let tile = level.tile(column, level.height() as i32 - 1 - world_row);
        if tile != Tile::Empty {
            return Some((tile, side, distance));
        }
    }
}

/// Where a line of sight enters a box, and which side of the box it sees.
/// Nothing is seen when looking away from the box, or from inside it
#[must_use]
pub fn box_hit(
    origin: Vec2,
    direction: Vec2,
    center: Vec2,
    half_size: Vec2,
) -> Option<(f32, Side)> {
    let inverse = direction.normalize().recip();
    let first = (center - half_size - origin) * inverse;
    let second = (center + half_size - origin) * inverse;
    let near = first.min(second);
    let far = first.max(second);
    let enter = near.x.max(near.y);
    let exit = far.x.min(far.y);
    if enter > exit || enter < 0.0 {
        return None;
    }
    let side = if near.x > near.y {
        Side::Vertical
    } else {
        Side::Horizontal
    };
    Some((enter, side))
}

/// The color of the first thing seen: a tile, an enemy or an item.
/// The things are given by their centers, and are the size of a tile
#[must_use]
pub fn color_seen(
    level: &Level,
    things: &[(Vec2, Thing)],
    origin: Vec2,
    direction: Vec2,
    max_distance: f32,
) -> Option<Color> {
    let tile = tile_hit(level, origin, direction, max_distance)
        .map(|(tile, side, distance)| (distance, tile_color(tile, side)));
    let thing = things
        .iter()
        .filter_map(|&(center, thing)| match thing_outline(thing) {
            Some(segments) => {
                crate::outline::outline_hit(segments, origin, direction, center, TILE_SIZE)
                    .map(|(distance, color)| (distance, Some(color)))
            }
            None => box_hit(origin, direction, center, Vec2::splat(TILE_SIZE / 2.0))
                .map(|(distance, side)| (distance, thing_color(thing, side))),
        })
        .filter(|&(distance, _)| distance <= max_distance)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    [tile, thing]
        .into_iter()
        .flatten()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .and_then(|(_, color)| color)
}

/// The colors of the segments of the Ardean View, counter-clockwise, starting at the right
#[must_use]
pub fn view_colors(
    level: &Level,
    things: &[(Vec2, Thing)],
    origin: Vec2,
    max_distance: f32,
) -> Vec<Color> {
    (0..SEGMENTS)
        .map(|segment| {
            let angle = (segment as f32 + 0.5) / SEGMENTS as f32 * std::f32::consts::TAU;
            let direction = Vec2::from_angle(angle);
            color_seen(level, things, origin, direction, max_distance).unwrap_or(NOTHING_COLOR)
        })
        .collect()
}

/// The inner and outer radius of the Ardean View, in world units, at a camera zoom.
/// The circle is as big as fits on the screen, and is 10 pixels thick
#[must_use]
pub fn view_radii(zoom: f32) -> (f32, f32) {
    let visible_height = VIEW_HEIGHT * zoom;
    let thickness = THICKNESS_PIXELS * visible_height / WINDOW_HEIGHT_PIXELS;
    let outer = visible_height / 2.0;
    (outer - thickness, outer)
}

/// The inner and outer radius of the Ardean View of a small or big player:
/// the view of a big player is twice as thick, so one can see the player is big
#[must_use]
pub fn view_radii_of(zoom: f32, big: bool) -> (f32, f32) {
    let (inner, outer) = view_radii(zoom);
    if big {
        (outer - 2.0 * (outer - inner), outer)
    } else {
        (inner, outer)
    }
}

/// A ring of colored segments, centered at the origin
#[must_use]
pub fn ring_mesh(colors: &[Color], inner_radius: f32, outer_radius: f32) -> Mesh {
    let mut positions = Vec::new();
    let mut vertex_colors = Vec::new();
    let mut indices = Vec::new();
    for (segment, color) in colors.iter().enumerate() {
        let start = segment as f32 / colors.len() as f32 * std::f32::consts::TAU;
        let end = (segment + 1) as f32 / colors.len() as f32 * std::f32::consts::TAU;
        let first = positions.len() as u32;
        for (angle, radius) in [
            (start, inner_radius),
            (start, outer_radius),
            (end, outer_radius),
            (end, inner_radius),
        ] {
            let point = Vec2::from_angle(angle) * radius;
            positions.push([point.x, point.y, 0.0]);
            vertex_colors.push(color.to_linear().to_f32_array());
        }
        indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vertex_colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// The Ardean View of a screen that shows a level
fn spawn_ardean_view(
    state: AppState,
) -> impl FnMut(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<ColorMaterial>>) {
    move |mut commands, mut meshes, mut materials| {
        commands.spawn((
            DespawnOnExit(state),
            ArdeanView,
            Mesh2d(meshes.add(ring_mesh(&[], 0.0, 0.0))),
            MeshMaterial2d(materials.add(ColorMaterial::default())),
            Transform::from_xyz(0.0, 0.0, ARDEAN_VIEW_Z),
        ));
    }
}

/// The camera zoom: the size of what is shown, where 1.0 is the normal size
#[must_use]
pub fn camera_zoom(projection: &Projection) -> f32 {
    match projection {
        Projection::Orthographic(orthographic) => orthographic.scale,
        _ => 1.0,
    }
}

/// Look around from where the character is, and show what it sees
fn update_ardean_view(
    level: Res<CurrentLevel>,
    players: Query<&Body, With<Player>>,
    walk_enemies: Query<&Body, (With<WalkEnemy>, Without<Player>)>,
    magic_mushrooms: Query<&Body, (With<MagicMushroom>, Without<Player>)>,
    stars: Query<&Body, (With<Star>, Without<Player>)>,
    fire_flowers: Query<&Body, (With<FireFlower>, Without<Player>)>,
    fire_balls: Query<&Body, (With<crate::game::FireBall>, Without<Player>)>,
    extra_lives: Query<&Body, (With<ExtraLife>, Without<Player>)>,
    plants: Query<(&Body, &crate::plant_enemy::PlantEnemy), Without<Player>>,
    enemies: Query<(&Body, &crate::enemies::Enemy), Without<Player>>,
    thrown: Query<(&Body, &crate::enemies::Thrown), Without<Player>>,
    cameras: Query<&Projection, With<MainCamera>>,
    mut views: Query<(&Mesh2d, &mut Transform), With<ArdeanView>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for projection in &cameras {
        for player in &players {
            let big = player.size.y > crate::level::TILE_SIZE;
            let (inner, outer) = view_radii_of(camera_zoom(projection), big);
            let things: Vec<(Vec2, Thing)> = walk_enemies
                .iter()
                .map(|enemy| (enemy.position, Thing::WalkEnemy))
                .chain(
                    magic_mushrooms
                        .iter()
                        .map(|magic_mushroom| (magic_mushroom.position, Thing::MagicMushroom)),
                )
                .chain(stars.iter().map(|star| (star.position, Thing::Star)))
                .chain(
                    fire_flowers
                        .iter()
                        .map(|flower| (flower.position, Thing::FireFlower)),
                )
                .chain(
                    fire_balls
                        .iter()
                        .map(|ball| (ball.position, Thing::FireBall)),
                )
                .chain(
                    extra_lives
                        .iter()
                        .map(|extra_life| (extra_life.position, Thing::ExtraLife)),
                )
                .chain(plants.iter().filter_map(|(body, plant)| {
                    plant
                        .exposed(body.position.x)
                        .map(|exposed| (exposed.position, Thing::PlantEnemy))
                }))
                .chain(enemies.iter().flat_map(|(body, enemy)| {
                    enemy
                        .parts(body)
                        .into_iter()
                        .map(|part| {
                            let thing = if matches!(
                                enemy.state,
                                crate::enemies::EnemyState::InShell
                                    | crate::enemies::EnemyState::Sliding
                            ) {
                                Thing::Shell(enemy.kind)
                            } else {
                                Thing::Enemy(enemy.kind)
                            };
                            (part.position, thing)
                        })
                        .collect::<Vec<_>>()
                }))
                .chain(
                    thrown
                        .iter()
                        .map(|(body, thrown)| (body.position, Thing::Thrown(*thrown))),
                )
                .collect();
            let colors = view_colors(&level.0, &things, player.position, SIGHT_DISTANCE);
            for (mesh, mut transform) in &mut views {
                transform.translation.x = player.position.x;
                transform.translation.y = player.position.y;
                meshes
                    .insert(&mesh.0, ring_mesh(&colors, inner, outer))
                    .unwrap();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::LevelPath;
    use crate::test_utils::*;

    /// An empty level of 10x10 tiles
    fn empty_level() -> Level {
        Level::new(10, 10)
    }

    fn center_of(column: usize, row: usize) -> Vec2 {
        crate::physics::tile_center(&empty_level(), column, row)
    }

    #[test]
    fn tiles_have_the_colors_of_the_tileset() {
        let ground = Color::from(Srgba::hex("#c06020").unwrap());
        let light_ground = Color::from(Srgba::hex("#d6986e").unwrap());
        assert_eq!(tile_color(Tile::Ground, Side::Vertical), Some(ground));
        assert_eq!(
            tile_color(Tile::Ground, Side::Horizontal),
            Some(light_ground)
        );
        // A tile without horizontal lines shows its vertical color from every side
        let pipe = Color::from(Srgba::hex("#00a800").unwrap());
        assert_eq!(tile_color(Tile::PipeLeft, Side::Horizontal), Some(pipe));
        assert_eq!(tile_color(Tile::Empty, Side::Vertical), None);
    }

    #[test]
    fn sees_the_first_tile_in_each_direction() {
        let mut level = empty_level();
        level.set_tile(8, 5, Tile::Brick);
        level.set_tile(1, 5, Tile::Ground);
        level.set_tile(4, 1, Tile::Question);
        level.set_tile(4, 8, Tile::HardBlock);
        let origin = center_of(4, 5);
        assert_eq!(
            first_tile_seen(&level, origin, Vec2::X, 1000.0),
            Some((Tile::Brick, Side::Vertical))
        );
        assert_eq!(
            first_tile_seen(&level, origin, Vec2::NEG_X, 1000.0),
            Some((Tile::Ground, Side::Vertical))
        );
        assert_eq!(
            first_tile_seen(&level, origin, Vec2::Y, 1000.0),
            Some((Tile::Question, Side::Horizontal))
        );
        assert_eq!(
            first_tile_seen(&level, origin, Vec2::NEG_Y, 1000.0),
            Some((Tile::HardBlock, Side::Horizontal))
        );
    }

    /// Tests R8.4: At each angle, the circle shows the color of the outline of the first block
    #[test]
    fn cannot_look_behind_anything() {
        let mut level = empty_level();
        level.set_tile(6, 5, Tile::Brick);
        level.set_tile(8, 5, Tile::Question);
        assert_eq!(
            first_tile_seen(&level, center_of(4, 5), Vec2::X, 1000.0),
            Some((Tile::Brick, Side::Vertical))
        );
    }

    #[test]
    fn sees_along_a_diagonal() {
        let mut level = empty_level();
        level.set_tile(6, 3, Tile::PipeLeft);
        let direction = Vec2::new(1.0, 1.0);
        assert_eq!(
            first_tile_seen(&level, center_of(4, 5), direction, 1000.0).map(|(tile, _)| tile),
            Some(Tile::PipeLeft)
        );
    }

    #[test]
    fn sees_nothing_far_away_or_in_empty_space() {
        let mut level = empty_level();
        level.set_tile(9, 5, Tile::Brick);
        assert_eq!(
            first_tile_seen(&level, center_of(4, 5), Vec2::X, 50.0),
            None
        );
        assert_eq!(
            first_tile_seen(&level, center_of(4, 5), Vec2::Y, 1000.0),
            None
        );
    }

    #[test]
    fn view_has_a_color_per_degree() {
        let mut level = empty_level();
        for column in 0..10 {
            level.set_tile(column, 9, Tile::Ground);
        }
        let colors = view_colors(&level, &[], center_of(4, 5), 1000.0);
        assert_eq!(colors.len(), 360);
        // Looking down, the character sees the ground; looking up, nothing
        assert_eq!(
            colors[270],
            tile_color(Tile::Ground, Side::Horizontal).unwrap()
        );
        assert_eq!(colors[90], NOTHING_COLOR);
    }

    /// Tests R8.3: The Ardean View is a circle around the character, as big as fits on the screen,
    #[test]
    fn view_fits_on_the_screen_and_is_20_pixels_thick() {
        assert_eq!(THICKNESS_PIXELS, 20.0);
        let (inner, outer) = view_radii(1.0);
        assert_eq!(outer, VIEW_HEIGHT / 2.0);
        assert!(((outer - inner) * WINDOW_HEIGHT_PIXELS / VIEW_HEIGHT - 20.0).abs() < 0.001);
        let (zoomed_inner, zoomed_outer) = view_radii(2.0);
        assert_eq!(zoomed_outer, 2.0 * outer);
        assert!((zoomed_outer - zoomed_inner - 2.0 * (outer - inner)).abs() < 0.001);
    }

    /// Tests R8.10: The circle is 20 pixels thick. In the Ardean View, it is visible whether
    #[test]
    fn the_view_of_a_big_player_is_twice_as_thick() {
        let (inner, outer) = view_radii(1.0);
        let (big_inner, big_outer) = view_radii_of(1.0, true);
        assert_eq!(big_outer, outer);
        assert!((big_outer - big_inner - 2.0 * (outer - inner)).abs() < 0.001);
        assert_eq!(view_radii_of(1.0, false), (inner, outer));
    }

    #[test]
    fn ring_has_a_colored_quad_per_segment() {
        let colors = [Color::WHITE, Color::BLACK, Color::WHITE];
        let mesh = ring_mesh(&colors, 1.0, 2.0);
        assert_eq!(mesh.count_vertices(), 12);
        assert_eq!(mesh.indices().unwrap().len(), 18);
    }

    #[test]
    fn camera_zoom_is_read_from_the_projection() {
        assert_eq!(
            camera_zoom(&Projection::Orthographic(
                OrthographicProjection::default_2d()
            )),
            1.0
        );
        assert_eq!(
            camera_zoom(&Projection::Perspective(PerspectiveProjection::default())),
            1.0
        );
    }

    fn play_level_1() -> App {
        let mut app = test_app();
        app.insert_resource(LevelPath::default());
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    /// Tests R8.1: The twist of the game is the Ardean View, which shows the 1D view that a 2D character has of the world
    #[test]
    fn ardean_view_is_around_the_player_and_over_everything() {
        let mut app = play_level_1();
        assert_eq!(count::<ArdeanView>(&mut app), 1);
        let player = *app
            .world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, With<ArdeanView>>();
        let transform = query.single(app.world()).unwrap();
        assert_eq!(transform.translation.truncate(), player.position);
        assert_eq!(transform.translation.z, ARDEAN_VIEW_Z);
    }

    /// Tests R8.8: The Ardean View updates when the character moves
    #[test]
    fn ardean_view_updates_when_the_player_moves() {
        let mut app = play_level_1();
        let handle = app
            .world_mut()
            .query_filtered::<&Mesh2d, With<ArdeanView>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        let colors_before = app
            .world()
            .resource::<Assets<Mesh>>()
            .get(&handle)
            .unwrap()
            .attribute(Mesh::ATTRIBUTE_COLOR)
            .unwrap()
            .len();
        assert_eq!(colors_before, 4 * SEGMENTS);
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..20 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowRight);
        let player = *app
            .world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, With<ArdeanView>>();
        assert_eq!(
            query.single(app.world()).unwrap().translation.x,
            player.position.x
        );
    }

    /// Tests R8.5: The Ardean View shows the lighter color when it sees a horizontal outline,
    #[test]
    fn sees_a_box_and_its_side() {
        let half = Vec2::splat(8.0);
        let center = Vec2::new(50.0, 0.0);
        assert_eq!(
            box_hit(Vec2::ZERO, Vec2::X, center, half),
            Some((42.0, Side::Vertical))
        );
        let above = Vec2::new(0.0, 50.0);
        assert_eq!(
            box_hit(Vec2::ZERO, Vec2::Y, above, half),
            Some((42.0, Side::Horizontal))
        );
        // Looking away from the box, or past it
        assert_eq!(box_hit(Vec2::ZERO, Vec2::NEG_X, center, half), None);
        assert_eq!(box_hit(Vec2::ZERO, Vec2::Y, center, half), None);
    }

    /// Tests R8.7: The Ardean View sees enemies and items too, with the same rules as tiles
    #[test]
    fn sees_enemies_before_tiles_behind_them() {
        let mut level = empty_level();
        level.set_tile(8, 5, Tile::Brick);
        let origin = center_of(4, 5);
        let enemy = center_of(6, 5);
        let seen = color_seen(
            &level,
            &[(enemy, Thing::WalkEnemy)],
            origin,
            Vec2::X,
            1000.0,
        )
        .unwrap();
        assert!(outline_colors(Thing::WalkEnemy).contains(&seen));
        // Without the enemy, the brick is seen
        assert_eq!(
            color_seen(&level, &[], origin, Vec2::X, 1000.0),
            tile_color(Tile::Brick, Side::Vertical)
        );
        // An enemy behind a tile cannot be seen
        let behind = center_of(9, 5);
        assert_eq!(
            color_seen(
                &level,
                &[(behind, Thing::WalkEnemy)],
                origin,
                Vec2::X,
                1000.0
            ),
            tile_color(Tile::Brick, Side::Vertical)
        );
    }

    /// The colors of the lines of the outline of a thing
    fn outline_colors(thing: Thing) -> Vec<Color> {
        thing_outline(thing)
            .unwrap()
            .iter()
            .map(|segment| segment.color)
            .collect()
    }

    /// Tests R8.6: The Ardean View sees the outlines of enemies as they are drawn, at any angle
    #[test]
    fn the_ardean_view_sees_the_outlines_of_enemies_at_any_angle() {
        let level = empty_level();
        let origin = center_of(2, 5);
        let enemy = center_of(6, 5);
        for thing in [
            Thing::WalkEnemy,
            Thing::Enemy(crate::enemies::EnemyKind::Shell),
            Thing::Enemy(crate::enemies::EnemyKind::Boss),
            Thing::Shell(crate::enemies::EnemyKind::Beetle),
            Thing::Shell(crate::enemies::EnemyKind::Shell),
            Thing::Thrown(crate::enemies::Thrown::Hammer),
        ] {
            let mut seen = Vec::new();
            for step in -20..=20 {
                let direction = (enemy + Vec2::new(0.0, step as f32 * 0.4)) - origin;
                if let Some(color) =
                    color_seen(&level, &[(enemy, thing)], origin, direction, 1000.0)
                {
                    assert!(outline_colors(thing).contains(&color), "{thing:?}");
                    if !seen.contains(&color) {
                        seen.push(color);
                    }
                }
            }
            // Slanted lines are seen in colors between the lighter and the darker color
            assert!(seen.len() >= 3, "{thing:?}");
        }
    }

    #[test]
    fn the_ardean_view_does_not_see_an_enemy_where_its_outline_is_not() {
        // The top corners of the walk_enemy are outside of its outline
        let level = empty_level();
        let enemy = center_of(6, 5);
        let origin = enemy + Vec2::new(-40.0, 7.5);
        assert_eq!(
            color_seen(
                &level,
                &[(enemy, Thing::WalkEnemy)],
                origin,
                Vec2::X,
                1000.0
            ),
            None
        );
    }

    #[test]
    fn a_line_of_an_enemy_outline_is_darker_when_steeper() {
        for thing in [
            Thing::WalkEnemy,
            Thing::Enemy(crate::enemies::EnemyKind::Fish),
        ] {
            let vertical = thing_color(thing, Side::Vertical).unwrap();
            let horizontal = thing_color(thing, Side::Horizontal).unwrap();
            let steepest = thing_outline(thing)
                .unwrap()
                .iter()
                .max_by(|a, b| a.steepness().total_cmp(&b.steepness()))
                .unwrap()
                .color;
            assert_eq!(vertical, steepest);
            assert_ne!(vertical, horizontal);
        }
        // Plants and fire bars are seen as boxes
        assert!(thing_outline(Thing::Enemy(crate::enemies::EnemyKind::FireBar)).is_none());
        assert!(thing_outline(Thing::PlantEnemy).is_none());
    }

    #[test]
    fn enemies_are_darker_vertically() {
        let vertical = thing_color(Thing::WalkEnemy, Side::Vertical)
            .unwrap()
            .to_srgba();
        let horizontal = thing_color(Thing::WalkEnemy, Side::Horizontal)
            .unwrap()
            .to_srgba();
        assert!(
            vertical.red + vertical.green + vertical.blue
                < horizontal.red + horizontal.green + horizontal.blue
        );
    }

    /// Tests R8.9: Whatever the zoom, the character sees 10 blocks far in all directions in the Ardean View
    #[test]
    fn character_sees_10_blocks_far() {
        assert_eq!(SIGHT_DISTANCE, 10.0 * TILE_SIZE);
        let mut level = Level::new(30, 3);
        let origin = crate::physics::tile_center(&level, 0, 1);
        // A block whose near side is 10 blocks away can be seen, one further cannot
        level.set_tile(10, 1, Tile::Brick);
        let colors = view_colors(&level, &[], origin, SIGHT_DISTANCE);
        assert_ne!(colors[0], NOTHING_COLOR);
        level.set_tile(10, 1, Tile::Empty);
        level.set_tile(12, 1, Tile::Brick);
        let colors = view_colors(&level, &[], origin, SIGHT_DISTANCE);
        assert_eq!(colors[0], NOTHING_COLOR);
    }

    #[test]
    fn sees_magic_mushrooms_in_red() {
        let level = empty_level();
        let magic_mushroom = center_of(6, 5);
        let seen = color_seen(
            &level,
            &[(magic_mushroom, Thing::MagicMushroom)],
            center_of(4, 5),
            Vec2::X,
            1000.0,
        )
        .unwrap();
        assert!(outline_colors(Thing::MagicMushroom).contains(&seen));
        let red = seen.to_srgba();
        assert!(red.red > red.green && red.red > red.blue);
    }

    #[test]
    fn the_ardean_view_sees_the_outlines_of_items_at_any_angle() {
        for thing in [
            Thing::MagicMushroom,
            Thing::Star,
            Thing::FireFlower,
            Thing::ExtraLife,
        ] {
            assert!(thing_outline(thing).is_some(), "{thing:?}");
        }
    }

    #[test]
    fn ardean_view_sees_magic_mushrooms_while_playing() {
        let mut app = play_level_1();
        let player = *app
            .world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap();
        let assets = app.world().resource::<crate::assets::GameAssets>().clone();
        crate::game::spawn_magic_mushroom(
            &mut app.world_mut().commands(),
            &assets,
            player.position + Vec2::new(0.0, 3.0 * TILE_SIZE),
        );
        app.world_mut().flush();
        app.update();
        let handle = app
            .world_mut()
            .query_filtered::<&Mesh2d, With<ArdeanView>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        let mesh = app.world().resource::<Assets<Mesh>>().get(&handle).unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) =
            mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("The Ardean View has vertex colors");
        };
        // Looking straight up, the character sees the Magic Mushroom
        let red = thing_color(Thing::MagicMushroom, Side::Horizontal)
            .unwrap()
            .to_linear()
            .to_f32_array();
        assert_eq!(colors[4 * 90], red);
    }

    #[test]
    fn sees_the_nearest_of_two_things() {
        let level = empty_level();
        let near = (center_of(6, 5), Thing::MagicMushroom);
        let far = (center_of(8, 5), Thing::WalkEnemy);
        let seen = color_seen(&level, &[far, near], center_of(4, 5), Vec2::X, 1000.0).unwrap();
        assert!(outline_colors(Thing::MagicMushroom).contains(&seen));
    }

    #[test]
    fn sees_stars_in_their_colors() {
        let white = thing_color(Thing::Star, Side::Horizontal)
            .unwrap()
            .to_srgba();
        assert!(white.green > 0.85 && white.blue > 0.85);
        let light_red = thing_color(Thing::Star, Side::Vertical).unwrap().to_srgba();
        assert_eq!(light_red.red, 1.0);
    }

    #[test]
    fn sees_fire_flowers_in_their_colors() {
        let yellow = thing_color(Thing::FireFlower, Side::Horizontal)
            .unwrap()
            .to_srgba();
        assert!(yellow.red == 1.0 && yellow.green > 0.6 && yellow.blue < 0.2);
        let red = thing_color(Thing::FireFlower, Side::Vertical)
            .unwrap()
            .to_srgba();
        assert!(red.red == 1.0 && red.green < 0.4);
        // Fire balls are in fire colors too: from yellow to orange
        let orange = thing_color(Thing::FireBall, Side::Vertical)
            .unwrap()
            .to_srgba();
        assert!(orange.red == 1.0 && orange.green < 0.8 && orange.blue < 0.2);
    }

    #[test]
    fn sees_walking_enemies_in_their_colors() {
        let mut colors = std::collections::HashSet::new();
        for kind in crate::enemies::EnemyKind::ALL {
            let vertical = thing_color(Thing::Enemy(kind), Side::Vertical).unwrap();
            let horizontal = thing_color(Thing::Enemy(kind), Side::Horizontal).unwrap();
            assert_ne!(vertical, horizontal);
            colors.insert(format!("{vertical:?}"));
        }
        assert_eq!(colors.len(), crate::enemies::EnemyKind::ALL.len());
        for thrown in [
            crate::enemies::Thrown::Hammer,
            crate::enemies::Thrown::BossFire,
        ] {
            assert!(thing_color(Thing::Thrown(thrown), Side::Vertical).is_some());
        }
    }

    #[test]
    fn sees_plants_in_their_colors() {
        let vertical = thing_color(Thing::PlantEnemy, Side::Vertical).unwrap();
        let horizontal = thing_color(Thing::PlantEnemy, Side::Horizontal).unwrap();
        assert_ne!(vertical, horizontal);
    }

    #[test]
    fn sees_extra_lives_in_greens() {
        for side in [Side::Horizontal, Side::Vertical] {
            let color = thing_color(Thing::ExtraLife, side).unwrap().to_srgba();
            assert!(color.green > color.red && color.green > color.blue);
        }
    }

    #[test]
    fn power_up_and_star_blocks_look_like_question_blocks() {
        for tile in [Tile::PowerUpBlock, Tile::StarBlock, Tile::ExtraLifeBlock] {
            for side in [Side::Horizontal, Side::Vertical] {
                let color = tile_color(tile, side).unwrap().to_srgba();
                let question = tile_color(Tile::Question, side).unwrap().to_srgba();
                assert!((color.red - question.red).abs() < 0.05);
                assert!((color.green - question.green).abs() < 0.05);
                assert!((color.blue - question.blue).abs() < 0.05);
            }
        }
    }
}
