//! The wind on Arde. The weather is very regular: the mornings are calm, in the afternoon a wind
//! blows from the west, the evenings are calm again, and before dawn a wind blows from the east.
//! The journey takes one day, from the early morning in level 1 to the evening in level 9,
//! so the wind follows the time of day, as in the book:
//!
//!  * level 1, early morning: the easterly of the night dies away, a mild wind from the east
//!  * levels 2 to 4, morning: no wind
//!  * level 5, around noon: the westerly begins, a mild wind from the west
//!  * levels 6 and 7, afternoon: a strong wind from the west
//!  * level 8, evening: the westerly dies down, a mild wind from the west
//!  * level 9, after sunset: no wind
//!
//! The wind pushes the player and the enemies

/// How much faster walking eastwards goes in a strong wind, and how much slower walking westwards,
/// in pixels per second
pub const WIND_SPEED: f32 = 0.3 * crate::physics::WALK_SPEED;

/// A mild wind is half as strong as a strong wind
pub const MILD_WIND_SPEED: f32 = WIND_SPEED / 2.0;

/// How far a raindrop moves to the east as it falls a distance down, in a wind.
/// Rain always falls down: in the strongest wind, it slants at most
/// `crate::rain::MAXIMUM_RAIN_ANGLE` degrees, so it never goes horizontally
#[must_use]
pub fn rain_slant(wind: f32) -> f32 {
    let most = crate::rain::MAXIMUM_RAIN_ANGLE.to_radians().tan();
    (wind / WIND_SPEED * 0.4).clamp(-most, most)
}

/// The hour of the day, from midnight, that the easterly wind stops: mid-morning
pub const EASTERLY_END: f32 = 10.0;

/// The hour of the day that the westerly wind starts: just before noon
pub const WESTERLY_START: f32 = 11.0;

/// The hour of the day of the sunset
pub const SUNSET: f32 = 18.0;

/// The hour of the day that the westerly wind stops: after sunset
pub const WESTERLY_END: f32 = 19.0;

/// The hour of the day that the easterly wind starts: just before midnight
pub const EASTERLY_START: f32 = 23.0;

/// The wind at an hour of the day (from 0.0 to 24.0), in pixels per second.
/// East is to the right, and west is to the left, so the journey goes to the right.
/// A wind is named after where it comes from: a westerly blows toward the east, to the right,
/// and has a positive speed; an easterly blows toward the west, to the left,
/// and has a negative speed. In between, from mid-morning until just before noon,
/// and from after sunset until just before midnight, there is no wind
#[must_use]
pub fn wind_at(hour: f32) -> f32 {
    if (WESTERLY_START..WESTERLY_END).contains(&hour) {
        WIND_SPEED
    } else if !(EASTERLY_END..EASTERLY_START).contains(&hour) {
        -WIND_SPEED
    } else {
        0.0
    }
}

