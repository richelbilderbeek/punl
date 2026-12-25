//! The screens of the game.

use bevy::prelude::*;

/// The screen the game shows
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Menu,
    /// The 'Start level' screen, shown before every level
    LevelStart,
    Playing,
    /// The 'Game Over' screen, shown when a player without lives left dies
    GameOver,
    GameWon,
    About,
    /// The 'Options' screen, to set the keys
    Options,
    /// The opening sequence, with which the game starts, see `crate::opening`
    Opening,
}

/// Go back to the main menu when Escape or Enter is pressed.
/// Holding Space triggers a flashbang instead
pub fn return_to_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::Enter]) {
        next_state.set(AppState::Menu);
    }
}

/// Go back to the main menu when Escape is pressed
pub fn escape_to_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::Menu);
    }
}

/// A full-screen UI node with centered content, removed when leaving the state
#[must_use]
pub fn screen(state: AppState, color: Color) -> impl Bundle {
    (
        DespawnOnExit(state),
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(16),
            ..default()
        },
        BackgroundColor(color),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    #[test]
    fn game_starts_in_the_menu() {
        let app = test_app();
        assert_eq!(state(&app), AppState::Menu);
    }

    /// Helps to test R5.2: Escape goes back to the main menu
    #[test]
    fn escape_returns_from_about_to_menu() {
        let mut app = test_app();
        go_to(&mut app, AppState::About);
        press(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), AppState::Menu);
    }
}
