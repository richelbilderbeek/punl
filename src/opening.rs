//! The opening sequence, with which the game starts.
//!
//! For now it is a stub: Yendred hangs on a balloon over the sea, in the afternoon,
//! when a wind blows from the west that takes it eastward. It looks the same as
//! a regular game screen: only the Ardean View is shown, until the 2D view is made visible too.
//! In the 2D view, the sea can be seen to contain all animals and plants of Arde
//! that live in or on the sea. It lasts 15 seconds, or until the escape key is pressed
//! or the symbol of the Escape button at the bottom-left is clicked,
//! after which it fades out and the main menu is shown.
//! As an easter egg, holding Space triggers a flashbang, as in the game.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/player_1_balloon.svg" alt="player_1_balloon" height="128">
//!
//! The animals and plants of the sea that are only in the opening sequence:
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/ilma_kabosh.svg" alt="ilma_kabosh" height="32">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/kobor_hoot.svg" alt="kobor_hoot" height="32">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/ara_hoot.svg" alt="ara_hoot" height="32">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/hadmsh_hab.svg" alt="hadmsh_hab" height="32">

use crate::app_state::AppState;
use crate::game::{Player, RegularView};
use crate::physics::Body;
use bevy::prelude::*;

/// The screen with which the game starts
pub const FIRST_STATE: AppState = AppState::Opening;

/// The path of the level of the opening sequence: the sea
pub const OPENING_PATH: &str = "assets/levels/opening.tmx";

/// How long the opening sequence lasts, in seconds, if no key is pressed
pub const OPENING_SECONDS: f32 = 15.0;

/// What Yendred says in the opening sequence, as the keys of the texts,
/// and from how many seconds after the start
pub const WORDS: [(&str, f32); 3] = [
    ("opening-punl", 0.0),
    ("opening-tonight", 5.0),
    ("opening-sleep", 10.0),
];

/// What Yendred says now, as the index in `WORDS`, and its text balloon
#[derive(Resource, Debug)]
pub struct Said {
    pub index: usize,
    pub balloon: Entity,
}

/// How long the opening sequence takes to fade out, in seconds
pub const FADE_SECONDS: f32 = 1.0;

/// The animals and plants of Arde that live in the sea, which are only in the 2D view of
/// the opening sequence, in high abundance, as an easter egg:
/// as the name of their sprite, and where they are: their column and how deep below the surface
/// of the sea, in blocks. The Balat Srar, the Mil Dwili and the Ilma Kabosh are in the level
/// of the opening sequence, so that the Ardean View sees these
#[must_use]
pub fn sea_life() -> Vec<(&'static str, f32, f32)> {
    (0..36)
        .flat_map(|index| {
            let column = 4.0 + index as f32 * 3.2;
            [
                ("kobor_hoot", column, 1.0 + (index % 3) as f32),
                ("ara_hoot", column + 1.6, 0.5 + (index % 4) as f32 * 0.8),
                ("hadmsh_hab", column + 0.8, 5.0),
            ]
        })
        .collect()
}

/// The size of an animal or plant of the sea:
/// as in Table 3 (see `Organism`)
#[must_use]
pub fn sea_life_size(name: &str) -> Vec2 {
    match name {
        "kobor_hoot" => crate::organisms::Organism::KoborHoot.size(),
        "ara_hoot" => crate::organisms::Organism::AraHoot.size(),
        // A Hadmsh Hab
        _ => crate::organisms::Organism::HadmshHab.size(),
    }
}

/// The opening sequence is fading out, after which the main menu is shown
#[derive(Resource, Debug)]
pub struct OpeningFade(pub Timer);

/// How long the opening sequence has been shown
#[derive(Resource, Debug, Default)]
pub struct OpeningTime(pub f32);

/// The black overlay that makes the opening sequence fade out
#[derive(Component)]
pub struct FadeOverlay;

/// The symbol of the Escape button, at the bottom-left, that closes the opening sequence when clicked
#[derive(Component)]
pub struct EscapeSymbol;

