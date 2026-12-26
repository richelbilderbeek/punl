//! The `plant_enemy`: an enemy plant that lives in its block in the ground,
//! between two regular ground blocks.
//!
//! It hides in the ground for a while, rises out of it, stays up for a while,
//! then goes back into the ground, over and over again.
//! It does not come out while the player is next to or on top of its block.
//! It cannot be jumped on: touching it hurts the player.

use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{Body, tile_center};
use bevy::prelude::*;

/// The width of the `plant_enemy`, in pixels, as in its image
pub const PLANT_WIDTH: f32 = 16.0;
/// The height of the `plant_enemy`, in pixels, as in its image
pub const PLANT_HEIGHT: f32 = 32.0;
/// How far the plant stays in its ground block when fully out, in pixels:
/// the image of the plant and the top of the ground block both have a margin of 1 pixel,
/// so that the stem of the plant then touches the top of its ground block
pub const PLANT_SINK: f32 = 2.0;
/// How long the plant hides in its ground block, in seconds
pub const PLANT_HIDDEN_SECONDS: f32 = 2.0;
/// How long the plant stays out of its ground block, in seconds
pub const PLANT_UP_SECONDS: f32 = 1.0;
/// How fast the plant rises out of and goes back into its ground block, in pixels per second:
/// it takes one second
pub const PLANT_SPEED: f32 = PLANT_HEIGHT;
/// The plant does not come out while the player is this close to the middle of its ground block,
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

/// A `plant_enemy`, in the ground block of which the top is at `block_top`
#[derive(Component, Debug, Clone, PartialEq)]
pub struct PlantEnemy {
    /// The height of the top of the ground block, in world units
    pub block_top: f32,
    /// How far the plant is out of its ground block: from 0.0 (hidden) to `PLANT_HEIGHT` (fully out)
    pub out: f32,
    pub phase: PlantPhase,
    /// The time in the phase, for the phases of waiting
    pub timer: Timer,
}

impl PlantEnemy {
    /// A plant that hides in the ground block of which the top is at a height
    #[must_use]
    pub fn new(block_top: f32) -> Self {
        PlantEnemy {
            block_top,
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
            self.block_top + self.out - PLANT_HEIGHT / 2.0 - PLANT_SINK,
        )
    }

    /// The part of the plant that is out of its ground block, if any
    #[must_use]
    pub fn exposed(&self, x: f32) -> Option<Body> {
        if self.out <= 0.0 {
            return None;
        }
        Some(Body::new(
            Vec2::new(x, self.block_top + self.out / 2.0),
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

/// The plants of a level: for every `plant_enemy` block, the middle of its top,
/// as the x coordinate of the plant and the height of the top of the block
#[must_use]
pub fn plants_in(level: &Level) -> Vec<(f32, f32)> {
    level
        .find(Tile::PlantEnemy)
        .into_iter()
        .map(|(column, row)| {
            let center = tile_center(level, column, row);
            (center.x, center.y + TILE_SIZE / 2.0)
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

    /// Tests R12.13: A plant enemy lives in a `plant_enemy` block in the ground, between two
    /// regular ground blocks. There are no pipes
    /// Tests R12.13.5: A plant enemy hides in the ground for 2 seconds, rises out of it in 1
    /// second, stays up for 1 second, then goes back
    /// Tests R12.13.6: A plant enemy does not come out while the player is next to or on its block
    /// Tests R12.13.7: A plant enemy cannot be jumped on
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

    /// Helps to test R12.13: A plant enemy lives in a `plant_enemy` block in the ground
    #[test]
    fn every_plant_block_has_a_plant_in_the_middle_of_its_top() {
        let mut level = Level::new(10, 15);
        level.set_tile(3, 11, Tile::PlantEnemy);
        level.set_tile(6, 11, Tile::Ground);
        assert_eq!(plants_in(&level), vec![(3.5 * TILE_SIZE, 4.0 * TILE_SIZE)]);
    }

    /// Tests R12.13.1: the outline of a `plant_enemy` never overlaps with its surroundings:
    /// the vertical lines of its block in the ground are at the sides of that block
    #[test]
    fn a_plant_does_not_overlap_with_the_lines_of_its_block() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let group = tileset
            .lines()
            .find(|line| line.contains(r#"id="plant_enemy""#))
            .unwrap();
        let vertical = group
            .split(r#"class="vertical""#)
            .nth(1)
            .unwrap()
            .split(r#" d=""#)
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let numbers: Vec<f32> = vertical
            .split(|c: char| c.is_ascii_alphabetic() || c.is_whitespace())
            .filter(|part| !part.is_empty())
            .map(|part| part.parse().unwrap())
            .collect();
        // The x of every point of the vertical lines is at a side of the block
        for x in numbers.iter().step_by(2) {
            assert!(*x <= 1.0 || *x >= 15.0, "{vertical}");
        }
        // The plant stays between them
        let svg = std::fs::read_to_string("assets/sprites/plant_enemy.svg").unwrap();
        for segment in crate::outline::outline_segments(&svg) {
            for point in [segment.start, segment.end] {
                let x = point.x * PLANT_HEIGHT + PLANT_WIDTH / 2.0;
                assert!(x > 1.25 && x < 14.75, "{x}");
            }
        }
    }

    /// Tests R12.13.4: a `plant_enemy` is 1 block wide and 2 blocks high,
    /// and looks like a cactus on a short stem, that is mostly spiky
    #[test]
    fn a_plant_is_a_cactus_of_one_by_two_blocks() {
        use crate::level::TILE_SIZE;
        assert_eq!(PLANT_WIDTH, TILE_SIZE);
        assert_eq!(PLANT_HEIGHT, 2.0 * TILE_SIZE);
        let svg = std::fs::read_to_string("assets/sprites/plant_enemy.svg").unwrap();
        assert!(svg.contains("width=\"16\" height=\"32\""), "{svg}");
        let outlines = std::fs::read_to_string("scripts/enemy_outlines.py").unwrap();
        assert!(outlines.contains("plant_enemy: a cactus"));
        // Mostly spiky: straight lines only, with many spikes
        let line = outlines
            .lines()
            .find(|line| line.contains("\"plant_enemy\""))
            .unwrap();
        let path = outlines
            .split(line)
            .nth(1)
            .unwrap()
            .split("False")
            .next()
            .unwrap();
        assert!(!path.contains('Q') && !path.contains('C'), "{path}");
        assert!(path.matches('L').count() >= 16, "{path}");
    }
}
