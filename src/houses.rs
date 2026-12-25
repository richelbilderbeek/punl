//! The keys of the houses and the houses below ground.
//!
//! A player finds keys in crates in the ground. With one key, the 2D view shows the houses
//! below the closed doors. With three keys, the player can enter a house,
//! by standing on its door and pressing Down.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/house_small.svg" alt="house_small" height="64">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/house_family.svg" alt="house_family" height="64">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/house_city.svg" alt="house_city" height="64">

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::controls::{Action, KeyBindings};
use crate::game::{CurrentLevel, Death, LevelCleared, LevelNumber, Player};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{Body, tile_center};
use crate::players::Players;
use bevy::prelude::*;

/// The number of keys needed to enter a house
pub const KEYS_TO_ENTER: usize = 3;
/// How long a player stays in a house, in seconds
pub const HOUSE_SECONDS: f32 = 6.0;
/// How long the character says something about its keys, in seconds
const TALK_SECONDS: f32 = 4.0;
/// The stories told in houses, as keys of `assets/locales/<language>/houses.ftl`
pub const STORIES: [&str; 8] = [
    "house-story-1",
    "house-story-2",
    "house-story-3",
    "house-story-4",
    "house-story-5",
    "house-story-6",
    "house-story-7",
    "house-story-8",
];

/// The sizes of the houses: all are 4 blocks high, a staircase above a room of 3 blocks
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HouseKind {
    Small,
    Family,
    City,
}

impl HouseKind {
    /// All kinds, from small to big
    pub const ALL: [HouseKind; 3] = [HouseKind::Small, HouseKind::Family, HouseKind::City];

    /// The name of its sprite
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            HouseKind::Small => "house_small",
            HouseKind::Family => "house_family",
            HouseKind::City => "house_city",
        }
    }

    /// The width in blocks
    #[must_use]
    pub fn width(self) -> usize {
        match self {
            HouseKind::Small => 4,
            HouseKind::Family => 7,
            HouseKind::City => 11,
        }
    }
}

/// The houses of a level: the kind, column and row of the stairs of each.
/// The houses take turns in size, but are never so wide that these overlap
#[must_use]
pub fn houses_in(level: &Level) -> Vec<(HouseKind, usize, usize)> {
    let mut doors = level.find(Tile::ClosedDoorStairs);
    doors.sort_unstable();
    doors
        .iter()
        .enumerate()
        .map(|(index, &(column, row))| {
            let room = doors
                .get(index + 1)
                .map_or(usize::MAX, |&(next, _)| next - column);
            let kind = HouseKind::ALL[..=index % HouseKind::ALL.len()]
                .iter()
                .rev()
                .find(|kind| kind.width() <= room)
                .copied()
                .unwrap_or(HouseKind::Small);
            (kind, column, row)
        })
        .collect()
}

/// The outline of a house below ground
#[derive(Component)]
pub struct HouseOutline;

/// The player is in a house: the game waits
#[derive(Resource, Debug)]
pub struct InHouse(pub Timer);

/// What the character says about keys and houses
#[derive(Component)]
pub struct HouseTalk(pub Timer);

/// Spawn the outlines of the houses, which are only shown when the player has a key
pub fn spawn_houses(commands: &mut Commands, assets: &GameAssets, level: &Level, parent: Entity) {
    for (kind, column, row) in houses_in(level) {
        let size = Vec2::new(kind.width() as f32, 4.0) * TILE_SIZE;
        // The stairs start below the door, which is the right half of the closed door
        let left = tile_center(level, column, row).x - TILE_SIZE / 2.0;
        let top = tile_center(level, column, row).y - TILE_SIZE / 2.0;
        let center = Vec2::new(left + size.x / 2.0, top - size.y / 2.0);
        commands.spawn((
            ChildOf(parent),
            HouseOutline,
            Sprite {
                custom_size: Some(size),
                ..Sprite::from_image(assets.houses[kind as usize].clone())
            },
            Visibility::Hidden,
            Transform::from_translation(center.extend(-0.5)),
        ));
    }
}

/// Keys and houses
pub struct HousesPlugin;

impl Plugin for HousesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (show_houses, stay_in_house, end_talk),
                enter_house
                    .run_if(not(resource_exists::<InHouse>))
                    .run_if(not(resource_exists::<Death>))
                    .run_if(not(resource_exists::<LevelCleared>)),
            )
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<CurrentLevel>),
        );
    }
}

/// The houses are shown (in the 2D view) when the player has a key
fn show_houses(players: Res<Players>, mut houses: Query<&mut Visibility, With<HouseOutline>>) {
    let wanted = if players.keys[players.current].is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut visibility in &mut houses {
        visibility.set_if_neq(wanted);
    }
}