/// The balloon on which Yendred hangs
#[derive(Component)]
pub struct Balloon;

/// An animal or plant of the sea, shown in the 2D view
#[derive(Component, Debug)]
pub struct SeaLife(pub &'static str);

pub struct OpeningPlugin;

impl Plugin for OpeningPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Opening), start_opening)
            .add_systems(
                Update,
                setup_opening_level
                    .run_if(in_state(AppState::Opening))
                    .run_if(not(resource_exists::<crate::game::CurrentLevel>))
                    .run_if(resource_exists::<crate::assets::GameAssets>),
            )
            .add_systems(
                Update,
                (
                    hang_on_balloon,
                    show_the_insides_in_the_2d_view,
                    add_sea_life.run_if(resource_exists::<crate::game::CurrentLevel>),
                    float_east,
                    stop_opening,
                    say_words,
                    fade_out,
                )
                    .chain()
                    .run_if(in_state(AppState::Opening)),
            )
            .add_systems(OnExit(AppState::Opening), end_opening)
            .add_observer(close_on_click);
    }
}

/// The opening sequence shows the sea, over which the character flies, hanging on a balloon
fn setup_opening_level(mut commands: Commands, assets: Res<crate::assets::GameAssets>) {
    let level = crate::level::Level::load(OPENING_PATH)
        .expect("The level of the opening sequence is part of the game");
    crate::game::spawn_level(
        &mut commands,
        &assets,
        level,
        AppState::Opening,
        true,
        false,
    );
}

/// The opening sequence starts: the level of the sea is loaded by `setup_opening_level`.
/// Yendred says that this is the start of the opening sequence
fn start_opening(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(OpeningTime::default());
    commands.remove_resource::<OpeningFade>();
    // The symbol of the Escape button, at the bottom-left, to close the opening sequence
    commands.spawn((
        DespawnOnExit(AppState::Opening),
        EscapeSymbol,
        bevy::ui_widgets::Button,
        ImageNode::new(images.add(crate::key_text::key_image(KeyCode::Escape, 32.0))),
        Node {
            position_type: PositionType::Absolute,
            left: px(16),
            bottom: px(16),
            ..default()
        },
    ));
}

/// Yendred says the words that fit the time since the opening sequence started
fn say_words(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    language: Res<crate::locale::Language>,
    opening_time: Res<OpeningTime>,
    said: Option<Res<Said>>,
) {
    let index = WORDS
        .iter()
        .rposition(|&(_, seconds)| opening_time.0 >= seconds)
        .unwrap_or_default();
    if let Some(said) = said {
        if said.index == index {
            return;
        }
        commands.entity(said.balloon).despawn();
    }
    let text = crate::locale::text(*language, WORDS[index].0, &[]);
    let balloon = crate::tutorial::spawn_text_balloon_in(
        &mut commands,
        &mut images,
        vec![crate::key_text::Part::Text(text.clone())],
        &text,
        AppState::Opening,
        Node {
            bottom: percent(crate::tutorial::TEXT_BALLOON_BOTTOM),
            ..default()
        },
    );
    commands.insert_resource(Said { index, balloon });
}

fn end_opening(mut commands: Commands) {
    commands.remove_resource::<Said>();
    commands.remove_resource::<OpeningTime>();
    commands.remove_resource::<OpeningFade>();
}

/// Yendred is visible, and holds a balloon with one arm
fn hang_on_balloon(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut players: Query<(Entity, &mut Sprite), Added<Player>>,
) {
    for (player, mut sprite) in &mut players {
        // Yendred is drawn by the sprite of Yendred holding the balloon
        sprite.color = Color::NONE;
        commands
            .entity(player)
            .insert(Visibility::Inherited)
            .with_children(|player| {
                player.spawn((
                    Balloon,
                    Sprite {
                        custom_size: Some(Vec2::new(16.0, 64.0)),
                        ..Sprite::from_image(asset_server.load("sprites/player_1_balloon.svg"))
                    },
                    // The lower half is Yendred, the upper half the balloon above its raised arm
                    Transform::from_xyz(0.0, crate::game::PLAYER_SIZE.y / 2.0, 0.0),
                ));
            });
    }
}

