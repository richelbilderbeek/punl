//! Movement and collision of bodies in a level.
//!
//! World coordinates are in pixels, with the origin at the bottom-left
//! corner of the level and the y axis pointing up.

use crate::level::{Level, TILE_SIZE};
use bevy::prelude::{Component, Vec2};

/// Gravity, in pixels per second squared
pub const GRAVITY: f32 = -900.0;
/// Highest falling speed, in pixels per second
pub const MAX_FALL_SPEED: f32 = -400.0;
/// Walking speed of the player, in pixels per second
pub const WALK_SPEED: f32 = 90.0;
/// Upwards speed at the start of a jump, in pixels per second
pub const JUMP_SPEED: f32 = 370.0;
/// Upwards speed after stomping an enemy, in pixels per second
pub const BOUNCE_SPEED: f32 = 200.0;
/// The horizontal speed of a star, in pixels per second
pub const STAR_SPEED: f32 = 80.0;
/// The vertical speed of a star when it jumps, in pixels per second
pub const STAR_JUMP_SPEED: f32 = 300.0;
/// Walking speed of a `walk_enemy`, in pixels per second
pub const WALK_ENEMY_SPEED: f32 = 30.0;

/// Something that moves and collides with the level
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Body {
    /// The center of the body
    pub position: Vec2,
    pub velocity: Vec2,
    pub size: Vec2,
}

impl Body {
    #[must_use]
    pub fn new(position: Vec2, size: Vec2) -> Self {
        Body {
            position,
            velocity: Vec2::ZERO,
            size,
        }
    }

    /// Does this body overlap with another body?
    #[must_use]
    pub fn overlaps(&self, other: &Body) -> bool {
        let distance = (self.position - other.position).abs();
        let reach = (self.size + other.size) / 2.0;
        distance.x < reach.x && distance.y < reach.y
    }
}

/// What happened during a step
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StepResult {
    /// The body stands on something solid
    pub on_ground: bool,
    /// The body walked into a wall
    pub hit_wall: bool,
    /// The column and row of the tile the body bumped its head against
    pub bumped: Option<(i32, i32)>,
}

/// The position of the center of a tile, in world coordinates
#[must_use]
pub fn tile_center(level: &Level, column: usize, row: usize) -> Vec2 {
    Vec2::new(
        (column as f32 + 0.5) * TILE_SIZE,
        ((level.height() - 1 - row) as f32 + 0.5) * TILE_SIZE,
    )
}

/// Is the tile at a column and a world row (counted from the bottom) solid?
/// Outside of the level there is nothing.
fn is_solid(level: &Level, column: i32, world_row: i32) -> bool {
    let row = level.height() as i32 - 1 - world_row;
    level.tile(column, row).is_solid()
}

/// The columns and world rows of the solid tiles that overlap with a body
pub(crate) fn solid_tiles_touched(level: &Level, position: Vec2, size: Vec2) -> Vec<(i32, i32)> {
    let half = size / 2.0;
    let first_column = ((position.x - half.x) / TILE_SIZE).floor() as i32;
    let last_column = ((position.x + half.x - 0.001) / TILE_SIZE).floor() as i32;
    let first_row = ((position.y - half.y) / TILE_SIZE).floor() as i32;
    let last_row = ((position.y + half.y - 0.001) / TILE_SIZE).floor() as i32;
    (first_row..=last_row)
        .flat_map(|row| (first_column..=last_column).map(move |column| (column, row)))
        .filter(|&(column, row)| is_solid(level, column, row))
        .collect()
}

/// Does a body overlap with a solid tile?
#[must_use]
pub fn touches_solid(level: &Level, body: &Body) -> bool {
    !solid_tiles_touched(level, body.position, body.size).is_empty()
}

/// How fast a body sinks into quicksand, in pixels per second
pub const QUICKSAND_SINK_SPEED: f32 = 12.0;

/// The tile at a point
#[must_use]
pub fn tile_at(level: &Level, x: f32, y: f32) -> crate::level::Tile {
    tile_below(level, x, y + 0.5)
}

/// Is a body in quicksand: does it stand on quicksand, or is its bottom under its surface?
#[must_use]
pub fn in_quicksand(level: &Level, body: &Body) -> bool {
    let bottom = body.position.y - body.size.y / 2.0;
    [bottom - 0.5, bottom + 1.0]
        .iter()
        .any(|&y| tile_at(level, body.position.x, y) == crate::level::Tile::Quicksand)
}

