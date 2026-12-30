//! The sound volume, that can be changed at every screen.
//!
//! The keys `-` and `+` (also those on the numeric keypad) and the left and right shoulder
//! buttons of a gamepad lower and raise the volume, in steps of 10%, from 0% to 100%.
//! The new volume is shown at the top right of the screen for 2 seconds.
//! The volume is that of the music and all sounds, also of those that are already playing.

use crate::enemy_sounds::EnemySound;
use bevy::audio::{GlobalVolume, Volume};
use bevy::prelude::*;

/// How much a key press changes the volume
pub const VOLUME_STEP: f32 = 0.1;

/// The keys that lower the volume
pub const VOLUME_DOWN_KEYS: [KeyCode; 2] = [KeyCode::Minus, KeyCode::NumpadSubtract];

/// The keys that raise the volume: the key with `+` on it, which is `=` without Shift
pub const VOLUME_UP_KEYS: [KeyCode; 2] = [KeyCode::Equal, KeyCode::NumpadAdd];

/// The gamepad button that lowers the volume: the left shoulder button
pub const VOLUME_DOWN_BUTTON: GamepadButton = GamepadButton::LeftTrigger;

/// The gamepad button that raises the volume: the right shoulder button
pub const VOLUME_UP_BUTTON: GamepadButton = GamepadButton::RightTrigger;

/// How many seconds the volume is shown after it changes
pub const VOLUME_SHOWN_SECONDS: f32 = 2.0;

/// The height of the text that shows the volume
pub const VOLUME_TEXT_SIZE: f32 = 24.0;

/// The volume of the music and all sounds, from 0.0 (silent) to 1.0 (as loud as possible)
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct SoundVolume(pub f32);

impl Default for SoundVolume {
    fn default() -> Self {
        Self(1.0)
    }
}

impl SoundVolume {
    /// The volume as a whole percentage, such as 70
    #[must_use]
    pub fn percentage(self) -> u32 {
        (self.0 * 100.0).round() as u32
    }

    /// The volume one step lower or higher, from 0% to 100%
    #[must_use]
    pub fn stepped(self, steps: i32) -> Self {
        let percentage = self.percentage() as i32 + steps * (VOLUME_STEP * 100.0) as i32;
        Self(percentage.clamp(0, 100) as f32 / 100.0)
    }
}

/// The text that shows the volume
#[must_use]
pub fn volume_text(language: crate::locale::Language, volume: SoundVolume) -> String {
    let percentage = volume.percentage().to_string();
    crate::locale::text(language, "volume", &[("percentage", &percentage)])
}

/// Marks the text that shows the volume
#[derive(Component)]
pub struct VolumeText;

/// How many seconds the volume is still shown
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct VolumeShownSeconds(pub f32);

/// The sound volume can be changed at every screen
pub struct VolumePlugin;

impl Plugin for VolumePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SoundVolume>()
            .init_resource::<VolumeShownSeconds>()
            .add_systems(
                Update,
                (
                    change_volume,
                    apply_volume.run_if(resource_changed::<SoundVolume>),
                    show_volume,
                )
                    .chain(),
            );
    }
}

/// The keys `-` and `+`, and the shoulder buttons of a gamepad, change the volume
fn change_volume(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    gamepads: Query<&Gamepad>,
    mut volume: ResMut<SoundVolume>,
    mut shown: ResMut<VolumeShownSeconds>,
) {
    let pressed = |pressed_keys: &[KeyCode], button: GamepadButton| {
        keys.as_ref()
            .is_some_and(|keys| keys.any_just_pressed(pressed_keys.iter().copied()))
            || gamepads.iter().any(|gamepad| gamepad.just_pressed(button))
    };
    let steps = i32::from(pressed(&VOLUME_UP_KEYS, VOLUME_UP_BUTTON))
        - i32::from(pressed(&VOLUME_DOWN_KEYS, VOLUME_DOWN_BUTTON));
    if steps != 0 {
        *volume = volume.stepped(steps);
        shown.0 = VOLUME_SHOWN_SECONDS;
    }
}

/// The volume is that of the music and all sounds: of those that will play,
/// and of those that are already playing. The enemy sounds have their own volume,
/// see `crate::enemy_sounds`, that takes this volume into account
fn apply_volume(
    volume: Res<SoundVolume>,
    global: Option<ResMut<GlobalVolume>>,
    mut sinks: Query<(&PlaybackSettings, &mut AudioSink), Without<EnemySound>>,
) {
    if let Some(mut global) = global {
        global.volume = Volume::Linear(volume.0);
    }
    for (settings, mut sink) in &mut sinks {
        sink.set_volume(settings.volume * Volume::Linear(volume.0));
    }
}

