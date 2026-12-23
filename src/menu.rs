//! The main menu: Start a 1 or 2 player game, About and Quit.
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

/// The items of the main menu, from top to bottom
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuItem {
    Start,
    /// The mode of the game: Beginner or Expert
    Mode,
    Controls,
    About,
    Quit,
}

impl MenuItem {
    pub const ALL: [MenuItem; 5] = [
        MenuItem::Start,
        MenuItem::Mode,
        MenuItem::Controls,
        MenuItem::About,
        MenuItem::Quit,
    ];

    /// The key that activates the menu item: the first letter of its label
    #[must_use]
    pub fn key(self) -> KeyCode {
        match self {
            MenuItem::Start => KeyCode::KeyS,
            MenuItem::Mode => KeyCode::KeyB,
            MenuItem::Controls => KeyCode::KeyC,
            MenuItem::About => KeyCode::KeyA,
            MenuItem::Quit => KeyCode::KeyQ,
        }
    }

    /// The text shown on the menu button, in a new menu
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            MenuItem::Start => "Start 1 player game",
            MenuItem::Mode => "Beginner",
            MenuItem::Controls => "Controls",
            MenuItem::About => "About",
            MenuItem::Quit => "Quit",
        }
    }
}

/// The main menu, which remembers which item is selected
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Menu {
    selected_index: usize,
    /// Is 'Start' set to a 2 player game?
    two_players: bool,
}

impl Menu {
    /// The number of players of the game that 'Start' starts: 1 or 2
    #[must_use]
    pub fn player_count(&self) -> usize {
        if self.two_players { 2 } else { 1 }
    }

    /// The text on the button of a menu item, in a mode of the game
    #[must_use]
    pub fn label(&self, item: MenuItem, mode: GameMode) -> String {
        match (item, mode) {
            (MenuItem::Start, _) => format!("Start {} player game", self.player_count()),
            (MenuItem::Mode, GameMode::Expert) => "Expert".to_string(),
            _ => item.label().to_string(),
        }
    }

    /// The key of a menu item, in a mode of the game: the first letter of its label
    #[must_use]
    pub fn key(item: MenuItem, mode: GameMode) -> KeyCode {
        match (item, mode) {
            (MenuItem::Mode, GameMode::Expert) => KeyCode::KeyE,
            _ => item.key(),
        }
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
                    update_labels,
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
pub const MENU_TIP: &str = "Tip: hold [Space] 3 seconds";

/// The hint that flies over the menu the first time it is shown
fn spawn_hint(commands: &mut Commands, images: &mut Assets<Image>) {
    let hint = MenuHint::default();
    commands.spawn((
        DespawnOnExit(AppState::Menu),
        crate::key_text::key_text_in(images, MENU_TIP, 32.0, hint_node(&hint)),
        hint,
        ZIndex(1),
    ));
}

#[allow(clippy::too_many_lines)]
fn spawn_menu(
    mut commands: Commands,
    menu: Res<Menu>,
    mode: Res<GameMode>,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    mut hint_shown: Local<bool>,
) {
    // The first time the menu is shown, a hint flies over it
    if !*hint_shown {
        *hint_shown = true;
        spawn_hint(&mut commands, &mut images);
    }
    let title = outlined_text(&mut images, "Punl: a 2D Journey", 48.0);
    let mut labels = Vec::new();
    for item in MenuItem::ALL {
        labels.push(button_label(&mut images, &menu, item, *mode));
    }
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
                    let mut labels = labels.into_iter();
                    // 'Start' is wide, with the mode next to it.
                    // The others are next to each other below these
                    let start = labels.next().unwrap();
                    let mode = labels.next().unwrap();
                    column
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(8),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(menu_button(MenuItem::Start, Val::Auto))
                                .with_children(|button| {
                                    button.spawn(start);
                                });
                            row.spawn(menu_button(MenuItem::Mode, Val::Auto))
                                .with_children(|button| {
                                    button.spawn(mode);
                                });
                        });
                    column
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(8),
                            ..default()
                        })
                        .with_children(|row| {
                            for (item, label) in MenuItem::ALL.into_iter().skip(2).zip(labels) {
                                row.spawn(menu_button(item, Val::Auto))
                                    .with_children(|button| {
                                        button.spawn(label);
                                    });
                            }
                        });
                });
        });
}

