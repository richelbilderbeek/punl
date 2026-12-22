//! Sprites never overlap: walking enemies bounce back when they bump into a power-up.
//! Walking enemies walk over each other, as is the custom of Arde.

use crate::enemies::Enemy;
use crate::game::{Cross, ExtraLife, WalkEnemy};
use crate::physics::Body;
use bevy::prelude::*;

pub struct BouncePlugin;

impl Plugin for BouncePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            bounce
                .run_if(crate::game::in_a_scene)
                .run_if(resource_exists::<crate::game::CurrentLevel>),
        );
    }
}

/// What a sprite does when it bumps into another
#[derive(Debug, Clone, Copy, PartialEq)]
enum Role {
    /// A walking enemy: it bounces back from other walking enemies
    Walker,
    /// Another enemy: items bounce back from it
    Enemy,
    /// A power-up, that does not move: walking enemies bounce back from it
    PowerUp,
    /// A bouncing enemy, that stays where it is: walking enemies bounce back from it
    Bouncer,
}

/// The role of a sprite, if any
fn role(walk_enemy: bool, enemy: Option<&Enemy>, power_up: bool) -> Option<Role> {
    if power_up {
        return Some(Role::PowerUp);
    }
    if walk_enemy {
        return Some(Role::Walker);
    }
    enemy.map(|enemy| {
        if matches!(enemy.kind, crate::enemies::EnemyKind::Bouncer(_)) {
            Role::Bouncer
        } else {
            Role::Enemy
        }
    })
}

/// The share of the overlap that a sprite moves away, when it bumps into another:
/// a walking enemy moves all of it away from a power-up or a bouncing enemy,
/// other sprites none of it
fn share(role: Role, other: Role) -> f32 {
    match (role, other) {
        // Walkers walk over each other, as is the custom of Arde
        (Role::Walker, Role::PowerUp | Role::Bouncer) => 1.0,
        _ => 0.0,
    }
}

/// How far a body must move sideways to no longer overlap another, and in which direction
fn push(body: &Body, other: &Body) -> Option<(f32, f32)> {
    if !body.overlaps(other) {
        return None;
    }
    let away = if body.position.x < other.position.x {
        -1.0
    } else {
        1.0
    };
    let overlap =
        f32::midpoint(body.size.x, other.size.x) - (body.position.x - other.position.x).abs();
    Some((away, overlap))
}

