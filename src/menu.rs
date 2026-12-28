//! The main menu: Start a game, Options,
//! About and Quit. The game is a 1-player game, in which the player controls Yendred.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/punl/screenshots/2026-12-21_screens/main_menu.png" alt="Main menu" width="384">

use crate::app_state::{AppState, screen};
use crate::flashbang::GameMode;
use crate::svg::outlined_text;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

/// The items of the main menu, row by row, from left to right
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuItem {
    Start,
    Options,
    About,
    Quit,
}

impl MenuItem {
    pub const ALL: [MenuItem; 4] = [
        MenuItem::Start,
        MenuItem::Options,
        MenuItem::About,
        MenuItem::Quit,
    ];

    /// The key of the text of the menu item in `assets/locales/<language>/menu.ftl`
    #[must_use]
    pub fn text_key(self) -> &'static str {
        match self {
            MenuItem::Start => "menu-start",
            MenuItem::Options => "menu-options",
            MenuItem::About => "menu-about",
            MenuItem::Quit => "menu-quit",
        }
    }

    /// The key that activates the menu item: the first letter of its label
    #[must_use]
    pub fn key(self, language: crate::locale::Language) -> KeyCode {
        let first = self.label(language).chars().next().unwrap_or(' ');
        key_of(first).unwrap_or(KeyCode::F24)
    }

    /// The text shown on the menu button, in a language
    #[must_use]
    pub fn label(self, language: crate::locale::Language) -> String {
        crate::locale::text(language, self.text_key(), &[])
    }
}

/// The key of a letter or digit, such as `KeyCode::KeyS` for 'S' or 's'
#[must_use]
pub fn key_of(character: char) -> Option<KeyCode> {
    const LETTERS: [KeyCode; 26] = [
        KeyCode::KeyA,
        KeyCode::KeyB,
        KeyCode::KeyC,
        KeyCode::KeyD,
        KeyCode::KeyE,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyH,
        KeyCode::KeyI,
        KeyCode::KeyJ,
        KeyCode::KeyK,
        KeyCode::KeyL,
        KeyCode::KeyM,
        KeyCode::KeyN,
        KeyCode::KeyO,
        KeyCode::KeyP,
        KeyCode::KeyQ,
        KeyCode::KeyR,
        KeyCode::KeyS,
        KeyCode::KeyT,
        KeyCode::KeyU,
        KeyCode::KeyV,
        KeyCode::KeyW,
        KeyCode::KeyX,
        KeyCode::KeyY,
        KeyCode::KeyZ,
    ];
    const DIGITS: [KeyCode; 10] = [
        KeyCode::Digit0,
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    let character = character.to_ascii_uppercase();
    if character.is_ascii_uppercase() {
        Some(LETTERS[(character as u8 - b'A') as usize])
    } else {
        character.to_digit(10).map(|digit| DIGITS[digit as usize])
    }
}

/// The main menu, which remembers which item is selected and whether the tutorial is done
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Menu {
    selected_index: usize,
    /// Has the player left or finished the tutorial? If not, 'Start' starts the tutorial
    tutorial_done: bool,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            selected_index: 0,
            tutorial_done: false,
        }
    }
}

impl Menu {
    /// Has the player left or finished the tutorial?
    #[must_use]
    pub fn tutorial_done(&self) -> bool {
        self.tutorial_done
    }

    /// The player has left or finished the tutorial: the game is in Beginner mode
    pub fn finish_tutorial(&mut self, mode: &mut GameMode) {
        self.tutorial_done = true;
        *mode = GameMode::Beginner;
    }

    #[must_use]
    pub fn selected(&self) -> MenuItem {
        MenuItem::ALL[self.selected_index]
    }

    pub fn select(&mut self, item: MenuItem) {
        self.selected_index = item as usize;
    }

    /// Select the item below, going to the top after the bottom item
    pub fn select_next(&mut self) {
        self.selected_index = (self.selected_index + 1) % MenuItem::ALL.len();
    }

