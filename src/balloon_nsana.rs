//! Nsana on balloons, that travel high above the player along the direction of the wind,
//! in the levels with wind. Like everything with a body, they cast shadows:
//! the player sees these shadows move over the ground, in the same direction as the wind.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/player_1_balloon.svg" alt="player_1_balloon" height="128">

use bevy::prelude::*;

/// An nsana on a balloon, travelling with the wind
#[derive(Component, Debug)]
pub struct BalloonNsana;

pub struct BalloonNsanaPlugin;

impl Plugin for BalloonNsanaPlugin {
    fn build(&self, _app: &mut App) {}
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
    /// on the ground, in the same direction as the wind
    #[test]
    fn nsana_on_balloons_travel_with_the_wind() {
        // Not in a level without wind
        let mut app = play_level(1);
        assert_eq!(balloons(&mut app).len(), 0);
        // High above the player, in the level with wind
        let mut app = play_level(crate::wind::WIND_LEVEL);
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
        let level = crate::level::Level::load(level_path(crate::wind::WIND_LEVEL)).unwrap();
        let sun = crate::ardean_view::sun_angle(crate::wind::WIND_LEVEL, false);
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
    }
}
