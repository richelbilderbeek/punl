//! The main menu: Start a game, of a type and in a mode, Options, About and Quit.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/screenshots/2026-12-21_screens/main_menu.png" alt="Main menu" width="384">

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
    /// The options of the list of the modes
    Beginner,
    Expert,
    /// The options of the list of the types of game
    Tutorial,
    OnePlayer,
    TwoPlayers,
    Options,
    About,
    Quit,
}

impl MenuItem {
    pub const ALL: [MenuItem; 9] = [
        MenuItem::Start,
        MenuItem::Beginner,
        MenuItem::Expert,
        MenuItem::Tutorial,
        MenuItem::OnePlayer,
        MenuItem::TwoPlayers,
        MenuItem::Options,
        MenuItem::About,
        MenuItem::Quit,
    ];

    /// The key of the text of the menu item in `assets/locales/<language>/menu.ftl`
    #[must_use]
    pub fn text_key(self) -> &'static str {
        match self {
            MenuItem::Start => "menu-start",
            MenuItem::Beginner => "menu-beginner",
            MenuItem::Expert => "menu-expert",
            MenuItem::Tutorial => "menu-tutorial",
            MenuItem::OnePlayer => "menu-one-player",
            MenuItem::TwoPlayers => "menu-two-players",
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

/// The types of game, in the order of their list
pub const GAME_TYPES: [MenuItem; 3] = [
    MenuItem::Tutorial,
    MenuItem::OnePlayer,
    MenuItem::TwoPlayers,
];

/// The main menu, which remembers which item is selected and which type of game is chosen
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Menu {
    selected_index: usize,
    /// The chosen type of game: 'Tutorial', '1 player' or '2 players'
    game_type: MenuItem,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            selected_index: 0,
            game_type: MenuItem::Tutorial,
        }
    }
}

impl Menu {
    /// The number of players of the game that 'Start' starts: 1 or 2.
    /// Until there is a tutorial, a tutorial is a game for one player
    #[must_use]
    pub fn player_count(&self) -> usize {
        if self.game_type == MenuItem::TwoPlayers {
            2
        } else {
            1
        }
    }

    /// The chosen type of game
    #[must_use]
    pub fn game_type(&self) -> MenuItem {
        self.game_type
    }

    /// Is a menu item the chosen option of its list?
    #[must_use]
    pub fn is_chosen(&self, item: MenuItem, mode: GameMode) -> bool {
        match item {
            MenuItem::Beginner => mode == GameMode::Beginner,
            MenuItem::Expert => mode == GameMode::Expert,
            MenuItem::Tutorial | MenuItem::OnePlayer | MenuItem::TwoPlayers => {
                item == self.game_type
            }
            _ => false,
        }
    }

    /// Choose a type of game: 'Tutorial', '1 player' or '2 players'
    pub fn choose_game_type(&mut self, game_type: MenuItem) {
        self.game_type = game_type;
    }

    /// Choose the next (1) or previous (-1) type of game, staying at the ends of the list
    pub fn choose_next_game_type(&mut self, step: isize) {
        let index = GAME_TYPES
            .iter()
            .position(|&item| item == self.game_type)
            .unwrap_or(1);
        let next = index.saturating_add_signed(step).min(GAME_TYPES.len() - 1);
        self.game_type = GAME_TYPES[next];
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

/// The sprite of a player above the title, by the number of the player: 1 or 2
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct MenuPlayer(pub usize);

/// The tip 'Tip: hold Space 3 seconds', that flies over the first menu
#[derive(Component, Debug, Default)]
pub struct MenuHint {
    /// How far the hint has flown, from 0.0 (at the right) to 1.0 (at the left)
    pub fraction: f32,
}

/// The sprites of the players, in the center of the screen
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
            .add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(
                Update,
                (
                    menu_keyboard,
                    select_hovered,
                    highlight_selected,
                    show_chosen,
                    show_menu_players.run_if(resource_changed::<Menu>),
                    fly_menu_hint,
                    remove_hint_after_flashbang
                        .run_if(resource_changed::<crate::flashbang::FlashbangShown>),
                )
                    .chain()
                    .run_if(in_state(AppState::Menu)),
            )
            .add_observer(on_button_activated);
    }
}

