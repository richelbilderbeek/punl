//! The 'Start level' screen, shown before every level is played:
//! it shows which player plays, the lives that player has left, and the level.
//! The screen is mostly black, without music.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/punl/screenshots/2026-12-21_screens/level_start.png" alt="'Start level' screen" width="384">

use crate::app_state::{AppState, escape_to_menu, screen};
use crate::game::{LevelNumber, LevelPath};
use crate::level::level_path;
use crate::menu::Menu;
use crate::music::Music;
use crate::players::{Players, level_name};
use crate::svg::outlined_text;
use bevy::prelude::*;
use std::path::PathBuf;

/// How long the 'Start level' screen is shown, in seconds
pub const LEVEL_START_SECONDS: f32 = 2.0;

/// Marks the text on the 'Start level' screen
#[derive(Component)]
pub struct LevelStartText;

/// Marks the sprite of the player on the 'Start level' screen
#[derive(Component)]
pub struct LevelStartSprite;

/// The size of a dot of a level on the journey, in pixels
pub const DOT_SIZE: f32 = 14.0;

/// The thick line of the journey of Yendred, at the bottom of the 'Start level' screen
#[derive(Component)]
pub struct JourneyLine;

/// The dot of a level on the journey. The current level is the level about to be played
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct JourneyDot {
    pub level: usize,
    pub current: bool,
}

/// The name of a place on the journey: where it starts, and where it ends
#[derive(Component)]
pub struct JourneyPlace;

/// The size of the dot of the level that is about to be played, in pixels
pub const CURRENT_DOT_SIZE: f32 = 26.0;

/// The thickness of the line of the journey, in pixels
pub const JOURNEY_LINE_THICKNESS: f32 = 6.0;

/// The color of the dot of the level about to be played, which vibrates over time
#[must_use]
pub fn current_dot_color(seconds: f32) -> Color {
    let vibration = (seconds * 40.0).sin().abs();
    Color::srgb(1.0, 0.1 + 0.3 * vibration, 0.1 + 0.2 * vibration)
}