    /// Select the item above, going to the bottom after the top item
    pub fn select_previous(&mut self) {
        self.selected_index = (self.selected_index + MenuItem::ALL.len() - 1) % MenuItem::ALL.len();
    }
}

/// The sprite of the player, Yendred, above the title
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct MenuPlayer;

/// The sprite of the player, in the center of the screen
#[derive(Component)]
pub struct MenuPlayers;

/// The buttons of the main menu, below the players
#[derive(Component)]
pub struct MenuButtons;

/// The title of the game, above the players
#[derive(Component)]
pub struct MenuTitle;

/// A button in the main menu
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct MenuButton(pub MenuItem);

/// The color of the outline of a button that is not selected
pub const NORMAL_COLOR: Color = Color::srgb(0.3, 0.3, 0.3);
/// The color of the outline of the selected button
pub const SELECTED_COLOR: Color = Color::srgb(1.0, 0.8, 0.2);
/// The background of the buttons
pub const NORMAL_BACKGROUND: Color = Color::NONE;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Menu>()
            .add_systems(OnEnter(AppState::Menu), (end_tutorial, spawn_menu).chain())
            .add_systems(
                Update,
                (menu_keyboard, select_hovered, highlight_selected)
                    .chain()
                    .run_if(in_state(AppState::Menu)),
            )
            .add_observer(on_button_activated);
    }
}

/// A row of buttons, next to each other, or a list, of which the options touch
fn row(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        column_gap: px(gap),
        ..default()
    }
}

/// Spawn the buttons of some menu items, in a row
fn spawn_buttons(
    parent: &mut ChildSpawnerCommands,
    images: &mut Assets<Image>,
    items: &[MenuItem],
    gap: f32,
    language: crate::locale::Language,
) {
    let labels: Vec<_> = items
        .iter()
        .map(|&item| button_label(images, item, language))
        .collect();
    parent.spawn(row(gap)).with_children(|row| {
        for (&item, label) in items.iter().zip(labels) {
            row.spawn(menu_button(item)).with_children(|button| {
                button.spawn(label);
            });
        }
    });
}

