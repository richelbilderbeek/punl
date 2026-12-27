//! The wind on Arde. The weather is very regular: the mornings are calm, in the afternoon a wind
//! blows from the west, the evenings are calm again, and before dawn a wind blows from the east.
//! The journey takes one day, so only level 4, reached in the afternoon, has wind:
//! it pushes the player and the enemies eastwards. The wind is shown only by slanting rain,
//! see `crate::rain`; wind streaks are never shown

use bevy::prelude::*;

/// The level that is reached in the afternoon, in which a wind blows from the west
pub const WIND_LEVEL: usize = 4;

/// How much faster walking eastwards goes in the wind, and how much slower walking westwards,
/// in pixels per second
pub const WIND_SPEED: f32 = 0.3 * crate::physics::WALK_SPEED;

/// How far a raindrop moves to the east as it falls a distance down, in a wind.
/// Rain always falls down: in the strongest wind, it slants at most
/// `crate::rain::MAXIMUM_RAIN_ANGLE` degrees, so it never goes horizontally
#[must_use]
pub fn rain_slant(wind: f32) -> f32 {
    let most = crate::rain::MAXIMUM_RAIN_ANGLE.to_radians().tan();
    (wind / WIND_SPEED * 0.4).clamp(-most, most)
}

/// The wind in a level, in pixels per second: positive when it blows eastwards,
/// that is from the west. The tutorial level has no wind
#[must_use]
pub fn wind_of(level: usize, tutorial: bool) -> f32 {
    if level == WIND_LEVEL && !tutorial {
        WIND_SPEED
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::LevelPath;
    use crate::game::tests_support::{flat_level, player_body, set_player};
    use crate::level::{LEVEL_COUNT, TILE_SIZE};
    use crate::test_utils::*;

    /// Tests R17.7: The journey takes one day: the player starts early in the morning, in level 1,
    /// and reaches the other side of the continent in the evening, in level 9
    /// Tests R17.7.4: As on [the Arde page](arde.md), the weather is very regular: the mornings are
    /// calm, in the afternoon a wind blows from the west, the evenings are calm again, and before
    /// dawn a wind blows from the east
    #[test]
    fn the_journey_takes_one_day_with_wind_in_the_afternoon() {
        let page = std::fs::read_to_string("docs/arde.md").unwrap();
        assert!(page.contains("in the afternoon a wind blows from the west"));
        assert_eq!(LEVEL_COUNT, 9);
        // Only the level in the afternoon has wind: from the west, so blowing eastwards
        for level in 1..=LEVEL_COUNT {
            let wind = wind_of(level, false);
            if level == WIND_LEVEL {
                assert!(wind > 0.0, "level {level}");
            } else {
                assert!(wind.abs() < f32::EPSILON, "level {level}");
            }
        }
        assert!(wind_of(WIND_LEVEL, true).abs() < f32::EPSILON);
    }

    /// How far the player walks in a level, in pixels, from the middle of a flat level
    fn walked(level: usize, key: KeyCode) -> f32 {
        let mut app = test_app();
        let path = temp_level_path(&format!("wind_{level}_{key:?}"));
        flat_level().save(&path).unwrap();
        app.insert_resource(LevelPath(path))
            .insert_resource(crate::game::LevelNumber(level));
        go_to(&mut app, AppState::Playing);
        app.update();
        let y = player_body(&mut app).position.y;
        set_player(&mut app, Vec2::new(20.0 * TILE_SIZE, y), Vec2::ZERO);
        app.update();
        let start = player_body(&mut app).position.x;
        hold(&mut app, key);
        for _ in 0..20 {
            app.update();
        }
        (player_body(&mut app).position.x - start).abs()
    }

    /// Tests R17.7.1: Level 4 is reached in the afternoon: in level 4, a wind blows from the west
    #[test]
    fn in_level_4_a_wind_blows_from_the_west() {
        // The player walks faster eastwards, and slower westwards
        assert!(walked(4, KeyCode::ArrowRight) > walked(3, KeyCode::ArrowRight) + 1.0);
        assert!(walked(4, KeyCode::ArrowLeft) + 1.0 < walked(3, KeyCode::ArrowLeft));
        // So do the walking enemies
        let mut level = crate::level::Level::new(40, 5);
        for column in 0..40 {
            level.set_tile(column, 4, crate::level::Tile::Ground);
        }
        let walk = |direction: f32, wind: f32| {
            let mut body = crate::physics::Body::new(
                Vec2::new(20.0 * TILE_SIZE, TILE_SIZE * 1.5),
                Vec2::splat(TILE_SIZE),
            );
            let mut moving = direction;
            let start = body.position.x;
            for _ in 0..20 {
                crate::physics::walk_step(&mut body, &mut moving, &level, 1.0 / 60.0, wind);
            }
            (body.position.x - start).abs()
        };
        let wind = wind_of(WIND_LEVEL, false);
        assert!(walk(1.0, wind) > walk(1.0, 0.0) + 1.0);
        assert!(walk(-1.0, wind) + 1.0 < walk(-1.0, 0.0));
    }

    /// Tests R17.7.2: Level 8 is reached in the evening, which is calm: in level 8, there is no wind
    #[test]
    fn in_level_8_there_is_no_wind() {
        assert!(wind_of(8, false).abs() < f32::EPSILON);
        assert!((walked(8, KeyCode::ArrowRight) - walked(3, KeyCode::ArrowRight)).abs() < 0.01);
    }

    /// The raindrops on the screen, a while after starting a level
    fn shown(level: usize) -> Vec<crate::rain::Raindrop> {
        let mut app = test_app();
        app.insert_resource(crate::game::LevelNumber(level));
        go_to(&mut app, AppState::Playing);
        app.update();
        let mut query = app.world_mut().query::<&crate::rain::Raindrop>();
        query.iter(app.world()).copied().collect()
    }

    /// Tests R17.7.3: The wind is shown only by the raindrops, that fall slanting toward the east
    #[test]
    fn the_wind_is_shown_by_slanting_rain() {
        // Without wind, raindrops fall straight down
        assert!(shown(3).iter().all(|drop| drop.slant.abs() < f32::EPSILON));
        // In the wind, raindrops slant toward the east
        let mut app = test_app();
        app.insert_resource(crate::game::LevelNumber(WIND_LEVEL));
        go_to(&mut app, AppState::Playing);
        app.update();
        let drops = |app: &mut App| -> Vec<crate::rain::Raindrop> {
            let mut query = app.world_mut().query::<&crate::rain::Raindrop>();
            query.iter(app.world()).copied().collect()
        };
        let drops_before = drops(&mut app);
        assert!(drops_before.iter().all(|drop| drop.slant > 0.0));
        app.update();
        app.update();
        // Moving east: further to the right, or wrapped around to the left of the screen
        for (before, after) in drops_before.iter().zip(drops(&mut app)) {
            assert!(
                after.x > before.x || after.x < before.x - 50.0,
                "{} {}",
                before.x,
                after.x
            );
        }
    }

    /// Tests R17.7.5: Wind streaks are never shown: wind is never indicated by lines flying over
    /// the screen, also not in the 'Opening sequence'
    #[test]
    fn wind_streaks_are_never_shown() {
        for (state, level) in [(AppState::Playing, WIND_LEVEL), (AppState::Opening, 1)] {
            let mut app = test_app();
            app.insert_resource(crate::game::LevelNumber(level));
            go_to(&mut app, state);
            for _ in 0..3 {
                app.update();
            }
            // A wind streak was a thin, standing, faint white line of 1 by 28 pixels
            let mut query = app.world_mut().query::<&Node>();
            assert!(!query.iter(app.world()).any(|node| {
                matches!((node.width, node.height), (Val::Px(1.0), Val::Px(28.0)))
            }));
        }
    }
}