/// A dot on the journey, centered on the line, at its place from left to right
fn journey_dot(level: usize, level_number: usize) -> impl Bundle {
    let current = level == level_number;
    let size = if current { CURRENT_DOT_SIZE } else { DOT_SIZE };
    let fraction = (level - 1) as f32 / (crate::level::LEVEL_COUNT - 1) as f32;
    (
        JourneyDot { level, current },
        Node {
            position_type: PositionType::Absolute,
            left: percent(100.0 * fraction),
            top: percent(50),
            width: px(size),
            height: px(size),
            margin: UiRect {
                left: px(-size / 2.0),
                top: px(-size / 2.0),
                ..default()
            },
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(if current {
            current_dot_color(0.0)
        } else {
            Color::WHITE
        }),
        // The dot of the current level is in front of the others
        ZIndex(i32::from(current)),
    )
}

/// The simplified view of the world of Arde, under the journey
#[derive(Component)]
pub struct WorldOfArde;

/// The sprite of a new type of enemy that a level introduces, at the top-right corner
#[derive(Component)]
pub struct NewEnemy;

/// A name in the world of Arde: of the world, the continent or a city
#[derive(Component)]
pub struct WorldName;

/// The font size of the names in the world of Arde: the longest name at a side fits on the screen
const WORLD_NAME_SIZE: f32 = 24.0;

/// A name in the world of Arde, centered at a place in that view, in percentages
fn world_name(images: &mut Assets<Image>, name: &str, left: f32, top: f32) -> impl Bundle + use<> {
    let width = 400.0;
    (
        Node {
            position_type: PositionType::Absolute,
            left: percent(left),
            top: percent(top),
            width: px(width),
            height: px(40),
            margin: UiRect::left(px(-width / 2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(WorldName, outlined_text(images, name, WORLD_NAME_SIZE))],
    )
}

/// How many times wider than high the view of the world of Arde is
pub const WORLD_ASPECT_RATIO: f32 = 4.0;

/// The simplified view of the world of Arde, under the journey: Yendred travels
/// from one side of the continent Ajem Kollosh to the other,
/// from Punizla to Vanizla. The continent is surrounded by water
pub fn world_of_arde(
    images: &mut Assets<Image>,
    asset_server: &AssetServer,
) -> impl Bundle + use<> {
    (
        WorldOfArde,
        ImageNode::new(asset_server.load("sprites/arde.svg")),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: percent(0),
            aspect_ratio: Some(WORLD_ASPECT_RATIO),
            ..default()
        },
        Children::spawn((
            Spawn(world_name(images, "Ajem Kollosh", 50.0, 0.0)),
            Spawn(world_name(images, "Dahl Radam", 50.0, 30.0)),
            Spawn(world_name(images, "Arde", 50.0, 72.0)),
            Spawn(world_name(images, "Punizla", 12.0, 38.0)),
            Spawn(world_name(images, "Vanizla", 88.0, 38.0)),
            Spawn(world_name(images, "Fiddib Har", 11.0, 66.0)),
            Spawn(world_name(images, "Fiddib Har", 89.0, 66.0)),
        )),
    )
}

/// The name of a place under an end of the journey: at the left or at the right
fn journey_place(images: &mut Assets<Image>, name: &str, at_right: bool) -> impl Bundle + use<> {
    let width = 300.0;
    (
        Node {
            position_type: PositionType::Absolute,
            left: percent(if at_right { 100.0 } else { 0.0 }),
            top: px(CURRENT_DOT_SIZE + 8.0),
            width: px(width),
            margin: UiRect::left(px(-width / 2.0)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(JourneyPlace, outlined_text(images, name, 32.0))],
    )
}

/// The journey of Yendred, eastwards from Punizla to Vanizla, at the bottom of the screen:
/// a thick line with a dot for every level
fn journey(images: &mut Assets<Image>, level_number: usize) -> impl Bundle + use<> {
    let dots: Vec<_> = (1..=crate::level::LEVEL_COUNT)
        .map(|level| journey_dot(level, level_number))
        .collect();
    (
        Node {
            position_type: PositionType::Absolute,
            left: percent(12),
            right: percent(12),
            bottom: percent(38),
            height: px(CURRENT_DOT_SIZE),
            ..default()
        },
        Children::spawn((
            Spawn((
                JourneyLine,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: percent(50),
                    height: px(JOURNEY_LINE_THICKNESS),
                    margin: UiRect::top(px(-JOURNEY_LINE_THICKNESS / 2.0)),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            )),
            bevy::ecs::spawn::SpawnIter(dots.into_iter()),
            Spawn(journey_place(images, "Punizla", false)),
            Spawn(journey_place(images, "Vanizla", true)),
        )),
    )
}

/// The dot of the level about to be played vibrates in color
fn vibrate_current_dot(time: Res<Time>, mut dots: Query<(&JourneyDot, &mut BackgroundColor)>) {
    for (dot, mut color) in &mut dots {
        if dot.current {
            color.0 = current_dot_color(time.elapsed_secs());
        }
    }
}

/// The time until the level starts
#[derive(Resource, Debug)]
pub struct LevelStartTimer(pub Timer);

pub struct LevelStartPlugin;

impl Plugin for LevelStartPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Players>()
            .add_systems(
                OnTransition {
                    exited: AppState::Menu,
                    entered: AppState::LevelStart,
                },
                start_new_game,
            )
            .add_systems(OnEnter(AppState::LevelStart), spawn_level_start)
            .add_systems(
                Update,
                (wait_for_level_start, escape_to_menu, vibrate_current_dot)
                    .run_if(in_state(AppState::LevelStart)),
            );
    }
}

/// The texts on the 'Start level' screen
#[must_use]
pub fn level_start_texts(
    players: &Players,
    level_number: usize,
    language: crate::locale::Language,
) -> [String; 3] {
    use crate::locale::text;
    [
        text(
            language,
            "player",
            &[("number", &players.number().to_string())],
        ),
        text(
            language,
            "lives",
            &[("lives", &players.lives().to_string())],
        ),
        text(language, "level", &[("level", &level_name(level_number))]),
    ]
}

/// Play the level of the player that plays now
pub fn go_to_level_of(players: &Players, commands: &mut Commands) {
    commands.insert_resource(LevelNumber(players.level()));
    commands.insert_resource(LevelPath(PathBuf::from(level_path(players.level()))));
}

/// The tutorial level is played, instead of the levels of the game
#[derive(Resource, Debug, Default)]
pub struct TutorialPlaying;

/// Start a game for the player, at level 1, or the tutorial level
fn start_new_game(mut commands: Commands, menu: Res<Menu>) {
    let players = Players::new(1);
    go_to_level_of(&players, &mut commands);
    commands.insert_resource(players);
    if menu.tutorial_done() {
        commands.remove_resource::<TutorialPlaying>();
    } else {
        commands.insert_resource(LevelPath(PathBuf::from(crate::level::TUTORIAL_PATH)));
        commands.insert_resource(TutorialPlaying);
    }
}

/// Show which player plays, with how many lives, at which level. There is no music
fn spawn_level_start(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    players: Res<Players>,
    level_number: Res<LevelNumber>,
    tutorial: Option<Res<TutorialPlaying>>,
    music: Query<Entity, With<Music>>,
    asset_server: Res<AssetServer>,
    language: Res<crate::locale::Language>,
) {
    music
        .iter()
        .for_each(|entity| commands.entity(entity).try_despawn());
    // The 'Tutorial Start Screen' is like the 'Start level' screen, without the lives,
    // as these are infinite, without the journey and without new enemies
    let tutorial = tutorial.is_some();
    let lines = if tutorial {
        vec![
            crate::locale::text(
                *language,
                "player",
                &[("number", &players.number().to_string())],
            ),
            crate::locale::tr(*language, "tutorial"),
        ]
    } else {
        level_start_texts(&players, level_number.0, *language).to_vec()
    };
    let mut texts = Vec::new();
    for text in lines {
        texts.push(outlined_text(&mut images, &text, 48.0));
    }
    let sprite = asset_server.load(format!("sprites/player_{}.svg", players.number()));
    let journey = (!tutorial).then(|| journey(&mut images, level_number.0));
    let world = world_of_arde(&mut images, &asset_server);
    let introduced = if tutorial {
        &[][..]
    } else {
        crate::enemies::introduced_enemies(level_number.0)
    };
    // The new types of enemy of this level, at the top-right corner, next to each other
    let new_enemies: Vec<_> = introduced
        .iter()
        .rev()
        .enumerate()
        .map(|(index, name)| {
            (
                NewEnemy,
                ImageNode::new(asset_server.load(format!("sprites/{name}.svg"))),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(24),
                    right: px(24.0 + 112.0 * index as f32),
                    // As high as the image is, for its width
                    width: px(96),
                    ..default()
                },
            )
        })
        .collect();
    commands
        .spawn(screen(AppState::LevelStart, Color::BLACK))
        .with_children(|parent| {
            // The sprite of the player, left of the text
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(32),
                    // Above the journey and the world of Arde
                    margin: UiRect::bottom(px(260)),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        LevelStartSprite,
                        ImageNode::new(sprite),
                        Node {
                            width: px(128),
                            height: px(128),
                            ..default()
                        },
                    ));
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        // A text keeps its own width, instead of being stretched to the widest one
                        align_items: AlignItems::Start,
                        row_gap: px(16),
                        ..default()
                    })
                    .with_children(|column| {
                        for text in texts {
                            column.spawn((LevelStartText, text));
                        }
                    });
                });
            if let Some(journey) = journey {
                parent.spawn(journey);
            }
            parent.spawn(world);
            parent.spawn(level_start_sun(level_number.0));
            for new_enemy in new_enemies {
                parent.spawn(new_enemy);
            }
        });
    commands.insert_resource(LevelStartTimer(Timer::from_seconds(
        LEVEL_START_SECONDS,
        TimerMode::Once,
    )));
}

