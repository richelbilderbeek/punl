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

/// The way a Ra Nifid walks: its direction, -1.0 is west and 1.0 is east,
/// and where it last jumped against a wall, if it did
#[derive(Component, Debug)]
pub struct RaNifidWalk {
    pub direction: f32,
    pub jumped_at: Option<f32>,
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
    use crate::game::tests_support::flat_level;
    use crate::level::{TILE_SIZE, Tile};
    use crate::mobs::Mob;
    use crate::physics::{Body, GRAVITY, JUMP_SPEED, WALK_SPEED};
    use crate::test_utils::{go_to, temp_level_path, test_app};

    /// Play a level with a Ra Nifid at column 10, and a wall of one block high at column 6
    fn play_with_a_ra_nifid() -> App {
        let mut level = flat_level();
        level.set_tile(10, 12, Tile::RaNifid);
        level.set_tile(6, 12, Tile::Ground);
        let mut app = test_app();
        let path = temp_level_path("ra_nifid_walks");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    fn ra_nifid(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Mob>>()
            .single(app.world())
            .unwrap()
    }

    /// Tests R12.27.3: A Ra Nifid can walk and jump
    #[test]
    fn a_ra_nifid_walks_and_jumps() {
        let mut app = play_with_a_ra_nifid();
        let start = ra_nifid(&mut app);
        let mut highest = start.position.y;
        let mut moved = false;
        for _ in 0..200 {
            app.update();
            let body = ra_nifid(&mut app);
            moved |= (body.position.x - start.position.x).abs() > TILE_SIZE;
            highest = highest.max(body.position.y);
        }
        assert!(moved);
        // It jumped, at the wall
        assert!(highest > start.position.y + TILE_SIZE / 2.0);
        // A wall that is too high to jump over makes it turn around
        let mut level = flat_level();
        level.set_tile(10, 12, Tile::RaNifid);
        for row in 4..13 {
            level.set_tile(6, row, Tile::Ground);
        }
        let mut app = test_app();
        let path = temp_level_path("ra_nifid_turns");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        let mut turned = false;
        for _ in 0..300 {
            app.update();
            turned |= app
                .world_mut()
                .query::<&RaNifidWalk>()
                .single(app.world())
                .unwrap()
                .direction
                > 0.0;
        }
        assert!(turned);
    }

    /// Tests R12.27.4: A Ra Nifid walks at twice the speed of the player
    #[test]
    fn a_ra_nifid_walks_at_twice_the_speed_of_the_player() {
        assert!((RA_NIFID_SPEED - 2.0 * WALK_SPEED).abs() < f32::EPSILON);
        let mut app = play_with_a_ra_nifid();
        for _ in 0..3 {
            app.update();
        }
        assert!((ra_nifid(&mut app).velocity.x.abs() - 2.0 * WALK_SPEED).abs() < 0.01);
    }

    /// Tests R12.27.5: A Ra Nifid jumps as high as a player
    #[test]
    fn a_ra_nifid_jumps_as_high_as_a_player() {
        let mut app = play_with_a_ra_nifid();
        let ground = ra_nifid(&mut app).position.y;
        let mut highest = ground;
        for _ in 0..300 {
            app.update();
            highest = highest.max(ra_nifid(&mut app).position.y);
        }
        // As high as a jump of the player: with the same speed, against the same gravity
        let player_jump = JUMP_SPEED * JUMP_SPEED / (2.0 * -GRAVITY);
        assert!(
            ((highest - ground) - player_jump).abs() < 0.1 * player_jump,
            "{}",
            highest - ground
        );
    }
}
