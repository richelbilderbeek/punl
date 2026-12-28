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

/// How high above the player the nsana on balloons travel: 7 blocks
pub const BALLOON_HEIGHT: f32 = 7.0 * TILE_SIZE;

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
) {
    let wind = crate::wind::wind_of(
        level_number.map_or(1, |number| number.0),
        tutorial.is_some(),
    );
    let wanted = wind != 0.0 && balloons.is_empty();
    for (player, start) in players
        .iter()
        .take(1)
        .filter(|_| wanted)
        .flat_map(|player| STARTS.map(|start| (player, start)))
    {
        let position = player.position + Vec2::new(start, BALLOON_HEIGHT);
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
        if away.abs() > BALLOON_RANGE {
            body.position.x = player_x - away.signum() * BALLOON_RANGE;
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
}