/// Yendred holding the balloon shows its insides only in the 2D view
fn show_the_insides_in_the_2d_view(
    asset_server: Res<AssetServer>,
    insides: Option<Res<crate::game::ShowsInsides>>,
    mut balloons: Query<&mut Sprite, With<Balloon>>,
) {
    let folder = if insides.is_some_and(|insides| insides.0) {
        "sprites_2d"
    } else {
        "sprites"
    };
    let path = format!("{folder}/player_1_balloon.svg");
    for mut sprite in &mut balloons {
        if sprite.image.path().map(ToString::to_string).as_deref() != Some(path.as_str()) {
            sprite.image = asset_server.load(path.clone());
        }
    }
}

/// In the 2D view, the animals and plants of the sea are shown
fn add_sea_life(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    level: Res<crate::game::CurrentLevel>,
    views: Query<Entity, Added<RegularView>>,
) {
    let tile = crate::level::TILE_SIZE;
    // The surface of the sea: the top of the highest water
    let surface = level
        .0
        .find(crate::level::Tile::Water)
        .iter()
        .map(|&(_, row)| row)
        .min()
        .map_or(0.0, |row| (level.0.height() - row) as f32 * tile);
    for view in &views {
        for (name, column, depth) in sea_life() {
            // Its top is at its depth below the surface
            let height = sea_life_size(name).y;
            let position = Vec2::new(column * tile, surface - depth * tile - height / 2.0);
            commands.spawn((
                ChildOf(view),
                SeaLife(name),
                Sprite {
                    custom_size: Some(sea_life_size(name)),
                    ..Sprite::from_image(asset_server.load(format!("sprites/{name}.svg")))
                },
                Transform::from_translation(position.extend(0.5)),
                // A Hadmsh Hab is too small to be shown
                if name == "hadmsh_hab" {
                    crate::organisms::Organism::HadmshHab.visibility()
                } else {
                    Visibility::Inherited
                },
            ));
        }
    }
}

/// The wind from the west takes Yendred eastward
fn float_east(time: Res<Time>, mut players: Query<&mut Body, With<Player>>) {
    for mut body in &mut players {
        body.position.x += crate::wind::WIND_SPEED * time.delta_secs();
    }
}

/// The opening sequence stops when the escape key is pressed, or after 15 seconds
fn stop_opening(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut opening_time: ResMut<OpeningTime>,
    fade: Option<Res<OpeningFade>>,
) {
    opening_time.0 += time.delta_secs();
    if fade.is_none() && (keys.just_pressed(KeyCode::Escape) || opening_time.0 >= OPENING_SECONDS) {
        start_fade(&mut commands);
    }
}

/// Clicking the symbol of the Escape button closes the opening sequence
fn close_on_click(
    activate: On<bevy::ui_widgets::Activate>,
    mut commands: Commands,
    symbols: Query<(), With<EscapeSymbol>>,
    fade: Option<Res<OpeningFade>>,
) {
    if symbols.contains(activate.entity) && fade.is_none() {
        start_fade(&mut commands);
    }
}

/// The opening sequence starts to fade out
fn start_fade(commands: &mut Commands) {
    commands.insert_resource(OpeningFade(Timer::from_seconds(
        FADE_SECONDS,
        TimerMode::Once,
    )));
    commands.spawn((
        DespawnOnExit(AppState::Opening),
        FadeOverlay,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::BLACK.with_alpha(0.0)),
        GlobalZIndex(i32::MAX - 1),
    ));
}

