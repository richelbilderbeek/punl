//! The About screen.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/screenshots/2026-12-21_screens/about.png" alt="About screen" width="384">

use crate::app_state::{AppState, return_to_menu, screen};
use crate::key_text::key_text;
use bevy::prelude::*;

/// The text on the About screen, with the version of the game
pub const ABOUT_TEXT: &str = concat!(
    "Super Ardean Brothers

Version ",
    env!("CARGO_PKG_VERSION"),
    "

Super Ardean Brothers is a true 2D platformer,
that shows the 1D world view of a 2D character.
The brothers travel over the land of Arde, eastwards,
from Vanizla to Kollosh, on the continent of Ajam Kollosh.
The levels scroll from left to right: from west to east.

Inspired by Super Mario Bros. by Nintendo,
which is not affiliated with this game,
and by the book 'The Planiverse' by A. K. Dewdney.

https://richelbilderbeek.github.io/super_ardean_brothers

License: GPL-3.0

Press [Escape] to go back to the main menu"
);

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

    /// Tests R2.8: The game makes clear somewhere what the story is
    #[test]
    fn about_tells_the_story() {
        let text = ABOUT_TEXT.replace('\n', " ");
        assert!(text.contains(
            "The brothers travel over the land of Arde, eastwards, from Vanizla to Kollosh, \
             on the continent of Ajam Kollosh. The levels scroll from left to right: \
             from west to east."
        ));
    }

    /// Tests R10.11: 'About' shows information about the game, the URL to the website,
    /// the software license and how to return to the main menu screen
    #[test]
    fn about_shows_the_game_its_website_its_license_and_how_to_go_back() {
        let text = ABOUT_TEXT.replace('\n', " ");
        assert!(text.contains(
            "Super Ardean Brothers is a true 2D platformer, that shows the 1D world view of a 2D character"
        ));
        assert!(text.contains("https://richelbilderbeek.github.io/super_ardean_brothers"));
        assert!(text.contains("GPL-3.0"));
        assert!(text.contains("Press [Escape] to go back to the main menu"));
        assert!(!text.contains("Controls"));
    }

    /// Tests R10.11.1: 'About' shows the version of the game, as in `Cargo.toml`
    #[test]
    fn about_shows_the_version_of_the_game() {
        let version = env!("CARGO_PKG_VERSION");
        assert!(ABOUT_TEXT.contains(&format!("Version {version}")));
    }

    #[test]
    fn about_screen_shows_keys_as_images_of_keys() {
        let mut app = test_app();
        go_to(&mut app, AppState::About);
        app.update();
        let keys = keys_shown(&mut app);
        assert_eq!(keys, vec![KeyCode::Escape]);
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
