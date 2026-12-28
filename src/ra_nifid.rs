//! The Ra Nifid: a dangerous animal, as in the book, found outside of the cities.
//! It waits in its burrow, a vertical shaft of 1 block wide and 3 blocks deep.
//! When a player comes within 4 blocks of its burrow, it climbs out and dashes at the player,
//! at twice the speed of the player, jumping over walls as high as a player.
//! After 3 seconds, it walks back to its burrow and climbs down into it.
//! Touching it hurts the player.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/ra_nifid.svg" alt="ra_nifid" height="64">

use crate::app_state::AppState;
use crate::physics::{Body, JUMP_SPEED, WALK_SPEED};
use bevy::prelude::*;

/// How fast a Ra Nifid walks: twice the speed of the player
pub const RA_NIFID_SPEED: f32 = 2.0 * WALK_SPEED;

/// How close a player must come to its burrow for a Ra Nifid to come out: 4 blocks
pub const RA_NIFID_REACH: f32 = 4.0 * crate::level::TILE_SIZE;

/// How deep the burrow of a Ra Nifid is: 3 blocks
pub const RA_NIFID_BURROW_DEPTH: f32 = 3.0 * crate::level::TILE_SIZE;

/// How fast a Ra Nifid climbs in its burrow, in pixels per second
pub const RA_NIFID_CLIMB_SPEED: f32 = 96.0;

/// How long a Ra Nifid dashes at the player, in seconds
pub const RA_NIFID_DASH_SECONDS: f32 = 3.0;

/// What a Ra Nifid does
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaNifidState {
    /// It waits in its burrow
    Waiting,
    /// It climbs out of its burrow
    Climbing,
    /// It dashes at the player
    Dashing,
    /// It walks back to its burrow
    Returning,
    /// It climbs down into its burrow
    Descending,
}

/// The way a Ra Nifid walks: its direction, -1.0 is west and 1.0 is east, what it does,
/// and where its burrow is
#[derive(Component, Debug)]
pub struct RaNifidWalk {
    pub direction: f32,
    pub state: RaNifidState,
    /// Where it waits in its burrow
    pub home: Vec2,
    /// How long it has been dashing, in seconds
    pub seconds: f32,
}

pub struct RaNifidPlugin;

impl Plugin for RaNifidPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (walk_and_jump, hurt_players)
                .chain()
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<crate::game::CurrentLevel>),
        );
    }
}

/// A Ra Nifid waits in its burrow. When a player comes near, it climbs out and dashes at the
/// player, jumping over walls. After a while, it walks back and climbs down into its burrow
fn walk_and_jump(
    time: Res<Time>,
    level: Res<crate::game::CurrentLevel>,
    players: Query<&Body, (With<crate::game::Player>, Without<RaNifidWalk>)>,
    mut ra_nifids: Query<(&mut Body, &mut RaNifidWalk)>,
) {
    let seconds = time.delta_secs();
    for (mut body, mut walk) in &mut ra_nifids {
        let home = walk.home;
        let surface = home.y + RA_NIFID_BURROW_DEPTH;
        // The nearest player, by its distance in whole pixels
        let x = body.position.x;
        let nearest = players
            .iter()
            .min_by_key(|player| (player.position.x - x).abs() as i64);
        let climb = RA_NIFID_CLIMB_SPEED * seconds;
        match walk.state {
            RaNifidState::Waiting => {
                if nearest
                    .is_some_and(|player| (player.position.x - home.x).abs() <= RA_NIFID_REACH)
                {
                    walk.state = RaNifidState::Climbing;
                }
            }
            RaNifidState::Climbing => {
                body.position.y = (body.position.y + climb).min(surface);
                if body.position.y >= surface {
                    walk.state = RaNifidState::Dashing;
                    walk.seconds = 0.0;
                }
            }
            RaNifidState::Dashing | RaNifidState::Returning => {
                walk.seconds += seconds;
                if walk.state == RaNifidState::Dashing && walk.seconds >= RA_NIFID_DASH_SECONDS {
                    walk.state = RaNifidState::Returning;
                }
                let target = match (walk.state, nearest) {
                    (RaNifidState::Dashing, Some(player)) => player.position.x,
                    _ => home.x,
                };
                walk.direction = if target >= body.position.x { 1.0 } else { -1.0 };
                body.velocity.x = walk.direction * RA_NIFID_SPEED;
                let back = walk.state == RaNifidState::Returning
                    && (target - body.position.x).abs() <= RA_NIFID_SPEED * seconds;
                if back {
                    body.position.x = home.x;
                    body.velocity = Vec2::ZERO;
                    walk.state = RaNifidState::Descending;
                    continue;
                }
                let result = crate::physics::step_in_quicksand(&mut body, &level.0, seconds);
                if result.hit_wall && result.on_ground {
                    body.velocity.y = JUMP_SPEED;
                }
            }
            RaNifidState::Descending => {
                body.position.y = (body.position.y - climb).max(home.y);
                if body.position.y <= home.y {
                    walk.state = RaNifidState::Waiting;
                }
            }
        }
    }
}