/// Say something, in a text balloon
pub fn say(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    language: crate::locale::Language,
    key: &str,
    seconds: f32,
) {
    let text = crate::locale::text(language, key, &[]);
    let balloon = crate::tutorial::spawn_text_balloon_in(
        commands,
        images,
        vec![crate::key_text::Part::Text(text.clone())],
        &text,
        AppState::Playing,
        Node {
            bottom: percent(crate::tutorial::TEXT_BALLOON_BOTTOM),
            ..default()
        },
    );
    commands
        .entity(balloon)
        .insert(HouseTalk(Timer::from_seconds(seconds, TimerMode::Once)));
}

/// What the character says about keys and houses goes away after a while
fn end_talk(mut commands: Commands, time: Res<Time>, mut talks: Query<(Entity, &mut HouseTalk)>) {
    for (entity, mut talk) in &mut talks {
        if talk.0.tick(time.delta()).is_finished() {
            commands.entity(entity).try_despawn();
        }
    }
}

/// A player that stands on a closed door and presses Down enters the house below it,
/// with three keys. The first house of a level gives an extra life, others tell a story
fn enter_house(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    language: Res<crate::locale::Language>,
    level: Res<CurrentLevel>,
    number: Res<LevelNumber>,
    mut all_players: ResMut<Players>,
    mut players: Query<(&mut Body, &Player)>,
) {
    if !keys.just_pressed(bindings.key(Action::Down)) {
        return;
    }
    for (mut body, player) in &mut players {
        if !player.on_ground {
            continue;
        }
        let column = (body.position.x / TILE_SIZE).floor() as i32;
        let world_row = ((body.position.y - body.size.y / 2.0 - 0.5) / TILE_SIZE).floor() as i32;
        let row = level.0.height() as i32 - 1 - world_row;
        let door = match level.0.tile(column, row) {
            Tile::ClosedDoorStairs => column as usize,
            Tile::ClosedDoor => column as usize - 1,
            _ => continue,
        };
        let current = all_players.current;
        let found = all_players.keys[current].len();
        if found == 0 {
            continue;
        }
        if found < KEYS_TO_ENTER {
            say(
                &mut commands,
                &mut images,
                *language,
                "house-locked",
                TALK_SECONDS,
            );
            continue;
        }
        let first_in_level = !all_players.houses[current]
            .iter()
            .any(|&(level, _)| level == number.0);
        // A house gives its reward once
        let new = all_players.houses[current].insert((number.0, door));
        let told = all_players.houses[current].len();
        let reward = if new && first_in_level {
            all_players.lives[current] += 1;
            "house-life"
        } else {
            STORIES[told % STORIES.len()]
        };
        body.velocity = Vec2::ZERO;
        commands.insert_resource(InHouse(Timer::from_seconds(HOUSE_SECONDS, TimerMode::Once)));
        say(&mut commands, &mut images, *language, reward, HOUSE_SECONDS);
    }
}