/// The sun on the 'Start level' screen, that shows where the sun is in that level
#[derive(Component, Debug)]
pub struct LevelStartSun;

/// The size of the sun on the 'Start level' screen, in pixels
const SUN_SIZE: f32 = 48.0;

/// Where the center of the sun is on the 'Start level' screen, as percentages of the width
/// and the height of the screen, from the left and the top: on an arc over the world of Arde,
/// with the east at the right
#[must_use]
pub fn sun_place(angle: f32) -> (f32, f32) {
    (50.0 + 45.0 * angle.cos(), 90.0 - 80.0 * angle.sin())
}

/// The sun on the 'Start level' screen, at the angle of the sun in a level
fn level_start_sun(level_number: usize) -> impl Bundle {
    let (left, top) = sun_place(crate::ardean_view::sun_angle(level_number, false));
    (
        LevelStartSun,
        Node {
            position_type: PositionType::Absolute,
            left: percent(left),
            top: percent(top),
            width: px(SUN_SIZE),
            height: px(SUN_SIZE),
            // Centered on its place
            margin: UiRect::new(px(-SUN_SIZE / 2.0), px(0), px(-SUN_SIZE / 2.0), px(0)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(crate::ardean_view::SUN_COLOR),
    )
}

/// After a while, the level starts
fn wait_for_level_start(
    time: Res<Time>,
    mut timer: ResMut<LevelStartTimer>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        next_state.set(AppState::Playing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg::OutlinedText;
    use crate::test_utils::*;

    fn texts(app: &mut App) -> Vec<String> {
        let mut query = app
            .world_mut()
            .query_filtered::<&OutlinedText, With<LevelStartText>>();
        query.iter(app.world()).map(|text| text.0.clone()).collect()
    }

    /// Tests R13.16.1: which player is playing
    #[test]
    fn starting_a_game_shows_player_1_with_3_lives_at_level_1_without_music() {
        let mut app = test_app();
        let mut mode = crate::flashbang::GameMode::Beginner;
        app.world_mut()
            .resource_mut::<Menu>()
            .finish_tutorial(&mut mode);
        press(&mut app, KeyCode::KeyS);
        app.update();
        assert_eq!(state(&app), AppState::LevelStart);
        assert_eq!(texts(&mut app), vec!["Player 1", "Lives: 3", "Level 1"]);
        assert_eq!(count::<Music>(&mut app), 0);
        assert_eq!(app.world().resource::<Players>().count, 1);
        for _ in 0..((LEVEL_START_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(1));
    }

    /// Tests R13.16: Before every level, the 'Start level' screen is shown for 2 seconds
    #[test]
    fn the_start_level_screen_lasts_2_seconds() {
        assert_eq!(LEVEL_START_SECONDS, 2.0);
    }

    /// Tests R13.16.2: how many lives the player has left
    #[test]
    fn the_level_is_shown_as_in_a_famous_platform_game() {
        let mut players = Players::new(2);
        players.next();
        players.lives[1] = 1;
        assert_eq!(
            level_start_texts(&players, 5, crate::locale::Language::English),
            ["Player 2", "Lives: 1", "Level 5"]
        );
    }

    /// Tests R13.16.4: the player's sprite, left of the text
    #[test]
    fn the_sprite_of_the_player_is_shown_left_of_the_text() {
        let mut app = test_app();
        let mut players = Players::new(2);
        players.next();
        app.insert_resource(players);
        // Not from the menu, as that starts a new game for player 1
        go_to(&mut app, AppState::About);
        go_to(&mut app, AppState::LevelStart);
        let mut query = app
            .world_mut()
            .query_filtered::<(&ImageNode, &ChildOf), With<LevelStartSprite>>();
        let (image, child_of) = query.single(app.world()).unwrap();
        assert_eq!(
            image.image.path().unwrap().to_string(),
            "sprites/player_2.svg"
        );
        // The sprite is the first in a row, so it is left of the text
        let row = child_of.parent();
        let children = app.world().get::<Children>(row).unwrap();
        assert_eq!(
            app.world().get::<Node>(row).unwrap().flex_direction,
            FlexDirection::Row
        );
        assert!(app.world().get::<LevelStartSprite>(children[0]).is_some());
    }

    /// Tests R13.16.9: where the sun is in that level. The goal of this is to give the player a
    /// sense of time, i.e. to be able to answer the question what time it is, from
    /// [#149](https://github.com/richelbilderbeek/punl/issues/149)
    #[test]
    fn the_start_level_screen_shows_where_the_sun_is() {
        let mut places = Vec::new();
        for level in [1, 5, 9] {
            let mut app = start_level(level);
            let mut suns = app
                .world_mut()
                .query_filtered::<&Node, With<LevelStartSun>>();
            let node = suns.single(app.world()).unwrap();
            let percent = |value: Val| match value {
                Val::Percent(percent) => percent,
                _ => panic!("The place of the sun is in percent"),
            };
            places.push((percent(node.left), percent(node.top)));
        }
        // In the morning, the sun is low in the east, which is at the right.
        // At noon, it is straight above the middle. In the evening, it is low in the west
        let (morning, noon, evening) = (places[0], places[1], places[2]);
        assert!(morning.0 > 50.0 + 1.0);
        assert!((noon.0 - 50.0).abs() < 1.0);
        assert!(evening.0 < 50.0 - 1.0);
        assert!(noon.1 < morning.1 && noon.1 < evening.1);
    }

    /// Show the 'Start level' screen at a level
    fn start_level(level: usize) -> App {
        let mut app = test_app();
        app.insert_resource(LevelNumber(level));
        go_to(&mut app, AppState::About);
        go_to(&mut app, AppState::LevelStart);
        app.update();
        app
    }

    /// Tests R13.16.8: if the level introduces new types of enemy, their sprites at the top-right corner
    #[test]
    fn the_new_types_of_enemy_are_shown_at_the_top_right() {
        for level in [1, 2, 5, 9] {
            let sprites: Vec<String> = crate::enemies::introduced_enemies(level)
                .iter()
                .map(|name| format!("sprites/{name}.svg"))
                .collect();
            assert_eq!(sprites.len(), 2);
            let mut app = start_level(level);
            let mut shown: Vec<(String, Node)> = app
                .world_mut()
                .query_filtered::<(&ImageNode, &Node), With<NewEnemy>>()
                .iter(app.world())
                .map(|(image, node)| (image.image.path().unwrap().to_string(), node.clone()))
                .collect();
            shown.sort_by_key(|(name, _)| sprites.iter().position(|sprite| sprite == name));
            let names: Vec<String> = shown.iter().map(|(name, _)| name.clone()).collect();
            assert_eq!(names, sprites, "level {level}");
            for (_, node) in &shown {
                assert_eq!(node.position_type, PositionType::Absolute);
                assert_ne!(node.top, Val::Auto);
                assert_ne!(node.right, Val::Auto);
            }
            // Next to each other
            for pair in shown.windows(2) {
                assert_ne!(pair[0].1.right, pair[1].1.right);
            }
        }
    }

    fn dots(app: &mut App) -> Vec<(JourneyDot, Node, BackgroundColor)> {
        let mut query = app
            .world_mut()
            .query::<(&JourneyDot, &Node, &BackgroundColor)>();
        let mut dots: Vec<_> = query
            .iter(app.world())
            .map(|(dot, node, color)| (*dot, node.clone(), *color))
            .collect();
        dots.sort_by_key(|(dot, _, _)| dot.level);
        dots
    }

    /// Tests R13.16.5: at the bottom, the journey of Yendred: a thick white line from left to
    /// right, with on it a bigger white dot for every level of the game (not the levels of the
    /// menus), equally spaced
    /// Tests R13.16.5.1: The dot of the level that is about to be played is red, bigger, and
    /// vibrates in color
    /// Tests R13.16.5.2: Under the left-most dot is the start of the journey, 'Punizla', under the
    /// right-most dot its destination, 'Vanizla': Yendred travels eastwards
    #[test]
    fn the_journey_shows_a_dot_for_every_level_with_the_current_level_red_and_bigger() {
        for level in [1, 5, crate::level::LEVEL_COUNT] {
            let mut app = start_level(level);
            assert_eq!(count::<JourneyLine>(&mut app), 1);
            let dots = dots(&mut app);
            assert_eq!(dots.len(), crate::level::LEVEL_COUNT);
            for (dot, node, color) in &dots {
                // Equally spaced, from left to right
                let fraction = (dot.level - 1) as f32 / (crate::level::LEVEL_COUNT - 1) as f32;
                assert_eq!(node.left, percent(100.0 * fraction));
                if dot.level == level {
                    assert!(dot.current);
                    assert!(matches!(node.width, Val::Px(width) if width > DOT_SIZE));
                    assert_ne!(color.0, Color::WHITE);
                } else {
                    assert!(!dot.current);
                    assert_eq!(node.width, px(DOT_SIZE));
                    assert_eq!(color.0, Color::WHITE);
                }
            }
        }
    }

    #[test]
    fn the_dot_of_the_current_level_vibrates_in_color() {
        let mut app = start_level(3);
        let mut colors = Vec::new();
        for _ in 0..20 {
            app.update();
            let color = dots(&mut app)[2].2.0;
            let red = color.to_srgba();
            assert!(red.red > red.green && red.red > red.blue);
            if !colors.contains(&color) {
                colors.push(color);
            }
        }
        assert!(colors.len() > 2);
    }

    /// Tests R2.6: The game makes clear what the story is, on the screen at the start of a level:
    /// the player travels over the land of Arde, eastwards, from Punizla to Vanizla
    #[test]
    fn the_journey_goes_eastwards_from_punizla_to_vanizla() {
        let mut app = start_level(1);
        let mut query = app
            .world_mut()
            .query_filtered::<(&OutlinedText, &ChildOf), With<JourneyPlace>>();
        let places: Vec<(String, Entity)> = query
            .iter(app.world())
            .map(|(text, child_of)| (text.0.clone(), child_of.parent()))
            .collect();
        let mut lefts: Vec<(Val, String)> = places
            .into_iter()
            .map(|(name, parent)| (app.world().get::<Node>(parent).unwrap().left, name))
            .collect();
        lefts.sort_by_key(|(_, name)| name.clone());
        // The journey starts at the left, in Punizla, and ends at the right, in Vanizla
        assert_eq!(
            lefts,
            vec![
                (percent(0), "Punizla".to_string()),
                (percent(100), "Vanizla".to_string())
            ]
        );
    }

    /// Tests R13.16.6: under the journey, a simplified view of the world of Arde:
    /// the continent Ajem Kollosh, surrounded by water, with the cities Punizla and Vanizla
    #[test]
    fn under_the_journey_is_the_world_of_arde() {
        let mut app = start_level(1);
        let (image, world_bottom) = {
            let (image, node) = app
                .world_mut()
                .query_filtered::<(&ImageNode, &Node), With<WorldOfArde>>()
                .single(app.world())
                .unwrap();
            (image.image.path().unwrap().to_string(), node.bottom)
        };
        assert_eq!(image, "sprites/arde.svg");
        let journey_bottom = app
            .world_mut()
            .query_filtered::<&ChildOf, With<JourneyLine>>()
            .iter(app.world())
            .map(ChildOf::parent)
            .next()
            .map(|journey| app.world().get::<Node>(journey).unwrap().bottom)
            .unwrap();
        let (Val::Percent(world), Val::Percent(journey)) = (world_bottom, journey_bottom) else {
            panic!("expected percentages");
        };
        assert!(world < journey);
        let mut names: Vec<String> = app
            .world_mut()
            .query_filtered::<&OutlinedText, With<WorldName>>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "Ajem Kollosh",
                "Arde",
                "Dahl Radam",
                "Fiddib Har",
                "Fiddib Har",
                "Punizla",
                "Vanizla"
            ]
        );
        let svg = std::fs::read_to_string("assets/sprites/arde.svg").unwrap();
        assert_eq!(svg.matches("class=\"water\"").count(), 2);
        assert_eq!(svg.matches("class=\"continent\"").count(), 1);
        assert_eq!(svg.matches("class=\"city\"").count(), 2);
    }

    /// Tests R13.16.7: the simplified view of the world of Arde names the ocean, 'Fiddib Har',
    /// and the plateau in the middle of the continent, 'Dahl Radam', which is higher than the rest
    /// of the continent
    #[test]
    fn the_world_of_arde_shows_the_ocean_and_the_plateau() {
        let mut app = test_app();
        press(&mut app, KeyCode::Enter);
        app.update();
        let names: Vec<String> = app
            .world_mut()
            .query_filtered::<&OutlinedText, With<WorldName>>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .collect();
        assert!(names.contains(&"Fiddib Har".to_string()), "{names:?}");
        assert!(names.contains(&"Dahl Radam".to_string()), "{names:?}");
        // The top of the continent, from west to east: the highest is in its middle third
        let svg = std::fs::read_to_string("assets/sprites/arde.svg").unwrap();
        let continent = svg
            .lines()
            .find(|line| line.contains("class=\"continent\""))
            .unwrap();
        let path = continent
            .split(" d=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let points: Vec<(f32, f32)> = path
            .split(['M', 'L', 'Z'])
            .filter_map(|point| {
                let (x, y) = point.trim().split_once(',')?;
                Some((x.parse().unwrap(), y.parse().unwrap()))
            })
            .collect();
        let top: Vec<(f32, f32)> = points
            .iter()
            .take_while(|(x, _)| *x < 740.0)
            .copied()
            .collect();
        let highest = |from: f32, to: f32| {
            top.iter()
                .filter(|(x, _)| (from..to).contains(x))
                .map(|(_, y)| *y)
                .fold(f32::INFINITY, f32::min)
        };
        // In an image, a higher place has a lower y
        let middle = highest(300.0, 500.0);
        assert!(middle + 20.0 < highest(60.0, 250.0), "{path}");
        assert!(middle + 20.0 < highest(550.0, 740.0), "{path}");
    }

    /// Helps to test R5.2: Escape goes back to the main menu
    #[test]
    fn escape_goes_back_to_the_menu() {
        let mut app = test_app();
        press(&mut app, KeyCode::Enter);
        app.update();
        press(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), AppState::Menu);
    }

    /// The 'Tutorial Start Screen', after choosing 'Start' in the main menu, when the tutorial is not done yet
    fn tutorial_start_screen() -> App {
        let mut app = test_app();
        press(&mut app, KeyCode::KeyT);
        press(&mut app, KeyCode::KeyS);
        app.update();
        assert_eq!(state(&app), AppState::LevelStart);
        app
    }

    fn texts_shown(app: &mut App) -> Vec<String> {
        app.world_mut()
            .query_filtered::<&crate::svg::OutlinedText, With<LevelStartText>>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .collect()
    }

    /// Tests R14.1: The 'Tutorial Start Screen' is similar to the 'Start level' screen
    #[test]
    fn the_tutorial_start_screen_is_like_the_start_level_screen() {
        let mut app = tutorial_start_screen();
        assert_eq!(count::<LevelStartSprite>(&mut app), 1);
        assert!(texts_shown(&mut app).contains(&"Player 1".to_string()));
    }

    /// Tests R14.2: The 'Tutorial Start Screen' shows that the tutorial level will be started
    #[test]
    fn the_tutorial_start_screen_shows_the_tutorial() {
        let mut app = tutorial_start_screen();
        assert!(texts_shown(&mut app).contains(&"Tutorial".to_string()));
        assert!(
            !texts_shown(&mut app)
                .iter()
                .any(|text| text.starts_with("Level"))
        );
    }

    /// Tests R14.3: The 'Tutorial Start Screen' does not show how many lives a player has,
    /// as in the tutorial, a player has infinite lives
    #[test]
    fn in_the_tutorial_the_player_has_infinite_lives() {
        let mut app = tutorial_start_screen();
        assert!(
            !texts_shown(&mut app)
                .iter()
                .any(|text| text.contains("Lives"))
        );
        go_to(&mut app, AppState::Playing);
        let lives = app.world().resource::<Players>().lives();
        app.world_mut().insert_resource(crate::game::Death::new());
        for _ in 0..500 {
            app.update();
            if state(&app) == AppState::LevelStart {
                break;
            }
        }
        assert_eq!(state(&app), AppState::LevelStart);
        assert_eq!(app.world().resource::<Players>().lives(), lives);
        assert!(texts_shown(&mut app).contains(&"Tutorial".to_string()));
    }

    /// Tests R14.4: The 'Tutorial Start Screen' does not show the journey progress bar
    #[test]
    fn the_tutorial_start_screen_has_no_journey() {
        let mut app = tutorial_start_screen();
        assert_eq!(count::<JourneyLine>(&mut app), 0);
        assert_eq!(count::<JourneyDot>(&mut app), 0);
    }

    /// Tests R14.5: The 'Tutorial Start Screen' does not show new enemies introduced in the level
    #[test]
    fn the_tutorial_start_screen_shows_no_new_enemies() {
        let mut app = tutorial_start_screen();
        assert_eq!(count::<NewEnemy>(&mut app), 0);
    }
}
