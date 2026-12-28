//! The 'Game Won' screen, shown after the last level is cleared.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/punl/screenshots/2026-12-21_screens/game_won.png" alt="'Game Won' screen" width="384">

use crate::app_state::{AppState, return_to_menu, screen};
use crate::assets::GameAssets;
use crate::key_text::key_text;
use crate::music::Music;
use bevy::prelude::*;

/// The text on the 'Game Won' screen, in a language
#[must_use]
pub fn game_won_text(language: crate::locale::Language) -> String {
    let line = |key: &str| crate::locale::tr(language, key);
    format!(
        "{}\n\n{}\n\n{}\n{}\n{}\n\n{}",
        line("game-won-title"),
        line("game-won-beaten"),
        line("game-won-story-1"),
        line("game-won-story-2"),
        line("game-won-story-3"),
        line("game-won-back"),
    )
}

/// Marks the text on the 'Game Won' screen
#[derive(Component)]
pub struct GameWonText;

/// Marks the song played on the 'Game Won' screen
#[derive(Component)]
pub struct GameWonMusic;

pub struct GameWonPlugin;

impl Plugin for GameWonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::GameWon), spawn_game_won)
            .add_systems(OnExit(AppState::GameWon), (resume_music, advance_mode))
            .add_systems(Update, return_to_menu.run_if(in_state(AppState::GameWon)));
    }
}

/// Show that the player has beaten the game, and play a happy song
fn spawn_game_won(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    assets: Res<GameAssets>,
    asset_server: Res<AssetServer>,
    run_time: Res<crate::run_time::RunTime>,
    mode: Res<crate::flashbang::GameMode>,
    language: Res<crate::locale::Language>,
) {
    let text = key_text(&mut images, &game_won_text(*language), 24.0);
    let mode = crate::locale::tr(
        *language,
        match *mode {
            crate::flashbang::GameMode::Beginner => "menu-beginner",
            crate::flashbang::GameMode::Expert => "menu-expert",
        },
    );
    let time = crate::run_time::format_time(run_time.total);
    let times = crate::svg::outlined_text(
        &mut images,
        &format!(
            "{}
{}",
            crate::locale::text(*language, "game-won-time", &[("time", &time)]),
            crate::locale::text(*language, "game-won-mode", &[("mode", &mode)]),
        ),
        24.0,
    );
    let world = crate::level_start::world_of_arde(&mut images, &asset_server);
    commands
        .spawn(screen(AppState::GameWon, Color::BLACK))
        .with_children(|parent| {
            parent.spawn((GameWonText, text));
            parent.spawn(times);
            // The texts are above the world of Arde, and do not overlap with it
            parent.spawn(Node {
                width: percent(100),
                aspect_ratio: Some(crate::level_start::WORLD_ASPECT_RATIO),
                flex_shrink: 0.0,
                ..default()
            });
            parent.spawn(world);
        });
    commands.spawn((
        DespawnOnExit(AppState::GameWon),
        GameWonMusic,
        AudioPlayer::new(assets.game_won_music.clone()),
        PlaybackSettings::DESPAWN,
    ));
}

/// After finishing Beginner mode, the game is in Expert mode.
/// After finishing Expert mode, the game stays in Expert mode
fn advance_mode(mut mode: ResMut<crate::flashbang::GameMode>) {
    *mode = crate::flashbang::GameMode::Expert;
}

