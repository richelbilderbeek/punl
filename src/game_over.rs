//! The 'Game Over' screen, shown when a player without lives left dies.
//! It shows which player died, that for this player the game is over,
//! and plays 5 seconds of sad music. Then the other player plays, if there is one left,
//! else the game goes back to the menu.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/punl/screenshots/2026-12-21_screens/game_over.png" alt="'Game Over' screen" width="384">

use crate::app_state::{AppState, screen};
use crate::assets::GameAssets;
use crate::level_start::go_to_level_of;
use crate::music::Music;
use crate::players::Players;
use crate::svg::outlined_text;
use bevy::prelude::*;

/// How long the 'Game Over' screen is shown, in seconds
pub const GAME_OVER_SECONDS: f32 = 5.0;

/// Marks the text on the 'Game Over' screen
#[derive(Component)]
pub struct GameOverText;

/// Marks the sad music on the 'Game Over' screen
#[derive(Component)]
pub struct GameOverMusic;

/// Marks the sprite of the player on the 'Game Over' screen
#[derive(Component)]
pub struct GameOverSprite;

/// The time until the 'Game Over' screen closes
#[derive(Resource, Debug)]
pub struct GameOverTimer(pub Timer);

pub struct GameOverPlugin;

impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::GameOver), spawn_game_over)
            .add_systems(
                Update,
                wait_after_game_over.run_if(in_state(AppState::GameOver)),
            );
    }
}

/// The texts on the 'Game Over' screen
#[must_use]
pub fn game_over_texts(players: &Players, language: crate::locale::Language) -> [String; 2] {
    [
        crate::locale::text(
            language,
            "player",
            &[("number", &players.number().to_string())],
        ),
        crate::locale::tr(language, "game-over"),
    ]
}

/// Show that the game is over for this player, and play sad music
fn spawn_game_over(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    assets: Res<GameAssets>,
    players: Res<Players>,
    music: Query<Entity, With<Music>>,
    asset_server: Res<AssetServer>,
    language: Res<crate::locale::Language>,
) {
    let sprite = asset_server.load(format!("sprites/player_{}.svg", players.number()));
    music
        .iter()
        .for_each(|entity| commands.entity(entity).try_despawn());
    let mut texts = Vec::new();
    for text in game_over_texts(&players, *language) {
        texts.push(outlined_text(&mut images, &text, 48.0));
    }
    commands
        .spawn(screen(AppState::GameOver, Color::BLACK))
        .with_children(|parent| {
            for text in texts {
                parent.spawn((GameOverText, text));
            }
            // The sprite of the player, at the bottom-right
            parent.spawn((
                GameOverSprite,
                ImageNode::new(sprite),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(0),
                    bottom: px(0),
                    width: px(128),
                    height: px(128),
                    ..default()
                },
            ));
        });
    commands.spawn((
        DespawnOnExit(AppState::GameOver),
        GameOverMusic,
        AudioPlayer::new(assets.game_over_music.clone()),
        PlaybackSettings::DESPAWN,
    ));
    commands.insert_resource(GameOverTimer(Timer::from_seconds(
        GAME_OVER_SECONDS,
        TimerMode::Once,
    )));
}

/// After the sad music, the other player plays, if there is one left. Else, back to the menu
fn wait_after_game_over(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<GameOverTimer>,
    mut players: ResMut<Players>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    players.next();
    if players.anyone_left() {
        go_to_level_of(&players, &mut commands);
        next_state.set(AppState::LevelStart);
    } else {
        next_state.set(AppState::Menu);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg::OutlinedText;
    use crate::test_utils::*;

    fn texts(app: &mut App) -> Vec<String> {
        let mut query = app
            .world_mut()
            .query_filtered::<&OutlinedText, With<GameOverText>>();
        query.iter(app.world()).map(|text| text.0.clone()).collect()
    }

    fn wait(app: &mut App) {
        for _ in 0..((GAME_OVER_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
    }

    /// Tests R13.18: When a player without lives left dies, a 'Game Over' screen is shown
    /// Tests R13.18.1: The 'Game Over' screen shows which player died, that for this player the
    /// game is over, and the player's sprite at the bottom-right of the screen
    /// Tests R13.18.2: The 'Game Over' screen plays 5 seconds of sad music. After 5 seconds, the
    /// 'Game Over' screen closes
    /// Tests R13.19: When the 'Game Over' screen closes, the game goes back to [the main
    /// menu](#main-menu)
    #[test]
    fn game_over_shows_the_player_and_plays_sad_music_then_goes_to_the_menu() {
        let mut app = test_app();
        let mut players = Players::new(1);
        players.game_over[0] = true;
        app.insert_resource(players);
        go_to(&mut app, AppState::GameOver);
        assert_eq!(texts(&mut app), vec!["Player 1", "Game Over"]);
        assert_eq!(count::<GameOverMusic>(&mut app), 1);
        assert_eq!(count::<Music>(&mut app), 0);
        wait(&mut app);
        assert_eq!(state(&app), AppState::Menu);
    }

    #[test]
    fn the_sprite_of_the_player_is_at_the_bottom_right() {
        let mut app = test_app();
        go_to(&mut app, AppState::GameOver);
        let mut query = app
            .world_mut()
            .query_filtered::<(&ImageNode, &Node), With<GameOverSprite>>();
        let (image, node) = query.single(app.world()).unwrap();
        assert_eq!(
            image.image.path().unwrap().to_string(),
            "sprites/player_1.svg"
        );
        assert_eq!(node.position_type, PositionType::Absolute);
        assert_eq!(node.right, px(0));
        assert_eq!(node.bottom, px(0));
    }

    #[test]
    fn after_game_over_the_other_player_plays() {
        let mut app = test_app();
        let mut players = Players::new(2);
        players.game_over[0] = true;
        players.levels[1] = 3;
        app.insert_resource(players);
        go_to(&mut app, AppState::GameOver);
        wait(&mut app);
        assert_eq!(state(&app), AppState::LevelStart);
        assert_eq!(app.world().resource::<Players>().number(), 2);
        assert_eq!(
            *app.world().resource::<crate::game::LevelNumber>(),
            crate::game::LevelNumber(3)
        );
    }
}
