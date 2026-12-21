//! Take a screenshot of a screen of the game, for the website.
//!
//! Usage, from the root of the repository:
//!
//! ```bash
//! cargo run --example screenshot -- menu docs/screenshots/menu.png
//! ```
//!
//! The screen is one of `menu`, `menu_2_players`, `about`, `playing`, `walking`,
//! `dying`, `items`, `fire_balls`, `menu_enter`, `star_power`, `level_2`, `level_start`, `controls`,
//! `level:<number>:<column>`
//! or `game_over`,
//! where `menu_2_players` is the menu after pressing the right arrow,
//! `walking` is playing after walking to the right for a while,
//! `dying` is what is shown just after the player died,
//! `items` is a solid player, next to a star and a fire flower, in debug mode,
//! `fire_balls` is a solid player that shot two fire balls, in debug mode,
//! `menu_enter` is the first menu after pressing F1,
//! `star_power` is a player that touched a star, next to an extra life, in debug mode,
//! `level_2` is level 2 near a pipe with an enemy, with its plant out, in debug mode,
//! `level_start` is the 'Start level' screen after starting a game,
//! `controls` is the 'Controls' screen,
//! and `game_over` is the 'Game Over' screen.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use super_ardean_brothers::app_state::AppState;
use super_ardean_brothers::assets::GameAssets;
use super_ardean_brothers::game::{
    Invincible, LevelNumber, LevelPath, Player, spawn_extra_life, spawn_fire_flower,
    spawn_magic_mushroom, spawn_star,
};
use super_ardean_brothers::level::level_path;
use super_ardean_brothers::physics::Body;
use super_ardean_brothers::players::Players;

/// The player cannot be hurt, so that a screenshot shows the level with its enemies
#[derive(Resource)]
struct PlayerInvincible;

/// Keep the player invincible
/// For `ardean_view`, only the Ardean View is shown: the player is hidden
fn hide_player(target: Res<Target>, mut players: Query<&mut Visibility, With<Player>>) {
    if target.name == "ardean_view" {
        for mut visibility in &mut players {
            *visibility = Visibility::Hidden;
        }
    }
}

fn keep_invincible(
    mut commands: Commands,
    invincible: Option<Res<PlayerInvincible>>,
    players: Query<Entity, With<Player>>,
) {
    if invincible.is_some() {
        for player in &players {
            commands
                .entity(player)
                .insert(Invincible(Timer::from_seconds(1000.0, TimerMode::Once)));
        }
    }
}