#[allow(clippy::too_many_lines)]
fn spawn_menu(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    language: Res<crate::locale::Language>,
) {
    let title = outlined_text(&mut images, "Punl: a 2D Journey", 40.0);
    commands
        .spawn(screen(AppState::Menu, Color::NONE))
        .with_children(|parent| {
            // The title, above the players
            parent
                .spawn((
                    MenuTitle,
                    Node {
                        position_type: PositionType::Absolute,
                        top: percent(20),
                        left: px(0),
                        right: px(0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_children(|row| {
                    row.spawn(title);
                });
            // The sprites of the players, in the center of the screen,
            // which is the center of the Ardean View
            parent
                .spawn((
                    MenuPlayers,
                    Node {
                        position_type: PositionType::Absolute,
                        top: percent(50),
                        margin: UiRect::top(px(-MENU_PLAYER_SIZE / 2.0)),
                        left: px(0),
                        right: px(0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::Center,
                        column_gap: px(16),
                        ..default()
                    },
                ))
                .with_children(|row| {
                    row.spawn((
                        MenuPlayer,
                        bevy::ui_widgets::Button,
                        ImageNode::new(asset_server.load("sprites/player_1.svg")),
                        Node {
                            width: px(MENU_PLAYER_SIZE),
                            height: px(MENU_PLAYER_SIZE),
                            ..default()
                        },
                    ));
                });
            // The buttons, below the players
            parent
                .spawn((
                    MenuButtons,
                    Node {
                        position_type: PositionType::Absolute,
                        top: percent(50),
                        margin: UiRect::top(px(MENU_PLAYER_SIZE / 2.0 + 16.0)),
                        left: px(0),
                        right: px(0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(8),
                        ..default()
                    },
                ))
                .with_children(|column| {
                    // 'Start'
                    spawn_buttons(column, &mut images, &[MenuItem::Start], 8.0, *language);
                    // 'Options', 'About' and 'Quit'
                    spawn_buttons(
                        column,
                        &mut images,
                        &[MenuItem::Options, MenuItem::About, MenuItem::Quit],
                        8.0,
                        *language,
                    );
                });
        });
}

/// A button of the main menu
fn menu_button(item: MenuItem) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        MenuButton(item),
        Node {
            height: px(MENU_BUTTON_HEIGHT),
            padding: UiRect::horizontal(px(6)),
            border: UiRect::all(px(3)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(NORMAL_COLOR),
        BackgroundColor(NORMAL_BACKGROUND),
    )
}

/// The height of a button of the main menu, in pixels
pub const MENU_BUTTON_HEIGHT: f32 = 80.0;
/// The font size of the text of a button of the main menu
pub const MENU_FONT_SIZE: f32 = 28.0;

/// When the tutorial is ended, either by finishing it or by pressing Escape,
/// the game mode is set to 'Beginner'
fn end_tutorial(
    mut commands: Commands,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    mut menu: ResMut<Menu>,
    mut mode: ResMut<GameMode>,
) {
    if tutorial.is_some() {
        commands.remove_resource::<crate::level_start::TutorialPlaying>();
        menu.finish_tutorial(&mut mode);
    }
}

/// The width and height of a player sprite in the menu, in pixels
pub const MENU_PLAYER_SIZE: f32 = 96.0;

/// Do what a menu item is for: start, choose an option of a list, or go to another screen
fn activate_item(
    item: MenuItem,
    next_state: &mut NextState<AppState>,
    exit: &mut MessageWriter<AppExit>,
) {
    match item {
        MenuItem::Start => next_state.set(AppState::LevelStart),
        MenuItem::Options => next_state.set(AppState::Options),
        MenuItem::About => next_state.set(AppState::About),
        MenuItem::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

fn menu_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    language: Res<crate::locale::Language>,
) {
    if keys.just_pressed(KeyCode::ArrowDown) {
        menu.select_next();
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        menu.select_previous();
    }
    // Only Enter activates the selected item: holding Space triggers a flashbang
    if keys.just_pressed(KeyCode::Enter) {
        let selected = menu.selected();
        activate_item(selected, &mut next_state, &mut exit);
    }
    if keys.just_pressed(KeyCode::Escape) {
        activate_item(MenuItem::Quit, &mut next_state, &mut exit);
    }
    for item in MenuItem::ALL {
        if keys.just_pressed(item.key(*language)) {
            menu.select(item);
            activate_item(item, &mut next_state, &mut exit);
        }
    }
}

/// Select the button under the mouse pointer
fn select_hovered(
    buttons: Query<(&Hovered, &MenuButton), Changed<Hovered>>,
    mut menu: ResMut<Menu>,
) {
    for (hovered, button) in &buttons {
        if hovered.0 {
            menu.select(button.0);
        }
    }
}

/// Do what a clicked menu button is for
fn on_button_activated(
    activate: On<Activate>,
    buttons: Query<&MenuButton>,
    mut menu: ResMut<Menu>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Ok(button) = buttons.get(activate.entity) {
        menu.select(button.0);
        activate_item(button.0, &mut next_state, &mut exit);
    }
}

/// The label of a menu button: its text, of which the first letter, its key, is bold
fn button_label(
    images: &mut Assets<Image>,
    item: MenuItem,
    language: crate::locale::Language,
) -> impl Bundle + use<> {
    let label = item.label(language);
    let image = crate::svg::bold_first_letter_image(&label, 32.0, crate::svg::TEXT_COLOR);
    (
        crate::svg::BoldFirstLetter(label.clone()),
        crate::svg::OutlinedText(label),
        ImageNode::new(images.add(image)),
    )
}

fn highlight_selected(menu: Res<Menu>, mut buttons: Query<(&MenuButton, &mut BorderColor)>) {
    for (button, mut color) in &mut buttons {
        let new_color = if button.0 == menu.selected() {
            SELECTED_COLOR
        } else {
            NORMAL_COLOR
        };
        *color = BorderColor::all(new_color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    fn node_of<T: Component>(app: &mut App) -> Node {
        app.world_mut()
            .query_filtered::<&Node, With<T>>()
            .single(app.world())
            .unwrap()
            .clone()
    }

    /// Tests R13.5: The sprite of the player in the menu is in the center of [the Ardean
    /// View](https://richelbilderbeek.github.io/punl/requirements/#6-ardean-view), with the title
    /// above him and the buttons below him, so that these do not overlap
    #[test]
    fn the_players_are_in_the_center_of_the_ardean_view_and_the_buttons_below_them() {
        let mut app = test_app();
        let players = node_of::<MenuPlayers>(&mut app);
        assert_eq!(players.position_type, PositionType::Absolute);
        assert_eq!(players.top, percent(50));
        assert_eq!(players.margin.top, px(-MENU_PLAYER_SIZE / 2.0));
        let buttons = node_of::<MenuButtons>(&mut app);
        assert_eq!(buttons.position_type, PositionType::Absolute);
        assert_eq!(buttons.top, percent(50));
        // The buttons start below the players
        let Val::Px(margin) = buttons.margin.top else {
            panic!("The margin of the buttons is in pixels");
        };
        assert!(margin >= MENU_PLAYER_SIZE / 2.0);
        // The title is above the players
        let title = node_of::<MenuTitle>(&mut app);
        let Val::Percent(top) = title.top else {
            panic!("The top of the title is a percentage");
        };
        assert!(top < 50.0);
    }

    /// Tests R13.3.2: To fit on the screen, 'Start' is above 'Options', 'About' and 'Quit',
    /// which are next to each other
    #[test]
    fn with_big_keys_the_buttons_fit_on_the_screen_in_two_rows() {
        let mut app = test_app();
        let mut query = app.world_mut().query::<(&MenuButton, &ChildOf)>();
        let parents: Vec<(MenuItem, Entity)> = query
            .iter(app.world())
            .map(|(button, child_of)| (button.0, child_of.parent()))
            .collect();
        let parent_of = |item: MenuItem| parents.iter().find(|(i, _)| *i == item).unwrap().1;
        // 'Options', 'About' and 'Quit' are next to each other
        let row = parent_of(MenuItem::Options);
        assert_eq!(parent_of(MenuItem::About), row);
        assert_eq!(parent_of(MenuItem::Quit), row);
        // 'Start' is in a row of its own
        assert_eq!(
            app.world()
                .get::<Node>(parent_of(MenuItem::Start))
                .unwrap()
                .flex_direction,
            FlexDirection::Row
        );
        assert_eq!(
            app.world().get::<Node>(row).unwrap().flex_direction,
            FlexDirection::Row
        );
        // Two rows, from top to bottom
        let buttons = app
            .world_mut()
            .query_filtered::<&Children, With<MenuButtons>>()
            .single(app.world())
            .unwrap()
            .to_vec();
        assert_eq!(buttons, vec![parent_of(MenuItem::Start), row]);
    }

    /// Tests R13.2: The main menu has 'Start', 'Options', 'About' and 'Quit'
    #[test]
    fn menu_has_start_about_quit() {
        let labels: Vec<_> = MenuItem::ALL
            .iter()
            .map(|item| item.label(crate::locale::Language::English))
            .collect();
        assert_eq!(labels, vec!["Start", "Options", "About", "Quit"]);
    }

    #[test]
    fn the_key_of_a_letter_or_digit_is_found() {
        assert_eq!(key_of('s'), Some(KeyCode::KeyS));
        assert_eq!(key_of('1'), Some(KeyCode::Digit1));
        assert_eq!(key_of('-'), None);
    }

    #[test]
    fn first_item_is_selected_at_start() {
        assert_eq!(Menu::default().selected(), MenuItem::Start);
    }

    #[test]
    fn selection_wraps_around() {
        let mut menu = Menu::default();
        menu.select_previous();
        assert_eq!(menu.selected(), MenuItem::Quit);
        menu.select_next();
        assert_eq!(menu.selected(), MenuItem::Start);
        menu.select(MenuItem::About);
        assert_eq!(menu.selected(), MenuItem::About);
    }

    #[test]
    fn menu_shows_four_buttons() {
        let mut app = test_app();
        assert_eq!(count::<MenuButton>(&mut app), 4);
    }

    /// All text in the menu is outlined text
    #[test]
    fn menu_text_is_outlined() {
        let mut app = test_app();
        let mut query = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, Without<crate::developer::DeveloperText>>(
            );
        let mut texts: Vec<_> = query.iter(app.world()).map(|text| text.0.clone()).collect();
        texts.sort();
        assert_eq!(
            texts,
            vec!["About", "Options", "Punl: a 2D Journey", "Quit", "Start"]
        );
    }

    fn selected_item(app: &App) -> MenuItem {
        app.world().resource::<Menu>().selected()
    }

    /// Tests R13.3: In the main menu, the first letter of every button is written in a bold font,
    /// to signal to the user that pressing that button means triggering that menu item
    #[test]
    fn the_first_letter_of_every_menu_item_is_bold() {
        let mut app = test_app();
        app.update();
        let labels: Vec<String> = app
            .world_mut()
            .query::<&crate::svg::BoldFirstLetter>()
            .iter(app.world())
            .map(|label| label.0.clone())
            .collect();
        for label in ["Start", "Options", "About", "Quit"] {
            assert!(labels.contains(&label.to_string()), "{labels:?}");
        }
        // No images of keys in the buttons
        assert!(!keys_shown(&mut app).contains(&KeyCode::KeyS));
        // The first letter is bold, the rest of the text is not
        let svg = crate::svg::bold_first_letter_svg("Start", 32.0, "white");
        assert!(svg.contains(r#"font-weight="bold""#));
        assert!(svg.contains(">S</tspan>tart</text>"));
        // 'Start' is in the row above the row with 'Options', 'About' and 'Quit'
        let row_of = |app: &mut App, item: MenuItem| {
            app.world_mut()
                .query::<(&MenuButton, &ChildOf)>()
                .iter(app.world())
                .find(|(button, _)| button.0 == item)
                .unwrap()
                .1
                .parent()
        };
        let start = row_of(&mut app, MenuItem::Start);
        let options = row_of(&mut app, MenuItem::Options);
        assert_eq!(options, row_of(&mut app, MenuItem::About));
        assert_eq!(options, row_of(&mut app, MenuItem::Quit));
        let column = app.world().get::<ChildOf>(start).unwrap().parent();
        let rows: Vec<Entity> = app.world().get::<Children>(column).unwrap().to_vec();
        let position = |row: Entity| rows.iter().position(|&other| other == row).unwrap();
        assert!(position(start) < position(options));
    }

    #[test]
    fn arrow_keys_change_the_selection() {
        let mut app = test_app();
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(selected_item(&app), MenuItem::Options);
        press(&mut app, KeyCode::ArrowUp);
        assert_eq!(selected_item(&app), MenuItem::Start);
    }

    #[test]
    fn selected_button_is_highlighted() {
        let mut app = test_app();
        press(&mut app, KeyCode::ArrowDown);
        let mut query = app.world_mut().query::<(&MenuButton, &BorderColor)>();
        for (button, color) in query.iter(app.world()) {
            let expected = if button.0 == MenuItem::Options {
                SELECTED_COLOR
            } else {
                NORMAL_COLOR
            };
            assert_eq!(*color, BorderColor::all(expected));
        }
    }

    /// Tests R13.6: 'Start' starts a game at the correct level. As long as the tutorial is not
    /// left or finished, [the tutorial level](#16-tutorial-level) is started, after that the
    /// regular levels are started
    /// Tests R2.5: The game is a 1-player game, in which the player controls the Ardean called
    /// Yendred
    #[test]
    fn start_shows_the_start_level_screen() {
        for tutorial_done in [false, true] {
            let mut app = test_app();
            if tutorial_done {
                let mut mode = crate::flashbang::GameMode::Beginner;
                app.world_mut()
                    .resource_mut::<Menu>()
                    .finish_tutorial(&mut mode);
            }
            press(&mut app, KeyCode::KeyS);
            assert_eq!(state(&app), AppState::LevelStart);
            app.update();
            assert_eq!(app.world().resource::<crate::players::Players>().count, 1);
            let path = app
                .world()
                .resource::<crate::game::LevelPath>()
                .0
                .to_string_lossy()
                .to_string();
            let expected = if tutorial_done {
                crate::level::level_path(1)
            } else {
                crate::level::TUTORIAL_PATH.to_string()
            };
            assert_eq!(path, expected);
        }
    }

    /// Tests R13.6.1: Finishing [the tutorial level](#16-tutorial-level) goes back to the main
    /// menu, in Beginner mode
    #[test]
    fn finishing_the_tutorial_goes_back_to_the_menu_in_beginner_mode() {
        let mut app = test_app();
        press(&mut app, KeyCode::KeyS);
        go_to(&mut app, AppState::Playing);
        app.world_mut()
            .insert_resource(crate::game::LevelCleared::new());
        for _ in 0..((crate::game::LEVEL_CLEARED_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::Menu);
        assert!(app.world().resource::<Menu>().tutorial_done());
        assert_eq!(mode(&app), crate::flashbang::GameMode::Beginner);
    }

    /// Tests R16.18: When the tutorial is ended, either by finishing it or by pressing Escape,
    /// the game mode is set to 'Beginner'
    #[test]
    fn escaping_from_the_tutorial_sets_the_mode_to_beginner() {
        let mut app = test_app();
        press(&mut app, KeyCode::KeyS);
        go_to(&mut app, AppState::Playing);
        press(&mut app, KeyCode::Escape);
        app.update();
        assert_eq!(state(&app), AppState::Menu);
        assert!(app.world().resource::<Menu>().tutorial_done());
        assert_eq!(mode(&app), crate::flashbang::GameMode::Beginner);
        assert!(
            !app.world()
                .contains_resource::<crate::level_start::TutorialPlaying>()
        );
    }

    /// Tests R13.9: 'Options' shows the 'Options' screen, in which the player can set the keys
    #[test]
    fn options_shows_the_options_screen() {
        let mut app = test_app();
        app.world_mut()
            .resource_mut::<Menu>()
            .select(MenuItem::Options);
        press(&mut app, KeyCode::Enter);
        assert_eq!(state(&app), AppState::Options);
        let mut app = test_app();
        press(&mut app, KeyCode::KeyO);
        assert_eq!(state(&app), AppState::Options);
    }

    /// Helps to test R13.1: All menu screens (the main menu, 'About' and 'Options') show an Ardean View
    #[test]
    fn about_shows_the_about_screen() {
        let mut app = test_app();
        for _ in 0..2 {
            press(&mut app, KeyCode::ArrowDown);
        }
        assert_eq!(selected_item(&app), MenuItem::About);
        press(&mut app, KeyCode::Enter);
        assert_eq!(state(&app), AppState::About);
    }

    /// Tests R13.8: In the menu, in English, pressing 'S' starts the game, 'O' shows the 'Options' screen,
    #[test]
    fn letter_keys_activate_menu_items() {
        let mut app = test_app();
        press(&mut app, KeyCode::KeyA);
        assert_eq!(state(&app), AppState::About);
        let mut app = test_app();
        press(&mut app, KeyCode::KeyS);
        assert_eq!(state(&app), AppState::LevelStart);
        let mut app = test_app();
        press(&mut app, KeyCode::KeyO);
        assert_eq!(state(&app), AppState::Options);
        let mut app = test_app();
        press(&mut app, KeyCode::KeyQ);
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    /// Helps to test R13.7: 'Quit' quits the game
    #[test]
    fn escape_quits_the_game() {
        let mut app = test_app();
        press(&mut app, KeyCode::Escape);
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    /// Tests R13.7: 'Quit' quits the game
    #[test]
    fn quit_quits_the_game() {
        let mut app = test_app();
        press(&mut app, KeyCode::ArrowUp);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    fn button_entity(app: &mut App, item: MenuItem) -> Entity {
        let mut query = app.world_mut().query::<(Entity, &MenuButton)>();
        query
            .iter(app.world())
            .find(|(_, button)| button.0 == item)
            .map(|(entity, _)| entity)
            .unwrap()
    }

    #[test]
    fn hovering_selects_a_button() {
        let mut app = test_app();
        let entity = button_entity(&mut app, MenuItem::About);
        app.world_mut().entity_mut(entity).insert(Hovered(true));
        app.update();
        assert_eq!(selected_item(&app), MenuItem::About);
        app.world_mut().entity_mut(entity).insert(Hovered(false));
        app.update();
        assert_eq!(selected_item(&app), MenuItem::About);
    }

    #[test]
    fn clicking_a_button_activates_it() {
        let mut app = test_app();
        let entity = button_entity(&mut app, MenuItem::About);
        app.world_mut().trigger(Activate { entity });
        app.update();
        assert_eq!(selected_item(&app), MenuItem::About);
        assert_eq!(state(&app), AppState::About);
    }

    #[test]
    fn activating_something_else_does_nothing() {
        let mut app = test_app();
        let entity = app.world_mut().spawn_empty().id();
        app.world_mut().trigger(Activate { entity });
        app.update();
        assert_eq!(state(&app), AppState::Menu);
    }

    fn mode(app: &App) -> crate::flashbang::GameMode {
        *app.world().resource::<crate::flashbang::GameMode>()
    }

    /// Tests R4.2: The game keeps track of the game mode: it starts with the tutorial, after
    /// which it is in Beginner mode
    #[test]
    fn at_startup_the_tutorial_is_not_done() {
        let app = test_app();
        assert!(!app.world().resource::<Menu>().tutorial_done());
        assert_eq!(mode(&app), crate::flashbang::GameMode::Beginner);
    }

    /// Tests R13.4: The main menu has no selection of game modes
    #[test]
    fn the_menu_has_no_game_mode_selection() {
        let mut app = test_app();
        for key in [KeyCode::ArrowRight, KeyCode::ArrowLeft, KeyCode::KeyE] {
            press(&mut app, key);
            assert_eq!(state(&app), AppState::Menu);
        }
        assert!(!app.world().resource::<Menu>().tutorial_done());
    }

    /// Tests R13.3.1: The texts of the buttons, and so their keys, change with the language: in
    /// every language, the first letter of every button is its key, and no two buttons have the
    /// same key
    /// Tests R13.3.1.1: In Swedish, the buttons are 'Starta', 'Inställningar', 'Om' and 'Avsluta'
    #[test]
    fn the_keys_of_the_buttons_change_with_the_language() {
        use crate::locale::Language;
        for language in Language::ALL {
            let keys: Vec<KeyCode> = MenuItem::ALL
                .iter()
                .map(|item| item.key(language))
                .collect();
            for (index, key) in keys.iter().enumerate() {
                assert!(!keys[..index].contains(key), "{key:?} in {language:?}");
            }
            for item in MenuItem::ALL {
                let first = item.label(language).chars().next().unwrap();
                assert_eq!(Some(item.key(language)), key_of(first), "{item:?}");
            }
        }
        assert_eq!(MenuItem::Options.label(Language::Swedish), "Inställningar");
        // In Swedish, 'I' shows the options, and the menu shows the Swedish texts
        let mut app = test_app();
        app.insert_resource(Language::Swedish);
        go_to(&mut app, AppState::About);
        go_to(&mut app, AppState::Menu);
        let texts: Vec<String> = app
            .world_mut()
            .query::<&crate::svg::OutlinedText>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .collect();
        assert!(texts.contains(&"Starta".to_string()), "{texts:?}");
        press(&mut app, KeyCode::KeyI);
        assert_eq!(state(&app), AppState::Options);
    }
}
