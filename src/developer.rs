//! Developer mode, for the developers of the game, to test it.
//! Developer mode is turned on by typing `iloverichel` anywhere, or by starting the game with
//! the `--iloverichel` flag, and cannot be turned off.
//! For now, on a tablet, holding a player character in the main menu for 10 seconds turns it on too,
//! and then shows the F keys on the screen.
//! All F keys are part of developer mode: F1 shows and hides the 2D view.

use crate::svg::outlined_text;
use bevy::prelude::*;

/// The key that shows and hides the 2D view, in developer mode
pub const TWO_D_VIEW_KEY: KeyCode = KeyCode::F1;

/// The text shown in developer mode
#[must_use]
pub fn developer_text(language: crate::locale::Language) -> String {
    crate::locale::tr(language, "dev-mode")
}

/// The height of the developer text
pub const DEVELOPER_TEXT_SIZE: f32 = 20.0;

/// What to type, anywhere, to turn on developer mode: all letters in lowercase, without spaces
pub const DEVELOPER_CODE: &str = "iloverichel";

/// The flag to start the game in developer mode with
pub const DEVELOPER_FLAG: &str = "--iloverichel";

/// Is the game started in developer mode, with the developer flag?
/// The arguments are those of the program, such as `std::env::args()`
#[must_use]
pub fn developer_mode_from_args(args: impl IntoIterator<Item = String>) -> DeveloperMode {
    DeveloperMode(args.into_iter().any(|arg| arg == DEVELOPER_FLAG))
}

/// How many seconds a player character in the main menu is held to turn on developer mode
pub const DEVELOPER_HOLD_SECONDS: f32 = 10.0;

/// The height of the countdown shown while a player character is held
pub const COUNTDOWN_TEXT_SIZE: f32 = 40.0;

/// The F keys that are shown on the screen after holding, in rows that get shorter,
/// so that these stay clear of the round Ardean View
pub const HELD_KEYS: [&[KeyCode]; 3] = [
    &[KeyCode::F1, KeyCode::F2, KeyCode::F3],
    &[KeyCode::F4, KeyCode::F5],
    &[KeyCode::F8, KeyCode::F9],
];

/// The F key to make the player invincible, or vulnerable again
pub const INVINCIBLE_KEY: KeyCode = KeyCode::F8;

/// The F key to make the player fly, or walk again
pub const FLYING_KEY: KeyCode = KeyCode::F9;

/// In developer mode, F8 makes the player invincible, and F9 makes it fly
fn toggle_invincible_and_flying(
    keys: Res<ButtonInput<KeyCode>>,
    mut invincible: ResMut<DeveloperInvincible>,
    mut flying: ResMut<DeveloperFlying>,
) {
    if keys.just_pressed(INVINCIBLE_KEY) {
        invincible.0 = !invincible.0;
    }
    if keys.just_pressed(FLYING_KEY) {
        flying.0 = !flying.0;
    }
}

/// Is the game in developer mode? Once on, it cannot be turned off
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct DeveloperMode(pub bool);

/// Is the 2D view shown, in developer mode?
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct TwoDView(pub bool);

/// Is the player invincible, in developer mode? Whenever it is damaged, it does not die
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct DeveloperInvincible(pub bool);

/// Does the player fly, in developer mode? It moves in the direction of the arrow keys,
/// also up and down, without falling, and through blocks
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct DeveloperFlying(pub bool);

/// The last keys typed, as letters, to see if the developer code is typed
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Typed(pub String);

/// Marks the text shown in developer mode
#[derive(Component)]
pub struct DeveloperText;

/// Marks the pling heard when developer mode is turned on
#[derive(Component)]
pub struct PlingSound;

/// How many seconds a player character in the main menu has been held
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct HeldSeconds(pub f32);

/// Was developer mode turned on by holding? Then the F keys are shown on the screen.
/// This is temporary, for tablets
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct TurnedOnByHolding(pub bool);

/// The F keys on the screen
#[derive(Component)]
pub struct FunctionKeys;

