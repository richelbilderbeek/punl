//! Take a screenshot of a screen of the game, for the website.
//!
//! Usage, from the root of the repository:
//!
//! ```bash
//! cargo run --example screenshot -- menu docs/screenshots/menu.png
//! ```
//!
//! The screen is one of `menu`, `about`, `playing`, `walking` or `dying`,
//! where `walking` is playing after walking to the right for a while,
//! and `dying` is what is shown just after the player died.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use super_ardean_brothers::app_state::AppState;

#[derive(Resource)]
struct Target {
    state: AppState,
    path: String,
    walk: bool,
    die: bool,
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    assert_eq!(
        arguments.len(),
        3,
        "Usage: screenshot [menu|about|playing] [file.png]"
    );
    let state = match arguments[1].as_str() {
        "menu" => AppState::Menu,
        "about" => AppState::About,
        "playing" | "walking" | "dying" => AppState::Playing,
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
            walk: arguments[1] == "walking",
            die: arguments[1] == "dying",
        })
        .add_systems(Update, take_screenshot)
        .run();
}

fn take_screenshot(
    mut commands: Commands,
    mut frame: Local<u32>,
    target: Res<Target>,
    mut next_state: ResMut<NextState<AppState>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    if target.walk && (20..90).contains(&*frame) {
        keys.press(KeyCode::ArrowRight);
    } else {
        keys.release(KeyCode::ArrowRight);
    }
    if *frame == 10 {
        next_state.set(target.state);
    }
    if target.die && *frame == 60 {
        commands.insert_resource(super_ardean_brothers::game::Death::new());
    }
    if *frame == 100 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(target.path.clone()));
    }
    if *frame == 160 {
        exit.write(AppExit::Success);
    }
}
