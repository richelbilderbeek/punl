//! The Tahti Neml: a small enemy that burrows through the upper layer of the ground, as in the book.
//! The ground above it shakes. When the player moves on shaking ground, it digs up and attacks.
//! Its poison makes the player 50% slower for 30 seconds.

use crate::enemies::{Enemy, EnemyKind, EnemyState};
use crate::game::{CurrentLevel, Player};
use crate::level::TILE_SIZE;
use crate::physics::Body;
use bevy::prelude::*;

/// The size of a Tahti Neml, as in Table 3 (see `Organism`)
pub const TAHTI_NEML_SIZE: Vec2 = crate::organisms::Organism::TahtiNeml.size();
/// How fast a Tahti Neml burrows, in pixels per second
pub const TAHTI_NEML_SPEED: f32 = 12.0;
/// How far a Tahti Neml burrows from where it started, in pixels
pub const TAHTI_NEML_RANGE: f32 = 3.0 * TILE_SIZE;
/// How fast a Tahti Neml digs up towards the player, in pixels per second
pub const TAHTI_NEML_STRIKE_SPEED: f32 = 48.0;
/// How long a Tahti Neml attacks, before it burrows back, in seconds
pub const TAHTI_NEML_STRIKE_SECONDS: f32 = 1.5;
/// How long the poison of a Tahti Neml lasts, in seconds
pub const POISON_SECONDS: f32 = 30.0;
/// How much slower a poisoned player is
pub const POISON_SLOWDOWN: f32 = 0.5;
/// How far the shaking ground moves to the left and right, in pixels
pub const SHAKE_DISTANCE: f32 = 1.0;

/// A player that has been poisoned by a Tahti Neml, for as long as the timer runs
#[derive(Component, Debug)]
pub struct Poisoned(pub Timer);

/// The top of the ground block in which a Tahti Neml started
fn surface(enemy: &Enemy) -> f32 {
    enemy.start.y + TILE_SIZE / 2.0
}

/// Where a burrowing Tahti Neml is: in the upper layer of the ground
fn burrow_height(enemy: &Enemy) -> f32 {
    surface(enemy) - TAHTI_NEML_SIZE.y
}

/// Is the player on the ground that a Tahti Neml makes shake: on the block above it?
#[must_use]
pub fn on_shaking_ground(enemy: &Enemy, body: &Body, player: &Body) -> bool {
    let column = (body.position.x / TILE_SIZE).floor();
    let left = column * TILE_SIZE;
    let bottom = player.position.y - player.size.y / 2.0;
    enemy.state == EnemyState::Walking
        && (bottom - surface(enemy)).abs() <= 2.0
        && player.position.x + player.size.x / 2.0 > left
        && player.position.x - player.size.x / 2.0 < left + TILE_SIZE
}

/// A Tahti Neml burrows to the left and right through the upper layer of the ground.
/// When the player moves on the shaking ground above it, it digs up towards the player,
/// after which it burrows back into the ground
pub fn move_tahti_neml(enemy: &mut Enemy, body: &mut Body, player: &Body, seconds: f32) {
    if enemy.state == EnemyState::Walking {
        body.position.y = burrow_height(enemy);
        body.position.x += enemy.direction * TAHTI_NEML_SPEED * seconds;
        if (body.position.x - enemy.start.x).abs() > TAHTI_NEML_RANGE {
            enemy.direction = -enemy.direction;
            body.position.x = enemy.start.x + enemy.direction.signum() * -TAHTI_NEML_RANGE;
        }
        if on_shaking_ground(enemy, body, player) && player.velocity.x.abs() > 0.0 {
            enemy.state = EnemyState::Striking;
            enemy.seconds = 0.0;
        }
        return;
    }
    enemy.seconds += seconds;
    let target = if enemy.seconds < TAHTI_NEML_STRIKE_SECONDS {
        player.position
    } else {
        Vec2::new(body.position.x, burrow_height(enemy))
    };
    let step = TAHTI_NEML_STRIKE_SPEED * seconds;
    let to_target = target - body.position;
    body.position += to_target.clamp_length_max(step);
    // Back in the ground, it burrows again
    if enemy.seconds >= TAHTI_NEML_STRIKE_SECONDS
        && (body.position.y - burrow_height(enemy)).abs() < 0.01
    {
        enemy.state = EnemyState::Walking;
    }
}

pub struct TahtiNemlPlugin;

impl Plugin for TahtiNemlPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (poison_players, wear_off_poison, shake_ground)
                .run_if(crate::game::in_a_scene)
                .run_if(resource_exists::<CurrentLevel>),
        );
    }
}