/// The countdown shown while a player character is held in the main menu
#[derive(Component)]
pub struct HoldCountdown;

/// An F key on the screen: pressing it does the same as pressing that key
#[derive(Component)]
pub struct FunctionKey(pub KeyCode);

pub struct DeveloperPlugin;

impl Plugin for DeveloperPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DeveloperMode>()
            .add_systems(
                OnEnter(crate::app_state::AppState::LevelStart),
                no_developer_mode_in_expert_mode,
            )
            .add_systems(
                OnEnter(crate::app_state::AppState::Playing),
                no_developer_mode_in_expert_mode,
            )
            .init_resource::<TwoDView>()
            .init_resource::<DeveloperInvincible>()
            .init_resource::<DeveloperFlying>()
            .init_resource::<Typed>()
            .init_resource::<HeldSeconds>()
            .init_resource::<TurnedOnByHolding>()
            .add_systems(Startup, spawn_developer_text)
            .add_systems(
                PreUpdate,
                press_function_keys.after(bevy::input::InputSystems),
            )
            .add_systems(
                Update,
                (hold_developer_mode, show_countdown, show_function_keys).chain(),
            )
            .add_systems(
                Update,
                (
                    type_developer_code,
                    toggle_two_d_view.run_if(in_developer_mode),
                    toggle_invincible_and_flying.run_if(in_developer_mode),
                    show_developer_text.run_if(resource_changed::<DeveloperMode>),
                    translate_developer_text
                        .run_if(resource_exists_and_changed::<crate::locale::Language>),
                )
                    .chain(),
            );
    }
}

/// Is the game in developer mode?
#[must_use]
pub fn in_developer_mode(developer_mode: Option<Res<DeveloperMode>>) -> bool {
    developer_mode.is_some_and(|mode| mode.0)
}

/// The developer text, at the top-left of the screen, above the level and everything else
fn spawn_developer_text(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    language: Option<Res<crate::locale::Language>>,
) {
    let language = language.as_deref().copied().unwrap_or_default();
    commands.spawn((
        DeveloperText,
        outlined_text(&mut images, &developer_text(language), DEVELOPER_TEXT_SIZE),
        Node {
            position_type: PositionType::Absolute,
            left: px(8),
            top: px(4),
            ..default()
        },
        GlobalZIndex(i32::MAX),
        Visibility::Hidden,
    ));
}

/// The character typed by pressing a key: a letter, in uppercase when Shift is held,
/// or '#' for any other key
#[must_use]
pub fn typed_character(key: KeyCode, shift: bool) -> char {
    let letter = format!("{key:?}")
        .strip_prefix("Key")
        .filter(|rest| rest.len() == 1)
        .and_then(|rest| rest.chars().next());
    match letter {
        Some(letter) if shift => letter.to_ascii_uppercase(),
        Some(letter) => letter.to_ascii_lowercase(),
        None => '#',
    }
}

/// A game in Expert mode is played without developer mode
fn no_developer_mode_in_expert_mode(
    mode: Res<crate::flashbang::GameMode>,
    mut developer_mode: ResMut<DeveloperMode>,
) {
    if *mode == crate::flashbang::GameMode::Expert && developer_mode.0 {
        developer_mode.0 = false;
    }
}

/// Typing the developer code turns on developer mode, with a pling
fn type_developer_code(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    asset_server: Option<Res<AssetServer>>,
    mut typed: ResMut<Typed>,
    mut developer_mode: ResMut<DeveloperMode>,
) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    for key in keys.get_just_pressed() {
        if matches!(key, KeyCode::ShiftLeft | KeyCode::ShiftRight) {
            continue;
        }
        typed.0.push(typed_character(*key, shift));
        let length = DEVELOPER_CODE.len();
        if typed.0.len() > length {
            typed.0.remove(0);
        }
        if typed.0 == DEVELOPER_CODE && !developer_mode.0 {
            developer_mode.0 = true;
            pling(&mut commands, asset_server.as_deref());
        }
    }
}

