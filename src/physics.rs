//! Movement and collision of bodies in a level.
//!
//! World coordinates are in pixels, with the origin at the bottom-left
//! corner of the level and the y axis pointing up.

use crate::level::{Level, TILE_SIZE, Tile};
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
/// Walking speed of a goomba, in pixels per second
pub const GOOMBA_SPEED: f32 = 30.0;

/// Something that moves and collides with the level
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Body {
    /// The center of the body
    pub position: Vec2,
    pub velocity: Vec2,
    pub size: Vec2,
}

impl Body {
    pub fn new(position: Vec2, size: Vec2) -> Self {
        todo!()
    }

    /// Does this body overlap with another body?
    pub fn overlaps(&self, other: &Body) -> bool {
        todo!()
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
pub fn tile_center(level: &Level, column: usize, row: usize) -> Vec2 {
        todo!()
    }

/// Is the tile at a column and a world row (counted from the bottom) solid?
/// The left and right sides of the level are walls,
/// below and above the level is empty space.
fn is_solid(level: &Level, column: i32, world_row: i32) -> bool {
        todo!()
    }

/// The columns and world rows of the solid tiles that overlap with a body
fn solid_tiles_touched(level: &Level, position: Vec2, size: Vec2) -> Vec<(i32, i32)> {
        todo!()
    }

/// Let gravity work on a body and move it, stopping at solid tiles
pub fn step(body: &mut Body, level: &Level, delta_seconds: f32) -> StepResult {
        todo!()
    }

/// Does a body overlap with a tile of one of the kinds?
pub fn touches_tile(level: &Level, body: &Body, kinds: &[Tile]) -> bool {
        todo!()
    }

/// The buttons the player presses
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
}

/// Change the velocity of the player according to the controls
pub fn apply_controls(velocity: &mut Vec2, controls: Controls, on_ground: bool) {
        todo!()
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
pub fn contact(player: &Body, enemy: &Body) -> Contact {
        todo!()
    }

/// Move a walking enemy: it turns around when it walks into a wall
pub fn walk_step(body: &mut Body, direction: &mut f32, level: &Level, delta_seconds: f32) {
        todo!()
    }

#[cfg(test)]
mod tests {
    use super::*;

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
        level.set_tile(3, 3, Tile::Brick);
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
        level.set_tile(1, 3, Tile::Brick);
        let mut body = player_at(40.5, 24.0);
        body.velocity.x = -100.0;
        let result = step(&mut body, &level, DT);
        assert!(result.hit_wall);
        assert_eq!(body.position.x, 40.0);
    }

    #[test]
    fn left_side_of_the_level_is_a_wall() {
        let level = floor_level();
        let mut body = player_at(8.5, 24.0);
        body.velocity.x = -100.0;
        assert!(step(&mut body, &level, DT).hit_wall);
        assert_eq!(body.position.x, 8.0);
    }

    #[test]
    fn body_bumps_its_head() {
        let mut level = floor_level();
        level.set_tile(2, 1, Tile::Question);
        let mut body = player_at(40.0, 47.5);
        body.velocity.y = 100.0;
        let result = step(&mut body, &level, DT);
        assert_eq!(result.bumped, Some((2, 1)));
        assert_eq!(body.position.y, 40.0);
        assert_eq!(body.velocity.y, 0.0);
    }

    #[test]
    fn touches_tile_detects_the_flag() {
        let mut level = floor_level();
        level.set_tile(5, 3, Tile::FlagPole);
        assert!(touches_tile(&level, &player_at(85.0, 24.0), &[Tile::FlagPole]));
        assert!(!touches_tile(&level, &player_at(40.0, 24.0), &[Tile::FlagPole]));
    }

    #[test]
    fn controls_set_walking_speed() {
        let mut velocity = Vec2::ZERO;
        apply_controls(&mut velocity, Controls { right: true, ..default_controls() }, true);
        assert_eq!(velocity.x, WALK_SPEED);
        apply_controls(&mut velocity, Controls { left: true, ..default_controls() }, true);
        assert_eq!(velocity.x, -WALK_SPEED);
        apply_controls(&mut velocity, Controls { left: true, right: true, jump: false }, true);
        assert_eq!(velocity.x, 0.0);
    }

    fn default_controls() -> Controls {
        Controls::default()
    }

    #[test]
    fn can_only_jump_from_the_ground() {
        let mut velocity = Vec2::ZERO;
        let jump = Controls { jump: true, ..default_controls() };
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

    #[test]
    fn walker_turns_around_at_a_wall() {
        let mut level = floor_level();
        level.set_tile(1, 3, Tile::PipeLeft);
        let mut body = player_at(40.0, 24.0);
        let mut direction = -1.0;
        for _ in 0..120 {
            walk_step(&mut body, &mut direction, &level, DT);
        }
        assert_eq!(direction, 1.0);
    }
}