/// A Tahti Neml that touches the player injects its poison, then burrows back
fn poison_players(
    mut commands: Commands,
    players: Query<(Entity, &Body), With<Player>>,
    mut enemies: Query<(&Body, &mut Enemy), Without<Player>>,
) {
    for (player_entity, player) in &players {
        for (body, mut enemy) in &mut enemies {
            if enemy.kind == EnemyKind::TahtiNeml
                && enemy.state == EnemyState::Striking
                && enemy.seconds < TAHTI_NEML_STRIKE_SECONDS
                && player.overlaps(body)
            {
                commands
                    .entity(player_entity)
                    .try_insert(Poisoned(Timer::from_seconds(
                        POISON_SECONDS,
                        TimerMode::Once,
                    )));
                enemy.seconds = TAHTI_NEML_STRIKE_SECONDS;
            }
        }
    }
}

/// After 30 seconds, the poison wears off
fn wear_off_poison(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<(Entity, &mut Poisoned)>,
) {
    for (entity, mut poisoned) in &mut players {
        if poisoned.0.tick(time.delta()).is_finished() {
            commands.entity(entity).try_remove::<Poisoned>();
        }
    }
}

/// The ground block above a burrowing Tahti Neml shakes
fn shake_ground(
    time: Res<Time>,
    level: Res<CurrentLevel>,
    enemies: Query<(&Body, &Enemy)>,
    mut tiles: Query<(&crate::assets::TileCell, &mut Transform)>,
) {
    let shaking: Vec<(usize, usize)> = enemies
        .iter()
        .filter(|(_, enemy)| {
            enemy.kind == EnemyKind::TahtiNeml && enemy.state == EnemyState::Walking
        })
        .map(|(body, enemy)| {
            let column = (body.position.x / TILE_SIZE).floor().max(0.0) as usize;
            let row = level.0.height() - 1 - (enemy.start.y / TILE_SIZE).floor() as usize;
            (column, row)
        })
        .collect();
    let offset = SHAKE_DISTANCE * (time.elapsed_secs() * 60.0).sin();
    for (cell, mut transform) in &mut tiles {
        let center = crate::physics::tile_center(&level.0, cell.column, cell.row).x;
        let x = if shaking.contains(&(cell.column, cell.row)) {
            center + offset
        } else {
            center
        };
        if (transform.translation.x - x).abs() > f32::EPSILON {
            transform.translation.x = x;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::LevelPath;
    use crate::game::tests_support::{died, flat_level, player_body, set_player};
    use crate::level::{LEVEL_COUNT, Level, Tile, level_path};
    use crate::test_utils::*;

    /// A flat level with a Tahti Neml in the ground, at column 10
    fn play_with_a_tahti_neml() -> App {
        let mut level = flat_level();
        level.set_tile(10, 13, Tile::TahtiNeml);
        let mut app = test_app();
        // Level 2 has no wind, that would change the walking speed
        app.insert_resource(crate::game::LevelNumber(2));
        let path = temp_level_path("tahti_neml");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    fn tahti_neml(app: &mut App) -> (Enemy, Body) {
        let (enemy, body) = app
            .world_mut()
            .query::<(&Enemy, &Body)>()
            .iter(app.world())
            .find(|(enemy, _)| enemy.kind == EnemyKind::TahtiNeml)
            .unwrap();
        (enemy.clone(), *body)
    }

    /// The top of the ground of a flat level, in pixels
    fn ground_top(app: &App) -> f32 {
        let level = &app.world().resource::<CurrentLevel>().0;
        (level.height() - 13) as f32 * TILE_SIZE
    }

    /// Tests R12.22: A Tahti Neml is a small enemy that burrows in the ground, as in the book.
    /// It is 0.2 by 0.08 blocks (as in Table 3). As it burrows, its sprite may overlap with ground blocks
    #[test]
    fn a_tahti_neml_burrows_in_the_ground() {
        let mut app = play_with_a_tahti_neml();
        let (enemy, body) = tahti_neml(&mut app);
        assert_eq!(body.size, Vec2::new(0.2, 0.08) * TILE_SIZE);
        // Its block is ground: it is in the ground, not in a hole
        let level = &app.world().resource::<CurrentLevel>().0;
        assert_eq!(level.tile(10, 13), Tile::Ground);
        let top = ground_top(&app);
        for _ in 0..30 {
            app.update();
            let (_, body) = tahti_neml(&mut app);
            assert!(body.position.y + body.size.y / 2.0 <= top + 0.01);
            assert!(body.position.y > top - TILE_SIZE);
        }
        // It moves
        assert_ne!(tahti_neml(&mut app).1.position.x, body.position.x);
        assert_eq!(enemy.state, EnemyState::Walking);
    }

    /// Tests R12.22.1: When a Tahti Neml moves through the upper layer of the ground, the ground above it shakes
    #[test]
    fn the_ground_above_a_tahti_neml_shakes() {
        let mut app = play_with_a_tahti_neml();
        let mut moved = false;
        for _ in 0..10 {
            app.update();
            let (_, body) = tahti_neml(&mut app);
            let column = (body.position.x / TILE_SIZE).floor() as usize;
            let level = app.world().resource::<CurrentLevel>().0.clone();
            let mut tiles = app
                .world_mut()
                .query::<(&crate::assets::TileCell, &Transform)>();
            for (cell, transform) in tiles.iter(app.world()) {
                let center = crate::physics::tile_center(&level, cell.column, cell.row).x;
                let shifted = (transform.translation.x - center).abs() > 0.01;
                if (cell.column, cell.row) == (column, 13) {
                    moved |= shifted;
                } else {
                    assert!(!shifted, "{cell:?}");
                }
            }
        }
        assert!(moved);
    }

    /// Tests R12.22.2: When the player moves on shaking ground, the Tahti Neml digs up and tries to attack the player
    #[test]
    fn a_tahti_neml_digs_up_when_the_player_moves_on_shaking_ground() {
        let mut app = play_with_a_tahti_neml();
        let (_, body) = tahti_neml(&mut app);
        let top = ground_top(&app);
        let above = Vec2::new(body.position.x, top + crate::game::PLAYER_SIZE.y / 2.0);
        set_player(&mut app, above, Vec2::ZERO);
        // Moving on the shaking ground
        hold(&mut app, KeyCode::ArrowRight);
        app.update();
        release(&mut app, KeyCode::ArrowRight);
        let (enemy, _) = tahti_neml(&mut app);
        assert_eq!(enemy.state, EnemyState::Striking);
        // It comes up, out of the ground, until it reaches the player on top of it
        for _ in 0..10 {
            app.update();
        }
        let mut poisoned = app
            .world_mut()
            .query_filtered::<(), (With<crate::game::Player>, With<Poisoned>)>();
        assert_eq!(poisoned.iter(app.world()).count(), 1);
    }

    /// Tests R12.22.3: When a Tahti Neml touches the player, it injects poison into the player:
    /// the player is 50% slower for 30 seconds
    #[test]
    fn the_poison_of_a_tahti_neml_slows_the_player_down() {
        let mut app = play_with_a_tahti_neml();
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        // Walking speed, before and after being poisoned
        let speed = |app: &mut App| {
            hold(app, KeyCode::ArrowRight);
            app.update();
            let speed = player_body(app).velocity.x;
            release(app, KeyCode::ArrowRight);
            speed
        };
        let healthy = speed(&mut app);
        // The Tahti Neml digs up into the player
        let (_, body) = tahti_neml(&mut app);
        let top = ground_top(&app);
        set_player(
            &mut app,
            Vec2::new(body.position.x, top + crate::game::PLAYER_SIZE.y / 2.0),
            Vec2::ZERO,
        );
        hold(&mut app, KeyCode::ArrowRight);
        app.update();
        release(&mut app, KeyCode::ArrowRight);
        for _ in 0..30 {
            app.update();
        }
        assert!(app.world().get::<Poisoned>(player).is_some());
        assert!(!died(&app));
        let poisoned = speed(&mut app);
        assert!(
            (poisoned - POISON_SLOWDOWN * healthy).abs() < 0.01,
            "{poisoned} {healthy}"
        );
        // After 30 seconds, the poison wears off
        for _ in 0..(30.5 / 0.02) as usize {
            app.update();
        }
        assert!(app.world().get::<Poisoned>(player).is_none());
    }

    /// Tests R12.22.4: As the short-tailed shrew on Earth, which it is most similar to, the Tahti Neml
    /// mostly lives in the cities, in levels 4 and 8, and a few live in the other levels.
    /// Level 3 introduces the Tahti Neml
    #[test]
    fn tahti_neml_mostly_live_in_the_cities() {
        let cities = [4, 8];
        let mut in_cities = 0;
        let mut elsewhere = 0;
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let tahti_nemls = level.find(Tile::TahtiNeml);
            if number < 3 || number == LEVEL_COUNT {
                assert!(tahti_nemls.is_empty(), "level {number}");
                continue;
            }
            assert!(!tahti_nemls.is_empty(), "level {number}");
            for &(column, row) in &tahti_nemls {
                // In the ground
                assert!(
                    level.tile(column as i32, row as i32 - 1) != Tile::Ground,
                    "level {number}"
                );
            }
            if cities.contains(&number) {
                in_cities += tahti_nemls.len();
            } else {
                elsewhere += tahti_nemls.len();
                // A city has more of these than any other level
                assert!(tahti_nemls.len() < 3, "level {number}");
            }
        }
        assert!(in_cities > elsewhere, "{in_cities} {elsewhere}");
        for city in cities {
            let level = Level::load(level_path(city)).unwrap();
            assert!(level.find(Tile::TahtiNeml).len() >= 3, "level {city}");
        }
        assert!(crate::enemies::introduced_enemies(3).contains(&"tahti_neml"));
    }
}