/// After a while, the player comes out of the house
fn stay_in_house(mut commands: Commands, time: Res<Time>, house: Option<ResMut<InHouse>>) {
    if let Some(mut house) = house
        && house.0.tick(time.delta()).is_finished()
    {
        commands.remove_resource::<InHouse>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests_support::{flat_level, set_player};
    use crate::game::{LevelPath, PLAYER_SIZE, RegularView};
    use crate::level::level_path;
    use crate::test_utils::*;

    /// A flat level with a closed door at columns 10 and 11, and a key crate at column 5
    fn play(keys: usize) -> App {
        let mut app = test_app();
        let path = temp_level_path(&format!("houses_{keys}_{:?}", std::thread::current().id()));
        let mut level = flat_level();
        level.set_tile(10, 13, Tile::ClosedDoorStairs);
        level.set_tile(11, 13, Tile::ClosedDoor);
        level.set_tile(5, 13, Tile::KeyBlockUp);
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        app.world_mut().resource_mut::<Players>().keys[0] = (100..100 + keys).collect();
        app
    }

    /// Stand on a column and press Down
    fn press_down_at(app: &mut App, column: usize) {
        let x = (column as f32 + 0.5) * TILE_SIZE;
        // The ground is the two lowest rows
        let position = Vec2::new(x, 2.0 * TILE_SIZE + PLAYER_SIZE.y / 2.0);
        set_player(app, position, Vec2::ZERO);
        app.update();
        app.update();
        hold(app, KeyCode::ArrowDown);
        app.update();
        release(app, KeyCode::ArrowDown);
        app.update();
    }

    fn players(app: &App) -> &Players {
        app.world().resource::<Players>()
    }

    fn inside(app: &App) -> bool {
        app.world().contains_resource::<InHouse>()
    }

    /// Wait until the player is out of the house
    fn leave(app: &mut App) {
        for _ in 0..400 {
            app.update();
        }
        assert!(!inside(app));
    }

    /// Tests R10.11: Levels 1, 4 and 7 each have one key of a house, in a crate in the ground.
    /// Other levels have none
    #[test]
    fn levels_1_4_and_7_have_a_key() {
        for number in 1..=9 {
            let level = Level::load(level_path(number)).unwrap();
            let expected = usize::from([1, 4, 7].contains(&number));
            assert_eq!(
                level.find(Tile::KeyBlockUp).len(),
                expected,
                "level {number}"
            );
        }
    }

    /// Tests R10.12: A player that opens a key crate gets its key, and keeps it when dying.
    /// Each level gives a player only one key
    #[test]
    fn a_key_is_found_once_per_level_and_kept() {
        let mut app = play(0);
        press_down_at(&mut app, 5);
        assert_eq!(players(&app).keys[0].len(), 1);
        assert_eq!(players(&app).keys[1].len(), 0);
        let mut all = players(&app).clone();
        all.die();
        assert_eq!(all.keys[0].len(), 1);
        // The same level, again
        app.world_mut()
            .resource_mut::<CurrentLevel>()
            .0
            .set_tile(5, 13, Tile::KeyBlockUp);
        press_down_at(&mut app, 5);
        assert_eq!(players(&app).keys[0].len(), 1);
        // The second and third key
        for keys in [1, 2] {
            let mut app = play(keys);
            press_down_at(&mut app, 5);
            assert_eq!(players(&app).keys[0].len(), keys + 1);
        }
    }

    /// Tests R10.13: With a key, the 2D view shows the houses below the closed doors.
    /// Without a key, it does not
    #[test]
    fn houses_are_only_shown_with_a_key() {
        for (keys, wanted) in [(0, Visibility::Hidden), (1, Visibility::Inherited)] {
            let mut app = play(keys);
            app.update();
            let mut query = app
                .world_mut()
                .query_filtered::<(&Visibility, &ChildOf), With<HouseOutline>>();
            let houses: Vec<_> = query
                .iter(app.world())
                .map(|(visibility, parent)| (*visibility, parent.parent()))
                .collect();
            assert_eq!(houses.len(), 1);
            assert_eq!(houses[0].0, wanted);
            // Part of the 2D view
            assert!(app.world().get::<RegularView>(houses[0].1).is_some());
        }
    }

    /// Tests R10.14: A house is a staircase above a room of 3 blocks high.
    /// Houses are 4, 7 or 11 blocks wide, and never overlap
    #[test]
    fn houses_come_in_three_sizes_that_do_not_overlap() {
        let mut sizes = std::collections::HashSet::new();
        for number in 1..=9 {
            let level = Level::load(level_path(number)).unwrap();
            let houses = houses_in(&level);
            assert_eq!(houses.len(), level.find(Tile::ClosedDoor).len());
            sizes.extend(houses.iter().map(|(kind, _, _)| kind.width()));
            for pair in houses.windows(2) {
                assert!(pair[0].1 + pair[0].0.width() <= pair[1].1, "level {number}");
            }
        }
        assert_eq!(sizes, [4, 7, 11].into());
        for kind in HouseKind::ALL {
            let path = format!("assets/sprites/{}.svg", kind.name());
            let svg = std::fs::read_to_string(path).unwrap();
            let width = kind.width() * 16;
            assert!(svg.contains(&format!(r#"width="{width}" height="64""#)));
        }
    }

    /// Tests R10.15: With 3 keys, a player enters a house by standing on its door
    /// and pressing Down. The game then shows the 2D view and waits. After 6 seconds,
    /// the player is out again. With fewer keys, the player cannot enter
    #[test]
    fn a_house_is_entered_with_3_keys() {
        for keys in [0, 2] {
            let mut app = play(keys);
            press_down_at(&mut app, 11);
            assert!(!inside(&app), "{keys} keys");
        }
        // Not while in the air
        let mut app = play(3);
        set_player(
            &mut app,
            Vec2::new(11.5 * TILE_SIZE, 6.0 * TILE_SIZE),
            Vec2::ZERO,
        );
        press(&mut app, KeyCode::ArrowDown);
        assert!(!inside(&app));
        for column in [10, 11] {
            let mut app = play(3);
            press_down_at(&mut app, column);
            assert!(inside(&app));
            let mut views = app
                .world_mut()
                .query_filtered::<&Visibility, With<RegularView>>();
            assert!(
                views
                    .iter(app.world())
                    .all(|view| *view == Visibility::Inherited)
            );
            leave(&mut app);
        }
    }

    /// Tests R10.16: The first house that a player enters in a level gives an extra life.
    /// Other houses, and a house entered before, tell a story about Arde
    #[test]
    fn a_house_gives_an_extra_life_or_a_story() {
        let mut app = play(3);
        let lives = players(&app).lives();
        press_down_at(&mut app, 11);
        assert_eq!(players(&app).lives(), lives + 1);
        leave(&mut app);
        press_down_at(&mut app, 11);
        assert_eq!(players(&app).lives(), lives + 1);
        let mut balloons = app.world_mut().query::<&crate::tutorial::TextBalloon>();
        let said: Vec<String> = balloons.iter(app.world()).map(|b| b.0.clone()).collect();
        let stories: Vec<String> = STORIES
            .iter()
            .map(|key| crate::locale::text(crate::locale::Language::English, key, &[]))
            .collect();
        assert!(said.iter().any(|text| stories.contains(text)), "{said:?}");
    }
}
