//! The keys the player uses, and the 'Options' screen to change these.
//!
//! In the 'Options' screen, the up and down arrows choose an action,
//! Enter starts changing the key of that action, and the next key pressed becomes its key.
//! Escape goes back to the menu.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/punl/screenshots/2026-12-21_screens/controls.png" alt="Options screen" width="384">

use crate::app_state::{AppState, screen};
use crate::key_text::{Part, parts_text};
use crate::menu::{NORMAL_COLOR, SELECTED_COLOR};
use crate::svg::outlined_text;
use bevy::prelude::*;

/// The actions a player can do with a key, in the order of the 'Options' screen
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Left,
    Right,
    Up,
    Down,
    /// The action key: holding it for 3 seconds triggers a flashbang
    Act,
}

impl Action {
    pub const ALL: [Action; 5] = [
        Action::Left,
        Action::Right,
        Action::Up,
        Action::Down,
        Action::Act,
    ];

    /// The name of the action, in a language
    #[must_use]
    pub fn name_in(self, language: crate::locale::Language) -> String {
        let key = match self {
            Action::Left => "action-left",
            Action::Right => "action-right",
            Action::Up => "action-up",
            Action::Down => "action-down",
            Action::Act => "action-act",
        };
        crate::locale::tr(language, key)
    }
}

/// The key of every action
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct KeyBindings {
    pub keys: [KeyCode; 5],
}

impl Default for KeyBindings {
    /// The arrows to move, the up arrow to jump and Space for an action
    fn default() -> Self {
        KeyBindings {
            keys: [
                KeyCode::ArrowLeft,
                KeyCode::ArrowRight,
                KeyCode::ArrowUp,
                KeyCode::ArrowDown,
                KeyCode::Space,
            ],
        }
    }
}

impl KeyBindings {
    /// The key of an action
    #[must_use]
    pub fn key(&self, action: Action) -> KeyCode {
        self.keys[action as usize]
    }

    /// Set the key of an action
    pub fn set(&mut self, action: Action, key: KeyCode) {
        self.keys[action as usize] = key;
    }
}

/// A readable name of a key, such as 'Arrow Left' or 'Space'
#[must_use]
pub fn key_name(key: KeyCode) -> String {
    let name = format!("{key:?}");
    let name = name
        .strip_prefix("Key")
        .or_else(|| name.strip_prefix("Digit"))
        .unwrap_or(&name)
        .to_string();
    // Put a space before every capital letter that follows a lower case letter
    let mut readable = String::new();
    let mut previous_is_lower = false;
    for character in name.chars() {
        if character.is_uppercase() && previous_is_lower {
            readable.push(' ');
        }
        previous_is_lower = character.is_lowercase();
        readable.push(character);
    }
    readable
}

/// The 'Options' screen: which action is selected, and if its key is being changed
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct ControlsScreen {
    pub selected: usize,
    pub waiting_for_key: bool,
}

/// The text shown for an action on the 'Options' screen,
/// with its key between square brackets
#[must_use]
pub fn action_text(
    bindings: &KeyBindings,
    action: Action,
    waiting: bool,
    language: crate::locale::Language,
) -> String {
    if waiting {
        press_a_key(action, language)
    } else {
        format!("{}: [{:?}]", action.name_in(language), bindings.key(action))
    }
}

/// The text shown while the key of an action is being changed
fn press_a_key(action: Action, language: crate::locale::Language) -> String {
    crate::locale::text(
        language,
        "options-press-a-key",
        &[("action", &action.name_in(language))],
    )
}

/// What is shown for an action on the 'Options' screen: its name and an image of its key
fn action_parts(
    bindings: &KeyBindings,
    action: Action,
    waiting: bool,
    language: crate::locale::Language,
) -> Vec<Part> {
    if waiting {
        vec![Part::Text(press_a_key(action, language))]
    } else {
        vec![
            Part::Text(format!("{}:", action.name_in(language))),
            Part::Key(bindings.key(action)),
        ]
    }
}

/// The title of the 'Options' screen
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct OptionsTitle;

/// The hint at the bottom of the 'Options' screen, how to change an option and go back
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct OptionsHint;