#[derive(Resource)]
struct Target {
    state: AppState,
    path: String,
    name: String,
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    assert_eq!(arguments.len(), 3, "Usage: screenshot [screen] [file.png]");
    let state = match arguments[1].as_str() {
        "menu" | "menu_2_players" | "menu_enter" | "level_start" => AppState::Menu,
        "game_over" => AppState::GameOver,
        "game_won" => AppState::GameWon,
        "controls" => AppState::Controls,
        // 'level:4:180' is level 4, around column 180, in debug mode, with an invincible player
        other if other.starts_with("level:") => AppState::Playing,
        "about" => AppState::About,
        "playing" | "ardean_view" | "walking" | "dying" | "items" | "fire_balls" | "star_power"
        | "level_2" => AppState::Playing,
        other => panic!("Unknown screen '{other}'"),
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Super Ardean Brothers".to_string(),
                        resolution: (768, 720).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(super_ardean_brothers::GamePlugin)
        .insert_resource(Target {
            state,
            path: arguments[2].clone(),
            name: arguments[1].clone(),
        })
        .add_systems(PreUpdate, take_screenshot.after(bevy::input::InputSystems))
        .add_systems(Update, (keep_invincible, hide_player))
        .run();
}

/// Press the keys of a screen: F1 for debug mode, Enter to start a game
fn press_keys(name: &str, frame: u32, keys: &mut ButtonInput<KeyCode>) {
    if name == "menu_enter" || name == "level_2" || name == "star_power" {
        if frame == 30 && name == "menu_enter" || frame == 60 && name != "menu_enter" {
            keys.press(KeyCode::F1);
        } else {
            keys.release(KeyCode::F1);
        }
    }
    if name == "level_start" && frame == 30 {
        keys.press(KeyCode::Enter);
    }
    // A solid player shoots fire balls
    if name == "fire_balls" && (frame == 75 || frame == 88) {
        keys.press(KeyCode::ShiftLeft);
    } else {
        keys.release(KeyCode::ShiftLeft);
    }
}

fn take_screenshot(
    mut commands: Commands,
    mut frame: Local<u32>,
    target: Res<Target>,
    mut next_state: ResMut<NextState<AppState>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
    assets: Option<Res<GameAssets>>,
    mut players: Query<&mut Body, With<Player>>,
) {
    *frame += 1;
    let name = target.name.as_str();
    press_keys(name, *frame, &mut keys);
    if name == "game_over" && *frame == 5 {
        let mut players = Players::new(1);
        players.game_over[0] = true;
        commands.insert_resource(players);
    }
    if let Some(place) = name.strip_prefix("level:") {
        let (number, column) = place.split_once(':').expect("Use 'level:number:column'");
        let number: usize = number.parse().unwrap();
        let column: f32 = column.parse().unwrap();
        if *frame == 5 {
            commands.insert_resource(LevelNumber(number));
            commands.insert_resource(LevelPath(level_path(number).into()));
        }
        if *frame == 15
            && let Ok(mut player) = players.single_mut()
        {
            player.position = Vec2::new(column * 16.0, 7.0 * 16.0);
            player.velocity = Vec2::ZERO;
        }
        if *frame == 16 {
            commands.insert_resource(PlayerInvincible);
        }
        if *frame == 60 {
            keys.press(KeyCode::F1);
        } else if *frame == 61 {
            keys.release(KeyCode::F1);
        }
    }
    if name == "level_2" && *frame == 5 {
        commands.insert_resource(LevelNumber(2));
        commands.insert_resource(LevelPath(level_path(2).into()));
    }
    // In level 2, start just left of the first pipe with an enemy
    if name == "level_2"
        && *frame == 15
        && let Ok(mut player) = players.single_mut()
    {
        player.position.x = 92.0 * 16.0;
    }
    if name == "star_power"
        && let (Some(assets), Ok(player)) = (assets.as_ref(), players.single())
    {
        match *frame {
            30 => spawn_star(&mut commands, assets, player.position),
            40 => spawn_extra_life(
                &mut commands,
                assets,
                player.position + Vec2::new(24.0, 8.0),
            ),
            _ => {}
        }
    }
    if name == "menu_2_players" && *frame == 30 {
        keys.press(KeyCode::ArrowRight);
    }
    if (name == "items" || name == "fire_balls")
        && let (Some(assets), Ok(player)) = (assets, players.single())
    {
        let position = player.position;
        match *frame {
            30 => spawn_magic_mushroom(&mut commands, &assets, position),
            40 => spawn_fire_flower(&mut commands, &assets, position),
            50 if name == "items" => {
                spawn_fire_flower(&mut commands, &assets, position + Vec2::new(-22.0, -8.0));
            }
            95 if name == "items" => {
                spawn_star(&mut commands, &assets, position + Vec2::new(22.0, 0.0));
            }
            60 => keys.press(KeyCode::F1),
            _ => keys.release(KeyCode::F1),
        }
    }
    if name == "walking" && (20..90).contains(&*frame) {
        keys.press(KeyCode::ArrowRight);
    } else {
        keys.release(KeyCode::ArrowRight);
    }
    if *frame == 10 && target.state != AppState::Menu {
        next_state.set(target.state);
    }
    if name == "dying" && *frame == 60 {
        commands.insert_resource(super_ardean_brothers::game::Death::new());
    }
    // In level 2, wait until the plant has come out of its pipe
    let screenshot_frame = if name == "level_2" || name.starts_with("level:") {
        250
    } else if name == "level_start" {
        // Soon after starting the game, while the 'Start level' screen is shown
        40
    } else {
        100
    };
    if *frame == screenshot_frame {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(target.path.clone()));
    }
    if *frame == screenshot_frame + 60 {
        exit.write(AppExit::Success);
    }
}
