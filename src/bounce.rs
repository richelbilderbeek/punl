//! Sprites never overlap: walking enemies bounce back when they bump into each other
//! or into a power-up, items that move bounce back when they bump into an enemy,
//! and a `fish_enemy` bounces back when it bumps into an enemy.

use crate::enemies::{Enemy, EnemyState};
use crate::game::{ExtraLife, MagicMushroom, WalkEnemy};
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
    /// An item that moves: it bounces back from enemies
    Item,
    /// A `fish_enemy`: it bounces back from the sprites it bumps into
    Fish,
    /// A `cloud_enemy`: it bounces into other clouds
    Cloud,
    /// Another enemy: items bounce back from it
    Enemy,
}

/// The role of a sprite, if any
fn role(walk_enemy: bool, enemy: Option<&Enemy>, item: bool) -> Option<Role> {
    if item {
        return Some(Role::Item);
    }
    if walk_enemy {
        return Some(Role::Walker);
    }
    let enemy = enemy?;
    if enemy.kind == crate::enemies::EnemyKind::Fish {
        return Some(Role::Fish);
    }
    if enemy.kind == crate::enemies::EnemyKind::Cloud {
        return Some(Role::Cloud);
    }
    Some(
        if enemy.kind.walks() && enemy.state == EnemyState::Walking {
            Role::Walker
        } else {
            Role::Enemy
        },
    )
}

/// The share of the overlap that a sprite moves away, when it bumps into another:
/// a walking enemy and what it bumps into both move half of it,
/// an item moves all of it away from an enemy, a fish moves all of it,
/// another enemy none of it
fn share(role: Role, other: Role) -> f32 {
    match (role, other) {
        (Role::Walker, Role::Walker | Role::Item)
        | (Role::Item, Role::Walker)
        | (Role::Cloud, Role::Cloud) => 0.5,
        (Role::Item, Role::Enemy | Role::Fish) | (Role::Fish, _) => 1.0,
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
            Option<&mut MagicMushroom>,
            Option<&mut ExtraLife>,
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
            // A fish goes back the other way
            if sprite
                .2
                .as_ref()
                .is_some_and(|enemy| enemy.kind == crate::enemies::EnemyKind::Fish)
            {
                sprite.0.velocity.x = away * sprite.0.velocity.x.abs();
            }
            let direction = [
                sprite
                    .1
                    .map(|walk_enemy| &mut walk_enemy.into_inner().direction),
                sprite.2.map(|enemy| &mut enemy.into_inner().direction),
                sprite
                    .3
                    .map(|magic_mushroom| &mut magic_mushroom.into_inner().direction),
                sprite
                    .4
                    .map(|extra_life| &mut extra_life.into_inner().direction),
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
            walk_enemy.direction = if body.position.x < 7.5 * TILE_SIZE {
                1.0
            } else {
                -1.0
            };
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

    /// Tests R9.5: Sprites never overlap: enemies cannot walk through blocks, enemies nor power-ups.
    /// When an enemy does, it bounces back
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

    /// Tests R9.5.1: an enemy that bumps into a power-up bounces back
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
            Vec2::new(30.5 * TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        let mut query = app.world_mut().query::<&mut WalkEnemy>();
        query.single_mut(app.world_mut()).unwrap().direction = -1.0;
        let assets = app.world().resource::<crate::assets::GameAssets>().clone();
        crate::game::spawn_magic_mushroom(
            &mut app.world_mut().commands(),
            &assets,
            Vec2::new(6.5 * TILE_SIZE, 12.5 * TILE_SIZE),
        );
        app.world_mut().flush();
        let mut bounced = false;
        for _ in 0..90 {
            app.update();
            bounced |= walk_enemies(&mut app)[0].1 > 0.0;
        }
        assert!(bounced);
    }

    /// Tests R8.1: Items that move never overlap with an enemy
    #[test]
    fn a_magic_mushroom_bounces_back_from_an_enemy() {
        let mut level = flat_level();
        level.set_tile(9, 12, Tile::WalkEnemy);
        let mut app = test_app();
        let path = temp_level_path("magic_mushroom_and_walk_enemy");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let assets = app.world().resource::<crate::assets::GameAssets>().clone();
        crate::game::spawn_magic_mushroom(
            &mut app.world_mut().commands(),
            &assets,
            Vec2::new(6.5 * TILE_SIZE, 2.5 * TILE_SIZE),
        );
        // An extra life bounces back too
        crate::game::spawn_extra_life(
            &mut app.world_mut().commands(),
            &assets,
            Vec2::new(5.5 * TILE_SIZE, 2.5 * TILE_SIZE),
        );
        app.world_mut().flush();
        // The player is far away, so that it does not take the Magic Mushroom
        crate::game::tests_support::set_player(
            &mut app,
            Vec2::new(30.5 * TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        let mut bounced = false;
        let mut extra_life_bounced = false;
        for _ in 0..90 {
            app.update();
            let (magic_mushroom, direction) = {
                let mut query = app.world_mut().query::<(&Body, &MagicMushroom)>();
                let (body, magic_mushroom) = query.single(app.world()).unwrap();
                (*body, magic_mushroom.direction)
            };
            let mut query = app.world_mut().query_filtered::<&Body, With<WalkEnemy>>();
            let enemy = *query.single(app.world()).unwrap();
            assert!(!magic_mushroom.overlaps(&enemy));
            bounced |= direction < 0.0;
            let mut query = app.world_mut().query::<(&Body, &ExtraLife)>();
            let (extra_life, extra_life_direction) = query
                .single(app.world())
                .map(|(body, extra_life)| (*body, extra_life.direction))
                .unwrap();
            assert!(!extra_life.overlaps(&enemy));
            extra_life_bounced |= extra_life_direction < 0.0;
        }
        assert!(bounced);
        assert!(extra_life_bounced);
    }
}
