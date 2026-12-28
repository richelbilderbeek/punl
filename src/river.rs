//! Temporary rivers, on the slopes of Dahl Radam.
//!
//! As in the book, rain cannot soak into the ground of Arde: the water runs downhill as
//! temporary rivers. In the game, a river is shallow: a player can stand in it, and is only
//! pushed a little bit downstream.

use crate::app_state::AppState;
use crate::ardean_view::first_seen;
use crate::game::{CurrentLevel, LevelNumber, Player, RegularView};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{Body, WALK_SPEED};
use bevy::prelude::*;

/// The levels with temporary rivers: on the slopes of Dahl Radam
pub const RIVER_LEVELS: [usize; 2] = [4, 6];
/// The seconds before the first river comes
pub const FIRST_RIVER_SECONDS: f32 = 8.0;
/// The seconds between the end of a river and the next one
pub const BETWEEN_RIVERS_SECONDS: f32 = 20.0;
/// How deep a river is, in pixels: less than half the height of a player
pub const RIVER_DEPTH: f32 = 10.0;
/// How long a river is, in pixels
pub const RIVER_LENGTH: f32 = 16.0 * TILE_SIZE;
/// How far upstream of the player a river appears, and how far past it flows on, in pixels
pub const RIVER_REACH: f32 = 16.0 * TILE_SIZE;
/// How fast a river flows, in pixels per second
pub const RIVER_SPEED: f32 = 80.0;
/// How fast a river pushes a player downstream, in pixels per second
pub const RIVER_PUSH: f32 = 0.2 * WALK_SPEED;
/// The color of water, in both views
pub const WATER_COLOR: Color = Color::srgb(0.3, 0.6, 1.0);

/// The temporary rivers of a level
#[derive(Resource, Debug, Clone, Copy)]
pub struct River {
    /// Where the water flows to: 1 is east, -1 is west
    pub flow: f32,
    /// The seconds before the next river comes
    pub wait: f32,
    /// Where the front of the river is, and how far it has come, while there is one
    pub front: Option<(f32, f32)>,
}

impl River {
    /// The rivers of a level, if it has them: they flow downhill
    #[must_use]
    pub fn of_level(number: usize) -> Option<River> {
        let flow = match RIVER_LEVELS.iter().position(|&level| level == number)? {
            // Up to the plateau, then down from it
            0 => -1.0,
            _ => 1.0,
        };
        Some(River {
            flow,
            wait: FIRST_RIVER_SECONDS,
            front: None,
        })
    }

    /// Is there water at this x coordinate?
    #[must_use]
    pub fn covers(&self, x: f32) -> bool {
        self.front.is_some_and(|(front, _)| {
            let behind = (front - x) * self.flow;
            (0.0..=RIVER_LENGTH).contains(&behind)
        })
    }
}

/// The height of the top of the ground in a column, if it has ground to flow over
fn ground_top(level: &Level, column: usize) -> Option<f32> {
    let column = i32::try_from(column).ok()?;
    let height = i32::try_from(level.height()).ok()?;
    let row = (0..height).find(|&row| {
        let tile = level.tile(column, row);
        tile.is_solid() || tile == Tile::Quicksand
    })?;
    (level.tile(column, row) != Tile::Finish).then(|| (height - row) as f32 * TILE_SIZE)
}

/// The water of a river: per column that it covers, the center of a box on top of the ground
#[must_use]
pub fn water(level: &Level, river: &River) -> Vec<Vec2> {
    (0..level.width())
        .filter_map(|column| {
            let x = (column as f32 + 0.5) * TILE_SIZE;
            let top = ground_top(level, column).filter(|_| river.covers(x))?;
            Some(Vec2::new(x, top + RIVER_DEPTH / 2.0))
        })
        .collect()
}

/// The size of the water in one column
const WATER_SIZE: Vec2 = Vec2::new(TILE_SIZE, RIVER_DEPTH);