/// Is the head of a body under the surface of quicksand?
#[must_use]
pub fn head_under_quicksand(level: &Level, body: &Body) -> bool {
    let top = body.position.y + body.size.y / 2.0;
    tile_at(level, body.position.x, top - 1.0) == crate::level::Tile::Quicksand
}

/// Move a body as `step` does, but in quicksand it sinks slowly and cannot jump out of it
pub fn step_in_quicksand(body: &mut Body, level: &Level, delta_seconds: f32) -> StepResult {
    let before = body.position.y;
    let mut result = step(body, level, delta_seconds);
    if in_quicksand(level, body) {
        // Sinking slowly: never faster, and never up
        let deepest = before - QUICKSAND_SINK_SPEED * delta_seconds;
        body.position.y = body.position.y.clamp(deepest, before);
        body.velocity.y = -QUICKSAND_SINK_SPEED;
        result.on_ground = false;
    }
    result
}

/// Let gravity work on a body and move it, stopping at solid tiles
///
/// # Panics
///
/// Never: a body that touches tiles touches at least one
pub fn step(body: &mut Body, level: &Level, delta_seconds: f32) -> StepResult {
    let mut result = StepResult::default();
    let half = body.size / 2.0;
    body.velocity.y = (body.velocity.y + GRAVITY * delta_seconds).max(MAX_FALL_SPEED);

    body.position.x += body.velocity.x * delta_seconds;
    let touched = solid_tiles_touched(level, body.position, body.size);
    if !touched.is_empty() {
        let columns = touched.iter().map(|&(column, _)| column);
        if body.velocity.x > 0.0 {
            body.position.x = columns.min().unwrap() as f32 * TILE_SIZE - half.x;
        } else {
            body.position.x = (columns.max().unwrap() + 1) as f32 * TILE_SIZE + half.x;
        }
        body.velocity.x = 0.0;
        result.hit_wall = true;
    }

    body.position.y += body.velocity.y * delta_seconds;
    let touched = solid_tiles_touched(level, body.position, body.size);
    if !touched.is_empty() {
        if body.velocity.y < 0.0 {
            let top = touched.iter().map(|&(_, row)| row).max().unwrap();
            body.position.y = (top + 1) as f32 * TILE_SIZE + half.y;
            result.on_ground = true;
        } else {
            let bottom = touched.iter().map(|&(_, row)| row).min().unwrap();
            body.position.y = bottom as f32 * TILE_SIZE - half.y;
            let column = (body.position.x / TILE_SIZE).floor() as i32;
            result.bumped = Some((column, level.height() as i32 - 1 - bottom));
        }
        body.velocity.y = 0.0;
    }
    result
}

/// Does a body stand on a tile of a kind?
/// The tile is the one below the middle of the body
#[must_use]
pub fn stands_on(level: &Level, body: &Body, kind: crate::level::Tile) -> bool {
    let column = (body.position.x / TILE_SIZE).floor() as i32;
    let world_row = ((body.position.y - body.size.y / 2.0 - 0.5) / TILE_SIZE).floor() as i32;
    level.tile(column, level.height() as i32 - 1 - world_row) == kind
}

/// The buttons the player presses: each is pressed or not
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub down: bool,
}

/// Change the velocity of the player according to the controls
pub fn apply_controls(velocity: &mut Vec2, controls: Controls, on_ground: bool) {
    // The player cannot run: it always walks at the same speed
    let speed = WALK_SPEED;
    velocity.x = match (controls.left, controls.right) {
        (true, false) => -speed,
        (false, true) => speed,
        _ => 0.0,
    };
    if controls.jump && on_ground {
        velocity.y = JUMP_SPEED;
    }
}

/// The result of a player touching an enemy
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Contact {
    /// The player and the enemy do not touch
    None,
    /// The player jumps on the enemy
    Stomp,
    /// The enemy hurts the player
    Hurt,
}

/// What happens when a player and an enemy meet
#[must_use]
pub fn contact(player: &Body, enemy: &Body) -> Contact {
    if !player.overlaps(enemy) {
        Contact::None
    } else if player.velocity.y < 0.0 && player.position.y - player.size.y / 2.0 > enemy.position.y
    {
        Contact::Stomp
    } else {
        Contact::Hurt
    }
}

