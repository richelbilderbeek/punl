//! The About screen.

use crate::app_state::{AppState, return_to_menu, screen};
use crate::key_text::key_text;
use bevy::prelude::*;

/// The text on the About screen
pub const ABOUT_TEXT: &str = "Super Ardean Brothers

A platformer inspired by a famous platform game,
made with Rust and the Bevy game engine.

Controls:
[ArrowLeft] [ArrowRight]: walk
[Space]: jump
[ShiftLeft]: run
[F2] [F3]: zoom in and out
[F4]: skip to the next level
[Escape]: back to the menu

Source code and license (GPL-3.0):
https://github.com/richelbilderbeek/super_ardean_brothers

Press [Enter] or [Escape] to go back";

/// Marks the text on the About screen
#[derive(Component)]
pub struct AboutText;

pub struct AboutPlugin;

impl Plugin for AboutPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::About), spawn_about)
            .add_systems(Update, return_to_menu.run_if(in_state(AppState::About)));
    }
}

fn spawn_about(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let text = key_text(&mut images, ABOUT_TEXT, 22.0);
    commands
        .spawn(screen(AppState::About, Color::NONE))
        .with_children(|parent| {
            parent.spawn((AboutText, text));
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg::OutlinedText;
    use crate::test_utils::*;

    #[test]
    fn about_screen_shows_the_about_text() {
        let mut app = test_app();
        go_to(&mut app, AppState::About);
        let mut query = app
            .world_mut()
            .query_filtered::<&OutlinedText, With<AboutText>>();
        let texts: Vec<_> = query.iter(app.world()).map(|text| text.0.clone()).collect();
        assert_eq!(texts, vec![ABOUT_TEXT.to_string()]);
    }

    #[test]
    fn about_text_describes_the_game_and_shows_no_controls() {
        assert!(ABOUT_TEXT.contains(
            "Super Ardean Brothers is a true 2D platformer,\nthat shows the 1D world\nhow a 2D character would see it"
        ));
        assert!(!ABOUT_TEXT.contains("Controls"));
        assert!(!ABOUT_TEXT.contains("walk"));
    }

    #[test]
    fn about_text_mentions_the_game_and_bevy() {
        assert!(ABOUT_TEXT.contains("Super Ardean Brothers"));
        assert!(ABOUT_TEXT.contains("Bevy"));
    }

    #[test]
    fn about_screen_shows_keys_as_images_of_keys() {
        let mut app = test_app();
        go_to(&mut app, AppState::About);
        app.update();
        let keys = keys_shown(&mut app);
        for key in [
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::Space,
            KeyCode::ShiftLeft,
            KeyCode::F2,
            KeyCode::F3,
            KeyCode::F4,
            KeyCode::Escape,
            KeyCode::Enter,
        ] {
            assert!(keys.contains(&key), "{key:?} is shown");
        }
        assert!(!ABOUT_TEXT.contains("Arrow keys"));
    }

    #[test]
    fn leaving_the_about_screen_removes_it() {
        let mut app = test_app();
        go_to(&mut app, AppState::About);
        press(&mut app, KeyCode::Enter);
        assert_eq!(state(&app), AppState::Menu);
        assert_eq!(count::<AboutText>(&mut app), 0);
    }
}
