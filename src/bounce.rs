//! Sprites never overlap: walking enemies bounce back when they bump into each other,
//! and items that move bounce back when they bump into an enemy.

use crate::enemies::{Enemy, EnemyState};
use crate::game::{Cross, ExtraLife, Star, WalkEnemy};
use crate::physics::Body;
use bevy::prelude::*;

pub struct BouncePlugin;

impl Plugin for BouncePlugin {
    fn build(&self, _app: &mut App) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::LevelPath;
    use crate::game::tests_support::flat_level;
    use crate::level::{TILE_SIZE, Tile};
    use crate::test_utils::*;

    /// A flat level with two walk enemies, near the player, walking towards each other
    fn two_walk_enemies() -> App {
        let mut level = flat_level();
        level.set_tile(6, 12, Tile::WalkEnemy);
        level.set_tile(9, 12, Tile::WalkEnemy);
        let mut app = test_app();
        let path = temp_level_path("two_walk_enemies");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let mut query = app.world_mut().query::<(&Body, &mut WalkEnemy)>();
        for (body, mut walk_enemy) in query.iter_mut(app.world_mut()) {
            walk_enemy.direction = if body.position.x < 7.5 * TILE_SIZE { 1.0 } else { -1.0 };
        }
        app
    }

    fn walk_enemies(app: &mut App) -> Vec<(Body, f32)> {
        let mut query = app.world_mut().query::<(&Body, &WalkEnemy)>();
        let mut walkers: Vec<(Body, f32)> = query
            .iter(app.world())
            .map(|(body, walk_enemy)| (*body, walk_enemy.direction))
            .collect();
        walkers.sort_by(|a, b| a.0.position.x.total_cmp(&b.0.position.x));
        walkers
    }

    /// Tests R7.6: Sprites never overlap: walking enemies cannot walk through each other
    #[test]
    fn walking_enemies_bounce_back_when_they_bump_into_each_other() {
        let mut app = two_walk_enemies();
        for _ in 0..60 {
            app.update();
            let walkers = walk_enemies(&mut app);
            assert!(!walkers[0].0.overlaps(&walkers[1].0));
        }
        // Both turned around
        let walkers = walk_enemies(&mut app);
        assert_eq!(walkers[0].1, -1.0);
        assert_eq!(walkers[1].1, 1.0);
    }

    /// Tests R6.10: Items that move never overlap with an enemy
    #[test]
    fn a_cross_bounces_back_from_an_enemy() {
        let mut level = flat_level();
        level.set_tile(9, 12, Tile::WalkEnemy);
        let mut app = test_app();
        let path = temp_level_path("cross_and_walk_enemy");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let assets = app.world().resource::<crate::assets::GameAssets>().clone();
        crate::game::spawn_cross(
            &mut app.world_mut().commands(),
            &assets,
            Vec2::new(6.5 * TILE_SIZE, 2.5 * TILE_SIZE),
        );
        app.world_mut().flush();
        let mut bounced = false;
        for _ in 0..90 {
            app.update();
            let (cross, direction) = {
                let mut query = app.world_mut().query::<(&Body, &Cross)>();
                let (body, cross) = query.single(app.world()).unwrap();
                (*body, cross.direction)
            };
            let mut query = app.world_mut().query_filtered::<&Body, With<WalkEnemy>>();
            let enemy = *query.single(app.world()).unwrap();
            assert!(!cross.overlaps(&enemy));
            bounced |= direction < 0.0;
        }
        assert!(bounced);
    }
}
