//! Start the game. All game code is in the library, where it is tested.

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Super Nsana Brothers".to_string(),
                        resolution: (768, 720).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(super_nsana_brothers::GamePlugin)
        .run();
}
