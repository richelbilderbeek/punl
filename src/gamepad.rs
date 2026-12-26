//! The game has one active player. All connected gamepads can control that player,
//! without pressing or releasing keys on the keyboard.

use crate::app_state::AppState;
use crate::controls::{Action, KeyBindings};
use bevy::ecs::system::SystemParam;
use bevy::prelude::GamepadButton::{
    DPadDown, DPadLeft, DPadRight, DPadUp, East, South, Start, West,
};
use bevy::prelude::*;

/// Read the connected gamepads after Bevy has processed their events.
/// The left stick acts like the directional pad, with a dead zone around the center.
pub fn read_gamepads(
    gamepads: Query<&Gamepad>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut buttons: ResMut<ButtonInput<GamepadButton>>,
    mut ignored: Local<Vec<GamepadButton>>,
) {
    let focused = windows.iter().all(|window| window.focused);
    buttons.clear();
    for button in [
        DPadLeft, DPadRight, DPadUp, DPadDown, South, East, West, Start,
    ] {
        // A small movement around the threshold must not repeat a menu choice
        let threshold = if buttons.pressed(button) { 0.35 } else { 0.5 };
        let held = gamepads.iter().any(|pad| {
            let stick = pad.left_stick();
            pad.pressed(button)
                || match button {
                    DPadLeft => stick.x < -threshold,
                    DPadRight => stick.x > threshold,
                    DPadUp => stick.y > threshold,
                    DPadDown => stick.y < -threshold,
                    _ => false,
                }
        });
        // A button held while the window was inactive must first be released
        if !focused || ignored.contains(&button) {
            buttons.reset(button);
            ignored.retain(|&other| other != button);
            if held {
                ignored.push(button);
            }
            continue;
        }
        // A tap can start and end in the same frame
        if held || gamepads.iter().any(|pad| pad.just_pressed(button)) {
            buttons.press(button);
        }
        if !held {
            buttons.release(button);
        }
    }
}

/// The keyboard (including the on-screen keys) and the gamepads
#[derive(SystemParam)]
pub struct Input<'w> {
    state: Res<'w, State<AppState>>,
    pub keyboard: Res<'w, ButtonInput<KeyCode>>,
    pad: Res<'w, ButtonInput<GamepadButton>>,
}

impl Input<'_> {
    fn start_goes_back(&self) -> bool {
        matches!(
            self.state.get(),
            AppState::Opening | AppState::Playing | AppState::LevelStart
        )
    }

    pub fn escape_held(&self) -> bool {
        self.keyboard.pressed(KeyCode::Escape)
            || self.pad.pressed(East)
            || (self.start_goes_back() && self.pad.pressed(Start))
    }

    pub fn starts_run(&self) -> bool {
        self.keyboard.get_just_pressed().next().is_some()
            || self.pad.get_just_pressed().next().is_some()
            || self.pad.get_pressed().next().is_some()
    }

    /// A direction or a jump can be shorter than one frame
    pub fn active(&self, action: Action, key: KeyCode) -> bool {
        self.keyboard.pressed(key) || self.gamepad_active(action)
    }

    fn gamepad_active(&self, action: Action) -> bool {
        let down = |button| self.pad.pressed(button) || self.pad.just_pressed(button);
        match action {
            Action::Left => down(DPadLeft),
            Action::Right => down(DPadRight),
            Action::Up => down(DPadUp) || (*self.state.get() == AppState::Playing && down(South)),
            Action::Down => down(DPadDown),
            Action::Act => self.pad.pressed(West),
        }
    }

    pub fn controls(&self, bindings: &KeyBindings) -> crate::physics::Controls {
        let mut controls = crate::game::read_controls(&self.keyboard, bindings);
        controls.left |= self.gamepad_active(Action::Left);
        controls.right |= self.gamepad_active(Action::Right);
        controls.jump |= self.gamepad_active(Action::Up);
        controls.down |= self.gamepad_active(Action::Down);
        controls
    }

    pub fn pressed_down(&self, bindings: &KeyBindings) -> bool {
        self.keyboard.just_pressed(bindings.key(Action::Down)) || self.pad.just_pressed(DPadDown)
    }

    pub fn moved_right(&self, bindings: &KeyBindings) -> bool {
        self.keyboard.just_pressed(bindings.key(Action::Right))
            || self.gamepad_active(Action::Right)
    }

    /// Menu keys are fixed, even when the player changes the keys for playing
    pub fn just_pressed(&self, key: KeyCode) -> bool {
        self.keyboard.just_pressed(key)
            || match key {
                KeyCode::ArrowLeft => self.pad.just_pressed(DPadLeft),
                KeyCode::ArrowRight => self.pad.just_pressed(DPadRight),
                KeyCode::ArrowUp => self.pad.just_pressed(DPadUp),
                KeyCode::ArrowDown => self.pad.just_pressed(DPadDown),
                KeyCode::Enter => self.pad.any_just_pressed([South, Start]),
                KeyCode::Escape => {
                    self.pad.just_pressed(East)
                        || (self.start_goes_back() && self.pad.just_pressed(Start))
                }
                _ => false,
            }
    }
}
