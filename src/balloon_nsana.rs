//! Nsana on balloons, that travel high above the player along the direction of the wind,
//! in every level with wind: toward the west in level 1, toward the east in levels 5 to 8. Like everything with a body, they cast shadows:
//! the player sees these shadows move over the ground, in the same direction as the wind.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/player_1_balloon.svg" alt="player_1_balloon" height="128">

use bevy::prelude::*;

use crate::app_state::AppState;
use crate::game::{LevelNumber, Player};
use crate::level::TILE_SIZE;
use crate::physics::Body;

/// An nsana on a balloon, travelling with the wind
#[derive(Component, Debug)]
pub struct BalloonNsana;

/// The top of the ground at a place in a level, in pixels: the top of the highest solid block
/// there, or the bottom of the level when there is none. Outside the level, as at its edge
#[must_use]
pub fn ground_below(level: &crate::level::Level, x: f32) -> f32 {
    // Outside the level, the ground is as at its edge
    let column = ((x / TILE_SIZE).floor() as i32).clamp(0, level.width() as i32 - 1);
    (0..level.height() as i32)
        .find(|&row| level.tile(column, row).is_solid())
        .map_or(0.0, |row| (level.height() as i32 - row) as f32 * TILE_SIZE)
}

/// How high the middle of an nsana on a balloon is, when it is as high above the ground as
/// it should be: above the highest ground near it
#[must_use]
pub fn wanted_height(level: &crate::level::Level, x: f32) -> f32 {
    let ground = [-BALLOON_LOOKAHEAD, 0.0, BALLOON_LOOKAHEAD]
        .into_iter()
        .map(|offset| ground_below(level, x + offset))
        .fold(f32::NEG_INFINITY, f32::max);
    ground + BALLOON_CLEARANCE + BALLOON_SIZE.y / 2.0
}

/// How high above the ground the nsana on balloons travel, from the ground to their bottom:
/// higher than the top of a player at the highest point of a jump, with half a block to spare,
/// and low enough that their shadows still reach the ground with the sun low
pub const BALLOON_CLEARANCE: f32 = crate::game::PLAYER_SIZE.y
    + crate::physics::JUMP_SPEED * crate::physics::JUMP_SPEED / (2.0 * -crate::physics::GRAVITY)
    + TILE_SIZE / 2.0;

/// How fast the nsana on balloons go up or down, to stay as high above the ground, in pixels
/// per second
pub const BALLOON_CLIMB_SPEED: f32 = 2.0 * TILE_SIZE;

/// When an nsana on a balloon is further than this from the height it should be at, in pixels,
/// it is put there at once. The ground goes up or down 1 block at a time
const BALLOON_SNAP_DISTANCE: f32 = 3.0 * TILE_SIZE;

/// How far ahead and behind an nsana on a balloon looks for the highest ground, in pixels,
/// so that it rises before it is above higher ground
const BALLOON_LOOKAHEAD: f32 = 2.0 * TILE_SIZE;

/// How far from the player, to the west and the east, the nsana on balloons travel:
/// one that passed the player this far, comes back at the other side
pub const BALLOON_RANGE: f32 = 16.0 * TILE_SIZE;

/// The size of an nsana on a balloon: the nsana below, and the balloon above it
pub const BALLOON_SIZE: Vec2 = Vec2::new(TILE_SIZE, 4.0 * TILE_SIZE);

/// Where the nsana on balloons start, compared to the player, along the wind: two of them
const STARTS: [f32; 2] = [-6.0 * TILE_SIZE, 6.0 * TILE_SIZE];

pub struct BalloonNsanaPlugin;

impl Plugin for BalloonNsanaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (spawn_balloons, travel_with_the_wind)
                .chain()
                .run_if(in_state(AppState::Playing)),
        );
    }
}