/// How fast the river pushes a body that stands at its place: only when the body wades
/// in it, and never into quicksand
#[must_use]
pub fn push(level: &Level, river: &River, body: &Body, on_ground: bool) -> f32 {
    let column = (body.position.x / TILE_SIZE).floor().max(0.0) as usize;
    let bottom = body.position.y - body.size.y / 2.0;
    let wades = on_ground
        && river.covers(body.position.x)
        && ground_top(level, column).is_some_and(|top| bottom < top + RIVER_DEPTH);
    let ahead = body.position.x + river.flow * (body.size.x / 2.0 + 1.0);
    if wades && crate::physics::tile_below(level, ahead, bottom) != Tile::Quicksand {
        river.flow * RIVER_PUSH
    } else {
        0.0
    }
}

/// The water is seen in the Ardean View, in front of what lies behind it
pub fn see_water(
    colors: &mut [Color],
    level: &Level,
    river: &River,
    things: &[(Vec2, crate::ardean_view::Thing)],
    origin: Vec2,
    max_distance: f32,
) {
    let boxes = water(level, river);
    let count = colors.len() as f32;
    for (segment, color) in colors.iter_mut().enumerate() {
        let angle = (segment as f32 + 0.5) / count * std::f32::consts::TAU;
        let direction = Vec2::from_angle(angle);
        let distance = boxes
            .iter()
            .filter_map(|&center| {
                crate::ardean_view::box_hit(origin, direction, center, WATER_SIZE / 2.0)
            })
            .map(|(distance, _)| distance)
            .min_by(f32::total_cmp);
        if let Some(distance) = distance
            && distance <= max_distance
            && first_seen(level, things, origin, direction, max_distance)
                .is_none_or(|(other, _)| distance < other)
        {
            *color = WATER_COLOR;
        }
    }
}

/// The water of one column, as shown in the 2D view
#[derive(Component)]
pub struct Water;

/// The sound of a river that comes
#[derive(Component)]
pub struct RiverSound;

/// The temporary rivers
pub struct RiverPlugin;

impl Plugin for RiverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), start_rivers)
            .add_systems(
                Update,
                (flow_river, wade, show_water)
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<River>)
                    .run_if(resource_exists::<CurrentLevel>)
                    .run_if(not(resource_exists::<crate::game::Death>))
                    .run_if(not(resource_exists::<crate::game::LevelCleared>)),
            );
    }
}

/// In a level with rivers, the first one comes after a while
fn start_rivers(
    mut commands: Commands,
    level: Res<LevelNumber>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
) {
    commands.remove_resource::<River>();
    if let Some(river) = River::of_level(level.0).filter(|_| tutorial.is_none()) {
        commands.insert_resource(river);
    }
}

/// A river appears upstream of the player, with a warning, and flows past it
fn flow_river(
    mut commands: Commands,
    time: Res<Time>,
    mut river: ResMut<River>,
    players: Query<&Body, With<Player>>,
    mut images: ResMut<Assets<Image>>,
    language: Res<crate::locale::Language>,
    asset_server: Res<AssetServer>,
    balloons: Query<Entity, With<crate::tutorial::TextBalloon>>,
) {
    let seconds = time.delta_secs();
    if let Some((front, travelled)) = river.front {
        let step = RIVER_SPEED * seconds;
        if travelled > 2.0 * RIVER_REACH + RIVER_LENGTH {
            river.front = None;
            river.wait = BETWEEN_RIVERS_SECONDS;
        } else {
            river.front = Some((front + river.flow * step, travelled + step));
        }
        return;
    }
    river.wait -= seconds;
    if river.wait > 0.0 {
        return;
    }
    if let Some(player) = players.iter().next() {
        river.front = Some((player.position.x - river.flow * RIVER_REACH, 0.0));
        // The warning takes the place of what was being said
        for balloon in &balloons {
            commands.entity(balloon).despawn();
        }
        crate::houses::say(&mut commands, &mut images, *language, "river-comes", 3.0);
        commands.spawn((
            RiverSound,
            AudioPlayer::<AudioSource>::new(asset_server.load("sounds/river.ogg")),
            PlaybackSettings::DESPAWN,
        ));
    }
}