/// The sound of developer mode being turned on
fn pling(commands: &mut Commands, asset_server: Option<&AssetServer>) {
    if let Some(asset_server) = asset_server {
        commands.spawn((
            PlingSound,
            AudioPlayer::<AudioSource>::new(asset_server.load("sounds/pling.ogg")),
            PlaybackSettings::DESPAWN,
        ));
    }
}

/// Holding a player character in the main menu for 10 seconds turns on developer mode
fn hold_developer_mode(
    mut commands: Commands,
    asset_server: Option<Res<AssetServer>>,
    time: Res<Time>,
    players: Query<Has<bevy::ui::Pressed>, With<crate::menu::MenuPlayer>>,
    mut held: ResMut<HeldSeconds>,
    mut by_holding: ResMut<TurnedOnByHolding>,
    mut developer_mode: ResMut<DeveloperMode>,
) {
    if !players.iter().any(|pressed| pressed) {
        held.0 = 0.0;
        return;
    }
    held.0 += time.delta_secs();
    if held.0 >= DEVELOPER_HOLD_SECONDS {
        by_holding.0 = true;
        if !developer_mode.0 {
            developer_mode.0 = true;
            pling(&mut commands, asset_server.as_deref());
        }
    }
}

/// While a player character is held, the seconds to go are counted down, near the top of
/// the screen, where the finger does not cover these
fn show_countdown(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    language: Option<Res<crate::locale::Language>>,
    held: Res<HeldSeconds>,
    by_holding: Res<TurnedOnByHolding>,
    countdowns: Query<Entity, With<HoldCountdown>>,
    mut shown: Local<u32>,
) {
    let seconds = if held.0 > 0.0 && !by_holding.0 {
        (DEVELOPER_HOLD_SECONDS - held.0).ceil() as u32
    } else {
        0
    };
    if seconds == *shown {
        return;
    }
    *shown = seconds;
    for entity in &countdowns {
        commands.entity(entity).despawn();
    }
    if seconds == 0 {
        return;
    }
    let language = language.as_deref().copied().unwrap_or_default();
    let text = format!("{}: {seconds}", developer_text(language));
    commands
        .spawn((
            HoldCountdown,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(12),
                justify_content: JustifyContent::Center,
                // As big as its image, not stretched
                align_items: AlignItems::FlexStart,
                ..default()
            },
            GlobalZIndex(i32::MAX),
            bevy::picking::Pickable::IGNORE,
        ))
        .with_child((
            outlined_text(&mut images, &text, COUNTDOWN_TEXT_SIZE),
            bevy::picking::Pickable::IGNORE,
        ));
}

/// After holding, the F keys are shown at the top left, below the developer text
fn show_function_keys(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    developer_mode: Res<DeveloperMode>,
    by_holding: Res<TurnedOnByHolding>,
    shown: Query<Entity, With<FunctionKeys>>,
) {
    let wanted = developer_mode.0 && by_holding.0;
    if !wanted {
        for entity in &shown {
            commands.entity(entity).despawn();
        }
    } else if shown.is_empty() {
        let keys = commands
            .spawn((
                FunctionKeys,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(4),
                    top: px(32),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    ..default()
                },
                GlobalZIndex(i32::MAX),
            ))
            .id();
        for row in HELD_KEYS {
            let row_entity = commands
                .spawn((
                    ChildOf(keys),
                    Node {
                        column_gap: px(4),
                        ..default()
                    },
                ))
                .id();
            for &key in row {
                let image = crate::key_text::key_image(key, crate::game::CONTROL_KEY_SIZE);
                let size = image.size_f32();
                commands.spawn((
                    ChildOf(row_entity),
                    FunctionKey(key),
                    bevy::ui_widgets::Button,
                    ImageNode::new(images.add(image)),
                    Node {
                        width: px(size.x),
                        height: px(size.y),
                        ..default()
                    },
                ));
            }
        }
    }
}