/// The line on the 'Options' screen to choose the language
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct LanguageLine;

/// The text on the line on the 'Options' screen to choose the language
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct LanguageText;

/// A line on the 'Options' screen, for an action
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ActionLine(pub Action);

/// The text of the line on the 'Options' screen to choose the language
#[must_use]
pub fn language_text(language: crate::locale::Language) -> String {
    crate::locale::text(
        language,
        "options-language",
        &[("language", language.name())],
    )
}

/// The number of lines that can be selected on the 'Options' screen:
/// one for each action, and one for the language
const LINE_COUNT: usize = Action::ALL.len() + 1;

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KeyBindings>()
            .add_systems(OnEnter(AppState::Options), spawn_controls)
            .add_systems(
                Update,
                (
                    controls_keyboard,
                    show_controls,
                    translate_options.run_if(resource_changed::<crate::locale::Language>),
                )
                    .chain()
                    .run_if(in_state(AppState::Options)),
            );
    }
}

/// The title and the hint of the 'Options' screen are in the chosen language
fn translate_options(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    language: Res<crate::locale::Language>,
    titles: Query<Entity, With<OptionsTitle>>,
    hints: Query<Entity, With<OptionsHint>>,
) {
    for entity in &titles {
        commands.entity(entity).insert(outlined_text(
            &mut images,
            &crate::locale::tr(*language, "options-title"),
            48.0,
        ));
    }
    for entity in &hints {
        commands
            .entity(entity)
            .despawn_related::<Children>()
            .insert(crate::key_text::key_text(
                &mut images,
                &crate::locale::tr(*language, "options-hint"),
                24.0,
            ));
    }
}

/// The text image of the line of an action
fn action_line(
    images: &mut Assets<Image>,
    bindings: &KeyBindings,
    action: Action,
    waiting: bool,
    language: crate::locale::Language,
) -> impl Bundle {
    let text = action_text(bindings, action, waiting, language);
    parts_text(
        images,
        vec![action_parts(bindings, action, waiting, language)],
        &text,
        32.0,
    )
}