/// The wind in a level, in pixels per second: positive when it blows eastwards,
/// that is from the west, negative when it blows westwards, that is from the east.
/// The tutorial level has no wind
#[must_use]
pub fn wind_of(level: usize, tutorial: bool) -> f32 {
    if tutorial {
        return 0.0;
    }
    match level {
        1 => -MILD_WIND_SPEED,
        5 | 8 => MILD_WIND_SPEED,
        6 | 7 => WIND_SPEED,
        _ => 0.0,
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
    use bevy::prelude::*;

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
    }

    /// Tests R17.7.1: In level 1, in the early morning, the easterly of the night dies away:
    /// a mild wind blows from the east
    #[test]
    fn in_level_1_a_mild_wind_blows_from_the_east() {
        // From the east, so blowing westwards
        assert!((wind_of(1, false) + MILD_WIND_SPEED).abs() < f32::EPSILON);
        // The player walks faster westwards, and slower eastwards
        assert!(walked(1, KeyCode::ArrowLeft) > walked(3, KeyCode::ArrowLeft) + 1.0);
        assert!(walked(1, KeyCode::ArrowRight) + 1.0 < walked(3, KeyCode::ArrowRight));
    }

    /// Tests R17.7.2: In levels 2 to 4, in the morning, there is no wind
    #[test]
    fn in_levels_2_to_4_there_is_no_wind() {
        for level in 2..=4 {
            assert!(wind_of(level, false).abs() < f32::EPSILON, "level {level}");
        }
        assert!((walked(4, KeyCode::ArrowRight) - walked(3, KeyCode::ArrowRight)).abs() < 0.01);
    }

    /// Tests R17.7.6: In level 5, around noon, the westerly begins: a mild wind blows from the west
    #[test]
    fn in_level_5_a_mild_wind_blows_from_the_west() {
        assert!((wind_of(5, false) - MILD_WIND_SPEED).abs() < f32::EPSILON);
    }

    /// Tests R17.7.7: In levels 6 and 7, in the afternoon, the westerly is strongest:
    /// a strong wind blows from the west
    #[test]
    fn in_levels_6_and_7_a_strong_wind_blows_from_the_west() {
        for level in 6..=7 {
            assert!((wind_of(level, false) - WIND_SPEED).abs() < f32::EPSILON);
        }
        // The player walks faster eastwards, and slower westwards
        assert!(walked(6, KeyCode::ArrowRight) > walked(3, KeyCode::ArrowRight) + 1.0);
        assert!(walked(6, KeyCode::ArrowLeft) + 1.0 < walked(3, KeyCode::ArrowLeft));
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
        let wind = wind_of(6, false);
        assert!(walk(1.0, wind) > walk(1.0, 0.0) + 1.0);
        assert!(walk(-1.0, wind) + 1.0 < walk(-1.0, 0.0));
    }

    /// Tests R17.7.8: In level 8, in the evening, the westerly dies down:
    /// a mild wind blows from the west
    #[test]
    fn in_level_8_a_mild_wind_blows_from_the_west() {
        assert!((wind_of(8, false) - MILD_WIND_SPEED).abs() < f32::EPSILON);
    }

    /// Tests R17.7.9: In level 9, after sunset, there is no wind
    #[test]
    fn in_level_9_there_is_no_wind() {
        assert!(wind_of(9, false).abs() < f32::EPSILON);
    }

    /// Tests R17.7.10: A mild wind is half as strong as a strong wind. The strong wind is as strong
    /// as the former wind of level 4, 0.3 times the walking speed
    #[test]
    fn a_mild_wind_is_half_a_strong_wind() {
        assert!((MILD_WIND_SPEED * 2.0 - WIND_SPEED).abs() < f32::EPSILON);
        assert!((WIND_SPEED - 0.3 * crate::physics::WALK_SPEED).abs() < f32::EPSILON);
    }

    /// Tests R17.7.11: The tutorial level has no wind
    #[test]
    fn the_tutorial_level_has_no_wind() {
        for level in 1..=LEVEL_COUNT {
            assert!(wind_of(level, true).abs() < f32::EPSILON, "level {level}");
        }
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

    /// The raindrops on the screen, a while after starting a level
    fn shown(level: usize) -> Vec<crate::rain::Raindrop> {
        let mut app = test_app();
        app.insert_resource(crate::game::LevelNumber(level));
        go_to(&mut app, AppState::Playing);
        app.update();
        let mut query = app.world_mut().query::<&crate::rain::Raindrop>();
        query.iter(app.world()).copied().collect()
    }

    /// Tests R17.7.3: Wind is shown in 2 ways: by slanted raindrops and by waves in water (see
    /// R17.7.23). The raindrops are slanted along the wind direction: in level 4 (calm) the rain
    /// falls straight down, and in level 6 (strong westerly) it slants toward the east
    #[test]
    fn the_wind_is_shown_by_slanting_rain_and_by_waves() {
        // The waves, see R17.7.23
        assert!(crate::waves::wave_height(wind_of(6, false)) > 0.0);
        assert!(crate::waves::wave_height(wind_of(4, false)).abs() < f32::EPSILON);
        // Without wind, in level 4, raindrops fall straight down
        assert!(shown(4).iter().all(|drop| drop.slant.abs() < f32::EPSILON));
        // In the strong westerly of level 6, raindrops slant toward the east,
        // the direction the wind blows to
        let mut app = test_app();
        app.insert_resource(crate::game::LevelNumber(6));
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

    /// Tests R17.7.12: In the game, east is to the right and west is to the left: the journey goes
    /// east, from Punizla to Vanizla, so the player walks to the right
    #[test]
    fn east_is_to_the_right() {
        // The 'right' key makes the player walk toward the east: its x increases
        assert!(walked_signed(3, KeyCode::ArrowRight) > 0.0);
        assert!(walked_signed(3, KeyCode::ArrowLeft) < 0.0);
        // The Arde page: the journey goes from Punizla in the west to Vanizla in the east
        let page = std::fs::read_to_string("docs/arde.md").unwrap();
        assert!(page.contains("from Punizla in the west to Vanizla in the east"));
    }

    /// How far the player walks in a level, in pixels: positive to the right
    fn walked_signed(level: usize, key: KeyCode) -> f32 {
        let mut app = test_app();
        let path = temp_level_path(&format!("wind_signed_{level}_{key:?}"));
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
        player_body(&mut app).position.x - start
    }

    /// Tests R17.7.13: A wind is named after where it comes from: a westerly comes from the west
    /// and blows toward the east, an easterly comes from the east and blows toward the west
    #[test]
    fn a_wind_is_named_after_where_it_comes_from() {
        // A westerly blows toward the east, to the right: positive
        assert!(wind_at(WESTERLY_START) > 0.0);
        // An easterly blows toward the west, to the left: negative
        assert!(wind_at(0.0) < 0.0);
    }

    /// Tests R17.7.14: From just before noon until after sunset, the wind blows from the west,
    /// toward the east: it blows to the right, in the direction of the journey
    #[test]
    fn from_just_before_noon_until_after_sunset_the_wind_blows_to_the_right() {
        const { assert!(WESTERLY_START < 12.0 && WESTERLY_START > 10.5) };
        const { assert!(WESTERLY_END > SUNSET) };
        for hour in [11.0, 12.0, 15.0, SUNSET, 18.9] {
            assert!((wind_at(hour) - WIND_SPEED).abs() < f32::EPSILON, "{hour}");
        }
    }

    /// Tests R17.7.15: From just before midnight until mid-morning, the wind blows from the east,
    /// toward the west: it blows to the left, against the direction of the journey
    #[test]
    fn from_just_before_midnight_until_mid_morning_the_wind_blows_to_the_left() {
        for hour in [23.0, 23.9, 0.0, 3.0, 6.0, 9.9] {
            assert!((wind_at(hour) + WIND_SPEED).abs() < f32::EPSILON, "{hour}");
        }
    }

    /// Tests R17.7.16: In between, from mid-morning until just before noon, and from after
    /// sunset until just before midnight, there is no wind
    #[test]
    fn in_between_there_is_no_wind() {
        for hour in [10.0, 10.5, 10.9, 19.0, 20.0, 22.9] {
            assert!(wind_at(hour).abs() < f32::EPSILON, "{hour}");
        }
    }

    /// Tests R17.7.17: In a wind that blows to the right, walking to the right goes faster and
    /// walking to the left goes slower. In a wind that blows to the left, it is the other way
    /// around
    #[test]
    fn walking_with_the_wind_is_faster_and_against_it_slower() {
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
        let westerly = wind_at(15.0);
        let easterly = wind_at(3.0);
        assert!(walk(1.0, westerly) > walk(1.0, 0.0) + 1.0);
        assert!(walk(-1.0, westerly) + 1.0 < walk(-1.0, 0.0));
        assert!(walk(-1.0, easterly) > walk(-1.0, 0.0) + 1.0);
        assert!(walk(1.0, easterly) + 1.0 < walk(1.0, 0.0));
    }

    /// Tests R17.7.18: The raindrops slant toward where the wind blows: toward the right in a
    /// westerly, toward the left in an easterly
    #[test]
    fn raindrops_slant_toward_where_the_wind_blows() {
        assert!(rain_slant(wind_at(15.0)) > 0.0);
        assert!(rain_slant(wind_at(3.0)) < 0.0);
        assert!(rain_slant(wind_at(20.0)).abs() < f32::EPSILON);
    }
}
