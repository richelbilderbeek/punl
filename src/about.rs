//! The About screen.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/screenshots/2026-12-23_release_0_21/about.png" alt="About screen" width="384">

use crate::app_state::{AppState, return_to_menu, screen};
use crate::key_text::key_text;
use bevy::prelude::*;

/// The text on the About screen, with the version of the game
pub const ABOUT_TEXT: &str = concat!(
    "Punl: a 2D Journey

Version ",
    env!("CARGO_PKG_VERSION"),
    "

Punl: a 2D Journey is a true 2D platformer,
that shows the 1D world view of a 2D character.

https://richelbilderbeek.github.io/super_ardean_brothers

License: GPL-3.0

Press [Escape] to go back to the main menu"
);

/// Marks the text on the About screen
#[derive(Component)]
pub struct AboutText;

/// The URL of the website of the game
pub const WEBSITE: &str = "https://richelbilderbeek.github.io/super_ardean_brothers";

/// The URL of the website, that can be clicked
#[derive(Component)]
pub struct AboutLink;

/// The line under the URL of the website, as under a link on a web page
#[derive(Component)]
pub struct LinkUnderline;

/// The color of a link, as on a web page
pub const LINK_COLOR: &str = "#4080ff";

/// The web pages opened by clicking a link
#[derive(Resource, Debug, Default)]
pub struct OpenedPages(pub Vec<String>);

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
        assert_eq!(texts.join("\n\n"), ABOUT_TEXT);
    }

    fn link(app: &mut App) -> Entity {
        app.world_mut()
            .query_filtered::<Entity, With<AboutLink>>()
            .single(app.world())
            .unwrap()
    }

    /// Tests R12.11.2: The URL of the game must look clickable,
    /// similar to how other HTML elements indicate that they are clickable
    #[test]
    fn the_url_looks_clickable() {
        let mut app = test_app();
        go_to(&mut app, AppState::About);
        let link = link(&mut app);
        // A button, in the color of a link, and underlined
        assert!(app.world().get::<bevy::ui_widgets::Button>(link).is_some());
        let text = app.world().get::<OutlinedText>(link).unwrap();
        assert_eq!(text.0, WEBSITE);
        assert_eq!(count::<LinkUnderline>(&mut app), 1);
        assert_ne!(LINK_COLOR, crate::svg::TEXT_COLOR);
    }

    /// Tests R12.11.3: When the user clicks on the URL of the game's Zensical homepage,
    /// the game opens a web browser at that page
    #[test]
    fn clicking_the_url_opens_a_web_browser_at_that_page() {
        let mut app = test_app();
        go_to(&mut app, AppState::About);
        let entity = link(&mut app);
        app.world_mut()
            .trigger(bevy::ui_widgets::Activate { entity });
        app.update();
        assert_eq!(
            app.world().resource::<OpenedPages>().0,
            vec![WEBSITE.to_string()]
        );
    }

    /// Tests R12.11: 'About' only shows information about the game, the URL to the website,
    /// the software license and how to return to the main menu screen
    #[test]
    fn about_shows_the_game_its_website_its_license_and_how_to_go_back() {
        let text = ABOUT_TEXT.replace('\n', " ");
        assert!(text.contains(
            "Punl: a 2D Journey is a true 2D platformer, that shows the 1D world view of a 2D character"
        ));
        assert!(text.contains("https://richelbilderbeek.github.io/super_ardean_brothers"));
        assert!(text.contains("GPL-3.0"));
        assert!(text.contains("Press [Escape] to go back to the main menu"));
        assert!(!text.contains("Controls"));
        // Nothing else: not the story, nor the sources of inspiration
        for extra in ["Vanizla", "Planiverse"] {
            assert!(!text.contains(extra), "{extra}");
        }
    }

    /// Tests R12.11.1: 'About' shows the version of the game, as in `Cargo.toml`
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
