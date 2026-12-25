//! Start the game. All game code is in the library, where it is tested.

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Punl: a 2D Journey".to_string(),
                        resolution: (768, 720).into(),
                        // In a web browser, the game is drawn on this canvas
                        canvas: Some("#super_ardean_brothers".to_string()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(super_ardean_brothers::GamePlugin)
        // The game starts with the opening sequence
        .insert_state(super_ardean_brothers::opening::FIRST_STATE)
        .run();
}
