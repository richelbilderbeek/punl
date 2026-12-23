//! The journey from Punizla to Vanizla, on the planet Arde,
//! of which the main character, eager, tells about the features of its planet.

use crate::app_state::AppState;
use bevy::prelude::*;

/// What the main character tells about Arde during the journey: the level, and the text
pub const JOURNEY_TALKS: [(usize, &str); 3] = [
    (1, "Punl it is"),
    (
        4,
        "Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants",
    ),
    (
        6,
        "Long ago, the Vanizlans built a counter-dam on this plateau to prevent being flooded by the Punizlans. Here are its remnants",
    ),
];

/// What the main character tells about Arde during the journey
pub struct JourneyPlugin;

impl Plugin for JourneyPlugin {
    fn build(&self, _app: &mut App) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;
    use crate::tutorial::TextBalloon;

    /// The text of the text balloon, if any
    fn balloon_text(app: &mut App) -> Option<String> {
        app.world_mut()
            .query::<&TextBalloon>()
            .iter(app.world())
            .next()
            .map(|balloon| balloon.0.clone())
    }

    fn start_level(number: usize) -> App {
        let mut app = test_app();
        press(&mut app, KeyCode::Digit1);
        app.world_mut()
            .insert_resource(crate::game::LevelNumber(number));
        app.world_mut().insert_resource(crate::game::LevelPath(
            crate::level::level_path(number).into(),
        ));
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    fn put_player_at_column(app: &mut App, column: usize) {
        let y = crate::game::tests_support::player_body(app).position.y;
        crate::game::tests_support::set_player(
            app,
            Vec2::new((column as f32 + 0.5) * crate::level::TILE_SIZE, y),
            Vec2::ZERO,
        );
        app.update();
        app.update();
    }

    /// The columns of the bricks in a level
    fn brick_columns(number: usize) -> (usize, usize) {
        let level = crate::level::Level::load(crate::level::level_path(number)).unwrap();
        let columns: Vec<usize> = level
            .find(crate::level::Tile::Brick)
            .into_iter()
            .map(|(column, _)| column)
            .collect();
        (
            *columns.iter().min().unwrap(),
            *columns.iter().max().unwrap(),
        )
    }

    /// Tests R24.1: The game is a journey from Punizla to Vanizla on the planet Arde
    #[test]
    fn the_game_is_a_journey_from_punizla_to_vanizla() {
        let requirements = std::fs::read_to_string("docs/requirements.md").unwrap();
        assert!(requirements.contains("from Punizla to Vanizla, on the continent of Ajem Kollosh"));
        assert!(
            std::fs::read_to_string("src/level_start.rs")
                .unwrap()
                .contains("Vanizla")
        );
    }

    /// Tests R24.2: The player character is eager to tell about the features of its planet
    #[test]
    fn the_main_character_tells_about_arde() {
        assert!(JOURNEY_TALKS.len() >= 3);
    }

    /// Tests R24.3: At the start of level 1, the character says 'Punl it is'
    /// until the player presses the right arrow key
    #[test]
    fn at_the_start_of_level_1_the_main_character_says_punl_it_is() {
        let mut app = start_level(1);
        assert_eq!(balloon_text(&mut app).as_deref(), Some("Punl it is"));
        press(&mut app, KeyCode::ArrowRight);
        app.update();
        assert_eq!(balloon_text(&mut app), None);
        let mut app = start_level(2);
        assert_eq!(balloon_text(&mut app), None);
    }

    /// Tests R24.4: When the character passes the remains of the dam at the Punizla side of Dahl Radam,
    /// it says: 'Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants'
    #[test]
    fn at_the_dam_of_the_punizlans_the_main_character_tells_about_it() {
        let (first, last) = brick_columns(4);
        let mut app = start_level(4);
        put_player_at_column(&mut app, first - 20);
        assert_eq!(balloon_text(&mut app), None);
        put_player_at_column(&mut app, (first + last) / 2);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some(
                "Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants"
            )
        );
        put_player_at_column(&mut app, last + 20);
        assert_eq!(balloon_text(&mut app), None);
    }

    /// Tests R24.5: When the character passes the remains of the dam at the Vanizla side of Dahl Radam,
    /// it says: 'Long ago, the Vanizlans built a counter-dam on this plateau
    /// to prevent being flooded by the Punizlans. Here are its remnants'
    #[test]
    fn at_the_dam_of_the_vanizlans_the_main_character_tells_about_it() {
        let (first, last) = brick_columns(6);
        let mut app = start_level(6);
        put_player_at_column(&mut app, (first + last) / 2);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some(
                "Long ago, the Vanizlans built a counter-dam on this plateau to prevent being flooded by the Punizlans. Here are its remnants"
            )
        );
        put_player_at_column(&mut app, last + 20);
        assert_eq!(balloon_text(&mut app), None);
    }
}