fn spawn_controls(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    bindings: Res<KeyBindings>,
    language: Res<crate::locale::Language>,
) {
    commands.insert_resource(ControlsScreen::default());
    let language_line = outlined_text(&mut images, &language_text(*language), 32.0);
    let title = (
        OptionsTitle,
        outlined_text(
            &mut images,
            &crate::locale::tr(*language, "options-title"),
            48.0,
        ),
    );
    let hint = (
        OptionsHint,
        crate::key_text::key_text(
            &mut images,
            &crate::locale::tr(*language, "options-hint"),
            24.0,
        ),
    );
    let mut lines = Vec::new();
    for action in Action::ALL {
        lines.push(action_line(
            &mut images,
            &bindings,
            action,
            false,
            *language,
        ));
    }
    commands
        .spawn(screen(AppState::Options, Color::NONE))
        .with_children(|parent| {
            parent.spawn(title);
            for (action, line) in Action::ALL.into_iter().zip(lines) {
                parent
                    .spawn((
                        ActionLine(action),
                        Node {
                            width: px(480),
                            height: px(48),
                            border: UiRect::all(px(3)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderColor::all(NORMAL_COLOR),
                    ))
                    .with_children(|button| {
                        button.spawn(line);
                    });
            }
            parent
                .spawn((
                    LanguageLine,
                    Node {
                        width: px(480),
                        height: px(48),
                        border: UiRect::all(px(3)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(NORMAL_COLOR),
                ))
                .with_children(|button| {
                    button.spawn((LanguageText, language_line));
                });
            parent.spawn(hint);
        });
}

/// Choose an action, start changing its key, or set its key
fn controls_keyboard(
    keys: crate::gamepad::Input,
    mut controls: ResMut<ControlsScreen>,
    mut bindings: ResMut<KeyBindings>,
    mut language: ResMut<crate::locale::Language>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if controls.waiting_for_key {
        // Escape stops changing the key; any other key becomes the key of the action
        if keys.just_pressed(KeyCode::Escape) {
            controls.waiting_for_key = false;
        } else if let Some(&key) = keys.keyboard.get_just_pressed().next() {
            bindings.set(Action::ALL[controls.selected], key);
            controls.waiting_for_key = false;
        }
        return;
    }
    let count = LINE_COUNT;
    if keys.just_pressed(KeyCode::ArrowDown) {
        controls.selected = (controls.selected + 1) % count;
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        controls.selected = (controls.selected + count - 1) % count;
    }
    if keys.just_pressed(KeyCode::Enter) {
        if controls.selected == Action::ALL.len() {
            *language = language.next();
        } else {
            controls.waiting_for_key = true;
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::Menu);
    }
}

/// Show the keys of the actions, and which action is selected
fn show_controls(
    controls: Res<ControlsScreen>,
    bindings: Res<KeyBindings>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
    mut lines: Query<(&ActionLine, &mut BorderColor, &Children)>,
    texts: Query<&crate::svg::OutlinedText>,
    language: Res<crate::locale::Language>,
    mut language_lines: Query<&mut BorderColor, (With<LanguageLine>, Without<ActionLine>)>,
    language_texts: Query<(Entity, &crate::svg::OutlinedText), With<LanguageText>>,
) {
    let selected = controls.selected == Action::ALL.len();
    for mut border in &mut language_lines {
        *border = BorderColor::all(if selected {
            SELECTED_COLOR
        } else {
            NORMAL_COLOR
        });
    }
    let text = language_text(*language);
    for (entity, shown) in &language_texts {
        if shown.0 != text {
            commands
                .entity(entity)
                .insert(outlined_text(&mut images, &text, 32.0));
        }
    }
    for (line, mut border, children) in &mut lines {
        let index = Action::ALL.iter().position(|&a| a == line.0).unwrap();
        let selected = index == controls.selected;
        *border = BorderColor::all(if selected {
            SELECTED_COLOR
        } else {
            NORMAL_COLOR
        });
        let waiting = selected && controls.waiting_for_key;
        let text = action_text(&bindings, line.0, waiting, *language);
        for &child in children {
            if texts.get(child).is_ok_and(|shown| shown.0 != text) {
                commands
                    .entity(child)
                    .despawn_related::<Children>()
                    .insert(action_line(
                        &mut images,
                        &bindings,
                        line.0,
                        waiting,
                        *language,
                    ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg::OutlinedText;
    use crate::test_utils::*;

    fn texts(app: &mut App) -> Vec<String> {
        let mut query = app.world_mut().query::<(&OutlinedText, &ChildOf)>();
        let lines: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<ActionLine>>()
            .iter(app.world())
            .collect();
        query
            .iter(app.world())
            .filter(|(_, child_of)| lines.contains(&child_of.parent()))
            .map(|(text, _)| text.0.clone())
            .collect()
    }

    /// Tests R5.1: By default, the arrow keys move, the up key (the up arrow) makes the player jump
    /// and the action key (Space) makes the player do an action
    #[test]
    fn the_default_keys_are_the_arrows_up_to_jump_and_space_for_an_action() {
        let bindings = KeyBindings::default();
        assert_eq!(bindings.key(Action::Left), KeyCode::ArrowLeft);
        assert_eq!(bindings.key(Action::Right), KeyCode::ArrowRight);
        assert_eq!(bindings.key(Action::Up), KeyCode::ArrowUp);
        assert_eq!(bindings.key(Action::Down), KeyCode::ArrowDown);
        assert_eq!(bindings.key(Action::Act), KeyCode::Space);
    }

    #[test]
    fn there_is_no_key_for_running() {
        assert!(
            !Action::ALL
                .iter()
                .any(|action| action.name_in(crate::locale::Language::English) == "Run")
        );
    }

    #[test]
    fn keys_have_readable_names() {
        assert_eq!(key_name(KeyCode::ArrowLeft), "Arrow Left");
        assert_eq!(key_name(KeyCode::ShiftLeft), "Shift Left");
        assert_eq!(key_name(KeyCode::KeyJ), "J");
        assert_eq!(key_name(KeyCode::Digit2), "2");
        assert_eq!(key_name(KeyCode::Space), "Space");
    }

    /// Helps to test R13.10: 'Options' shows the 'Options' screen, in which the player can set the keys
    #[test]
    fn the_controls_screen_shows_the_key_of_every_action() {
        let mut app = test_app();
        go_to(&mut app, AppState::Options);
        app.update();
        assert_eq!(
            texts(&mut app),
            vec![
                "Left: [ArrowLeft]",
                "Right: [ArrowRight]",
                "Up: [ArrowUp]",
                "Down: [ArrowDown]",
                "Action: [Space]"
            ]
        );
        app.update();
        let keys = keys_shown(&mut app);
        for key in [
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::Space,
            KeyCode::Enter,
            KeyCode::Escape,
        ] {
            assert!(keys.contains(&key), "{key:?} is shown");
        }
    }

    /// Helps to test R13.10: 'Options' shows the 'Options' screen, in which the player can set the keys
    #[test]
    fn the_key_of_an_action_can_be_changed() {
        let mut app = test_app();
        go_to(&mut app, AppState::Options);
        // Select 'Jump'
        for _ in 0..4 {
            press(&mut app, KeyCode::ArrowDown);
        }
        press(&mut app, KeyCode::ArrowUp);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        app.update();
        assert!(texts(&mut app).contains(&"Action: press a key".to_string()));
        press(&mut app, KeyCode::KeyJ);
        app.update();
        assert_eq!(
            app.world().resource::<KeyBindings>().key(Action::Act),
            KeyCode::KeyJ
        );
        assert!(texts(&mut app).contains(&"Action: [KeyJ]".to_string()));
        app.update();
        assert!(keys_shown(&mut app).contains(&KeyCode::KeyJ));
        assert!(!keys_shown(&mut app).contains(&KeyCode::Space));
        // Escape while waiting for a key keeps the key
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Escape);
        assert_eq!(
            app.world().resource::<KeyBindings>().key(Action::Act),
            KeyCode::KeyJ
        );
        assert_eq!(state(&app), AppState::Options);
        // Escape goes back to the menu
        press(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), AppState::Menu);
    }

    /// Tests R13.10.1: In 'Options', the player can change the language of the game
    #[test]
    fn the_language_can_be_changed_in_options() {
        let mut app = test_app();
        go_to(&mut app, AppState::Options);
        let language_text = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&OutlinedText, With<LanguageText>>()
                .iter(app.world())
                .map(|text| text.0.clone())
                .collect::<Vec<String>>()
        };
        assert_eq!(
            language_text(&mut app),
            vec!["Language: English".to_string()]
        );
        // The language is the line below the actions
        press(&mut app, KeyCode::ArrowUp);
        press(&mut app, KeyCode::Enter);
        app.update();
        assert_eq!(
            *app.world().resource::<crate::locale::Language>(),
            crate::locale::Language::Swedish
        );
        assert_eq!(language_text(&mut app), vec!["Språk: Svenska".to_string()]);
        // The 'Options' screen is in Swedish now
        app.update();
        let title = app
            .world_mut()
            .query_filtered::<&OutlinedText, With<OptionsTitle>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert_eq!(title, "Inställningar");
        // Choosing the language does not change a key
        assert_eq!(
            *app.world().resource::<KeyBindings>(),
            KeyBindings::default()
        );
    }
}

#[cfg(test)]
mod gamepad_tests {
    use super::*;
    use crate::game::tests_support::{flat_level, player_body};
    use crate::game::{ACTIVE_KEY_COLOR, ControlKey, CurrentLevel, LevelPath};
    use crate::level::Tile;
    use crate::menu::{Menu, MenuItem};
    use crate::players::Players;
    use crate::test_utils::*;
    use bevy::input::InputPlugin;
    use bevy::input::gamepad::{
        GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
        RawGamepadButtonChangedEvent, RawGamepadEvent,
    };
    use bevy::prelude::GamepadButton::{DPadDown, DPadLeft, DPadRight, East, South, Start, West};

    fn connect(app: &mut App) -> Entity {
        let pad = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(GamepadConnectionEvent::new(
            pad,
            GamepadConnection::Connected {
                name: "Test".to_string(),
                vendor_id: None,
                product_id: None,
            },
        ));
        app.update();
        pad
    }

    fn button(app: &mut App, pad: Entity, button: GamepadButton, value: f32) {
        app.world_mut()
            .write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
                pad, button, value,
            )));
    }

    fn stick(app: &mut App, pad: Entity, axis: GamepadAxis, value: f32) {
        app.world_mut()
            .write_message(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(
                pad, axis, value,
            )));
        app.update();
    }

    fn tap(app: &mut App, pad: Entity, key: GamepadButton) {
        button(app, pad, key, 1.0);
        button(app, pad, key, 0.0);
        app.update();
    }

    fn game_with_gamepad() -> (App, Entity) {
        let mut app = test_app_without_developer_mode();
        app.add_plugins(InputPlugin);
        let pad = connect(&mut app);
        (app, pad)
    }

    fn control_key(app: &mut App, action: Action) -> Entity {
        app.world_mut()
            .query::<(Entity, &ControlKey)>()
            .iter(app.world())
            .find(|(_, key)| key.0 == action)
            .unwrap()
            .0
    }

    /// Tests R5.8: The game can be played with a gamepad, including the menus
    #[test]
    fn choose_a_game_with_a_gamepad() {
        let (mut app, pad) = game_with_gamepad();
        button(&mut app, pad, DPadRight, 1.0);
        app.update();
        assert!(app.world().get::<Gamepad>(pad).unwrap().pressed(DPadRight));
        app.update();
        assert_eq!(
            app.world().resource::<Menu>().game_type(),
            MenuItem::OnePlayer
        );
        tap(&mut app, pad, South);
        app.update();
        assert_eq!(state(&app), AppState::LevelStart);
    }

    /// Helps to test R5.8: A gamepad can choose an option, but cannot become a keyboard binding
    #[test]
    fn use_the_gamepad_in_options() {
        let (mut app, pad) = game_with_gamepad();
        go_to(&mut app, AppState::Options);
        tap(&mut app, pad, DPadDown);
        assert_eq!(app.world().resource::<ControlsScreen>().selected, 1);
        tap(&mut app, pad, South);
        tap(&mut app, pad, DPadLeft);
        assert!(app.world().resource::<ControlsScreen>().waiting_for_key);
        tap(&mut app, pad, East);
        assert!(!app.world().resource::<ControlsScreen>().waiting_for_key);
        assert_eq!(
            *app.world().resource::<KeyBindings>(),
            KeyBindings::default()
        );
        tap(&mut app, pad, East);
        app.update();
        assert_eq!(state(&app), AppState::Menu);
    }

    /// Helps to test R5.8: Walk with the stick, open a crate and jump with the gamepad
    #[test]
    fn play_with_a_gamepad() {
        let (mut app, pad) = game_with_gamepad();
        let mut level = flat_level();
        level.set_tile(2, 13, Tile::QuestionUp);
        let path = temp_level_path("gamepad");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        tap(&mut app, pad, DPadDown);
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 13),
            Tile::Ground
        );
        assert!(app.world().resource::<crate::run_time::RunTime>().started);
        let start = player_body(&mut app).position;
        stick(&mut app, pad, GamepadAxis::LeftStickX, 0.9);
        assert!(player_body(&mut app).position.x > start.x);
        stick(&mut app, pad, GamepadAxis::LeftStickX, 0.1);
        assert_eq!(player_body(&mut app).velocity.x, 0.0);
        tap(&mut app, pad, South);
        assert!(player_body(&mut app).position.y > start.y);
        tap(&mut app, pad, East);
        app.update();
        assert_eq!(state(&app), AppState::Menu);
    }

    /// Helps to test R5.8: Disconnecting releases only that gamepad's controls
    #[test]
    fn a_gamepad_does_not_release_a_key_or_another_gamepad() {
        let (mut app, pad) = game_with_gamepad();
        let other = connect(&mut app);
        go_to(&mut app, AppState::Playing);
        let right = control_key(&mut app, Action::Right);
        button(&mut app, pad, DPadRight, 1.0);
        app.update();
        assert_eq!(
            app.world().get::<ImageNode>(right).unwrap().color,
            ACTIVE_KEY_COLOR
        );
        assert!(
            !app.world()
                .resource::<ButtonInput<KeyCode>>()
                .pressed(KeyCode::ArrowRight)
        );
        button(&mut app, other, DPadRight, 1.0);
        app.world_mut().write_message(GamepadConnectionEvent::new(
            pad,
            GamepadConnection::Disconnected,
        ));
        app.update();
        assert!(player_body(&mut app).velocity.x > 0.0);
        hold(&mut app, KeyCode::ArrowRight);
        app.world_mut().write_message(GamepadConnectionEvent::new(
            other,
            GamepadConnection::Disconnected,
        ));
        app.update();
        assert!(player_body(&mut app).velocity.x > 0.0);
        release(&mut app, KeyCode::ArrowRight);
        app.update();
        assert_eq!(player_body(&mut app).velocity.x, 0.0);
    }

    /// Helps to test R5.8: The stick moves once per tilt and a held button does not close the next screen
    #[test]
    fn navigate_without_repeating() {
        let (mut app, pad) = game_with_gamepad();
        stick(&mut app, pad, GamepadAxis::LeftStickY, -0.8);
        stick(&mut app, pad, GamepadAxis::LeftStickY, -0.45);
        stick(&mut app, pad, GamepadAxis::LeftStickY, -0.6);
        assert_eq!(
            app.world().resource::<Menu>().selected(),
            MenuItem::Beginner
        );
        stick(&mut app, pad, GamepadAxis::LeftStickY, 0.8);
        assert_eq!(app.world().resource::<Menu>().selected(), MenuItem::Start);
        go_to(&mut app, AppState::Opening);
        button(&mut app, pad, Start, 1.0);
        app.update();
        assert!(
            app.world()
                .contains_resource::<crate::opening::OpeningFade>()
        );
        for _ in 0..60 {
            app.update();
        }
        assert_eq!(state(&app), AppState::Menu);
    }

    /// Helps to test R5.8: The stick and the on-screen key can be used together
    #[test]
    fn the_gamepad_stops_when_the_window_loses_focus() {
        let (mut app, pad) = game_with_gamepad();
        let window = app
            .world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow))
            .id();
        app.world_mut()
            .resource_mut::<KeyBindings>()
            .set(Action::Left, KeyCode::F1);
        go_to(&mut app, AppState::Playing);
        let left = control_key(&mut app, Action::Left);
        stick(&mut app, pad, GamepadAxis::LeftStickX, -0.8);
        assert!(player_body(&mut app).velocity.x < 0.0);
        assert!(
            !app.world()
                .resource::<ButtonInput<KeyCode>>()
                .pressed(KeyCode::F1)
        );
        app.world_mut().entity_mut(left).insert(bevy::ui::Pressed);
        stick(&mut app, pad, GamepadAxis::LeftStickX, 0.0);
        assert!(player_body(&mut app).velocity.x < 0.0);
        stick(&mut app, pad, GamepadAxis::LeftStickX, -0.8);
        app.world_mut()
            .entity_mut(left)
            .remove::<bevy::ui::Pressed>();
        app.update();
        assert!(player_body(&mut app).velocity.x < 0.0);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        app.update();
        assert_eq!(player_body(&mut app).velocity.x, 0.0);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
        app.update();
        assert_eq!(player_body(&mut app).velocity.x, 0.0);
        stick(&mut app, pad, GamepadAxis::LeftStickX, 0.0);
        stick(&mut app, pad, GamepadAxis::LeftStickX, -0.8);
        assert!(player_body(&mut app).velocity.x < 0.0);
    }

    /// Helps to test R5.8: The left face button must be held for three seconds
    #[test]
    fn hold_for_one_flashbang() {
        let (mut app, pad) = game_with_gamepad();
        let before = app.world().resource::<Players>().flashbangs[0];
        button(&mut app, pad, West, 1.0);
        for _ in 0..149 {
            app.update();
        }
        assert_eq!(app.world().resource::<Players>().flashbangs[0], before);
        for _ in 0..160 {
            app.update();
        }
        assert_eq!(app.world().resource::<Players>().flashbangs[0], before - 1);
    }
}