/// The music of the game, paused when the level was cleared, plays again
fn resume_music(music: Query<&AudioSink, With<Music>>) {
    music.iter().for_each(bevy::audio::AudioSinkPlayback::play);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg::OutlinedText;
    use crate::test_utils::*;

    /// Helps to test R13.21: Clearing the last level shows the 'Game Won' screen: it shows that the player
    #[test]
    fn game_won_screen_shows_that_the_game_is_beaten_and_plays_a_song() {
        let mut app = test_app();
        go_to(&mut app, AppState::GameWon);
        let mut query = app
            .world_mut()
            .query_filtered::<&OutlinedText, With<GameWonText>>();
        assert_eq!(
            query.single(app.world()).unwrap().0,
            game_won_text(crate::locale::Language::English)
        );
        assert!(game_won_text(crate::locale::Language::English).contains("beaten"));
        assert!(game_won_text(crate::locale::Language::English).contains("Punl: a 2D Journey"));
        assert_eq!(count::<GameWonMusic>(&mut app), 1);
        app.update();
        assert_eq!(keys_shown(&mut app), vec![KeyCode::Enter]);
    }

    /// Tests R13.21.1: the 'Game Won' screen shows the story of the game: Yendred travelled
    /// over the land of Arde, eastwards, from Punizla to Vanizla, on the continent of Ajem Kollosh
    #[test]
    fn game_won_screen_shows_the_story() {
        let text = game_won_text(crate::locale::Language::English).replace('\n', " ");
        assert!(text.contains(
            "Yendred travelled over the land of Arde, eastwards, from Punizla to Vanizla, \
             on the continent of Ajem Kollosh"
        ));
    }

    /// Tests R13.21.2: the 'Game Won' screen shows the map of Arde, as on the 'Start level' screen
    #[test]
    fn game_won_screen_shows_the_map_of_arde() {
        let mut app = test_app();
        go_to(&mut app, AppState::GameWon);
        let mut query = app
            .world_mut()
            .query_filtered::<&ImageNode, With<crate::level_start::WorldOfArde>>();
        let map = query.single(app.world()).unwrap();
        assert_eq!(map.image.path().unwrap().to_string(), "sprites/arde.svg");
    }

    /// Helps to test R5.2: Escape goes back to the main menu
    #[test]
    fn enter_goes_back_to_the_menu() {
        let mut app = test_app();
        go_to(&mut app, AppState::GameWon);
        press(&mut app, KeyCode::Enter);
        assert_eq!(state(&app), AppState::Menu);
        assert_eq!(count::<GameWonText>(&mut app), 0);
    }

    fn game_won_texts(app: &mut App) -> String {
        app.world_mut()
            .query::<&OutlinedText>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .collect::<Vec<String>>()
            .join("\n")
    }

    /// Tests R13.21.3: the 'Game Won' screen displays the total time in the run
    #[test]
    fn game_won_screen_shows_the_total_time() {
        let mut app = test_app();
        app.world_mut()
            .resource_mut::<crate::run_time::RunTime>()
            .total = 83.5;
        go_to(&mut app, AppState::GameWon);
        assert!(game_won_texts(&mut app).contains("1:23.5"));
    }

    /// Tests R13.21.4: the 'Game Won' screen displays the game mode, i.e. 'Beginner' or 'Expert'
    #[test]
    fn game_won_screen_shows_the_game_mode() {
        let mut app = test_app();
        go_to(&mut app, AppState::GameWon);
        assert!(game_won_texts(&mut app).contains("Beginner"));
        go_to(&mut app, AppState::Menu);
        app.insert_resource(crate::flashbang::GameMode::Expert);
        go_to(&mut app, AppState::GameWon);
        assert!(game_won_texts(&mut app).contains("Expert"));
    }

    /// Helps to test R4.2: After finishing Beginner mode, the game is in Expert mode,
    /// and after finishing Expert mode, it stays in Expert mode
    #[test]
    fn finishing_a_mode_advances_the_game_mode() {
        let mut app = test_app();
        let mode = |app: &App| *app.world().resource::<crate::flashbang::GameMode>();
        assert_eq!(mode(&app), crate::flashbang::GameMode::Beginner);
        go_to(&mut app, AppState::GameWon);
        go_to(&mut app, AppState::Menu);
        assert_eq!(mode(&app), crate::flashbang::GameMode::Expert);
        go_to(&mut app, AppState::GameWon);
        go_to(&mut app, AppState::Menu);
        assert_eq!(mode(&app), crate::flashbang::GameMode::Expert);
    }
}
