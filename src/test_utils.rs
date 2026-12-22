//! Helper functions for testing the game.

use crate::GamePlugin;
use crate::app_state::AppState;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use std::path::PathBuf;
use std::time::Duration;

/// A game without a window, in developer mode, which has done its first update
pub fn test_app() -> App {
    let mut app = test_app_without_developer_mode();
    app.insert_resource(crate::developer::DeveloperMode(true));
    app.update();
    app
}

/// The zoom of the main camera
///
/// # Panics
///
/// When there is not exactly one main camera with an orthographic projection
pub fn main_camera_zoom(app: &mut App) -> f32 {
    let mut query = app
        .world_mut()
        .query_filtered::<&Projection, With<crate::MainCamera>>();
    match query.single(app.world()).unwrap() {
        Projection::Orthographic(orthographic) => orthographic.scale,
        _ => panic!("The camera must have an orthographic projection"),
    }
}

/// A game without a window, not in developer mode, which has done its first update
pub fn test_app_without_developer_mode() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<TextureAtlasLayout>()
        .init_asset::<AudioSource>()
        .init_asset::<Mesh>()
        .init_asset::<ColorMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .add_plugins(GamePlugin);
    app.update();
    app
}

/// A path for a level file, unique for this test run
#[must_use]
pub fn temp_level_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "super_ardean_brothers_{}_{name}_{:?}.tmx",
        std::process::id(),
        std::thread::current().id()
    ))
}

/// The current screen
pub fn state(app: &App) -> AppState {
    *app.world().resource::<State<AppState>>().get()
}

/// Go to a screen
pub fn go_to(app: &mut App, state: AppState) {
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(state);
    app.update();
}

/// Press and release a key, then let the game respond
pub fn press(app: &mut App, key: KeyCode) {
    hold(app, key);
    release(app, key);
    app.update();
}

/// Press a key and keep it pressed for one update
pub fn hold(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
}

/// Release a key
pub fn release(app: &mut App, key: KeyCode) {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
}

/// The keys shown as images of keys, in no particular order
pub fn keys_shown(app: &mut App) -> Vec<KeyCode> {
    app.world_mut()
        .query::<&crate::key_text::Part>()
        .iter(app.world())
        .filter_map(|part| match part {
            crate::key_text::Part::Key(key) => Some(*key),
            crate::key_text::Part::Text(_) => None,
        })
        .collect()
}

/// The number of entities with a component
pub fn count<C: Component>(app: &mut App) -> usize {
    app.world_mut().query::<&C>().iter(app.world()).count()
}