/// The player bounces off an enemy, so that the two do not overlap:
/// the player is moved out along the direction in which they overlap the least,
/// and stops moving towards the enemy. Returns the direction in which the player moved away
/// horizontally (-1.0 to the left, 1.0 to the right), or 0.0 when moved vertically or not at all
pub fn bounce_off(player: &mut Body, enemy: &Body) -> f32 {
    if !player.overlaps(enemy) {
        return 0.0;
    }
    let reach = (player.size + enemy.size) / 2.0;
    let distance = player.position - enemy.position;
    let overlap = reach - distance.abs();
    if overlap.x <= overlap.y {
        let away = if distance.x < 0.0 { -1.0 } else { 1.0 };
        player.position.x = enemy.position.x + away * (reach.x + 0.01);
        player.velocity.x = away * player.velocity.x.abs();
        away
    } else {
        let away = if distance.y < 0.0 { -1.0 } else { 1.0 };
        player.position.y = enemy.position.y + away * (reach.y + 0.01);
        player.velocity.y = away * player.velocity.y.abs();
        0.0
    }
}

/// Move a walking enemy: it turns around when it walks into a wall.
/// A wind, positive when it blows eastwards, makes it faster in that direction
pub fn walk_step(
    body: &mut Body,
    direction: &mut f32,
    level: &Level,
    delta_seconds: f32,
    wind: f32,
) {
    let before = *body;
    let front = |body: &Body, direction: f32| {
        tile_below(
            level,
            body.position.x + direction * (body.size.x / 2.0 - 0.5),
            body.position.y - body.size.y / 2.0,
        )
    };
    let was_on_edge = front(&before, *direction) == crate::level::Tile::PitEdge;
    let moving = *direction;
    // With the wind, faster; against the wind, slower
    let speed = WALK_ENEMY_SPEED + *direction * wind;
    walk_step_at(body, direction, speed, level, delta_seconds);
    // A walker turns around at the edge of a pit_edge block, instead of walking off it
    if was_on_edge && !front(body, moving).is_solid() {
        body.position.x = before.position.x;
        body.velocity.x = 0.0;
        *direction = -moving;
    }
}

/// Does a body touch a tile of a kind: overlap it, or stand next to it, on it or under it?
#[must_use]
pub fn touches_tile(level: &Level, body: &Body, kind: crate::level::Tile) -> bool {
    let half = body.size / 2.0 + Vec2::splat(0.5);
    let height = level.height() as i32;
    let first_column = ((body.position.x - half.x) / TILE_SIZE).floor() as i32;
    let last_column = ((body.position.x + half.x) / TILE_SIZE).floor() as i32;
    let first_row = ((body.position.y - half.y) / TILE_SIZE).floor() as i32;
    let last_row = ((body.position.y + half.y) / TILE_SIZE).floor() as i32;
    (first_column..=last_column).any(|column| {
        (first_row..=last_row).any(|world_row| level.tile(column, height - 1 - world_row) == kind)
    })
}

/// The tile just below a point, such as the bottom of a body
#[must_use]
pub fn tile_below(level: &Level, x: f32, y: f32) -> crate::level::Tile {
    let column = (x / TILE_SIZE).floor() as i32;
    let world_row = ((y - 0.5) / TILE_SIZE).floor() as i32;
    level.tile(column, level.height() as i32 - 1 - world_row)
}