/// A button of the main menu, as wide as given
fn menu_button(item: MenuItem, width: Val) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        MenuButton(item),
        Node {
            width,
            height: px(88),
            padding: UiRect::horizontal(px(6)),
            border: UiRect::all(px(3)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(NORMAL_COLOR),
    )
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

/// Do what a menu item is for
fn activate_item(
    item: MenuItem,
    mode: &mut GameMode,
    next_state: &mut NextState<AppState>,
    exit: &mut MessageWriter<AppExit>,
) {
    match item {
        MenuItem::Start => next_state.set(AppState::LevelStart),
        MenuItem::Mode => {
            *mode = match *mode {
                GameMode::Beginner => GameMode::Expert,
                GameMode::Expert => GameMode::Beginner,
            };
        }
        MenuItem::Controls => next_state.set(AppState::Controls),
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
) {
    if keys.just_pressed(KeyCode::ArrowDown) {
        menu.select_next();
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        menu.select_previous();
    }
    if keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::Digit2]) {
        menu.two_players = true;
    }
    if keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::Digit1]) {
        menu.two_players = false;
    }
    // Only Enter activates the selected item: holding Space triggers a flashbang
    if keys.just_pressed(KeyCode::Enter) {
        activate_item(menu.selected(), &mut mode, &mut next_state, &mut exit);
    }
    if keys.just_pressed(KeyCode::Escape) {
        activate_item(MenuItem::Quit, &mut mode, &mut next_state, &mut exit);
    }
    // 'B' chooses Beginner mode, 'E' chooses Expert mode
    for (key, chosen) in [
        (KeyCode::KeyB, GameMode::Beginner),
        (KeyCode::KeyE, GameMode::Expert),
    ] {
        if keys.just_pressed(key) {
            menu.select(MenuItem::Mode);
            *mode = chosen;
        }
    }
    for item in MenuItem::ALL {
        if item != MenuItem::Mode && keys.just_pressed(item.key()) {
            menu.select(item);
            activate_item(item, &mut mode, &mut next_state, &mut exit);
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
        activate_item(button.0, &mut mode, &mut next_state, &mut exit);
    }
}

/// The images of keys in the menu are twice as big as elsewhere
pub const MENU_KEY_SCALE: f32 = 2.0;

/// The label of a menu button: the image of its key, as its first letter, and the rest of its text
fn button_label(
    images: &mut Assets<Image>,
    menu: &Menu,
    item: MenuItem,
    mode: GameMode,
) -> impl Bundle + use<> {
    let label = menu.label(item, mode);
    let rest: String = label.chars().skip(1).collect();
    crate::key_text::parts_text_with_big_keys(
        images,
        vec![vec![
            crate::key_text::Part::Key(Menu::key(item, mode)),
            crate::key_text::Part::Text(rest),
        ]],
        &label,
        32.0,
        MENU_KEY_SCALE,
    )
}

