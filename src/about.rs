//! The About screen.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/punl/screenshots/2026-12-24_release_0_24/about.png" alt="About screen" width="384">

use crate::app_state::{AppState, return_to_menu, screen};
use crate::key_text::key_text;
use bevy::prelude::*;

/// The text on the About screen, with the version of the game, in a language
#[must_use]
pub fn about_text(language: crate::locale::Language) -> String {
    use crate::locale::{text, tr};
    format!(
        "Punl: a 2D Journey\n\n{}\n\n{}\n{}\n\n{WEBSITE}\n\n{}\n\n{}",
        text(
            language,
            "about-version",
            &[("version", env!("CARGO_PKG_VERSION"))]
        ),
        tr(language, "about-description-1"),
        tr(language, "about-description-2"),
        tr(language, "about-license"),
        tr(language, "about-back"),
    )
}

/// Marks the text on the About screen
#[derive(Component)]
pub struct AboutText;

/// The URL of the website of the game
pub const WEBSITE: &str = "https://richelbilderbeek.github.io/punl";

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
        app.init_resource::<OpenedPages>()
            .add_systems(OnEnter(AppState::About), spawn_about)
            .add_systems(Update, return_to_menu.run_if(in_state(AppState::About)))
            .add_observer(open_clicked_link);
    }
}

/// The size of the text on the About screen
const ABOUT_FONT_SIZE: f32 = 19.0;

/// The About text, with the URL of the website as a link: in the color of a link, and underlined
fn spawn_about(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    language: Res<crate::locale::Language>,
) {
    let about_text = about_text(*language);
    let (before, after) = about_text
        .split_once(WEBSITE)
        .expect("The About text has the URL of the website");
    let before = key_text(&mut images, before.trim_end(), ABOUT_FONT_SIZE);
    let after = key_text(&mut images, after.trim_start(), ABOUT_FONT_SIZE);
    // The URL is long: a bit smaller, to fit within the Ardean View
    let link = images.add(crate::svg::outlined_text_image(
        WEBSITE,
        0.8 * ABOUT_FONT_SIZE,
        LINK_COLOR,
    ));
    commands
        .spawn(screen(AppState::About, Color::NONE))
        .with_children(|parent| {
            parent.spawn((AboutText, before));
            parent
                .spawn((
                    AboutText,
                    AboutLink,
                    bevy::ui_widgets::Button,
                    crate::svg::OutlinedText(WEBSITE.to_string()),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_children(|link_node| {
                    link_node.spawn(ImageNode::new(link));
                    link_node.spawn((
                        LinkUnderline,
                        Node {
                            width: percent(100),
                            height: px(2),
                            ..default()
                        },
                        BackgroundColor(Srgba::hex(LINK_COLOR).unwrap_or(Srgba::BLUE).into()),
                    ));
                });
            parent.spawn((AboutText, after));
        });
}

/// Clicking the URL of the website opens a web browser at that page
fn open_clicked_link(
    activate: On<bevy::ui_widgets::Activate>,
    links: Query<&crate::svg::OutlinedText, With<AboutLink>>,
    mut opened: ResMut<OpenedPages>,
) {
    if let Ok(link) = links.get(activate.entity) {
        open_in_web_browser(&link.0);
        opened.0.push(link.0.clone());
    }
}

/// Open a web page in a web browser. Not done in tests
#[cfg(all(not(test), not(target_arch = "wasm32")))]
fn open_in_web_browser(url: &str) {
    if let Err(error) = open::that(url) {
        warn!("Cannot open {url}: {error}");
    }
}

/// Open a web page in a new tab of the web browser that plays the game
#[cfg(all(not(test), target_arch = "wasm32"))]
fn open_in_web_browser(url: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.open_with_url_and_target(url, "_blank");
    }
}

/// In tests, no web browser is opened
#[cfg(test)]
fn open_in_web_browser(_url: &str) {}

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
        // The text is split around the link, in three parts
        assert_eq!(texts.len(), 3);
        assert!(
            texts
                .iter()
                .all(|text| about_text(crate::locale::Language::English).contains(text.as_str()))
        );
        assert_eq!(
            texts.iter().map(String::len).sum::<usize>() + 4,
            about_text(crate::locale::Language::English).len()
        );
    }

    fn link(app: &mut App) -> Entity {
        app.world_mut()
            .query_filtered::<Entity, With<AboutLink>>()
            .single(app.world())
            .unwrap()
    }

    /// Tests R13.11.2: The URL of the game must look clickable,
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

    /// Tests R13.11.3: When the user clicks on the URL of the game's Zensical homepage,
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

    /// Tests R13.11: 'About' only shows (1) information about the game, (2) the URL to the Zensical
    /// pages of the game, (3) the software license and (4) how to return to [the main
    /// menu](#main-menu) screen
    /// Tests R13.11.4: The information about the game is 'Punl: a 2D Journey is a true 2D
    /// platformer, that shows the 1D world view of a 2D character'
    #[test]
    fn about_shows_the_game_its_website_its_license_and_how_to_go_back() {
        let text = about_text(crate::locale::Language::English).replace('\n', " ");
        assert!(text.contains(
            "Punl: a 2D Journey is a true 2D platformer, that shows the 1D world view of a 2D character"
        ));
        assert!(text.contains("https://richelbilderbeek.github.io/punl"));
        assert!(text.contains("GPL-3.0"));
        assert!(text.contains("Press [Escape] to go back to the main menu"));
        assert!(!text.contains("Options"));
        // Nothing else: not the story, nor the sources of inspiration
        for extra in ["Vanizla", "Planiverse"] {
            assert!(!text.contains(extra), "{extra}");
        }
    }

    /// Tests R13.11.1: 'About' shows the version of the game, as in `Cargo.toml`
    #[test]
    fn about_shows_the_version_of_the_game() {
        let version = env!("CARGO_PKG_VERSION");
        assert!(
            about_text(crate::locale::Language::English).contains(&format!("Version {version}"))
        );
    }

    /// Helps to test R5.3: Keys are shown as images of keys, not as words: an arrow key as a key with an arrow on it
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