/// The volume is shown at the top right of the screen, for a while after it changes
fn show_volume(
    mut commands: Commands,
    time: Res<Time>,
    volume: Res<SoundVolume>,
    mut shown: ResMut<VolumeShownSeconds>,
    mut images: Option<ResMut<Assets<Image>>>,
    language: Option<Res<crate::locale::Language>>,
    texts: Query<Entity, With<VolumeText>>,
) {
    let changed = volume.is_changed() && !volume.is_added();
    if !changed {
        shown.0 = (shown.0 - time.delta_secs()).max(0.0);
    }
    let showing = shown.0 > 0.0;
    if changed || !showing {
        texts
            .iter()
            .for_each(|text| commands.entity(text).despawn());
    }
    if changed
        && showing
        && let Some(images) = images.as_deref_mut()
    {
        let language = language.as_deref().copied().unwrap_or_default();
        commands.spawn((
            VolumeText,
            crate::svg::outlined_text(images, &volume_text(language, *volume), VOLUME_TEXT_SIZE),
            Node {
                position_type: PositionType::Absolute,
                right: px(8),
                top: px(4),
                ..default()
            },
            GlobalZIndex(i32::MAX),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::test_utils::*;

    /// The volume, after pressing these keys, one after the other, in an app at this screen
    fn press_at(state: AppState, keys: &[KeyCode]) -> (App, SoundVolume) {
        let mut app = test_app();
        go_to(&mut app, state);
        app.update();
        for &key in keys {
            press(&mut app, key);
            app.update();
            release(&mut app, key);
            app.update();
        }
        let volume = *app.world().resource::<SoundVolume>();
        (app, volume)
    }

    /// Tests R18.10: It must be possible to change the sound volume at every screen,
    /// from [#175](https://github.com/richelbilderbeek/punl/issues/175), suggested by
    /// `JeanMarcBilderbeek`
    #[test]
    fn the_volume_can_be_changed_at_every_screen() {
        for state in [
            AppState::Menu,
            AppState::About,
            AppState::Options,
            AppState::LevelStart,
            AppState::Playing,
        ] {
            let (_, volume) = press_at(state, &[KeyCode::Minus]);
            assert_eq!(volume, SoundVolume(0.9), "{state:?}");
        }
    }

    /// Tests R18.10.1: On every screen, the keys `-` and `+` (also those on the numeric keypad)
    /// and the left and right shoulder buttons of a gamepad lower and raise the volume, in steps
    /// of 10%, from 0% to 100%. The volume starts at 100%
    #[test]
    fn keys_and_shoulder_buttons_change_the_volume_in_steps() {
        assert_eq!(SoundVolume::default(), SoundVolume(1.0));
        // Not louder than 100%
        let (_, volume) = press_at(AppState::Menu, &[KeyCode::Equal]);
        assert_eq!(volume, SoundVolume(1.0));
        // Down and up, with both kinds of keys
        let (_, volume) = press_at(
            AppState::Menu,
            &[KeyCode::Minus, KeyCode::NumpadSubtract, KeyCode::NumpadAdd],
        );
        assert_eq!(volume, SoundVolume(0.9));
        // Not softer than 0%
        let (_, volume) = press_at(AppState::Menu, &[KeyCode::Minus; 12]);
        assert_eq!(volume, SoundVolume(0.0));
        assert_eq!(SoundVolume(0.0).stepped(1), SoundVolume(0.1));
        // The shoulder buttons of a gamepad
        let mut app = test_app();
        go_to(&mut app, AppState::Menu);
        let gamepad = app.world_mut().spawn(Gamepad::default()).id();
        for (button, expected) in [(VOLUME_DOWN_BUTTON, 0.9), (VOLUME_UP_BUTTON, 1.0)] {
            for pressed in [true, false] {
                let mut pad = app.world_mut().get_mut::<Gamepad>(gamepad).unwrap();
                if pressed {
                    pad.digital_mut().press(button);
                } else {
                    pad.digital_mut().release(button);
                }
                app.update();
                // As the input systems would do in the next frame
                let mut pad = app.world_mut().get_mut::<Gamepad>(gamepad).unwrap();
                pad.digital_mut().clear_just_pressed(button);
                pad.digital_mut().clear_just_released(button);
            }
            assert_eq!(
                *app.world().resource::<SoundVolume>(),
                SoundVolume(expected)
            );
        }
    }

    /// Tests R18.10.2: When the volume changes, the new volume is shown at the top right of the
    /// screen for 2 seconds, such as 'Volume: 70%'
    #[test]
    fn the_new_volume_is_shown_for_2_seconds() {
        use crate::locale::Language;
        assert_eq!(
            volume_text(Language::English, SoundVolume(0.7)),
            "Volume: 70%"
        );
        assert_eq!(
            volume_text(Language::Swedish, SoundVolume(0.7)),
            "Volym: 70 %"
        );
        let shown = |app: &mut App| {
            let mut query = app.world_mut().query_filtered::<&Node, With<VolumeText>>();
            query
                .iter(app.world())
                .map(|node| node.right == px(8) && node.top == px(4))
                .collect::<Vec<_>>()
        };
        // Nothing is shown before the volume changes
        let (mut app, _) = press_at(AppState::Menu, &[]);
        assert_eq!(shown(&mut app), Vec::<bool>::new());
        let (mut app, _) = press_at(AppState::Menu, &[KeyCode::Minus]);
        assert_eq!(shown(&mut app), [true]);
        // Pressing again shows the new volume, once
        press(&mut app, KeyCode::Minus);
        app.update();
        assert_eq!(shown(&mut app), [true]);
        // After 2 seconds, it is gone
        app.world_mut().resource_mut::<VolumeShownSeconds>().0 = 0.0;
        app.update();
        assert_eq!(shown(&mut app), Vec::<bool>::new());
    }

    /// Tests R18.10.3: The volume is that of the music and all sounds, also of those that are
    /// already playing
    #[test]
    fn the_volume_is_that_of_all_sounds_also_those_already_playing() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(GlobalVolume::new(Volume::Linear(1.0)))
            .add_plugins(VolumePlugin);
        let sink = app
            .world_mut()
            .spawn((
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.5)),
                AudioSink::new(rodio::Player::new().0),
            ))
            .id();
        app.update();
        app.world_mut().resource_mut::<SoundVolume>().0 = 0.4;
        app.update();
        // Sounds that will play
        let global = app.world().resource::<GlobalVolume>().volume;
        assert!((global.to_linear() - 0.4).abs() < 0.001);
        // Sounds already playing, as loud as they are meant to be, times the volume
        let sink = app.world().get::<AudioSink>(sink).unwrap();
        assert!((sink.volume().to_linear() - 0.2).abs() < 0.001);
    }
}