/// Move something that walks at a speed: it turns around when it walks into a wall
pub fn walk_step_at(
    body: &mut Body,
    direction: &mut f32,
    speed: f32,
    level: &Level,
    delta_seconds: f32,
) -> StepResult {
    body.velocity.x = *direction * speed;
    let result = step_in_quicksand(body, level, delta_seconds);
    if result.hit_wall {
        *direction = -*direction;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Tile;

    const DT: f32 = 1.0 / 60.0;

    /// A 10x5 level with a floor at the bottom row
    fn floor_level() -> Level {
        let mut level = Level::new(10, 5);
        for column in 0..10 {
            level.set_tile(column, 4, Tile::Ground);
        }
        level
    }

    fn player_at(x: f32, y: f32) -> Body {
        Body::new(Vec2::new(x, y), Vec2::new(16.0, 16.0))
    }

    #[test]
    fn tile_center_counts_rows_from_the_top() {
        let level = floor_level();
        assert_eq!(tile_center(&level, 0, 4), Vec2::new(8.0, 8.0));
        assert_eq!(tile_center(&level, 2, 0), Vec2::new(40.0, 72.0));
    }

    #[test]
    fn bodies_overlap_when_close() {
        let a = player_at(10.0, 10.0);
        assert!(a.overlaps(&player_at(20.0, 20.0)));
        assert!(!a.overlaps(&player_at(30.0, 10.0)));
        assert!(!a.overlaps(&player_at(10.0, 30.0)));
    }

    #[test]
    fn body_falls_in_the_air() {
        let level = floor_level();
        let mut body = player_at(40.0, 60.0);
        let result = step(&mut body, &level, DT);
        assert!(body.velocity.y < 0.0);
        assert!(body.position.y < 60.0);
        assert!(!result.on_ground);
    }

    #[test]
    fn falling_speed_is_limited() {
        let level = Level::new(1, 1);
        let mut body = player_at(8.0, 1000.0);
        body.velocity.y = -10000.0;
        step(&mut body, &level, DT);
        assert_eq!(body.velocity.y, MAX_FALL_SPEED);
    }

    #[test]
    fn body_lands_on_the_floor() {
        let level = floor_level();
        let mut body = player_at(40.0, 24.5);
        body.velocity.y = -100.0;
        let result = step(&mut body, &level, DT);
        assert!(result.on_ground);
        assert_eq!(body.position.y, 24.0);
        assert_eq!(body.velocity.y, 0.0);
    }

    #[test]
    fn body_falls_into_a_pit() {
        let mut level = floor_level();
        level.set_tile(2, 4, Tile::Empty);
        let mut body = player_at(40.0, 24.0);
        for _ in 0..60 {
            step(&mut body, &level, DT);
        }
        assert!(body.position.y < 0.0);
    }

    #[test]
    fn body_stops_at_a_wall_on_the_right() {
        let mut level = floor_level();
        level.set_tile(3, 3, Tile::Question);
        let mut body = player_at(39.5, 24.0);
        body.velocity.x = 100.0;
        let result = step(&mut body, &level, DT);
        assert!(result.hit_wall);
        assert_eq!(body.position.x, 40.0);
        assert_eq!(body.velocity.x, 0.0);
    }

    #[test]
    fn body_stops_at_a_wall_on_the_left() {
        let mut level = floor_level();
        level.set_tile(1, 3, Tile::Question);
        let mut body = player_at(40.5, 24.0);
        body.velocity.x = -100.0;
        let result = step(&mut body, &level, DT);
        assert!(result.hit_wall);
        assert_eq!(body.position.x, 40.0);
    }

    /// Helps to test R9.4: At the start of a level there is an invisible wall, so that neither the player nor enemies
    #[test]
    fn outside_of_the_level_there_is_nothing() {
        let level = floor_level();
        let mut body = player_at(-8.0, 24.0);
        let result = step(&mut body, &level, DT);
        assert!(!result.on_ground);
        assert!(!result.hit_wall);
        assert!(body.position.y < 24.0);
    }

    #[test]
    fn body_bumps_its_head() {
        let mut level = floor_level();
        level.set_tile(2, 1, Tile::Question);
        let mut body = player_at(40.0, 39.5);
        body.velocity.y = 100.0;
        let result = step(&mut body, &level, DT);
        assert_eq!(result.bumped, Some((2, 1)));
        assert_eq!(body.position.y, 40.0);
        assert_eq!(body.velocity.y, 0.0);
    }

    #[test]
    fn controls_set_walking_speed() {
        let mut velocity = Vec2::ZERO;
        apply_controls(
            &mut velocity,
            Controls {
                right: true,
                ..default_controls()
            },
            true,
        );
        assert_eq!(velocity.x, WALK_SPEED);
        apply_controls(
            &mut velocity,
            Controls {
                left: true,
                ..default_controls()
            },
            true,
        );
        assert_eq!(velocity.x, -WALK_SPEED);
        apply_controls(
            &mut velocity,
            Controls {
                left: true,
                right: true,
                ..default_controls()
            },
            true,
        );
        assert_eq!(velocity.x, 0.0);
    }

    fn default_controls() -> Controls {
        Controls::default()
    }

    #[test]
    fn can_only_jump_from_the_ground() {
        let mut velocity = Vec2::ZERO;
        let jump = Controls {
            jump: true,
            ..default_controls()
        };
        apply_controls(&mut velocity, jump, false);
        assert_eq!(velocity.y, 0.0);
        apply_controls(&mut velocity, jump, true);
        assert_eq!(velocity.y, JUMP_SPEED);
    }

    #[test]
    fn falling_on_an_enemy_stomps_it() {
        let mut player = player_at(40.0, 34.0);
        player.velocity.y = -50.0;
        let enemy = player_at(40.0, 24.0);
        assert_eq!(contact(&player, &enemy), Contact::Stomp);
    }

    #[test]
    fn walking_into_an_enemy_hurts() {
        let player = player_at(30.0, 24.0);
        let enemy = player_at(40.0, 24.0);
        assert_eq!(contact(&player, &enemy), Contact::Hurt);
        assert_eq!(contact(&player_at(0.0, 24.0), &enemy), Contact::None);
    }

    /// Helps to test R9.6: The player sprite never overlaps with an enemy sprite: the player bounces off an enemy
    #[test]
    fn the_player_bounces_off_an_enemy_in_the_direction_it_overlaps_least() {
        let enemy = Body::new(Vec2::ZERO, Vec2::splat(16.0));
        // Not touching
        let mut player = Body::new(Vec2::new(40.0, 0.0), Vec2::splat(16.0));
        assert!(bounce_off(&mut player, &enemy).abs() < f32::EPSILON);
        // At the left, moving right
        let mut player = Body::new(Vec2::new(-14.0, 2.0), Vec2::splat(16.0));
        player.velocity = Vec2::new(50.0, 0.0);
        assert!((bounce_off(&mut player, &enemy) + 1.0).abs() < f32::EPSILON);
        assert!(!player.overlaps(&enemy));
        assert!(player.velocity.x < 0.0);
        // At the right
        let mut player = Body::new(Vec2::new(14.0, 2.0), Vec2::splat(16.0));
        assert!((bounce_off(&mut player, &enemy) - 1.0).abs() < f32::EPSILON);
        assert!(!player.overlaps(&enemy));
        // Below, moving up
        let mut player = Body::new(Vec2::new(2.0, -14.0), Vec2::splat(16.0));
        player.velocity = Vec2::new(0.0, 50.0);
        assert!(bounce_off(&mut player, &enemy).abs() < f32::EPSILON);
        assert!(!player.overlaps(&enemy));
        assert!(player.velocity.y < 0.0);
        // Above
        let mut player = Body::new(Vec2::new(2.0, 14.0), Vec2::splat(16.0));
        bounce_off(&mut player, &enemy);
        assert!(!player.overlaps(&enemy));
    }

    /// A walker turns around at a wall
    #[test]
    fn walker_turns_around_at_a_wall() {
        let mut level = floor_level();
        level.set_tile(1, 3, Tile::Ground);
        let mut body = player_at(40.0, 24.0);
        let mut direction = -1.0;
        for _ in 0..120 {
            walk_step(&mut body, &mut direction, &level, DT, 0.0);
        }
        assert_eq!(direction, 1.0);
    }

    #[test]
    fn body_stands_on_the_tile_below_it() {
        let level = floor_level();
        assert!(stands_on(&level, &player_at(40.0, 24.0), Tile::Ground));
        assert!(!stands_on(&level, &player_at(40.0, 40.0), Tile::Ground));
        assert!(!stands_on(&level, &player_at(40.0, 24.0), Tile::Finish));
    }

    /// Tests R8.5: As the game is a true 2D game, sprites can never overlap, as there is no third spatial dimension.
    /// The exception to this rule is when this rule hurts gameplay too much
    #[test]
    fn bodies_that_meet_bounce_off_instead_of_overlapping() {
        let enemy = Body::new(Vec2::ZERO, Vec2::splat(16.0));
        for position in [
            Vec2::new(-12.0, 0.0),
            Vec2::new(12.0, 0.0),
            Vec2::new(0.0, 12.0),
            Vec2::new(0.0, -12.0),
            Vec2::new(10.0, 14.0),
        ] {
            let mut player = Body::new(position, Vec2::new(16.0, 32.0));
            assert!(player.overlaps(&enemy));
            bounce_off(&mut player, &enemy);
            assert!(!player.overlaps(&enemy), "{position}");
        }
    }
}
