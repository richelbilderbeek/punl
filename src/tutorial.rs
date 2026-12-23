//! The tutorial level, in which the main character tells the player how to play,
//! in a text balloon.

use crate::app_state::AppState;
use bevy::prelude::*;

/// A text balloon of the main character, which makes it appear the main character is talking
#[derive(Component, Debug)]
pub struct TextBalloon;

/// The text balloons of the tutorial
pub struct TutorialPlugin;

impl Plugin for TutorialPlugin {
    fn build(&self, _app: &mut App) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Action;
    use crate::key_text::Part;
    use crate::test_utils::*;

    fn start_tutorial() -> App {
        let mut app = test_app();
        press(&mut app, KeyCode::KeyT);
        press(&mut app, KeyCode::KeyS);
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    fn start_level_1() -> App {
        let mut app = test_app();
        press(&mut app, KeyCode::Digit1);
        press(&mut app, KeyCode::KeyS);
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    /// Tests R20.1: In the tutorial level, text is displayed via a text balloon from the main character,
    /// making it appear the main character is talking
    #[test]
    fn in_the_tutorial_the_main_character_talks_in_a_text_balloon() {
        let mut app = start_tutorial();
        assert_eq!(count::<TextBalloon>(&mut app), 1);
        // Above the main character, which is in the center of the screen
        let node = app
            .world_mut()
            .query_filtered::<&Node, With<TextBalloon>>()
            .single(app.world())
            .unwrap()
            .clone();
        assert_eq!(node.bottom, percent(50));
        let mut app = start_level_1();
        assert_eq!(count::<TextBalloon>(&mut app), 0);
    }

    /// Tests R20.2: At the start of the tutorial level, the main character says
    /// 'Press [→] to move right', with the symbol of the key to move right.
    /// The text balloon goes away when the player pressed the key to move right
    #[test]
    fn at_the_start_of_the_tutorial_the_main_character_says_how_to_move_right() {
        let mut app = start_tutorial();
        let right = app
            .world()
            .resource::<crate::controls::KeyBindings>()
            .key(Action::Right);
        let parts: Vec<Part> = app
            .world_mut()
            .query::<&Part>()
            .iter(app.world())
            .cloned()
            .collect();
        assert!(parts.contains(&Part::Key(right)));
        assert!(parts.contains(&Part::Text("Press ".to_string())));
        assert!(parts.contains(&Part::Text(" to move right".to_string())));
        press(&mut app, right);
        app.update();
        assert_eq!(count::<TextBalloon>(&mut app), 0);
    }
}