/// In a level with wind, nsana on balloons travel high above the player
fn spawn_balloons(
    mut commands: Commands,
    asset_server: Option<Res<AssetServer>>,
    level_number: Option<Res<LevelNumber>>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    players: Query<&Body, With<Player>>,
    balloons: Query<(), With<BalloonNsana>>,
    level: Option<Res<crate::game::CurrentLevel>>,
) {
    let wind = crate::wind::wind_of(
        level_number.map_or(1, |number| number.0),
        tutorial.is_some(),
    );
    // Once the level is there, as they travel high above its ground
    let Some(level) = level else {
        return;
    };
    let wanted = wind != 0.0 && balloons.is_empty();
    for (player, start) in players
        .iter()
        .take(1)
        .filter(|_| wanted)
        .flat_map(|player| STARTS.map(|start| (player, start)))
    {
        let x = player.position.x + start;
        let position = Vec2::new(x, wanted_height(&level.0, x));
        let image = asset_server
            .as_ref()
            .map_or_else(Handle::default, |server| {
                server.load("sprites/player_1_balloon.svg")
            });
        commands.spawn((
            BalloonNsana,
            DespawnOnExit(AppState::Playing),
            Body::new(position, BALLOON_SIZE),
            Sprite {
                image,
                custom_size: Some(BALLOON_SIZE),
                ..default()
            },
            Transform::from_translation(position.extend(0.5)),
        ));
    }
}

/// Where an nsana on a balloon is after a time in the wind: to the right in a westerly,
/// to the left in an easterly
fn moved_by_wind(x: f32, wind: f32, delta_seconds: f32) -> f32 {
    x + wind * delta_seconds
}