/// The river pushes the players that stand in it, unless there is a wall
fn wade(
    time: Res<Time>,
    river: Res<River>,
    level: Res<CurrentLevel>,
    house: Option<Res<crate::houses::InHouse>>,
    mut players: Query<(&mut Body, &Player)>,
) {
    if house.is_some() {
        return;
    }
    for (mut body, player) in &mut players {
        let push = push(&level.0, &river, &body, player.on_ground);
        let position = body.position + Vec2::new(push * time.delta_secs(), 0.0);
        if crate::physics::solid_tiles_touched(&level.0, position, body.size).is_empty() {
            body.position = position;
        }
    }
}

/// Show the water in the 2D view
fn show_water(
    mut commands: Commands,
    river: Res<River>,
    level: Res<CurrentLevel>,
    views: Query<Entity, With<RegularView>>,
    old: Query<Entity, With<Water>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let centers = water(&level.0, &river);
    for view in &views {
        for center in &centers {
            commands.spawn((
                Water,
                ChildOf(view),
                Sprite::from_color(WATER_COLOR.with_alpha(0.5), WATER_SIZE),
                Transform::from_translation(center.extend(5.0)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests_support::set_player;
    use crate::game::{LevelPath, PLAYER_SIZE};
    use crate::test_utils::*;

    /// A level with two rows of ground
    fn flat() -> Level {
        let mut level = Level::new(100, 15);
        for column in 0..100 {
            level.set_tile(column, 13, Tile::Ground);
            level.set_tile(column, 14, Tile::Ground);
        }
        level.set_tile(2, 12, Tile::PlayerStart);
        level
    }

    /// The top of the ground of the flat level
    const GROUND: f32 = 2.0 * TILE_SIZE;

    /// A body that stands on the flat ground, at a column
    fn standing(column: f32) -> Body {
        let position = Vec2::new(column * TILE_SIZE, GROUND + PLAYER_SIZE.y / 2.0);
        Body::new(position, PLAYER_SIZE)
    }

    /// A river of a level, with its front at a column
    fn river_at(number: usize, column: f32) -> River {
        River {
            front: Some((column * TILE_SIZE, 0.0)),
            ..River::of_level(number).unwrap()
        }
    }

    /// Play the flat level as level 4
    fn play() -> App {
        let mut app = test_app();
        let path = temp_level_path(&format!("river_{:?}", std::thread::current().id()));
        flat().save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        app.insert_resource(LevelNumber(4));
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    /// Let the next river come now
    fn let_it_come(app: &mut App) {
        app.world_mut().resource_mut::<River>().wait = 0.0;
        app.update();
    }

    /// Tests R10.26: Temporary rivers flow in levels 4 and 6, on the slopes of Dahl Radam:
    /// the first after a short while, then again and again
    #[test]
    fn rivers_come_again_and_again_in_levels_4_and_6() {
        let with_rivers: Vec<usize> = (1..=9)
            .filter(|&number| River::of_level(number).is_some())
            .collect();
        assert_eq!(with_rivers, [4, 6]);
        let mut app = play();
        let river = *app.world().resource::<River>();
        assert!(river.front.is_none());
        assert!(river.wait > 0.0 && river.wait <= FIRST_RIVER_SECONDS);
        let_it_come(&mut app);
        assert!(app.world().resource::<River>().front.is_some());
        while app.world().resource::<River>().front.is_some() {
            app.update();
        }
        assert_eq!(app.world().resource::<River>().wait, BETWEEN_RIVERS_SECONDS);
    }

    /// Tests R10.27: A river flows downhill: west in level 4, east in level 6
    #[test]
    fn a_river_flows_downhill() {
        assert_eq!(River::of_level(4).unwrap().flow, -1.0);
        assert_eq!(River::of_level(6).unwrap().flow, 1.0);
        let mut app = play();
        let_it_come(&mut app);
        let front = |app: &App| app.world().resource::<River>().front.unwrap().0;
        let before = front(&app);
        app.update();
        assert!(front(&app) < before);
    }

    /// Tests R10.28: A river is shallow: it flows over the ground, less than half as deep as a
    /// player is high, so that a player can stand in it
    #[test]
    fn a_river_is_shallow() {
        const { assert!(RIVER_DEPTH < PLAYER_SIZE.y / 2.0) };
        let level = flat();
        let boxes = water(&level, &river_at(6, 50.0));
        assert_eq!(boxes.len(), 16);
        assert!(
            boxes
                .iter()
                .all(|center| center.y == GROUND + RIVER_DEPTH / 2.0)
        );
    }

    /// Tests R10.29: A river pushes a player that stands in it a little bit downstream.
    /// A jumping player is not pushed
    #[test]
    fn a_river_pushes_a_standing_player_a_little() {
        use bevy::ecs::system::RunSystemOnce;

        const { assert!(RIVER_PUSH < WALK_SPEED / 2.0) };
        let level = flat();
        assert_eq!(
            push(&level, &river_at(6, 50.0), &standing(45.0), true),
            RIVER_PUSH
        );
        assert_eq!(
            push(&level, &river_at(6, 50.0), &standing(45.0), false),
            0.0
        );
        let mut app = play();
        let x = |app: &mut App| {
            let mut query = app.world_mut().query_filtered::<&Body, With<Player>>();
            query.single(app.world()).unwrap().position.x
        };
        set_player(&mut app, standing(30.0).position, Vec2::ZERO);
        app.update();
        app.update();
        let before = x(&mut app);
        // The river reaches the player
        let_it_come(&mut app);
        for _ in 0..200 {
            app.update();
        }
        assert!(x(&mut app) < before);
        // A player that is in a house is below the river, so is not pushed
        app.world_mut()
            .insert_resource(crate::houses::InHouse::for_tests());
        let inside = x(&mut app);
        app.world_mut().run_system_once(wade).unwrap();
        assert_eq!(x(&mut app), inside);
    }

    /// Tests R10.30: A river never pushes a player into quicksand
    #[test]
    fn a_river_does_not_push_into_quicksand() {
        let mut level = flat();
        level.set_tile(46, 13, Tile::Quicksand);
        // The front of the player is at the edge of the quicksand
        let column = 46.0 - crate::game::PLAYER_SIZE.x / 2.0 / TILE_SIZE;
        assert_eq!(
            push(&level, &river_at(6, 50.0), &standing(column), true),
            0.0
        );
    }

    /// Tests R10.31: The 2D view and the Ardean View show the water of a river
    #[test]
    fn both_views_show_the_water() {
        let level = flat();
        let mut colors = vec![crate::ardean_view::NOTHING_COLOR; 360];
        let origin = standing(45.0).position;
        see_water(&mut colors, &level, &river_at(6, 50.0), &[], origin, 200.0);
        // Down to the left and right is water, up is not
        assert_eq!(colors[200], WATER_COLOR);
        assert_eq!(colors[340], WATER_COLOR);
        assert_eq!(colors[90], crate::ardean_view::NOTHING_COLOR);
        let mut app = play();
        let_it_come(&mut app);
        for _ in 0..100 {
            app.update();
        }
        assert!(count::<Water>(&mut app) > 0);
    }

    /// Tests R10.32: When a river comes, the character says so, and the rush of water is heard
    #[test]
    fn a_river_is_announced() {
        let mut app = play();
        assert_eq!(count::<RiverSound>(&mut app), 0);
        let_it_come(&mut app);
        assert_eq!(count::<RiverSound>(&mut app), 1);
        let mut balloons = app.world_mut().query::<&crate::tutorial::TextBalloon>();
        assert!(
            balloons
                .iter(app.world())
                .any(|b| b.0 == "A river is coming!")
        );
    }
}
