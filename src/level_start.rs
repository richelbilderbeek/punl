//! The 'Start level' screen, shown before every level is played:
//! it shows which player plays, the lives that player has left, and the level.
//! The screen is mostly black, without music.

use crate::app_state::{AppState, escape_to_menu, screen};
use crate::game::{LevelNumber, LevelPath};
use crate::level::level_path;
use crate::menu::Menu;
use crate::music::Music;
use crate::players::{Players, level_name};
use crate::svg::outlined_text;
use bevy::prelude::*;
use std::path::PathBuf;

/// How long the 'Start level' screen is shown, in seconds
pub const LEVEL_START_SECONDS: f32 = 2.0;

/// Marks the text on the 'Start level' screen
#[derive(Component)]
pub struct LevelStartText;

/// Marks the sprite of the player on the 'Start level' screen
#[derive(Component)]
pub struct LevelStartSprite;

/// The time until the level starts
#[derive(Resource, Debug)]
pub struct LevelStartTimer(pub Timer);

pub struct LevelStartPlugin;

impl Plugin for LevelStartPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Players>()
            .add_systems(
                OnTransition {
                    exited: AppState::Menu,
                    entered: AppState::LevelStart,
                },
                start_new_game,
            )
            .add_systems(OnEnter(AppState::LevelStart), spawn_level_start)
            .add_systems(
                Update,
                (wait_for_level_start, escape_to_menu).run_if(in_state(AppState::LevelStart)),
            );
    }
}

/// The texts on the 'Start level' screen
pub fn level_start_texts(players: &Players, level_number: usize) -> [String; 3] {
    [
        format!("Player {}", players.number()),
        format!("Lives: {}", players.lives()),
        format!("Level {}", level_name(level_number)),
    ]
}

/// Play the level of the player that plays now
pub fn go_to_level_of(players: &Players, commands: &mut Commands) {
    commands.insert_resource(LevelNumber(players.level()));
    commands.insert_resource(LevelPath(PathBuf::from(level_path(players.level()))));
}

/// Start a game for as many players as the menu says, at level 1
fn start_new_game(mut commands: Commands, menu: Res<Menu>) {
    let players = Players::new(menu.player_count());
    go_to_level_of(&players, &mut commands);
    commands.insert_resource(players);
}

/// Show which player plays, with how many lives, at which level. There is no music
fn spawn_level_start(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    players: Res<Players>,
    level_number: Res<LevelNumber>,
    music: Query<Entity, With<Music>>,
    asset_server: Res<AssetServer>,
) {
    music
        .iter()
        .for_each(|entity| commands.entity(entity).try_despawn());
    let mut texts = Vec::new();
    for text in level_start_texts(&players, level_number.0) {
        texts.push(outlined_text(&mut images, &text, 48.0));
    }
    let sprite = asset_server.load(format!("sprites/player_{}.svg", players.number()));
    commands
        .spawn(screen(AppState::LevelStart, Color::BLACK))
        .with_children(|parent| {
            // The sprite of the player, left of the text
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(32),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        LevelStartSprite,
                        ImageNode::new(sprite),
                        Node {
                            width: px(128),
                            height: px(128),
                            ..default()
                        },
                    ));
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(16),
                        ..default()
                    })
                    .with_children(|column| {
                        for text in texts {
                            column.spawn((LevelStartText, text));
                        }
                    });
                });
        });
    commands.insert_resource(LevelStartTimer(Timer::from_seconds(
        LEVEL_START_SECONDS,
        TimerMode::Once,
    )));
}

/// After a while, the level starts
fn wait_for_level_start(
    time: Res<Time>,
    mut timer: ResMut<LevelStartTimer>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        next_state.set(AppState::Playing);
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
            .query_filtered::<&OutlinedText, With<LevelStartText>>();
        query.iter(app.world()).map(|text| text.0.clone()).collect()
    }

    #[test]
    fn starting_a_game_shows_player_1_with_3_lives_at_level_1_without_music() {
        let mut app = test_app();
        press(&mut app, KeyCode::Enter);
        app.update();
        assert_eq!(state(&app), AppState::LevelStart);
        assert_eq!(texts(&mut app), vec!["Player 1", "Lives: 3", "Level 1-1"]);
        assert_eq!(count::<Music>(&mut app), 0);
        assert_eq!(app.world().resource::<Players>().count, 1);
        for _ in 0..((LEVEL_START_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(1));
    }

    #[test]
    fn the_start_level_screen_lasts_2_seconds() {
        assert_eq!(LEVEL_START_SECONDS, 2.0);
    }

    #[test]
    fn starting_a_2_player_game_has_two_players() {
        let mut app = test_app();
        press(&mut app, KeyCode::ArrowRight);
        press(&mut app, KeyCode::Enter);
        app.update();
        assert_eq!(app.world().resource::<Players>().count, 2);
    }

    #[test]
    fn the_level_is_shown_as_in_a_famous_platform_game() {
        let mut players = Players::new(2);
        players.next();
        players.lives[1] = 1;
        assert_eq!(
            level_start_texts(&players, 5),
            ["Player 2", "Lives: 1", "Level 2-1"]
        );
    }

    #[test]
    fn the_sprite_of_the_player_is_shown_left_of_the_text() {
        let mut app = test_app();
        let mut players = Players::new(2);
        players.next();
        app.insert_resource(players);
        // Not from the menu, as that starts a new game for player 1
        go_to(&mut app, AppState::About);
        go_to(&mut app, AppState::LevelStart);
        let mut query = app
            .world_mut()
            .query_filtered::<(&ImageNode, &ChildOf), With<LevelStartSprite>>();
        let (image, child_of) = query.single(app.world()).unwrap();
        assert_eq!(
            image.image.path().unwrap().to_string(),
            "sprites/player_2.svg"
        );
        // The sprite is the first in a row, so it is left of the text
        let row = child_of.parent();
        let children = app.world().get::<Children>(row).unwrap();
        assert_eq!(
            app.world().get::<Node>(row).unwrap().flex_direction,
            FlexDirection::Row
        );
        assert!(app.world().get::<LevelStartSprite>(children[0]).is_some());
    }

    #[test]
    fn escape_goes_back_to_the_menu() {
        let mut app = test_app();
        press(&mut app, KeyCode::Enter);
        app.update();
        press(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), AppState::Menu);
    }
}