/// The nsana on balloons travel with the wind, at the speed of the wind.
/// One that passed the player far enough, comes back at the other side
fn travel_with_the_wind(
    time: Res<Time>,
    level_number: Option<Res<LevelNumber>>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    players: Query<&Body, (With<Player>, Without<BalloonNsana>)>,
    mut balloons: Query<(&mut Body, &mut Transform), With<BalloonNsana>>,
    level: Option<Res<crate::game::CurrentLevel>>,
) {
    let wind = crate::wind::wind_of(
        level_number.map_or(1, |number| number.0),
        tutorial.is_some(),
    );
    // Where the player is, or else nowhere to travel around
    let player = players.iter().next().map(|player| player.position.x);
    for (mut body, mut transform) in balloons.iter_mut().filter(|_| player.is_some()) {
        let player_x = player.unwrap_or_default();
        body.position.x = moved_by_wind(body.position.x, wind, time.delta_secs());
        let away = body.position.x - player_x;
        let wrapped = away.abs() > BALLOON_RANGE;
        if wrapped {
            body.position.x = player_x - away.signum() * BALLOON_RANGE;
        }
        // It stays as high above the ground, going up and down slowly. It is there at once when
        // it comes back at the other side, far away, or when it is far too high or too low,
        // which is only so when it has just been spawned for another level
        if let Some(level) = &level {
            let wanted = wanted_height(&level.0, body.position.x);
            let climb = BALLOON_CLIMB_SPEED * time.delta_secs();
            let far_off = (wanted - body.position.y).abs() > BALLOON_SNAP_DISTANCE;
            body.position.y = if wrapped || far_off {
                wanted
            } else {
                body.position.y + (wanted - body.position.y).clamp(-climb, climb)
            };
        }
        transform.translation.x = body.position.x;
        transform.translation.y = body.position.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::{LevelNumber, LevelPath, Player};
    use crate::level::{TILE_SIZE, level_path};
    use crate::physics::Body;
    use crate::test_utils::{go_to, test_app};

    fn play_level(number: usize) -> App {
        let mut app = test_app();
        app.insert_resource(LevelNumber(number));
        app.insert_resource(LevelPath(level_path(number).into()));
        go_to(&mut app, AppState::Playing);
        for _ in 0..3 {
            app.update();
        }
        app
    }

    fn balloons(app: &mut App) -> Vec<Body> {
        app.world_mut()
            .query_filtered::<&Body, With<BalloonNsana>>()
            .iter(app.world())
            .copied()
            .collect()
    }

    fn player(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    /// Tests R17.7.5: In the levels with wind, there are nsana on balloon travelling high above
    /// the player, along the direction of the wind. Due to this, the player can see shadows move
    /// on the ground, in the same direction as the wind. They travel in every level with wind,
    /// toward the west in level 1, toward the east in levels 5 to 8
    #[test]
    fn nsana_on_balloons_travel_with_the_wind() {
        // Not in a level without wind
        let mut app = play_level(4);
        assert_eq!(balloons(&mut app).len(), 0);
        // In level 1, toward the west
        let mut app = play_level(1);
        let start = balloons(&mut app);
        assert_ne!(start.len(), 0);
        for _ in 0..30 {
            app.update();
        }
        assert!(balloons(&mut app)[0].position.x < start[0].position.x);
        // In levels 5 to 8, toward the east
        for number in 5..=8 {
            let mut app = play_level(number);
            let start = balloons(&mut app);
            assert_ne!(start.len(), 0, "level {number}");
            for _ in 0..30 {
                app.update();
            }
            assert!(balloons(&mut app)[0].position.x > start[0].position.x);
        }
        // High above the player, in a level with wind
        let mut app = play_level(6);
        let start = balloons(&mut app);
        assert_ne!(start.len(), 0);
        let player = player(&mut app);
        for balloon in &start {
            assert!(balloon.position.y > player.position.y + 4.0 * TILE_SIZE);
        }
        // Along the direction of the wind, from the west to the east
        for _ in 0..30 {
            app.update();
        }
        let later = balloons(&mut app);
        assert!(later[0].position.x > start[0].position.x);
        // Their shadows move over the ground, with them
        let level = crate::level::Level::load(level_path(6)).unwrap();
        let sun = crate::ardean_view::sun_angle(6, false);
        let shadow_of = |balloon: &Body| {
            let caster = [(balloon.position, balloon.size / 2.0)];
            let with = crate::light::shadow_rows(&level, &caster, player.position, sun);
            let without = crate::light::shadow_rows(&level, &[], player.position, sun);
            let ground = |rows: &[crate::light::ShadowRow]| {
                rows.iter()
                    .filter(|row| (row.y - player.position.y).abs() < TILE_SIZE)
                    .map(|row| row.to - row.from)
                    .sum::<f32>()
            };
            ground(&with) > ground(&without)
        };
        assert!(shadow_of(&start[0]));
        // When the player goes on to the east, they come back at the west side
        let far = player.position + Vec2::new(40.0 * TILE_SIZE, 0.0);
        crate::game::tests_support::set_player(&mut app, far, Vec2::ZERO);
        app.update();
        let player_x = crate::game::tests_support::player_body(&mut app).position.x;
        for balloon in balloons(&mut app) {
            assert!((balloon.position.x - player_x).abs() <= BALLOON_RANGE + 1.0);
        }
    }

    /// Tests R17.7.19: The nsana on balloons travel toward where the wind blows: to the right in
    /// a westerly, to the left in an easterly
    #[test]
    fn nsana_on_balloons_travel_toward_where_the_wind_blows() {
        assert!(moved_by_wind(0.0, crate::wind::wind_at(15.0), 1.0) > 0.0);
        assert!(moved_by_wind(0.0, crate::wind::wind_at(3.0), 1.0) < 0.0);
    }

    /// A flat level of 200 blocks wide, with the top of the ground at row 15 of 20,
    /// played as level 1, which has wind, with the player walking
    fn play_flat_level_with_wind() -> App {
        let mut level = crate::level::Level::new(200, 20);
        for column in 0..200 {
            for row in 15..20 {
                level.set_tile(column, row, crate::level::Tile::Ground);
            }
        }
        level.set_tile(20, 14, crate::level::Tile::PlayerStart);
        let path = crate::test_utils::temp_level_path("balloons");
        level.save(&path).unwrap();
        let mut app = test_app();
        app.insert_resource(LevelNumber(1));
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        for _ in 0..30 {
            app.update();
        }
        app
    }

    /// The top of the ground of `play_flat_level_with_wind`, in pixels
    const GROUND: f32 = 5.0 * TILE_SIZE;

    /// Tests R17.7.20: The nsana that are travelling by balloon fly above the maximum height a
    /// player can jump, from [#155](https://github.com/richelbilderbeek/punl/issues/155)
    #[test]
    fn nsana_on_balloons_fly_above_where_a_player_can_jump() {
        use crate::physics::{GRAVITY, JUMP_SPEED};
        let highest_jump = JUMP_SPEED * JUMP_SPEED / (2.0 * -GRAVITY);
        let reach = GROUND + crate::game::PLAYER_SIZE.y + highest_jump;
        let mut app = play_flat_level_with_wind();
        assert_ne!(balloons(&mut app).len(), 0);
        for balloon in balloons(&mut app) {
            let bottom = balloon.position.y - balloon.size.y / 2.0;
            assert!(bottom > reach, "{bottom} {reach}");
        }
        // Also in the levels with wind, where the ground goes up and down
        for number in [1, 5, 6, 7, 8] {
            let mut app = play_level(number);
            crate::test_utils::hold(&mut app, KeyCode::ArrowRight);
            for _ in 0..300 {
                app.update();
                let level = app
                    .world()
                    .resource::<crate::game::CurrentLevel>()
                    .0
                    .clone();
                for balloon in balloons(&mut app) {
                    let ground = ground_below(&level, balloon.position.x);
                    let bottom = balloon.position.y - balloon.size.y / 2.0;
                    let reach = ground + crate::game::PLAYER_SIZE.y + highest_jump;
                    assert!(bottom > reach, "level {number}: {bottom} {reach}");
                }
            }
        }
    }

    /// Tests R17.7.21: The shadows of the nsana that are travelling by balloon reach the
    /// ground, from [#155](https://github.com/richelbilderbeek/punl/issues/155)
    #[test]
    fn the_shadows_of_nsana_on_balloons_reach_the_ground() {
        let mut app = play_flat_level_with_wind();
        let level = app
            .world()
            .resource::<crate::game::CurrentLevel>()
            .0
            .clone();
        // Also with the lowest sun, in the morning and in the evening
        for sun in [
            crate::ardean_view::sun_angle(1, false),
            crate::ardean_view::sun_angle(5, false),
            crate::ardean_view::sun_angle(9, false),
        ] {
            let direction = crate::light::sun_direction(sun);
            for balloon in balloons(&mut app) {
                // Just above the ground, where the sunbeam through the nsana, at the bottom,
                // hits it
                let nsana = balloon.position - Vec2::new(0.0, balloon.size.y / 2.0 - 1.0);
                let height = nsana.y - GROUND;
                let point = nsana - direction * (height - 0.5) / direction.y;
                let caster = [(balloon.position, balloon.size / 2.0)];
                assert!(crate::light::is_in_shadow(&level, &caster, point, sun));
                assert!(!crate::light::is_in_shadow(&level, &[], point, sun));
                let rows = crate::light::shadow_rows(&level, &caster, point, sun);
                assert!(crate::light::is_in_2d_shadow(&rows, point));
            }
        }
    }

    /// Tests R17.7.22: The nsana that are travelling by balloon are visible in the Ardean View,
    /// from [#155](https://github.com/richelbilderbeek/punl/issues/155)
    #[test]
    fn nsana_on_balloons_are_visible_in_the_ardean_view() {
        let mut app = play_flat_level_with_wind();
        let level = app
            .world()
            .resource::<crate::game::CurrentLevel>()
            .0
            .clone();
        let player = player(&mut app).position;
        let distance = crate::ardean_view::SIGHT_DISTANCE;
        for balloon in balloons(&mut app) {
            // Above the player, within sight
            let above = Vec2::new(player.x, balloon.position.y);
            assert!(above.distance(player) < distance);
            let thing = [(above, crate::ardean_view::Thing::BalloonNsana)];
            assert_ne!(
                crate::ardean_view::view_colors(&level, &thing, player, distance),
                crate::ardean_view::view_colors(&level, &[], player, distance)
            );
        }
        // The Ardean View of the game sees them: it changes when they are above the player,
        // compared to when these are far away
        let colors_with = |app: &mut App, x: f32| {
            let mut balloons = app
                .world_mut()
                .query_filtered::<&mut Body, With<BalloonNsana>>();
            for mut balloon in balloons.iter_mut(app.world_mut()) {
                balloon.position.x = x;
            }
            app.update();
            let handle = app
                .world_mut()
                .query_filtered::<&Mesh2d, With<crate::ardean_view::ArdeanView>>()
                .single(app.world())
                .unwrap()
                .0
                .clone();
            format!(
                "{:?}",
                app.world()
                    .resource::<Assets<Mesh>>()
                    .get(&handle)
                    .unwrap()
                    .attribute(Mesh::ATTRIBUTE_COLOR)
            )
        };
        let above = colors_with(&mut app, player.x);
        let far_away = colors_with(&mut app, player.x + BALLOON_RANGE - TILE_SIZE);
        assert_ne!(above, far_away);
    }
}