/// Walking enemies that bump into each other both bounce back,
/// and an item that bumps into an enemy bounces back, so that sprites never overlap
fn bounce(
    mut sprites: Query<
        (
            &mut Body,
            Option<&mut WalkEnemy>,
            Option<&mut Enemy>,
            Option<&Cross>,
            Option<&ExtraLife>,
        ),
        Without<crate::game::Player>,
    >,
) {
    let mut combinations = sprites.iter_combinations_mut();
    while let Some([a, b]) = combinations.fetch_next() {
        let roles = (
            role(
                a.1.is_some(),
                a.2.as_deref(),
                a.3.is_some() || a.4.is_some(),
            ),
            role(
                b.1.is_some(),
                b.2.as_deref(),
                b.3.is_some() || b.4.is_some(),
            ),
        );
        let (Some(role_a), Some(role_b)) = roles else {
            continue;
        };
        let (share_a, share_b) = (share(role_a, role_b), share(role_b, role_a));
        let Some((away, overlap)) = push(&a.0, &b.0) else {
            continue;
        };
        for (mut sprite, share, away) in [(a, share_a, away), (b, share_b, -away)] {
            if share == 0.0 {
                continue;
            }
            sprite.0.position.x += away * (share * overlap + 0.01);
            let direction = [
                sprite
                    .1
                    .map(|walk_enemy| &mut walk_enemy.into_inner().direction),
                sprite.2.map(|enemy| &mut enemy.into_inner().direction),
            ];
            for direction in direction.into_iter().flatten() {
                *direction = away;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::LevelPath;

    #[test]
    fn a_walker_moves_all_the_way_away_from_a_power_up() {
        assert!((share(Role::Walker, Role::PowerUp) - 1.0).abs() < f32::EPSILON);
        assert!(share(Role::PowerUp, Role::Walker).abs() < f32::EPSILON);
    }

    #[test]
    fn an_enemy_that_is_not_a_walker_has_the_enemy_role() {
        let enemy = crate::enemies::Enemy::new(crate::enemies::EnemyKind::Floater(
            crate::floating::FloaterKind::Harmless,
        ));
        assert!(matches!(
            role(false, Some(&enemy), false),
            Some(Role::Enemy)
        ));
        assert!(role(false, None, false).is_none());
    }
    use crate::game::tests_support::flat_level;
    use crate::level::{TILE_SIZE, Tile};
    use crate::test_utils::*;

    fn walk_enemies(app: &mut App) -> Vec<(Body, f32)> {
        let mut query = app.world_mut().query::<(&Body, &WalkEnemy)>();
        let mut walkers: Vec<(Body, f32)> = query
            .iter(app.world())
            .map(|(body, walk_enemy)| (*body, walk_enemy.direction))
            .collect();
        walkers.sort_by(|a, b| a.0.position.x.total_cmp(&b.0.position.x));
        walkers
    }

    /// Tests R11.5: Sprites never overlap: enemies cannot walk through blocks, enemies nor power-ups.
    /// When an enemy walks into a block, it turns around
    #[test]
    fn a_walking_enemy_turns_around_at_a_block() {
        let mut level = flat_level();
        level.set_tile(4, 12, Tile::Ground);
        level.set_tile(6, 12, Tile::WalkEnemy);
        let mut app = test_app();
        let path = temp_level_path("walker_and_wall");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        for _ in 0..120 {
            app.update();
            let walker = walk_enemies(&mut app)[0].0;
            assert!(walker.position.x - walker.size.x / 2.0 >= 5.0 * TILE_SIZE - 0.01);
        }
        assert_eq!(walk_enemies(&mut app)[0].1, 1.0);
    }

    /// Tests R11.5.1: an enemy that bumps into a power-up bounces back
    #[test]
    fn an_enemy_bounces_back_from_a_power_up() {
        let mut level = flat_level();
        level.set_tile(9, 12, Tile::WalkEnemy);
        let mut app = test_app();
        let path = temp_level_path("walk_enemy_and_star");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        crate::game::tests_support::set_player(
            &mut app,
            Vec2::new(20.5 * TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        let mut query = app.world_mut().query::<&mut WalkEnemy>();
        query.single_mut(app.world_mut()).unwrap().direction = -1.0;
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
            bounced |= walk_enemies(&mut app)[0].1 > 0.0;
        }
        assert!(bounced);
    }

    /// Tests R10.1: Power-ups (the cross and the extra life) never overlap with an enemy:
    /// an enemy that bumps into a power-up bounces back
    #[test]
    fn an_enemy_bounces_back_from_power_ups() {
        let mut level = flat_level();
        level.set_tile(9, 12, Tile::WalkEnemy);
        let mut app = test_app();
        let path = temp_level_path("power_ups_and_walk_enemy");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let assets = app.world().resource::<crate::assets::GameAssets>().clone();
        let cross_start = Vec2::new(6.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        let extra_life_start = Vec2::new(12.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        crate::game::spawn_cross(&mut app.world_mut().commands(), &assets, cross_start);
        crate::game::spawn_extra_life(&mut app.world_mut().commands(), &assets, extra_life_start);
        app.world_mut().flush();
        // The player is near, but far enough not to take the power-ups
        crate::game::tests_support::set_player(
            &mut app,
            Vec2::new(20.5 * TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        let mut directions = std::collections::HashSet::new();
        for _ in 0..300 {
            app.update();
            let cross = {
                let mut query = app.world_mut().query_filtered::<&Body, With<Cross>>();
                *query.single(app.world()).unwrap()
            };
            let extra_life = {
                let mut query = app.world_mut().query_filtered::<&Body, With<ExtraLife>>();
                *query.single(app.world()).unwrap()
            };
            let (enemy, direction) = walk_enemies(&mut app)[0];
            assert!(!cross.overlaps(&enemy));
            assert!(!extra_life.overlaps(&enemy));
            // The power-ups stay where they are
            assert_eq!(cross.position, cross_start);
            assert_eq!(extra_life.position, extra_life_start);
            directions.insert(direction > 0.0);
        }
        // The enemy bounced back from both
        assert_eq!(directions.len(), 2);
    }

    /// Tests R11.5.2: when a walker enemy bumps into a bouncing enemy, the walker enemy turns around.
    /// Their sprites do not overlap
    #[test]
    fn a_walker_turns_around_at_a_bouncing_enemy() {
        let mut level = flat_level();
        // Next to the bouncing enemy, which first waits on the ground
        level.set_tile(8, 12, Tile::WalkEnemy);
        level.set_tile(6, 12, Tile::HarmlessBouncer);
        let mut app = test_app();
        let path = temp_level_path("walker_and_bouncer");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        crate::game::tests_support::set_player(
            &mut app,
            Vec2::new(20.5 * TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        let mut turned = false;
        for _ in 0..200 {
            app.update();
            let bouncer = {
                let mut query = app.world_mut().query_filtered::<&Body, With<Enemy>>();
                *query.single(app.world()).unwrap()
            };
            let (walker, direction) = walk_enemies(&mut app)[0];
            assert!(!walker.overlaps(&bouncer));
            turned |= direction > 0.0;
        }
        assert!(turned);
    }
}
