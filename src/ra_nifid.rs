//! The Ra Nifid: a neutral mob, found outside of the cities, that walks and jumps.
//! It walks at twice the speed of the player, and jumps as high as a player:
//! when it walks into a wall, it jumps, and when it still cannot pass, it turns around.
//! It also turns around when it meets a player.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/ra_nifid.svg" alt="ra_nifid" height="64">

use crate::app_state::AppState;
use crate::physics::{Body, JUMP_SPEED, WALK_SPEED};
use bevy::prelude::*;

/// How fast a Ra Nifid walks: twice the speed of the player
pub const RA_NIFID_SPEED: f32 = 2.0 * WALK_SPEED;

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

/// The way a Ra Nifid walks: its direction, -1.0 is west and 1.0 is east,
/// and where it last jumped against a wall, if it did
#[derive(Component, Debug)]
pub struct RaNifidWalk {
    pub direction: f32,
    pub jumped_at: Option<f32>,
    pub state: RaNifidState,
}

pub struct RaNifidPlugin;

impl Plugin for RaNifidPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            walk_and_jump
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<crate::game::CurrentLevel>),
        );
    }
}

/// A Ra Nifid walks, at twice the speed of the player. When it walks into a wall, it jumps,
/// as high as a player. When it still cannot pass, it turns around
fn walk_and_jump(
    time: Res<Time>,
    level: Res<crate::game::CurrentLevel>,
    players: Query<&Body, (With<crate::game::Player>, Without<RaNifidWalk>)>,
    mut ra_nifids: Query<(&mut Body, &mut RaNifidWalk)>,
) {
    for (mut body, mut walk) in &mut ra_nifids {
        // It turns around when it meets a player, instead of pushing the player away
        let mut ahead = *body;
        ahead.position.x += walk.direction;
        if players.iter().any(|player| ahead.overlaps(player)) {
            walk.direction = -walk.direction;
        }
        body.velocity.x = walk.direction * RA_NIFID_SPEED;
        // It turns around at the sides of the level
        let width = level.0.width() as f32 * crate::level::TILE_SIZE;
        let half = body.size.x / 2.0;
        if (walk.direction < 0.0 && body.position.x - half <= 0.0)
            || (walk.direction > 0.0 && body.position.x + half >= width)
        {
            walk.direction = -walk.direction;
            body.velocity.x = walk.direction * RA_NIFID_SPEED;
        }
        let result = crate::physics::step_in_quicksand(&mut body, &level.0, time.delta_secs());
        if result.hit_wall && result.on_ground {
            let x = body.position.x;
            if walk
                .jumped_at
                .is_some_and(|jumped_at| (jumped_at - x).abs() < 1.0)
            {
                // The jump was not high enough: walk the other way
                walk.direction = -walk.direction;
                walk.jumped_at = None;
            } else {
                body.velocity.y = JUMP_SPEED;
                walk.jumped_at = Some(x);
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
    /// Ra Nifid at column 20, from row 13 to 15
    fn burrow_level() -> Level {
        let mut level = Level::new(40, 18);
        for column in 0..40 {
            for row in 13..18 {
                level.set_tile(column, row, Tile::Ground);
            }
        }
        level.set_tile(2, 12, Tile::PlayerStart);
        for row in 13..15 {
            level.set_tile(20, row, Tile::Empty);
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

    /// Tests R12.27.3: A Ra Nifid waits in its burrow: a vertical shaft of 1 block wide and
    /// 3 blocks deep, in which it stands with its head 1 block below the surface
    #[test]
    fn a_ra_nifid_waits_in_its_burrow() {
        let mut app = play(&burrow_level(), "ra_nifid_waits");
        let start = ra_nifid(&mut app);
        assert_eq!(start.position.x, 20.5 * TILE_SIZE);
        assert_eq!(start.position.y + start.size.y / 2.0, SURFACE - TILE_SIZE);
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
        level.set_tile(22, 12, Tile::Ground);
        let mut app = play(&level, "ra_nifid_jumps");
        let ground = SURFACE + TILE_SIZE;
        let mut highest = ground;
        for _ in 0..180 {
            set_player(&mut app, on_the_ground(24.0), Vec2::ZERO);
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