/// Touching a Ra Nifid hurts the player
fn hurt_players(
    mut commands: Commands,
    players: Query<(Entity, &Body), With<crate::game::Player>>,
    ra_nifids: Query<&Body, With<RaNifidWalk>>,
) {
    for ra_nifid in &ra_nifids {
        // Players bounce off it, so it is touched when it is less than a pixel away
        let reach = Body::new(ra_nifid.position, ra_nifid.size + Vec2::splat(2.0));
        for (entity, player) in &players {
            if reach.overlaps(player) {
                commands.entity(entity).try_insert(crate::game::Hurt);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::LevelPath;
    use crate::game::tests_support::set_player;
    use crate::level::{Level, TILE_SIZE, Tile};
    use crate::mobs::Mob;
    use crate::physics::{Body, GRAVITY, JUMP_SPEED, WALK_SPEED};
    use crate::test_utils::{go_to, temp_level_path, test_app};

    /// The top of the ground of `burrow_level`, in pixels
    const SURFACE: f32 = 5.0 * TILE_SIZE;

    /// A flat level of 18 rows, with the top of the ground at row 13, and the burrow of a
    /// Ra Nifid at columns 20 and 21, from row 13 to 15
    fn burrow_level() -> Level {
        let mut level = Level::new(40, 18);
        for column in 0..40 {
            for row in 13..18 {
                level.set_tile(column, row, Tile::Ground);
            }
        }
        level.set_tile(2, 12, Tile::PlayerStart);
        for column in [20, 21] {
            for row in 13..15 {
                level.set_tile(column, row, Tile::Empty);
            }
        }
        level.set_tile(20, 15, Tile::RaNifid);
        level
    }

    /// Play a level, with an invincible player
    fn play(level: &Level, name: &str) -> App {
        let mut app = test_app();
        let path = temp_level_path(name);
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.insert_resource(crate::developer::DeveloperInvincible(true));
        app.update();
        app
    }

    fn ra_nifid(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Mob>>()
            .single(app.world())
            .unwrap()
    }

    fn state(app: &mut App) -> RaNifidState {
        app.world_mut()
            .query::<&RaNifidWalk>()
            .single(app.world())
            .unwrap()
            .state
    }

    /// Where a player stands on the ground, at a column
    fn on_the_ground(column: f32) -> Vec2 {
        Vec2::new(
            column * TILE_SIZE,
            SURFACE + crate::game::PLAYER_SIZE.y / 2.0,
        )
    }

    /// Tests R12.27.3: A Ra Nifid waits in its burrow: a vertical shaft of 2 blocks wide and
    /// 3 blocks deep, in which it stands with its head 1.4 blocks below the surface
    #[test]
    fn a_ra_nifid_waits_in_its_burrow() {
        let mut app = play(&burrow_level(), "ra_nifid_waits");
        let start = ra_nifid(&mut app);
        // In the middle of its shaft, which is at columns 20 and 21
        assert_eq!(start.position.x, 21.0 * TILE_SIZE);
        let head = start.position.y + start.size.y / 2.0;
        assert!((head - (SURFACE - 1.4 * TILE_SIZE)).abs() < 0.01, "{head}");
        for _ in 0..100 {
            set_player(&mut app, on_the_ground(4.0), Vec2::ZERO);
            app.update();
        }
        assert_eq!(ra_nifid(&mut app).position, start.position);
        assert_eq!(state(&mut app), RaNifidState::Waiting);
    }

    /// Tests R12.27.4: When a player comes within 4 blocks of its burrow, a Ra Nifid climbs out
    /// and dashes at the player, at twice the speed of the player
    #[test]
    fn a_ra_nifid_dashes_at_a_player_near_its_burrow() {
        assert!((RA_NIFID_SPEED - 2.0 * WALK_SPEED).abs() < f32::EPSILON);
        let mut app = play(&burrow_level(), "ra_nifid_dashes");
        let mut out = false;
        let mut fastest: f32 = 0.0;
        for _ in 0..120 {
            set_player(&mut app, on_the_ground(24.0), Vec2::ZERO);
            app.update();
            let body = ra_nifid(&mut app);
            out |= body.position.y - body.size.y / 2.0 >= SURFACE - 0.01;
            if state(&mut app) == RaNifidState::Dashing {
                fastest = fastest.max(body.velocity.x);
            }
        }
        assert!(out);
        // To the east, at the player
        assert!((fastest - 2.0 * WALK_SPEED).abs() < 0.01, "{fastest}");
    }

    /// Tests R12.27.5: While dashing, a Ra Nifid jumps over walls, as high as a player
    #[test]
    fn a_dashing_ra_nifid_jumps_over_walls() {
        let mut level = burrow_level();
        // A wall, one block east of its burrow
        level.set_tile(23, 12, Tile::Ground);
        let mut app = play(&level, "ra_nifid_jumps");
        // Where its middle is when it stands on the ground
        let ground = SURFACE + crate::organisms::Organism::RaNifid.size().y / 2.0;
        let mut highest = ground;
        for _ in 0..180 {
            set_player(&mut app, on_the_ground(25.0), Vec2::ZERO);
            app.update();
            if state(&mut app) == RaNifidState::Dashing {
                highest = highest.max(ra_nifid(&mut app).position.y);
            }
        }
        // As high as a jump of the player: with the same speed, against the same gravity
        let player_jump = JUMP_SPEED * JUMP_SPEED / (2.0 * -GRAVITY);
        assert!(
            ((highest - ground) - player_jump).abs() < 0.1 * player_jump,
            "{}",
            highest - ground
        );
    }

    /// Tests R12.27.6: After dashing for 3 seconds, a Ra Nifid walks back to its burrow and
    /// climbs down into it
    #[test]
    fn a_ra_nifid_goes_back_into_its_burrow() {
        let mut app = play(&burrow_level(), "ra_nifid_returns");
        let start = ra_nifid(&mut app);
        for _ in 0..60 {
            set_player(&mut app, on_the_ground(23.0), Vec2::ZERO);
            app.update();
        }
        assert_ne!(state(&mut app), RaNifidState::Waiting);
        // The player is far away now
        let mut returned = false;
        for _ in 0..900 {
            set_player(&mut app, on_the_ground(37.0), Vec2::ZERO);
            app.update();
            returned |= state(&mut app) == RaNifidState::Returning;
        }
        assert!(returned);
        assert_eq!(state(&mut app), RaNifidState::Waiting);
        let back = ra_nifid(&mut app);
        assert!((back.position - start.position).length() < 0.01);
    }
}