/// Pressing an F key on the screen does the same as pressing it on a keyboard
fn press_function_keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    function_keys: Query<(&FunctionKey, Has<bevy::ui::Pressed>)>,
    mut held: Local<Vec<KeyCode>>,
) {
    for (function_key, pressed) in &function_keys {
        let key = function_key.0;
        let was_held = held.contains(&key);
        if pressed && !was_held {
            keys.press(key);
            held.push(key);
        } else if !pressed && was_held {
            keys.release(key);
            held.retain(|&other| other != key);
        }
    }
}

fn toggle_two_d_view(keys: Res<ButtonInput<KeyCode>>, mut two_d_view: ResMut<TwoDView>) {
    if keys.just_pressed(TWO_D_VIEW_KEY) {
        two_d_view.0 = !two_d_view.0;
    }
}

/// The developer text is in the chosen language
fn translate_developer_text(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    language: Res<crate::locale::Language>,
    texts: Query<Entity, With<DeveloperText>>,
) {
    for entity in &texts {
        commands.entity(entity).insert(outlined_text(
            &mut images,
            &developer_text(*language),
            DEVELOPER_TEXT_SIZE,
        ));
    }
}

fn show_developer_text(
    developer_mode: Res<DeveloperMode>,
    mut texts: Query<&mut Visibility, With<DeveloperText>>,
) {
    for mut visibility in &mut texts {
        *visibility = if developer_mode.0 {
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

    fn developer_text_visibility(app: &mut App) -> Visibility {
        let mut query = app
            .world_mut()
            .query_filtered::<&Visibility, With<DeveloperText>>();
        *query.single(app.world()).unwrap()
    }

    /// Type a text, key by key
    fn type_text(app: &mut App, text: &str) {
        for character in text.chars() {
            let key = match character {
                ' ' => KeyCode::Space,
                letter => {
                    let name = format!("Key{}", letter.to_ascii_uppercase());
                    [
                        KeyCode::KeyA,
                        KeyCode::KeyC,
                        KeyCode::KeyE,
                        KeyCode::KeyH,
                        KeyCode::KeyI,
                        KeyCode::KeyL,
                        KeyCode::KeyO,
                        KeyCode::KeyR,
                        KeyCode::KeyV,
                    ]
                    .into_iter()
                    .find(|key| format!("{key:?}") == name)
                    .unwrap()
                }
            };
            press(app, key);
        }
    }

    fn developer_mode(app: &App) -> bool {
        app.world().resource::<DeveloperMode>().0
    }

    /// Tests R20.14: The game can be started in developer mode, by running it with the
    /// `--iloverichel` flag, from [#174](https://github.com/richelbilderbeek/punl/issues/174)
    #[test]
    fn the_game_starts_in_developer_mode_with_a_flag() {
        let args = |args: &[&str]| args.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(
            developer_mode_from_args(args(&["punl", "--iloverichel"])),
            DeveloperMode(true)
        );
        assert_eq!(
            developer_mode_from_args(args(&["punl"])),
            DeveloperMode(false)
        );
        assert_eq!(
            developer_mode_from_args(args(&["punl", "iloverichel"])),
            DeveloperMode(false)
        );
        // `main.rs` uses this
        let main = std::fs::read_to_string("src/main.rs").unwrap();
        assert!(main.contains("developer_mode_from_args(std::env::args())"));
        // The game keeps developer mode, as set at the start
        let mut app = App::new();
        app.insert_resource(DeveloperMode(true))
            .add_plugins(MinimalPlugins)
            .add_plugins(DeveloperPlugin);
        assert_eq!(
            *app.world().resource::<DeveloperMode>(),
            DeveloperMode(true)
        );
    }

    /// Tests R20.15: The script `docs/scripts/build_and_run.sh` starts the game in developer mode
    /// when it is called with the `--iloverichel` flag, from [#174](https://github.com/richelbilderbeek/punl/issues/174)
    #[test]
    fn the_build_and_run_script_passes_the_developer_flag() {
        let script = std::fs::read_to_string("docs/scripts/build_and_run.sh").unwrap();
        // The arguments of the script go to the game
        assert!(script.contains("cargo run --release -- \"$@\""));
        assert!(script.contains(DEVELOPER_FLAG));
    }

    /// Tests R20.1: Developer mode is turned on by typing `iloverichel` anywhere:
    /// all letters in lowercase, without spaces. A pling is heard when developer mode is turned on.
    /// Developer mode cannot be turned off
    /// Tests R20.9: F8 makes the player invincible: whenever the player is damaged, it does not
    /// die. Pressing F8 again makes the player vulnerable again
    #[test]
    fn f8_makes_the_player_invincible() {
        let mut app = test_app();
        go_to(&mut app, crate::app_state::AppState::Playing);
        app.update();
        press(&mut app, KeyCode::F8);
        assert_eq!(
            *app.world().resource::<DeveloperInvincible>(),
            DeveloperInvincible(true)
        );
        // Damaged, the player does not die
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<crate::game::Player>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(player).insert(crate::game::Hurt);
        app.update();
        assert!(!app.world().contains_resource::<crate::game::Death>());
        press(&mut app, KeyCode::F8);
        assert_eq!(
            *app.world().resource::<DeveloperInvincible>(),
            DeveloperInvincible(false)
        );
        app.world_mut().entity_mut(player).insert(crate::game::Hurt);
        app.update();
        assert!(app.world().contains_resource::<crate::game::Death>());
    }

    /// Tests R20.10: F9 makes the player fly: it moves in the direction of the arrow keys, also up
    /// and down, without falling, and through blocks. Pressing F9 again makes the player walk again
    #[test]
    fn f9_makes_the_player_fly() {
        let mut app = test_app();
        go_to(&mut app, crate::app_state::AppState::Playing);
        app.update();
        let height = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&crate::physics::Body, With<crate::game::Player>>()
                .single(app.world())
                .unwrap()
                .position
                .y
        };
        press(&mut app, KeyCode::F9);
        assert_eq!(
            *app.world().resource::<DeveloperFlying>(),
            DeveloperFlying(true)
        );
        // Up goes up, without falling back
        let start = height(&mut app);
        hold(&mut app, KeyCode::ArrowUp);
        for _ in 0..20 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowUp);
        let up = height(&mut app);
        assert!(up > start + 1.0);
        for _ in 0..20 {
            app.update();
        }
        assert!((height(&mut app) - up).abs() < 0.01);
        // Down goes down, also through the ground
        hold(&mut app, KeyCode::ArrowDown);
        for _ in 0..60 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowDown);
        assert!(height(&mut app) < start - 1.0);
        press(&mut app, KeyCode::F9);
        assert_eq!(
            *app.world().resource::<DeveloperFlying>(),
            DeveloperFlying(false)
        );
    }

    #[test]
    fn typing_iloverichel_turns_on_developer_mode() {
        let mut app = test_app_without_developer_mode();
        assert!(!developer_mode(&app));
        assert_eq!(developer_text_visibility(&mut app), Visibility::Hidden);
        // With a space, nothing happens
        type_text(&mut app, "ilove richel");
        assert!(!developer_mode(&app));
        // In uppercase, nothing happens
        hold(&mut app, KeyCode::ShiftLeft);
        type_text(&mut app, "iloverichel");
        release(&mut app, KeyCode::ShiftLeft);
        assert!(!developer_mode(&app));
        type_text(&mut app, "iloverichel");
        assert!(developer_mode(&app));
        assert_eq!(count::<PlingSound>(&mut app), 1);
        assert_eq!(developer_text_visibility(&mut app), Visibility::Inherited);
        // It cannot be turned off: not by typing it again, nor by pressing F1
        type_text(&mut app, "iloverichel");
        press(&mut app, KeyCode::F1);
        assert!(developer_mode(&app));
        // Also while playing
        let mut app = test_app_without_developer_mode();
        go_to(&mut app, AppState::Playing);
        type_text(&mut app, "iloverichel");
        assert!(developer_mode(&app));
    }

    /// Tests R20.2: All F keys (F1, F2, etc.) are part of developer mode:
    /// when the game is not in developer mode, the F keys have no effect
    #[test]
    fn f_keys_have_no_effect_outside_of_developer_mode() {
        let mut app = test_app_without_developer_mode();
        go_to(&mut app, AppState::Playing);
        app.update();
        let lives = app.world().resource::<crate::players::Players>().lives();
        let zoom = main_camera_zoom(&mut app);
        for key in [
            KeyCode::F1,
            KeyCode::F2,
            KeyCode::F3,
            KeyCode::F4,
            KeyCode::F5,
        ] {
            press(&mut app, key);
        }
        assert_eq!(*app.world().resource::<TwoDView>(), TwoDView(false));
        assert_eq!(
            app.world().resource::<crate::players::Players>().lives(),
            lives
        );
        assert!((main_camera_zoom(&mut app) - zoom).abs() < 0.0001);
        assert_eq!(
            app.world().resource::<crate::game::LevelNumber>().0,
            1,
            "F4 does not skip a level"
        );
        assert_eq!(typed_character(KeyCode::KeyA, false), 'a');
        assert_eq!(typed_character(KeyCode::KeyA, true), 'A');
        assert_eq!(typed_character(KeyCode::Digit1, false), '#');
    }

    /// Tests R20.3: F1 shows the 2D view: pressing it shows the 2D view, pressing it again hides it
    #[test]
    fn f1_shows_and_hides_the_two_d_view() {
        let mut app = test_app();
        press(&mut app, KeyCode::F1);
        assert_eq!(*app.world().resource::<TwoDView>(), TwoDView(true));
        press(&mut app, KeyCode::F1);
        assert_eq!(*app.world().resource::<TwoDView>(), TwoDView(false));
    }

    #[test]
    fn the_two_d_view_works_while_playing() {
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        press(&mut app, KeyCode::F1);
        assert_eq!(*app.world().resource::<TwoDView>(), TwoDView(true));
    }

    /// Tests R20.7: Developer mode can be triggered by users that have a keyboard, or, for now,
    /// by holding a player character for 10 seconds in the main menu
    #[test]
    fn developer_mode_needs_a_keyboard_or_a_long_hold() {
        // The keys that can be pressed on the screen are the control keys, of which none is a letter
        let bindings = crate::controls::KeyBindings::default();
        for action in crate::controls::Action::ALL {
            let key = bindings.key(action);
            assert!(!format!("{key:?}").starts_with("Key"), "{key:?}");
        }
        assert!(
            DEVELOPER_CODE
                .chars()
                .all(|letter| letter.is_ascii_lowercase())
        );
        // Or holding a player character for 10 seconds
        let mut app = test_app_without_developer_mode();
        hold_player(&mut app, 9.0);
        assert!(!developer_mode(&app));
        // Letting go starts again
        hold_player(&mut app, 9.0);
        assert!(!developer_mode(&app));
        hold_player(&mut app, 10.0);
        assert!(developer_mode(&app));
    }

    /// Hold the first player character of the main menu for some seconds, then let go
    fn hold_player(app: &mut App, seconds: f32) {
        // A frame is never longer than a quarter of a second
        let frame = std::time::Duration::from_millis(250);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame));
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<crate::menu::MenuPlayer>>()
            .iter(app.world())
            .next()
            .unwrap();
        app.world_mut().entity_mut(player).insert(bevy::ui::Pressed);
        for _ in 0..(seconds * 4.0) as usize {
            app.update();
        }
        app.world_mut()
            .entity_mut(player)
            .remove::<bevy::ui::Pressed>();
        app.update();
    }

    /// Press and let go of the first of the buttons of a kind that is wanted
    fn tap<C: Component>(app: &mut App, wanted: impl Fn(&C) -> bool) {
        let mut query = app.world_mut().query::<(Entity, &C)>();
        let entity = query
            .iter(app.world())
            .find(|(_, button)| wanted(button))
            .unwrap()
            .0;
        app.world_mut().entity_mut(entity).insert(bevy::ui::Pressed);
        app.update();
        // In the game, this is done at the start of every frame
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.world_mut()
            .entity_mut(entity)
            .remove::<bevy::ui::Pressed>();
        app.update();
    }

    /// Tests R20.11: After developer mode is triggered by holding, the F keys F1 to F5, F8 and F9
    /// are shown as images of keys at the top left, and pressing one does the same as pressing that key.
    /// This is temporary, for tablets
    #[test]
    fn after_holding_the_f_keys_are_on_the_screen() {
        let mut app = test_app_without_developer_mode();
        type_text(&mut app, "iloverichel");
        assert_eq!(count::<FunctionKey>(&mut app), 0);
        // Typing may have left the main menu
        go_to(&mut app, AppState::Menu);
        hold_player(&mut app, DEVELOPER_HOLD_SECONDS);
        assert_eq!(count::<FunctionKey>(&mut app), 7);
        tap::<FunctionKey>(&mut app, |key| key.0 == KeyCode::F1);
        assert_eq!(*app.world().resource::<TwoDView>(), TwoDView(true));
        // Without developer mode, as in Expert mode, they are gone
        app.insert_resource(DeveloperMode(false));
        app.update();
        assert_eq!(count::<FunctionKey>(&mut app), 0);
    }

    /// Tests R13.15: Whenever the game is in developer mode, this is displayed by showing the text
    /// 'Dev mode' at the top-left corner of the screen
    #[test]
    fn developer_mode_shows_dev_mode_at_the_top_left() {
        let mut app = test_app_without_developer_mode();
        assert_eq!(developer_text_visibility(&mut app), Visibility::Hidden);
        type_text(&mut app, "iloverichel");
        assert_eq!(developer_text_visibility(&mut app), Visibility::Inherited);
        let (text, node) = app
            .world_mut()
            .query_filtered::<(&OutlinedText, &Node), With<DeveloperText>>()
            .single(app.world())
            .map(|(text, node)| (text.0.clone(), node.clone()))
            .unwrap();
        assert_eq!(text, "Dev mode");
        assert_ne!(node.left, Val::Auto);
        assert_eq!(node.right, Val::Auto);
        // Above the level, that is at the top-left too
        assert!(
            matches!(node.top, Val::Px(top) if top + DEVELOPER_TEXT_SIZE <= crate::game::HUD_TOP)
        );
    }

    /// Tests R20.8: Developer mode is disabled whenever the user starts a game in Expert mode
    #[test]
    fn developer_mode_is_disabled_in_expert_mode() {
        let mut app = test_app();
        // In Beginner mode, developer mode stays
        go_to(&mut app, AppState::LevelStart);
        assert!(app.world().resource::<DeveloperMode>().0);
        go_to(&mut app, AppState::Menu);
        app.insert_resource(crate::flashbang::GameMode::Expert);
        go_to(&mut app, AppState::LevelStart);
        assert!(!app.world().resource::<DeveloperMode>().0);
    }

    /// Tests R20.12: While a player character is held in the main menu, the seconds to go until
    /// developer mode is triggered are counted down near the top of the screen
    #[test]
    fn holding_a_player_counts_down() {
        let mut app = test_app_without_developer_mode();
        let frame = std::time::Duration::from_millis(250);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame));
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<crate::menu::MenuPlayer>>()
            .iter(app.world())
            .next()
            .unwrap();
        let shown = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Children, With<HoldCountdown>>()
                .iter(app.world())
                .map(|children| children[0])
                .collect::<Vec<_>>()
                .into_iter()
                .map(|child| app.world().get::<OutlinedText>(child).unwrap().0.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(&mut app), Vec::<String>::new());
        app.world_mut().entity_mut(player).insert(bevy::ui::Pressed);
        app.update();
        assert_eq!(shown(&mut app), ["Dev mode: 10"]);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(shown(&mut app), ["Dev mode: 9"]);
        // Letting go takes it away
        app.world_mut()
            .entity_mut(player)
            .remove::<bevy::ui::Pressed>();
        app.update();
        assert_eq!(shown(&mut app), Vec::<String>::new());
        // And it is gone once developer mode is on
        hold_player(&mut app, DEVELOPER_HOLD_SECONDS);
        assert_eq!(shown(&mut app), Vec::<String>::new());
    }
}
