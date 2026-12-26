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

/// The line on the 'Options' screen to choose the colours: regular or colour-blind
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ColoursLine;

/// The text on the line on the 'Options' screen to choose the colours
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ColoursText;

/// The text of the line on the 'Options' screen to choose the colours
#[must_use]
pub fn colours_text(language: crate::locale::Language, colour_blind: bool) -> String {
    let colours = crate::locale::tr(
        language,
        if colour_blind {
            "options-colours-colour-blind"
        } else {
            "options-colours-regular"
        },
    );
    crate::locale::text(language, "options-colours", &[("colours", &colours)])
}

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
/// one for each action, one for the language and one for the colours
const LINE_COUNT: usize = Action::ALL.len() + 2;

/// The index of the line on the 'Options' screen to choose the language
const LANGUAGE_LINE: usize = Action::ALL.len();

/// The index of the line on the 'Options' screen to choose the colours
const COLOURS_LINE: usize = Action::ALL.len() + 1;

/// The height of a line on the 'Options' screen, in pixels
const OPTIONS_LINE_HEIGHT: f32 = 42.0;

/// The font size of a line on the 'Options' screen
const OPTIONS_FONT_SIZE: f32 = 28.0;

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
        OPTIONS_FONT_SIZE,
    )
}

fn spawn_controls(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    bindings: Res<KeyBindings>,
    language: Res<crate::locale::Language>,
    colour_blind: Res<crate::colour_blind::ColourBlind>,
) {
    commands.insert_resource(ControlsScreen::default());
    let language_line = outlined_text(&mut images, &language_text(*language), OPTIONS_FONT_SIZE);
    let colours_line = outlined_text(
        &mut images,
        &colours_text(*language, colour_blind.0),
        OPTIONS_FONT_SIZE,
    );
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
                            height: px(OPTIONS_LINE_HEIGHT),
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
                        height: px(OPTIONS_LINE_HEIGHT),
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
            parent
                .spawn((
                    ColoursLine,
                    Node {
                        width: px(480),
                        height: px(OPTIONS_LINE_HEIGHT),
                        border: UiRect::all(px(3)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(NORMAL_COLOR),
                ))
                .with_children(|button| {
                    button.spawn((ColoursText, colours_line));
                });
            parent.spawn(hint);
        });
}

/// Choose an action, start changing its key, or set its key
fn controls_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut controls: ResMut<ControlsScreen>,
    mut bindings: ResMut<KeyBindings>,
    mut language: ResMut<crate::locale::Language>,
    mut colour_blind: ResMut<crate::colour_blind::ColourBlind>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if controls.waiting_for_key {
        // Escape stops changing the key; any other key becomes the key of the action
        if let Some(&key) = keys.get_just_pressed().next() {
            if key != KeyCode::Escape {
                bindings.set(Action::ALL[controls.selected], key);
            }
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
        if controls.selected == LANGUAGE_LINE {
            *language = language.next();
        } else if controls.selected == COLOURS_LINE {
            colour_blind.0 = !colour_blind.0;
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
    colour_blind: Res<crate::colour_blind::ColourBlind>,
    mut colours_lines: Query<
        &mut BorderColor,
        (
            With<ColoursLine>,
            Without<ActionLine>,
            Without<LanguageLine>,
        ),
    >,
    colours_texts: Query<(Entity, &crate::svg::OutlinedText), With<ColoursText>>,
) {
    let colours_selected = controls.selected == COLOURS_LINE;
    for mut border in &mut colours_lines {
        *border = BorderColor::all(if colours_selected {
            SELECTED_COLOR
        } else {
            NORMAL_COLOR
        });
    }
    let text = colours_text(*language, colour_blind.0);
    for (entity, shown) in &colours_texts {
        if shown.0 != text {
            commands
                .entity(entity)
                .insert(outlined_text(&mut images, &text, OPTIONS_FONT_SIZE));
        }
    }
    let selected = controls.selected == LANGUAGE_LINE;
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
                .insert(outlined_text(&mut images, &text, OPTIONS_FONT_SIZE));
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
        // The language is the line below the actions, above the colours
        press(&mut app, KeyCode::ArrowUp);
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