/// Show the number of players on the 'Start' button, and the mode on its button
fn update_labels(
    mut commands: Commands,
    menu: Res<Menu>,
    mode: Res<GameMode>,
    mut images: ResMut<Assets<Image>>,
    buttons: Query<(&MenuButton, &Children)>,
    texts: Query<&crate::svg::OutlinedText>,
) {
    for (button, children) in &buttons {
        let label = menu.label(button.0, *mode);
        for &child in children {
            if texts.get(child).is_ok_and(|text| text.0 != label) {
                commands
                    .entity(child)
                    .despawn_related::<Children>()
                    .insert(button_label(&mut images, &menu, button.0, *mode));
            }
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

    /// Tests R12.5: With 'Start 1 player game', the menu shows the sprite of player 1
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

    #[test]
    fn with_big_keys_the_buttons_fit_on_the_screen_in_two_rows() {
        let mut app = test_app();
        let mut query = app.world_mut().query::<(&MenuButton, &ChildOf)>();
        let parents: Vec<(MenuItem, Entity)> = query
            .iter(app.world())
            .map(|(button, child_of)| (button.0, child_of.parent()))
            .collect();
        let parent_of = |item: MenuItem| parents.iter().find(|(i, _)| *i == item).unwrap().1;
        // 'Controls', 'About' and 'Quit' are next to each other, below 'Start'
        let row = parent_of(MenuItem::Controls);
        assert_eq!(parent_of(MenuItem::About), row);
        assert_eq!(parent_of(MenuItem::Quit), row);
        assert_ne!(parent_of(MenuItem::Start), row);
        // 'Start' and the mode are next to each other, above these
        assert_eq!(parent_of(MenuItem::Mode), parent_of(MenuItem::Start));
        assert_ne!(parent_of(MenuItem::Mode), row);
        assert_eq!(
            app.world().get::<Node>(row).unwrap().flex_direction,
            FlexDirection::Row
        );
    }

    /// Tests R12.2: The main menu has 'Start 1 player game', 'Beginner', 'Controls', 'About' and 'Quit'
    #[test]
    fn menu_has_start_about_quit() {
        let labels: Vec<_> = MenuItem::ALL.iter().map(|item| item.label()).collect();
        assert_eq!(
            labels,
            vec![
                "Start 1 player game",
                "Beginner",
                "Controls",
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
        assert_eq!(count::<MenuButton>(&mut app), 5);
    }

    /// Tests R15.1: All text in the game is only outlines of the letters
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
                "About",
                "Beginner",
                "Controls",
                "Punl: a 2D Journey",
                "Quit",
                "Start 1 player game"
            ]
        );
    }

    fn start_label(app: &mut App) -> String {
        let mut query = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, Without<crate::developer::DeveloperText>>(
            );
        query
            .iter(app.world())
            .map(|text| text.0.clone())
            .find(|text| text.starts_with("Start"))
            .unwrap()
    }

    /// Tests R12.4: Pressing the right arrow or '2' changes 'Start 1 player game' into
    #[test]
    fn right_arrow_and_2_choose_a_2_player_game_left_arrow_and_1_a_1_player_game() {
        let mut app = test_app();
        assert_eq!(app.world().resource::<Menu>().player_count(), 1);
        for (key, player_count) in [
            (KeyCode::ArrowRight, 2),
            (KeyCode::ArrowLeft, 1),
            (KeyCode::Digit2, 2),
            (KeyCode::Digit1, 1),
        ] {
            press(&mut app, key);
            assert_eq!(app.world().resource::<Menu>().player_count(), player_count);
            assert_eq!(
                start_label(&mut app),
                format!("Start {player_count} player game")
            );
        }
        assert_eq!(count::<MenuButton>(&mut app), 5);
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

    #[test]
    fn the_menu_shows_the_sprites_of_the_players_above_the_title() {
        let mut app = test_app();
        assert_eq!(shown_players(&mut app), vec![1]);
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!(shown_players(&mut app), vec![1, 2]);
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(shown_players(&mut app), vec![1]);
    }

    /// Tests R12.9: The first time the menu is shown, the tip 'Tip: hold Space 3 seconds' flies over it,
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

    /// Tests R12.3: In the main menu, the first letter of every item is an image of its key,
    #[test]
    fn the_first_letter_of_every_menu_item_is_an_image_of_its_key() {
        let mut app = test_app();
        app.update();
        let keys = keys_shown(&mut app);
        for item in MenuItem::ALL {
            assert!(keys.contains(&item.key()), "{item:?}");
        }
        let texts: Vec<_> = app
            .world_mut()
            .query::<&crate::key_text::Part>()
            .iter(app.world())
            .cloned()
            .collect();
        assert!(texts.contains(&crate::key_text::Part::Text(
            "tart 1 player game".to_string()
        )));
        assert!(texts.contains(&crate::key_text::Part::Text("uit".to_string())));
        // With 2 players, the label changes, still with the image of the key
        press(&mut app, KeyCode::ArrowRight);
        app.update();
        let texts: Vec<_> = app
            .world_mut()
            .query::<&crate::key_text::Part>()
            .iter(app.world())
            .cloned()
            .collect();
        assert!(texts.contains(&crate::key_text::Part::Text(
            "tart 2 player game".to_string()
        )));
        assert!(keys_shown(&mut app).contains(&KeyCode::KeyS));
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
        assert_eq!(selected_item(&app), MenuItem::Mode);
        press(&mut app, KeyCode::ArrowUp);
        assert_eq!(selected_item(&app), MenuItem::Start);
    }

    #[test]
    fn selected_button_is_highlighted() {
        let mut app = test_app();
        press(&mut app, KeyCode::ArrowDown);
        let mut query = app.world_mut().query::<(&MenuButton, &BorderColor)>();
        for (button, color) in query.iter(app.world()) {
            let expected = if button.0 == MenuItem::Mode {
                SELECTED_COLOR
            } else {
                NORMAL_COLOR
            };
            assert_eq!(*color, BorderColor::all(expected));
        }
    }

    /// Tests R12.6: 'Start 1 player game' and 'Start 2 player game' start a game at level 1,
    #[test]
    fn start_shows_the_start_level_screen() {
        let mut app = test_app();
        press(&mut app, KeyCode::Enter);
        assert_eq!(state(&app), AppState::LevelStart);
    }

    /// Tests R12.10: 'Controls' shows the 'Controls' screen, in which the player can set the keys
    #[test]
    fn controls_shows_the_controls_screen() {
        let mut app = test_app();
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        assert_eq!(state(&app), AppState::Controls);
        let mut app = test_app();
        press(&mut app, KeyCode::KeyC);
        assert_eq!(state(&app), AppState::Controls);
    }

    #[test]
    fn about_shows_the_about_screen() {
        let mut app = test_app();
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        assert_eq!(state(&app), AppState::About);
    }

    /// Tests R12.8: In the menu, pressing 'S' starts the game, 'C' shows the 'Controls' screen,
    #[test]
    fn letter_keys_activate_menu_items() {
        let mut app = test_app();
        press(&mut app, KeyCode::KeyA);
        assert_eq!(state(&app), AppState::About);
        let mut app = test_app();
        press(&mut app, KeyCode::KeyS);
        assert_eq!(state(&app), AppState::LevelStart);
        let mut app = test_app();
        press(&mut app, KeyCode::KeyQ);
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    #[test]
    fn escape_quits_the_game() {
        let mut app = test_app();
        press(&mut app, KeyCode::Escape);
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    /// Tests R12.7: 'Quit' quits the game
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

    /// Tests R12.4.1: Next to 'Start' is the mode of the game: 'Beginner' or 'Expert'.
    /// Pressing 'B' chooses Beginner mode and 'E' chooses Expert mode.
    /// Activating the button of the mode switches between the two.
    /// A game is played in the mode that the menu shows
    #[test]
    fn the_menu_chooses_beginner_or_expert_mode() {
        use crate::flashbang::GameMode;
        let mut app = test_app();
        assert_eq!(mode(&app), GameMode::Beginner);
        assert!(labels(&mut app).contains(&"Beginner".to_string()));
        press(&mut app, KeyCode::KeyE);
        app.update();
        assert_eq!(mode(&app), GameMode::Expert);
        assert!(labels(&mut app).contains(&"Expert".to_string()));
        assert!(!labels(&mut app).contains(&"Beginner".to_string()));
        press(&mut app, KeyCode::KeyB);
        app.update();
        assert_eq!(mode(&app), GameMode::Beginner);
        // Activating the mode button switches the mode, and stays in the menu
        app.world_mut()
            .resource_mut::<Menu>()
            .select(MenuItem::Mode);
        press(&mut app, KeyCode::Enter);
        assert_eq!(mode(&app), GameMode::Expert);
        press(&mut app, KeyCode::Enter);
        assert_eq!(mode(&app), GameMode::Beginner);
        assert_eq!(state(&app), AppState::Menu);
    }
}