/// The opening sequence fades to black, after which the main menu is shown
fn fade_out(
    time: Res<Time>,
    fade: Option<ResMut<OpeningFade>>,
    mut overlays: Query<&mut BackgroundColor, With<FadeOverlay>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Some(mut fade) = fade else {
        return;
    };
    fade.0.tick(time.delta());
    for mut color in &mut overlays {
        color.0 = Color::BLACK.with_alpha(fade.0.fraction());
    }
    if fade.0.is_finished() {
        next_state.set(AppState::Menu);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    /// A game that starts with the opening sequence, as the game itself does
    fn opening_app() -> App {
        let mut app = test_app();
        go_to(&mut app, AppState::Opening);
        app.update();
        app.update();
        app
    }

    fn updates(app: &mut App, seconds: f32) {
        for _ in 0..(seconds / 0.02).ceil() as usize {
            app.update();
        }
    }

    /// Tests R13.22: The game starts with showing the 'Opening sequence'
    #[test]
    fn the_game_starts_with_the_opening_sequence() {
        assert_eq!(FIRST_STATE, AppState::Opening);
        let main = std::fs::read_to_string("src/main.rs").unwrap();
        assert!(main.contains(".insert_state(punl::opening::FIRST_STATE)"));
        // A game that starts in the first state shows the opening sequence
        let mut app = test_app_without_developer_mode();
        app.insert_state(FIRST_STATE);
        app.update();
        assert_eq!(state(&app), AppState::Opening);
    }

    /// Tests R13.23: The 'Opening sequence' can be stopped directly by pressing the escape key
    #[test]
    fn the_opening_sequence_can_be_stopped_by_pressing_escape() {
        let mut app = opening_app();
        press(&mut app, KeyCode::Escape);
        assert!(app.world().contains_resource::<OpeningFade>());
        // Other keys, such as Space for the flashbangs and F1 to show the 2D view, do not stop it
        for key in [KeyCode::KeyA, KeyCode::Space, KeyCode::Enter, KeyCode::F1] {
            let mut app = opening_app();
            press(&mut app, key);
            assert!(!app.world().contains_resource::<OpeningFade>(), "{key:?}");
        }
    }

    /// Tests R13.24: When the 'Opening sequence' is stopped, the opening sequence fades out,
    /// after which the program displays the main menu
    #[test]
    fn the_opening_sequence_fades_out_to_the_main_menu() {
        let mut app = opening_app();
        press(&mut app, KeyCode::Escape);
        updates(&mut app, FADE_SECONDS / 2.0);
        assert_eq!(state(&app), AppState::Opening);
        let alpha = app
            .world_mut()
            .query_filtered::<&BackgroundColor, With<FadeOverlay>>()
            .single(app.world())
            .unwrap()
            .0
            .alpha();
        assert!(alpha > 0.2 && alpha < 0.8, "{alpha}");
        updates(&mut app, FADE_SECONDS);
        assert_eq!(state(&app), AppState::Menu);
        assert_eq!(count::<FadeOverlay>(&mut app), 0);
    }

    /// Tests R13.25: The 'Opening sequence' is only a stub for now: it plays music
    /// that fits an opening sequence
    #[test]
    fn the_opening_sequence_plays_music() {
        let mut app = opening_app();
        let paths: Vec<String> = app
            .world_mut()
            .query_filtered::<&AudioPlayer<AudioSource>, With<crate::music::Music>>()
            .iter(app.world())
            .filter_map(|player| player.0.path().map(ToString::to_string))
            .collect();
        assert_eq!(paths, vec![crate::music::MUSIC_PATH.to_string()]);
    }

    /// Tests R13.26: The 'Opening sequence' looks the same as a regular game screen:
    /// it only shows the Ardean View, until the 2D view is made visible too, by a flashbang or F1
    #[test]
    fn the_opening_sequence_looks_like_a_game_screen() {
        let mut app = opening_app();
        assert_eq!(count::<crate::ardean_view::ArdeanView>(&mut app), 1);
        let regular_view = |app: &mut App| {
            *app.world_mut()
                .query_filtered::<&Visibility, With<RegularView>>()
                .single(app.world())
                .unwrap()
        };
        assert_eq!(regular_view(&mut app), Visibility::Hidden);
        // In developer mode, F1 shows the 2D view
        press(&mut app, KeyCode::F1);
        app.update();
        assert_eq!(regular_view(&mut app), Visibility::Inherited);
    }

    /// Tests R13.27: The 'Opening sequence' starts with Yendred hanging on a balloon over the sea.
    /// In the 2D view, the sea can be seen to contain all animals and plants of Arde that live
    /// in or on the sea
    #[test]
    fn yendred_hangs_on_a_balloon_over_the_sea() {
        let mut app = opening_app();
        // Yendred is visible, with a balloon
        let visibility = *app
            .world_mut()
            .query_filtered::<&Visibility, With<Player>>()
            .single(app.world())
            .unwrap();
        assert_eq!(visibility, Visibility::Inherited);
        assert_eq!(count::<Balloon>(&mut app), 1);
        // Over the sea
        let level = crate::level::Level::load(OPENING_PATH).unwrap();
        let water = level.find(crate::level::Tile::Water);
        let (start, start_row) = level.find(crate::level::Tile::PlayerStart)[0];
        assert!(
            water
                .iter()
                .any(|&(column, row)| column == start && row > start_row)
        );
        // All animals and plants of the sea
        let enemies: Vec<crate::enemies::EnemyKind> = app
            .world_mut()
            .query::<&crate::enemies::Enemy>()
            .iter(app.world())
            .map(|enemy| enemy.kind)
            .collect();
        assert!(enemies.contains(&crate::enemies::EnemyKind::BalatSrar));
        assert!(enemies.contains(&crate::enemies::EnemyKind::MilDwili));
        let sea_life: Vec<&str> = app
            .world_mut()
            .query::<&SeaLife>()
            .iter(app.world())
            .map(|life| life.0)
            .collect();
        for name in ["kobor_hoot", "ara_hoot", "hadmsh_hab"] {
            assert!(sea_life.contains(&name), "{name}");
        }
        let ilma_kabosh = app
            .world_mut()
            .query::<&crate::mobs::Mob>()
            .iter(app.world())
            .filter(|mob| mob.0 == crate::mobs::MobKind::IlmaKabosh)
            .count();
        assert_ne!(ilma_kabosh, 0);
    }

    /// What is said, in text balloons
    fn said(app: &mut App) -> Vec<String> {
        app.world_mut()
            .query::<&crate::tutorial::TextBalloon>()
            .iter(app.world())
            .map(|balloon| balloon.0.clone())
            .collect()
    }

    /// Tests R13.28: In the 'Opening sequence', Yendred says 'Punl it is' for around 5 seconds
    #[test]
    fn yendred_says_punl_it_is() {
        let mut app = opening_app();
        assert_eq!(said(&mut app), vec!["Punl it is".to_string()]);
        updates(&mut app, 4.5);
        assert_eq!(said(&mut app), vec!["Punl it is".to_string()]);
    }

    /// Tests R13.33: In the 'Opening sequence', after 5 seconds,
    /// Yendred says 'Tonight I will land in the city of Vanizla...'
    #[test]
    fn after_5_seconds_yendred_says_where_to_land_tonight() {
        let mut app = opening_app();
        updates(&mut app, 5.5);
        assert_eq!(
            said(&mut app),
            vec!["Tonight I will land in the city of Vanizla...".to_string()]
        );
    }

    /// Tests R13.34: In the 'Opening sequence', after 10 seconds,
    /// Yendred says 'then I will sleep and continue the journey in the morning.'
    #[test]
    fn after_10_seconds_yendred_says_to_sleep_and_continue_in_the_morning() {
        let mut app = opening_app();
        updates(&mut app, 10.5);
        let words = vec!["then I will sleep and continue the journey in the morning.".to_string()];
        assert_eq!(said(&mut app), words);
        updates(&mut app, 3.0);
        assert_eq!(said(&mut app), words);
    }

    /// Tests R13.29: The 'Opening sequence' takes place in the afternoon, when a wind blows
    /// from the west, as in the journey, taking the character floating eastward.
    /// The blowing wind is shown in the same way as in the regular game, by slanted raindrops
    #[test]
    fn the_wind_takes_yendred_eastward() {
        let mut app = opening_app();
        let x = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Body, With<Player>>()
                .single(app.world())
                .unwrap()
                .position
                .x
        };
        let before = x(&mut app);
        updates(&mut app, 1.0);
        assert!(x(&mut app) > before + crate::wind::WIND_SPEED * 0.9);
    }

    /// Tests R13.30: The 'Opening sequence' lasts 15 seconds. After that, it fades out,
    /// in the same way as when a key is pressed
    #[test]
    fn the_opening_sequence_lasts_15_seconds() {
        assert_eq!(OPENING_SECONDS, 15.0);
        let mut app = opening_app();
        updates(&mut app, OPENING_SECONDS - 1.0);
        assert!(!app.world().contains_resource::<OpeningFade>());
        updates(&mut app, 1.5);
        assert!(app.world().contains_resource::<OpeningFade>());
        updates(&mut app, FADE_SECONDS + 0.1);
        assert_eq!(state(&app), AppState::Menu);
    }

    /// Tests R13.31: In the bottom-left of the 'Opening sequence', a symbol of the Escape button is shown.
    /// Pressing Escape or clicking on that symbol closes the opening sequence
    #[test]
    fn an_escape_symbol_at_the_bottom_left_closes_the_opening_sequence() {
        let mut app = opening_app();
        let (entity, node) = app
            .world_mut()
            .query_filtered::<(Entity, &Node), (With<EscapeSymbol>, With<ImageNode>)>()
            .single(app.world())
            .map(|(entity, node)| (entity, node.clone()))
            .unwrap();
        assert_eq!(node.position_type, PositionType::Absolute);
        assert_ne!(node.left, Val::Auto);
        assert_ne!(node.bottom, Val::Auto);
        app.world_mut()
            .trigger(bevy::ui_widgets::Activate { entity });
        app.update();
        assert!(app.world().contains_resource::<OpeningFade>());
    }

    /// Tests R13.32: In the 'Opening sequence', flashbangs can be triggered by holding space.
    /// This is not indicated visually: it is an easter egg
    #[test]
    fn holding_space_triggers_a_flashbang_as_an_easter_egg() {
        let mut app = opening_app();
        // Not indicated: nothing said mentions it
        assert_eq!(said(&mut app), vec!["Punl it is".to_string()]);
        hold(&mut app, KeyCode::Space);
        updates(&mut app, crate::flashbang::FLASHBANG_HOLD_SECONDS + 0.2);
        assert!(app.world().resource::<crate::flashbang::FlashbangShown>().0);
        assert_eq!(state(&app), AppState::Opening);
    }

    /// The size of the sprites of a kind of sea life
    fn sea_life_sizes(app: &mut App, name: &str) -> Vec<Option<Vec2>> {
        app.world_mut()
            .query::<(&SeaLife, &Sprite)>()
            .iter(app.world())
            .filter(|(life, _)| life.0 == name)
            .map(|(_, sprite)| sprite.custom_size)
            .collect()
    }

    /// Tests R12.25: A Kobor Hoot is 1 x 0.3 blocks big (as in Table 3)
    #[test]
    fn a_kobor_hoot_is_as_big_as_in_table_3() {
        let mut app = opening_app();
        let sizes = sea_life_sizes(&mut app, "kobor_hoot");
        assert_ne!(sizes.len(), 0);
        let size = Some(Vec2::new(1.0, 0.3) * crate::level::TILE_SIZE);
        assert!(sizes.iter().all(|&s| s == size));
    }

    /// Tests R12.26: An Ara Hoot is 0.4 x 0.1 blocks big (as in Table 3)
    #[test]
    fn an_ara_hoot_is_as_big_as_in_table_3() {
        let mut app = opening_app();
        let sizes = sea_life_sizes(&mut app, "ara_hoot");
        assert_ne!(sizes.len(), 0);
        let size = Some(Vec2::new(0.4, 0.1) * crate::level::TILE_SIZE);
        assert!(sizes.iter().all(|&s| s == size));
    }

    /// Tests R12.28: A Hadmsh Hab is a neutral mob in the sea
    #[test]
    fn a_hadmsh_hab_is_a_neutral_mob_in_the_sea() {
        let mut app = opening_app();
        let level = crate::level::Level::load(OPENING_PATH).unwrap();
        let tile = crate::level::TILE_SIZE;
        let rows: Vec<usize> = level
            .find(crate::level::Tile::Water)
            .iter()
            .map(|&(_, row)| row)
            .collect();
        let top = (level.height() - rows.iter().min().unwrap()) as f32 * tile;
        let bottom = (level.height() - rows.iter().max().unwrap() - 1) as f32 * tile;
        let positions: Vec<Vec2> = app
            .world_mut()
            .query::<(&SeaLife, &Transform)>()
            .iter(app.world())
            .filter(|(life, _)| life.0 == "hadmsh_hab")
            .map(|(_, transform)| transform.translation.truncate())
            .collect();
        assert_ne!(positions.len(), 0);
        for position in positions {
            assert!(position.y < top && position.y > bottom, "{position}");
        }
        // Neutral: it has no body to collide with
        let bodies = app
            .world_mut()
            .query_filtered::<&SeaLife, With<Body>>()
            .iter(app.world())
            .count();
        assert_eq!(bodies, 0);
    }

    /// Tests R12.28.1: A Hadmsh Hab is a mob in the 'Opening sequence', as there the main
    /// character floats over the sea
    #[test]
    fn a_hadmsh_hab_is_shown_in_the_opening_sequence() {
        let mut app = opening_app();
        assert_ne!(sea_life_sizes(&mut app, "hadmsh_hab").len(), 0);
    }

    /// Tests R12.28.2: A Hadmsh Hab is 0.1 blocks wide and 0.02 blocks high (as in Table 3),
    /// too small to be shown
    #[test]
    fn a_hadmsh_hab_is_too_small_to_be_shown() {
        let mut app = opening_app();
        let mut visibilities = app.world_mut().query::<(&SeaLife, &Visibility)>();
        assert!(
            visibilities
                .iter(app.world())
                .filter(|(life, _)| life.0 == "hadmsh_hab")
                .all(|(_, visibility)| *visibility == Visibility::Hidden)
        );
        let size = Some(Vec2::new(0.1, 0.02) * crate::level::TILE_SIZE);
        assert!(
            sea_life_sizes(&mut app, "hadmsh_hab")
                .iter()
                .all(|&s| s == size)
        );
    }

    /// Tests R12.24: An Ilma Kabosh is 1.2 blocks wide and 0.3 blocks high (as in Table 3)
    #[test]
    fn an_ilma_kabosh_is_as_big_as_in_table_3() {
        let mut app = opening_app();
        let tile = crate::level::TILE_SIZE;
        let sizes: Vec<Vec2> = app
            .world_mut()
            .query::<(&Body, &crate::mobs::Mob)>()
            .iter(app.world())
            .filter(|(_, mob)| mob.0 == crate::mobs::MobKind::IlmaKabosh)
            .map(|(body, _)| body.size)
            .collect();
        assert_ne!(sizes.len(), 0);
        assert!(
            sizes
                .iter()
                .all(|&s| s == Vec2::new(1.2 * tile, 0.3 * tile))
        );
    }

    /// Tests R13.35: In the 'Opening sequence', the player floats only 1 block above the sea.
    /// This is an easter egg
    #[test]
    fn the_player_floats_1_block_above_the_sea() {
        let mut app = opening_app();
        let level = crate::level::Level::load(OPENING_PATH).unwrap();
        let tile = crate::level::TILE_SIZE;
        let surface_row = level
            .find(crate::level::Tile::Water)
            .iter()
            .map(|&(_, row)| row)
            .min()
            .unwrap();
        let surface = (level.height() - surface_row) as f32 * tile;
        let player = *app
            .world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap();
        let bottom = player.position.y - player.size.y / 2.0;
        assert!((bottom - surface - tile).abs() < 1.0, "{bottom} {surface}");
    }

    /// Tests R9.14: The player can hold a balloon with 1 arm, as in the 'Opening sequence'
    #[test]
    fn the_player_holds_a_balloon_with_1_arm() {
        let svg = std::fs::read_to_string("assets/sprites/player_1_balloon.svg").unwrap();
        assert!(svg.contains("width=\"16\"") && svg.contains("height=\"64\""));
        let mut app = opening_app();
        let balloons: Vec<Option<Vec2>> = app
            .world_mut()
            .query_filtered::<&Sprite, With<Balloon>>()
            .iter(app.world())
            .map(|sprite| sprite.custom_size)
            .collect();
        assert_eq!(balloons, vec![Some(Vec2::new(16.0, 64.0))]);
        // The player itself is drawn by the sprite of the player holding the balloon
        let color = app
            .world_mut()
            .query_filtered::<&Sprite, With<Player>>()
            .single(app.world())
            .unwrap()
            .color;
        assert_eq!(color.alpha(), 0.0);
    }

    /// The things that the Ardean View sees in the opening sequence, as in `update_ardean_view`:
    /// the enemies and the mobs
    fn things(app: &mut App) -> Vec<(Vec2, crate::ardean_view::Thing)> {
        let mut things: Vec<(Vec2, crate::ardean_view::Thing)> = app
            .world_mut()
            .query::<(&Body, &crate::enemies::Enemy)>()
            .iter(app.world())
            .map(|(body, enemy)| (body.position, crate::ardean_view::Thing::Enemy(enemy.kind)))
            .collect();
        things.extend(
            app.world_mut()
                .query::<(&Body, &crate::mobs::Mob)>()
                .iter(app.world())
                .map(|(body, mob)| (body.position, crate::ardean_view::Thing::Mob(mob.0))),
        );
        things
    }

    /// Tests R13.36: The Ardean View works as usual in the 'Opening sequence'
    #[test]
    fn the_ardean_view_works_as_usual_in_the_opening_sequence() {
        let mut app = opening_app();
        let mesh = app
            .world_mut()
            .query_filtered::<&Mesh2d, With<crate::ardean_view::ArdeanView>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        let vertices = app
            .world()
            .resource::<Assets<Mesh>>()
            .get(&mesh)
            .unwrap()
            .count_vertices();
        assert_ne!(vertices, 0);
    }

    /// Tests R13.37: The level of the 'Opening sequence' is set up to at least show a Mil Dwili
    /// and an Ilma Kabosh in the Ardean View
    #[test]
    fn the_ardean_view_shows_a_mil_dwili_and_an_ilma_kabosh() {
        let mut app = opening_app();
        let level = app
            .world()
            .resource::<crate::game::CurrentLevel>()
            .0
            .clone();
        let player = *app
            .world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap();
        let things = things(&mut app);
        let seen = |things: &[(Vec2, crate::ardean_view::Thing)]| {
            crate::ardean_view::view_colors(
                &level,
                things,
                player.position,
                crate::ardean_view::SIGHT_DISTANCE,
            )
        };
        let all = seen(&things);
        for kind in [
            crate::ardean_view::Thing::Enemy(crate::enemies::EnemyKind::MilDwili),
            crate::ardean_view::Thing::Mob(crate::mobs::MobKind::IlmaKabosh),
        ] {
            let others: Vec<_> = things.iter().copied().filter(|&(_, t)| t != kind).collect();
            assert_ne!(seen(&others), all, "{kind:?} is not seen");
        }
    }

    /// Tests R13.38: In the 2D View of the 'Opening sequence', all other sea creatures
    /// are shown in high abundance. This is an easter egg
    #[test]
    fn the_2d_view_shows_many_sea_creatures() {
        let mut app = opening_app();
        for name in ["kobor_hoot", "ara_hoot", "hadmsh_hab"] {
            assert!(sea_life_sizes(&mut app, name).len() >= 20, "{name}");
        }
    }
}