/// The tip that flies over the menu the first time it is shown: how to trigger a flashbang
#[must_use]
pub fn menu_tip(language: crate::locale::Language) -> String {
    crate::locale::text(language, "menu-tip", &[("action", "[Space]")])
}

/// The hint that flies over the menu the first time it is shown
fn spawn_hint(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    language: crate::locale::Language,
) {
    let hint = MenuHint::default();
    commands.spawn((
        DespawnOnExit(AppState::Menu),
        crate::key_text::key_text_in(images, &menu_tip(language), 32.0, hint_node(&hint)),
        hint,
        ZIndex(1),
    ));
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
    menu: Res<Menu>,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    language: Res<crate::locale::Language>,
    mut hint_shown: Local<bool>,
) {
    // The first time the menu is shown, a hint flies over it
    if !*hint_shown {
        *hint_shown = true;
        spawn_hint(&mut commands, &mut images, *language);
    }
    let title = outlined_text(&mut images, "Punl: a 2D Journey", 48.0);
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
                    for player in [1, 2] {
                        row.spawn((
                            MenuPlayer(player),
                            ImageNode::new(
                                asset_server.load(format!("sprites/player_{player}.svg")),
                            ),
                            menu_player_node(player, menu.player_count()),
                        ));
                    }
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
                    // 'Start', with the lists of the types of game and of the modes next to it
                    let start = button_label(&mut images, MenuItem::Start, *language);
                    column.spawn(row(16.0)).with_children(|row| {
                        row.spawn(menu_button(MenuItem::Start))
                            .with_children(|button| {
                                button.spawn(start);
                            });
                        spawn_list(row, &mut images, &GAME_TYPES, *language);
                        spawn_list(
                            row,
                            &mut images,
                            &[MenuItem::Beginner, MenuItem::Expert],
                            *language,
                        );
                    });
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
pub const MENU_BUTTON_HEIGHT: f32 = 88.0;
/// The font size of the text of a button of the main menu
pub const MENU_FONT_SIZE: f32 = 32.0;
/// The font size of an option of a list in the main menu
pub const LIST_FONT_SIZE: f32 = MENU_FONT_SIZE / 3.0;
/// The height of an option of a list in the main menu, in pixels
pub const LIST_OPTION_HEIGHT: f32 = MENU_BUTTON_HEIGHT / 3.0;
/// The width of an option of a list in the main menu, in pixels
pub const LIST_OPTION_WIDTH: f32 = 96.0;

/// A list of options in the main menu, above each other, with the chosen one in bold
fn spawn_list(
    parent: &mut ChildSpawnerCommands,
    images: &mut Assets<Image>,
    items: &[MenuItem],
    language: crate::locale::Language,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .with_children(|column| {
            for &item in items {
                let size = LIST_FONT_SIZE;
                let regular = images.add(crate::svg::small_text_image(
                    &item.label(language),
                    size,
                    false,
                ));
                let bold = images.add(crate::svg::small_text_image(
                    &item.label(language),
                    size,
                    true,
                ));
                column
                    .spawn((
                        Button,
                        Hovered::default(),
                        MenuButton(item),
                        Node {
                            width: px(LIST_OPTION_WIDTH),
                            height: px(LIST_OPTION_HEIGHT),
                            padding: UiRect::horizontal(px(4)),
                            border: UiRect::all(px(1)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderColor::all(NORMAL_COLOR),
                        BackgroundColor(NORMAL_BACKGROUND),
                    ))
                    .with_children(|button| {
                        button.spawn((
                            crate::svg::OutlinedText(item.label(language)),
                            ListOption {
                                item,
                                regular: regular.clone(),
                                bold,
                            },
                            ImageNode::new(regular),
                            Node {
                                height: px(LIST_FONT_SIZE * 1.1),
                                ..default()
                            },
                        ));
                    });
            }
        });
}

/// The text of an option of a list, with an image of it in a regular and a bold font
#[derive(Component, Debug, Clone)]
pub struct ListOption {
    pub item: MenuItem,
    pub regular: Handle<Image>,
    pub bold: Handle<Image>,
}
/// The hint flies from the right of the screen to the left, then starts again
fn hint_node(hint: &MenuHint) -> Node {
    Node {
        position_type: PositionType::Absolute,
        top: percent(12.0),
        left: percent(100.0 - 160.0 * hint.fraction),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        ..default()
    }
}

/// The speed of the hint in the menu, in fractions of its flight per second
pub const MENU_HINT_SPEED: f32 = 0.125;

/// After triggering a flashbang, the tip is gone: there is only one tip
fn remove_hint_after_flashbang(
    mut commands: Commands,
    flashbang: Res<crate::flashbang::FlashbangShown>,
    hints: Query<Entity, With<MenuHint>>,
) {
    if flashbang.0 {
        hints
            .iter()
            .for_each(|entity| commands.entity(entity).try_despawn());
    }
}

fn fly_menu_hint(time: Res<Time>, mut hints: Query<(&mut MenuHint, &mut Node)>) {
    for (mut hint, mut node) in &mut hints {
        hint.fraction = (hint.fraction + MENU_HINT_SPEED * time.delta_secs()) % 1.0;
        *node = hint_node(&hint);
    }
}

/// The sprite of a player is shown only if the game is for that many players
fn menu_player_node(player: usize, player_count: usize) -> Node {
    Node {
        width: px(MENU_PLAYER_SIZE),
        height: px(MENU_PLAYER_SIZE),
        display: if player <= player_count {
            Display::Flex
        } else {
            Display::None
        },
        ..default()
    }
}

/// Show as many player sprites as there are players
fn show_menu_players(menu: Res<Menu>, mut players: Query<(&MenuPlayer, &mut Node)>) {
    for (player, mut node) in &mut players {
        *node = menu_player_node(player.0, menu.player_count());
    }
}

/// The width and height of a player sprite in the menu, in pixels
pub const MENU_PLAYER_SIZE: f32 = 96.0;

/// Do what a menu item is for: start, choose an option of a list, or go to another screen
fn activate_item(
    item: MenuItem,
    menu: &mut Menu,
    mode: &mut GameMode,
    next_state: &mut NextState<AppState>,
    exit: &mut MessageWriter<AppExit>,
) {
    match item {
        MenuItem::Start => next_state.set(AppState::LevelStart),
        MenuItem::Beginner => *mode = GameMode::Beginner,
        MenuItem::Expert => *mode = GameMode::Expert,
        MenuItem::Tutorial | MenuItem::OnePlayer | MenuItem::TwoPlayers => {
            menu.choose_game_type(item);
        }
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
    mut mode: ResMut<GameMode>,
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
    // The right and left arrows choose the next and previous type of game
    if keys.just_pressed(KeyCode::ArrowRight) {
        menu.choose_next_game_type(1);
    }
    if keys.just_pressed(KeyCode::ArrowLeft) {
        menu.choose_next_game_type(-1);
    }
    // Only Enter activates the selected item: holding Space triggers a flashbang
    if keys.just_pressed(KeyCode::Enter) {
        let selected = menu.selected();
        activate_item(selected, &mut menu, &mut mode, &mut next_state, &mut exit);
    }
    if keys.just_pressed(KeyCode::Escape) {
        activate_item(
            MenuItem::Quit,
            &mut menu,
            &mut mode,
            &mut next_state,
            &mut exit,
        );
    }
    for item in MenuItem::ALL {
        if keys.just_pressed(item.key(*language)) {
            menu.select(item);
            activate_item(item, &mut menu, &mut mode, &mut next_state, &mut exit);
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
    mut mode: ResMut<GameMode>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Ok(button) = buttons.get(activate.entity) {
        menu.select(button.0);
        activate_item(button.0, &mut menu, &mut mode, &mut next_state, &mut exit);
    }
}

/// The images of keys in the menu are twice as big as elsewhere
pub const MENU_KEY_SCALE: f32 = 2.0;

/// The label of a menu button: the image of its key, as its first letter, and the rest of its text
fn button_label(
    images: &mut Assets<Image>,
    item: MenuItem,
    language: crate::locale::Language,
) -> impl Bundle + use<> {
    let label = item.label(language);
    let rest: String = label.chars().skip(1).collect();
    crate::key_text::parts_text_with_big_keys(
        images,
        vec![vec![
            crate::key_text::Part::Key(item.key(language)),
            crate::key_text::Part::Text(rest),
        ]],
        &label,
        32.0,
        MENU_KEY_SCALE,
    )
}

/// The chosen option of a list is shown in bold
fn show_chosen(
    menu: Res<Menu>,
    mode: Res<GameMode>,
    mut options: Query<(&ListOption, &mut ImageNode)>,
) {
    for (option, mut image) in &mut options {
        let wanted = if menu.is_chosen(option.item, *mode) {
            &option.bold
        } else {
            &option.regular
        };
        if image.image != *wanted {
            image.image = wanted.clone();
        }
    }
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

    /// Tests R13.5: With '1 player' or 'Tutorial', the menu shows the sprite of player 1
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

    /// To fit on the screen, 'Start', the list of the types of game and the list of the modes
    /// are next to each other, with 'Options', 'About' and 'Quit' next to each other below these
    #[test]
    fn with_big_keys_the_buttons_fit_on_the_screen_in_two_rows() {
        let mut app = test_app();
        let mut query = app.world_mut().query::<(&MenuButton, &ChildOf)>();
        let parents: Vec<(MenuItem, Entity)> = query
            .iter(app.world())
            .map(|(button, child_of)| (button.0, child_of.parent()))
            .collect();
        let parent_of = |item: MenuItem| parents.iter().find(|(i, _)| *i == item).unwrap().1;
        let grandparent_of = |app: &App, item: MenuItem| {
            app.world()
                .get::<ChildOf>(parent_of(item))
                .unwrap()
                .parent()
        };
        // 'Options', 'About' and 'Quit' are next to each other
        let row = parent_of(MenuItem::Options);
        assert_eq!(parent_of(MenuItem::About), row);
        assert_eq!(parent_of(MenuItem::Quit), row);
        // The options of a list are together
        let modes = parent_of(MenuItem::Beginner);
        assert_eq!(parent_of(MenuItem::Expert), modes);
        let types = parent_of(MenuItem::Tutorial);
        assert_eq!(parent_of(MenuItem::OnePlayer), types);
        assert_eq!(parent_of(MenuItem::TwoPlayers), types);
        // 'Start' is next to the lists, of which the options are above each other
        for item in [MenuItem::Beginner, MenuItem::Tutorial] {
            assert_eq!(grandparent_of(&app, item), parent_of(MenuItem::Start));
        }
        for parent in [row, parent_of(MenuItem::Start)] {
            assert_eq!(
                app.world().get::<Node>(parent).unwrap().flex_direction,
                FlexDirection::Row
            );
        }
        for list in [modes, types] {
            assert_eq!(
                app.world().get::<Node>(list).unwrap().flex_direction,
                FlexDirection::Column
            );
        }
        // Two rows, from top to bottom
        let buttons = app
            .world_mut()
            .query_filtered::<&Children, With<MenuButtons>>()
            .single(app.world())
            .unwrap()
            .to_vec();
        assert_eq!(buttons, vec![parent_of(MenuItem::Start), row]);
        assert_eq!(
            MenuItem::OnePlayer.key(crate::locale::Language::English),
            KeyCode::Digit1
        );
    }

    /// Tests R13.2: The main menu has 'Start', a list of the types of game ('Tutorial', '1 player' and '2 players'),
    /// a list of the modes ('Beginner' and 'Expert'), 'Options', 'About' and 'Quit'
    #[test]
    fn menu_has_start_about_quit() {
        let labels: Vec<_> = MenuItem::ALL
            .iter()
            .map(|item| item.label(crate::locale::Language::English))
            .collect();
        assert_eq!(
            labels,
            vec![
                "Start",
                "Beginner",
                "Expert",
                "Tutorial",
                "1 player",
                "2 players",
                "Options",
                "About",
                "Quit"
            ]
        );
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
        assert_eq!(count::<MenuButton>(&mut app), 9);
    }

    /// All text in the menu is outlined text
    #[test]
    fn menu_text_is_outlined() {
        let mut app = test_app();
        let mut query = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, (Without<crate::developer::DeveloperText>, Without<MenuHint>)>();
        let mut texts: Vec<_> = query.iter(app.world()).map(|text| text.0.clone()).collect();
        texts.sort();
        assert_eq!(
            texts,
            vec![
                "1 player",
                "2 players",
                "About",
                "Beginner",
                "Expert",
                "Options",
                "Punl: a 2D Journey",
                "Quit",
                "Start",
                "Tutorial"
            ]
        );
    }

    /// Tests R13.4: The list of the types of game always shows 'Tutorial', '1 player' and '2 players',
    /// of which one is chosen. Pressing 'T', '1' or '2' chooses that type of game.
    /// The right arrow chooses the next type of game, the left arrow the previous one.
    /// Activating an option chooses it
    #[test]
    fn the_list_of_the_types_of_game_has_one_chosen_option() {
        let mut app = test_app();
        let game_type = |app: &App| app.world().resource::<Menu>().game_type();
        for (key, expected) in [
            (KeyCode::ArrowRight, MenuItem::OnePlayer),
            (KeyCode::ArrowRight, MenuItem::TwoPlayers),
            (KeyCode::ArrowRight, MenuItem::TwoPlayers),
            (KeyCode::ArrowLeft, MenuItem::OnePlayer),
            (KeyCode::ArrowLeft, MenuItem::Tutorial),
            (KeyCode::ArrowLeft, MenuItem::Tutorial),
            (KeyCode::Digit2, MenuItem::TwoPlayers),
            (KeyCode::Digit1, MenuItem::OnePlayer),
            (KeyCode::KeyT, MenuItem::Tutorial),
        ] {
            press(&mut app, key);
            assert_eq!(game_type(&app), expected, "{key:?}");
            // All three options are always shown
            for option in GAME_TYPES {
                assert!(labels(&mut app).contains(&option.label(crate::locale::Language::English)));
            }
            assert_eq!(state(&app), AppState::Menu);
        }
        assert_eq!(app.world().resource::<Menu>().player_count(), 1);
        // Activating an option chooses it
        let entity = button_entity(&mut app, MenuItem::TwoPlayers);
        app.world_mut().trigger(Activate { entity });
        app.update();
        assert_eq!(game_type(&app), MenuItem::TwoPlayers);
        assert_eq!(app.world().resource::<Menu>().player_count(), 2);
        assert_eq!(count::<MenuButton>(&mut app), 9);
    }

    /// The numbers of the players shown above the title
    fn shown_players(app: &mut App) -> Vec<usize> {
        let mut query = app.world_mut().query::<(&MenuPlayer, &Node)>();
        let mut players: Vec<usize> = query
            .iter(app.world())
            .filter(|(_, node)| node.display != Display::None)
            .map(|(player, _)| player.0)
            .collect();
        players.sort_unstable();
        players
    }

    /// Helps to test R13.5: With '1 player' or 'Tutorial', the menu shows the sprite of player 1
    #[test]
    fn the_menu_shows_the_sprites_of_the_players_above_the_title() {
        let mut app = test_app();
        assert_eq!(shown_players(&mut app), vec![1]);
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!(shown_players(&mut app), vec![1]);
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!(shown_players(&mut app), vec![1, 2]);
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(shown_players(&mut app), vec![1]);
    }

    /// Tests R13.9: The first time the menu is shown, the tip 'Tip: hold Space 3 seconds' flies over it,
    /// with an image of the Space key. After triggering a flashbang, the tip is gone: there is only one tip
    #[test]
    fn the_first_menu_shows_a_flying_tip_to_hold_space() {
        let mut app = test_app();
        assert_eq!(count::<MenuHint>(&mut app), 1);
        let mut query = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, With<MenuHint>>();
        assert_eq!(
            query.single(app.world()).unwrap().0,
            "Tip: hold [Space] 3 seconds"
        );
        app.update();
        assert!(keys_shown(&mut app).contains(&KeyCode::Space));
        let left = |app: &mut App| {
            let mut query = app.world_mut().query_filtered::<&Node, With<MenuHint>>();
            format!("{:?}", query.single(app.world()).unwrap().left)
        };
        let before = left(&mut app);
        for _ in 0..10 {
            app.update();
        }
        assert_ne!(left(&mut app), before);
        // The second time the menu is shown, there is no hint
        go_to(&mut app, AppState::About);
        go_to(&mut app, AppState::Menu);
        assert_eq!(count::<MenuHint>(&mut app), 0);
    }

    fn hint_texts(app: &mut App) -> Vec<String> {
        let mut query = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, With<MenuHint>>();
        query.iter(app.world()).map(|text| text.0.clone()).collect()
    }

    #[test]
    fn after_triggering_a_flashbang_the_tip_is_gone() {
        let mut app = test_app();
        assert_eq!(hint_texts(&mut app), vec!["Tip: hold [Space] 3 seconds"]);
        hold(&mut app, KeyCode::Space);
        for _ in 0..155 {
            app.update();
        }
        release(&mut app, KeyCode::Space);
        app.update();
        assert_eq!(count::<MenuHint>(&mut app), 0);
        // After the flashbang, it does not come back
        for _ in 0..200 {
            app.update();
        }
        assert_eq!(count::<MenuHint>(&mut app), 0);
    }

    fn selected_item(app: &App) -> MenuItem {
        app.world().resource::<Menu>().selected()
    }

    /// Tests R13.3: In the main menu, the first letter of every button is an image of its key,
    /// with 1 pixel horizontally between the image of a key and the text after it
    #[test]
    fn the_first_letter_of_every_menu_item_is_an_image_of_its_key() {
        let mut app = test_app();
        app.update();
        let gaps: Vec<Val> = app
            .world_mut()
            .query::<(&crate::key_text::Part, &ChildOf)>()
            .iter(app.world())
            .filter(|(part, _)| matches!(part, crate::key_text::Part::Key(KeyCode::KeyS)))
            .map(|(_, child_of)| child_of.parent())
            .collect::<Vec<_>>()
            .into_iter()
            .map(|row| app.world().get::<Node>(row).unwrap().column_gap)
            .collect();
        assert_eq!(gaps, vec![px(1)]);
        let keys = keys_shown(&mut app);
        for item in [
            MenuItem::Start,
            MenuItem::Options,
            MenuItem::About,
            MenuItem::Quit,
        ] {
            assert!(
                keys.contains(&item.key(crate::locale::Language::English)),
                "{item:?}"
            );
        }
        let texts: Vec<_> = app
            .world_mut()
            .query::<&crate::key_text::Part>()
            .iter(app.world())
            .cloned()
            .collect();
        for text in ["tart", "uit"] {
            assert!(
                texts.contains(&crate::key_text::Part::Text(text.to_string())),
                "{text}"
            );
        }
    }

    #[test]
    fn the_keys_in_the_menu_are_twice_as_big() {
        let mut app = test_app();
        app.update();
        let handle = app
            .world_mut()
            .query::<(&crate::key_text::Part, &ImageNode)>()
            .iter(app.world())
            .find(|(part, _)| **part == crate::key_text::Part::Key(KeyCode::KeyS))
            .unwrap()
            .1
            .image
            .clone();
        let height = app
            .world()
            .resource::<Assets<Image>>()
            .get(&handle)
            .unwrap()
            .height();
        let normal = crate::key_text::key_image(KeyCode::KeyS, 32.0).height();
        assert!(
            height >= 2 * normal - 4 && height <= 2 * normal,
            "{height} {normal}"
        );
    }

    #[test]
    fn arrow_keys_change_the_selection() {
        let mut app = test_app();
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(selected_item(&app), MenuItem::Beginner);
        press(&mut app, KeyCode::ArrowUp);
        assert_eq!(selected_item(&app), MenuItem::Start);
    }

    #[test]
    fn selected_button_is_highlighted() {
        let mut app = test_app();
        press(&mut app, KeyCode::ArrowDown);
        let mut query = app.world_mut().query::<(&MenuButton, &BorderColor)>();
        for (button, color) in query.iter(app.world()) {
            let expected = if button.0 == MenuItem::Beginner {
                SELECTED_COLOR
            } else {
                NORMAL_COLOR
            };
            assert_eq!(*color, BorderColor::all(expected));
        }
    }

    /// Tests R13.6: 'Start' starts a game at level 1: for one player with '1 player',
    /// for two players with '2 players'. With 'Tutorial', it starts the tutorial level, for one player
    #[test]
    fn start_shows_the_start_level_screen() {
        for (game_type, players) in [
            (KeyCode::Digit1, 1),
            (KeyCode::Digit2, 2),
            (KeyCode::KeyT, 1),
        ] {
            let mut app = test_app();
            press(&mut app, game_type);
            app.world_mut()
                .resource_mut::<Menu>()
                .select(MenuItem::Start);
            press(&mut app, KeyCode::Enter);
            assert_eq!(state(&app), AppState::LevelStart);
            app.update();
            assert_eq!(
                app.world().resource::<crate::players::Players>().count,
                players
            );
            let path = app
                .world()
                .resource::<crate::game::LevelPath>()
                .0
                .to_string_lossy()
                .to_string();
            let expected = if game_type == KeyCode::KeyT {
                crate::level::TUTORIAL_PATH.to_string()
            } else {
                crate::level::level_path(1)
            };
            assert_eq!(path, expected);
        }
    }

    /// Tests R13.6.1: Finishing the tutorial level goes back to the main menu,
    /// with '1 player' as the chosen type of game
    #[test]
    fn finishing_the_tutorial_goes_back_to_the_menu_with_1_player() {
        let mut app = test_app();
        press(&mut app, KeyCode::KeyT);
        press(&mut app, KeyCode::KeyS);
        go_to(&mut app, AppState::Playing);
        app.world_mut()
            .insert_resource(crate::game::LevelCleared::new());
        for _ in 0..((crate::game::LEVEL_CLEARED_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::Menu);
        assert_eq!(
            app.world().resource::<Menu>().game_type(),
            MenuItem::OnePlayer
        );
    }

    /// Tests R13.10: 'Options' shows the 'Options' screen, in which the player can set the keys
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
        for _ in 0..7 {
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

    fn labels(app: &mut App) -> Vec<String> {
        let mut query = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, Without<crate::developer::DeveloperText>>(
            );
        query.iter(app.world()).map(|text| text.0.clone()).collect()
    }

    fn mode(app: &App) -> crate::flashbang::GameMode {
        *app.world().resource::<crate::flashbang::GameMode>()
    }

    /// Tests R13.4.1: The list of the modes always shows 'Beginner' and 'Expert',
    /// of which one is chosen. Pressing 'B' or 'E' chooses that mode.
    /// Activating an option chooses it. A game is played in the mode that the menu shows
    #[test]
    fn the_menu_chooses_beginner_or_expert_mode() {
        use crate::flashbang::GameMode;
        let mut app = test_app();
        assert_eq!(mode(&app), GameMode::Beginner);
        for (key, expected) in [
            (KeyCode::KeyE, GameMode::Expert),
            (KeyCode::KeyE, GameMode::Expert),
            (KeyCode::KeyB, GameMode::Beginner),
        ] {
            press(&mut app, key);
            assert_eq!(mode(&app), expected);
            // Both options are always shown
            assert!(labels(&mut app).contains(&"Beginner".to_string()));
            assert!(labels(&mut app).contains(&"Expert".to_string()));
        }
        // Activating an option chooses it, and stays in the menu
        app.world_mut()
            .resource_mut::<Menu>()
            .select(MenuItem::Expert);
        press(&mut app, KeyCode::Enter);
        assert_eq!(mode(&app), GameMode::Expert);
        press(&mut app, KeyCode::Enter);
        assert_eq!(mode(&app), GameMode::Expert);
        assert_eq!(state(&app), AppState::Menu);
    }

    /// Tests R13.4.2: The options of a list are above each other, in a font that is readable at small sizes,
    /// three times as small as the font of the buttons, so that the three types of game together
    /// are as high as one button. The modes use the same font size.
    /// The chosen option of a list is shown in bold
    #[test]
    fn the_options_of_the_lists_are_small_and_the_chosen_ones_bold() {
        assert!((LIST_FONT_SIZE * 3.0 - MENU_FONT_SIZE).abs() < 0.01);
        assert!(!Menu::default().is_chosen(MenuItem::Start, GameMode::Beginner));
        let empty = crate::svg::small_text_image(" ", LIST_FONT_SIZE, true);
        assert_eq!(empty.width(), 1);
        assert!((LIST_OPTION_HEIGHT * 3.0 - MENU_BUTTON_HEIGHT).abs() < 0.01);
        let mut app = test_app();
        app.update();
        let options: Vec<_> = app
            .world_mut()
            .query::<(&MenuButton, &Node)>()
            .iter(app.world())
            .filter(|(button, _)| GAME_TYPES.contains(&button.0))
            .map(|(_, node)| node.height)
            .collect();
        assert_eq!(options, vec![px(LIST_OPTION_HEIGHT); 3]);
        let bold = |app: &mut App| {
            let mut query = app.world_mut().query::<(&ListOption, &ImageNode)>();
            let mut items: Vec<MenuItem> = query
                .iter(app.world())
                .filter(|(option, image)| image.image == option.bold)
                .map(|(option, _)| option.item)
                .collect();
            items.sort_by_key(|&item| item as usize);
            items
        };
        assert_eq!(bold(&mut app), vec![MenuItem::Beginner, MenuItem::Tutorial]);
        press(&mut app, KeyCode::KeyE);
        press(&mut app, KeyCode::Digit1);
        assert_eq!(bold(&mut app), vec![MenuItem::Expert, MenuItem::OnePlayer]);
    }

    /// Tests R13.4.3: At startup, the game type is 'Tutorial' and the game mode is 'Beginner'
    #[test]
    fn at_startup_the_tutorial_is_chosen_in_beginner_mode() {
        let app = test_app();
        assert_eq!(
            app.world().resource::<Menu>().game_type(),
            MenuItem::Tutorial
        );
        assert_eq!(mode(&app), GameMode::Beginner);
    }

    /// Tests R4.2: The game has three types of game: 'Tutorial', '1 player' and '2 players'
    #[test]
    fn there_are_three_types_of_game() {
        let labels: Vec<_> = GAME_TYPES
            .iter()
            .map(|item| item.label(crate::locale::Language::English))
            .collect();
        assert_eq!(labels, vec!["Tutorial", "1 player", "2 players"]);
    }

    /// Tests R13.3.1: The texts of the buttons, and so their keys, change with the language:
    /// in every language, the first letter of every button is its key,
    /// and no two buttons have the same key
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
