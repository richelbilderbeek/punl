//! The `plant_enemy`: an enemy plant that lives in a pipe with an enemy,
//! and behaves as in a famous platform game.
//!
//! It hides in its pipe for a while, rises out of it, stays up for a while,
//! then goes back into its pipe, over and over again.
//! It does not come out while the player is next to or on top of its pipe.
//! It cannot be jumped on: touching it hurts the player, unless the player is invincible
//! by a star, which kills it.

use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{Body, tile_center};
use bevy::prelude::*;

/// The width of the `plant_enemy`, in pixels, as in its image
pub const PLANT_WIDTH: f32 = 16.0;
/// The height of the `plant_enemy`, in pixels, as in its image
pub const PLANT_HEIGHT: f32 = 21.25;
/// How far the plant stays in its pipe when fully out, in pixels:
/// the image of the plant and the top of the pipe both have a margin of 1 pixel,
/// so that the stem of the plant then touches the top of its pipe
pub const PLANT_SINK: f32 = 2.0;
/// How long the plant hides in its pipe, in seconds
pub const PLANT_HIDDEN_SECONDS: f32 = 2.0;
/// How long the plant stays out of its pipe, in seconds
pub const PLANT_UP_SECONDS: f32 = 1.0;
/// How fast the plant rises out of and goes back into its pipe, in pixels per second:
/// it takes one second
pub const PLANT_SPEED: f32 = PLANT_HEIGHT;
/// The plant does not come out while the player is this close to the middle of its pipe,
/// in pixels
pub const PLANT_SHY_DISTANCE: f32 = 1.5 * TILE_SIZE + PLANT_WIDTH / 2.0;

/// What the plant is doing
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlantPhase {
    Hidden,
    Rising,
    Up,
    Lowering,
}

/// A `plant_enemy`, in the pipe of which the top is at `pipe_top`
#[derive(Component, Debug, Clone, PartialEq)]
pub struct PlantEnemy {
    /// The height of the top of the pipe, in world units
    pub pipe_top: f32,
    /// How far the plant is out of its pipe: from 0.0 (hidden) to `PLANT_HEIGHT` (fully out)
    pub out: f32,
    pub phase: PlantPhase,
    /// The time in the phase, for the phases of waiting
    pub timer: Timer,
}

impl PlantEnemy {
    /// A plant that hides in the pipe of which the top is at a height
    #[must_use]
    pub fn new(pipe_top: f32) -> Self {
        PlantEnemy {
            pipe_top,
            out: 0.0,
            phase: PlantPhase::Hidden,
            timer: Timer::from_seconds(PLANT_HIDDEN_SECONDS, TimerMode::Once),
        }
    }

    /// The center of the plant
    #[must_use]
    pub fn center(&self, x: f32) -> Vec2 {
        Vec2::new(
            x,
            self.pipe_top + self.out - PLANT_HEIGHT / 2.0 - PLANT_SINK,
        )
    }

    /// The part of the plant that is out of its pipe, if any
    #[must_use]
    pub fn exposed(&self, x: f32) -> Option<Body> {
        if self.out <= 0.0 {
            return None;
        }
        Some(Body::new(
            Vec2::new(x, self.pipe_top + self.out / 2.0),
            Vec2::new(PLANT_WIDTH, self.out),
        ))
    }

    /// Let time pass. A plant that is hidden does not come out while the player is near
    pub fn update(&mut self, seconds: f32, player_is_near: bool) {
        match self.phase {
            PlantPhase::Hidden => {
                self.timer.tick(std::time::Duration::from_secs_f32(seconds));
                if self.timer.is_finished() && !player_is_near {
                    self.phase = PlantPhase::Rising;
                }
            }
            PlantPhase::Rising => {
                self.out = (self.out + PLANT_SPEED * seconds).min(PLANT_HEIGHT);
                if self.out >= PLANT_HEIGHT {
                    self.phase = PlantPhase::Up;
                    self.timer = Timer::from_seconds(PLANT_UP_SECONDS, TimerMode::Once);
                }
            }
            PlantPhase::Up => {
                self.timer.tick(std::time::Duration::from_secs_f32(seconds));
                if self.timer.is_finished() {
                    self.phase = PlantPhase::Lowering;
                }
            }
            PlantPhase::Lowering => {
                self.out = (self.out - PLANT_SPEED * seconds).max(0.0);
                if self.out <= 0.0 {
                    self.phase = PlantPhase::Hidden;
                    self.timer = Timer::from_seconds(PLANT_HIDDEN_SECONDS, TimerMode::Once);
                }
            }
        }
    }
}

/// The plants of a level: for every pipe with an enemy, the middle of its top,
/// as the x coordinate of the plant and the height of the top of the pipe
#[must_use]
pub fn plants_in(level: &Level) -> Vec<(f32, f32)> {
    level
        .find(Tile::EnemyPipeTopLeft)
        .into_iter()
        .map(|(column, row)| {
            let center = tile_center(level, column, row);
            (center.x + TILE_SIZE / 2.0, center.y + TILE_SIZE / 2.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(plant: &mut PlantEnemy, seconds: f32, player_is_near: bool) {
        let steps = (seconds / 0.02).round() as usize;
        for _ in 0..steps {
            plant.update(0.02, player_is_near);
        }
    }

    /// Tests R7.4.7: a `plant_enemy` lives in a pipe with an enemy. It hides in its pipe for 2 seconds,
    #[test]
    fn a_plant_hides_rises_stays_up_and_goes_back() {
        let mut plant = PlantEnemy::new(100.0);
        assert_eq!(plant.exposed(50.0), None);
        run(&mut plant, PLANT_HIDDEN_SECONDS + 0.1, false);
        assert_eq!(plant.phase, PlantPhase::Rising);
        run(&mut plant, 1.0, false);
        assert_eq!(plant.phase, PlantPhase::Up);
        assert_eq!(plant.out, PLANT_HEIGHT);
        let exposed = plant.exposed(50.0).unwrap();
        assert_eq!(
            exposed.position,
            Vec2::new(50.0, 100.0 + PLANT_HEIGHT / 2.0)
        );
        assert_eq!(
            plant.center(50.0),
            Vec2::new(50.0, 100.0 + PLANT_HEIGHT / 2.0 - PLANT_SINK)
        );
        run(&mut plant, PLANT_UP_SECONDS + 0.1, false);
        assert_eq!(plant.phase, PlantPhase::Lowering);
        run(&mut plant, 1.1, false);
        assert_eq!(plant.phase, PlantPhase::Hidden);
        assert_eq!(plant.out, 0.0);
    }

    #[test]
    fn a_plant_does_not_come_out_when_the_player_is_near() {
        let mut plant = PlantEnemy::new(100.0);
        run(&mut plant, PLANT_HIDDEN_SECONDS + 1.0, true);
        assert_eq!(plant.phase, PlantPhase::Hidden);
        plant.update(0.02, false);
        assert_eq!(plant.phase, PlantPhase::Rising);
    }

    #[test]
    fn every_pipe_with_an_enemy_has_a_plant_in_the_middle_of_its_top() {
        let mut level = Level::new(10, 15);
        level.set_tile(3, 11, Tile::EnemyPipeTopLeft);
        level.set_tile(4, 11, Tile::EnemyPipeTopRight);
        level.set_tile(6, 11, Tile::PipeTopLeft);
        assert_eq!(plants_in(&level), vec![(4.0 * TILE_SIZE, 4.0 * TILE_SIZE)]);
    }
}
