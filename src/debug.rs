//! Debug mode, switched on and off with the debug key F1.

use crate::svg::outlined_text;
use bevy::prelude::*;

/// The key that switches debug mode on and off
pub const DEBUG_KEY: KeyCode = KeyCode::F1;

/// The text shown in debug mode
pub const DEBUG_TEXT: &str = "Debug mode";

/// Is the game in debug mode?
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct DebugMode(pub bool);

/// Marks the text shown in debug mode
#[derive(Component)]
pub struct DebugText;

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DebugMode>()
            .add_systems(Startup, spawn_debug_text)
            .add_systems(
                Update,
                (
                    toggle_debug_mode,
                    show_debug_text.run_if(resource_changed::<DebugMode>),
                )
                    .chain(),
            );
    }
}

/// The debug text, at the top-left of the screen, above everything else
fn spawn_debug_text(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn((
        DebugText,
        outlined_text(&mut images, DEBUG_TEXT, 24.0),
        Node {
            position_type: PositionType::Absolute,
            left: px(8),
            top: px(8),
            ..default()
        },
        GlobalZIndex(i32::MAX),
        Visibility::Hidden,
    ));
}

fn toggle_debug_mode(keys: Res<ButtonInput<KeyCode>>, mut debug_mode: ResMut<DebugMode>) {
    if keys.just_pressed(DEBUG_KEY) {
        debug_mode.0 = !debug_mode.0;
    }
}

fn show_debug_text(debug_mode: Res<DebugMode>, mut texts: Query<&mut Visibility, With<DebugText>>) {
    for mut visibility in &mut texts {
        *visibility = if debug_mode.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::svg::OutlinedText;
    use crate::test_utils::*;

    fn debug_text_visibility(app: &mut App) -> Visibility {
        let mut query = app
            .world_mut()
            .query_filtered::<&Visibility, With<DebugText>>();
        *query.single(app.world()).unwrap()
    }

    #[test]
    fn game_starts_in_normal_mode() {
        let mut app = test_app();
        assert_eq!(*app.world().resource::<DebugMode>(), DebugMode(false));
        assert_eq!(debug_text_visibility(&mut app), Visibility::Hidden);
    }

    /// Tests R3.3: F1 is the debug key: pressing it enters debug mode, pressing it again
    #[test]
    fn debug_key_switches_debug_mode_on_and_off() {
        let mut app = test_app();
        press(&mut app, KeyCode::F1);
        assert_eq!(*app.world().resource::<DebugMode>(), DebugMode(true));
        assert_eq!(debug_text_visibility(&mut app), Visibility::Inherited);
        press(&mut app, KeyCode::F1);
        assert_eq!(*app.world().resource::<DebugMode>(), DebugMode(false));
        assert_eq!(debug_text_visibility(&mut app), Visibility::Hidden);
    }

    #[test]
    fn debug_mode_shows_debug_mode_as_outlined_text() {
        let mut app = test_app();
        let mut query = app
            .world_mut()
            .query_filtered::<&OutlinedText, With<DebugText>>();
        assert_eq!(query.single(app.world()).unwrap().0, "Debug mode");
    }

    #[test]
    fn debug_mode_works_while_playing() {
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        press(&mut app, KeyCode::F1);
        assert_eq!(*app.world().resource::<DebugMode>(), DebugMode(true));
    }
}
