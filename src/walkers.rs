//! The walker enemies: half circles that walk, with three compartments
//! (back, center and front) that each have a spike, or not.
//! A compartment with a spike is red on the outside, one without is green.
//! A spike at the back or front stabs horizontally, a spike in the center stabs upwards.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/harmless_walker.svg" alt="harmless_walker" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/forward_walker.svg" alt="forward_walker" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/horizontal_walker.svg" alt="horizontal_walker" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/upwards_walker.svg" alt="upwards_walker" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/aggressive_walker.svg" alt="aggressive_walker" width="48">

use crate::level::Tile;
use crate::physics::{Body, Contact};

/// The types of walker enemies, by their spikes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WalkerKind {
    /// No spikes: it does not harm the player
    Harmless,
    /// A spike at its front, that stabs forwards
    Forward,
    /// Spikes at its front and back, that stab in both horizontal directions
    Horizontal,
    /// A spike in its center, that stabs upwards
    Upwards,
    /// All three spikes: it stabs horizontally and upwards
    Aggressive,
}

/// Which compartments of a walker enemy have a spike
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spikes {
    pub back: bool,
    pub center: bool,
    pub front: bool,
}

impl WalkerKind {
    pub const ALL: [WalkerKind; 5] = [
        WalkerKind::Harmless,
        WalkerKind::Forward,
        WalkerKind::Horizontal,
        WalkerKind::Upwards,
        WalkerKind::Aggressive,
    ];

    /// The name of the walker enemy, as in the name of its image and its tile
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            WalkerKind::Harmless => "harmless_walker",
            WalkerKind::Forward => "forward_walker",
            WalkerKind::Horizontal => "horizontal_walker",
            WalkerKind::Upwards => "upwards_walker",
            WalkerKind::Aggressive => "aggressive_walker",
        }
    }

    /// The tile that marks where a walker enemy of this type starts
    #[must_use]
    pub fn tile(self) -> Tile {
        match self {
            WalkerKind::Harmless => Tile::WalkEnemy,
            WalkerKind::Forward => Tile::ForwardWalker,
            WalkerKind::Horizontal => Tile::HorizontalWalker,
            WalkerKind::Upwards => Tile::UpwardsWalker,
            WalkerKind::Aggressive => Tile::AggressiveWalker,
        }
    }

    /// The type of walker enemy that starts at a tile, if any
    #[must_use]
    pub fn of_tile(tile: Tile) -> Option<WalkerKind> {
        WalkerKind::ALL.into_iter().find(|kind| kind.tile() == tile)
    }

    /// Which compartments have a spike
    #[must_use]
    pub fn spikes(self) -> Spikes {
        let (back, center, front) = match self {
            WalkerKind::Harmless => (false, false, false),
            WalkerKind::Forward => (false, false, true),
            WalkerKind::Horizontal => (true, false, true),
            WalkerKind::Upwards => (false, true, false),
            WalkerKind::Aggressive => (true, true, true),
        };
        Spikes {
            back,
            center,
            front,
        }
    }
}

/// A walker enemy that lies down, to let another walker walk over it, as is the custom of Arde
#[derive(bevy::prelude::Component, Debug)]
pub struct LyingDown;

/// How high a walker enemy is when it lies down, in pixels
pub const LYING_HEIGHT: f32 = 4.0;

/// How strong a walker enemy is: its number of spikes
#[must_use]
pub fn strength(kind: WalkerKind) -> usize {
    let spikes = kind.spikes();
    [spikes.back, spikes.center, spikes.front]
        .iter()
        .filter(|spike| **spike)
        .count()
}

/// Does a walker that walks in a direction (-1.0 to the left, 1.0 to the right), at a position,
/// in a level, go down, towards the edges of the continent?
/// Levels 1 to 4 go up to the middle of the continent, levels 6 to 9 go down from it,
/// and the middle of level 5 is the middle of the continent
#[must_use]
pub fn going_down(direction: f32, x: f32, level_number: usize) -> bool {
    let to_the_middle = match level_number {
        number if number < 5 => 1.0,
        number if number > 5 => -1.0,
        _ if x < 100.0 * crate::level::TILE_SIZE => 1.0,
        _ => -1.0,
    };
    direction * to_the_middle < 0.0
}

/// Walker enemies that meet walk over each other, as is the custom of Arde:
/// the stronger lies down to let the weaker pass. When both are equally strong,
/// the one going down lies down. A walker stands up again when the other has passed
#[allow(clippy::type_complexity)]
pub fn walk_over_each_other(
    mut commands: bevy::prelude::Commands,
    level_number: Option<bevy::prelude::Res<crate::game::LevelNumber>>,
    mut walkers: bevy::prelude::Query<(
        bevy::prelude::Entity,
        &mut Body,
        &crate::game::WalkEnemy,
        &mut bevy::prelude::Sprite,
        bevy::prelude::Has<LyingDown>,
    )>,
) {
    let level_number = level_number.map_or(1, |number| number.0);
    let mut covered = std::collections::HashSet::new();
    let mut combinations = walkers.iter_combinations_mut();
    while let Some([mut a, mut b]) = combinations.fetch_next() {
        let close = (a.1.position.x - b.1.position.x).abs() < f32::midpoint(a.1.size.x, b.1.size.x)
            && (a.1.position.y - b.1.position.y).abs() < crate::level::TILE_SIZE;
        if !close {
            continue;
        }
        if !a.4 && !b.4 {
            // Who lies down?
            let (strength_a, strength_b) = (strength(a.2.kind), strength(b.2.kind));
            let a_lies = if strength_a == strength_b {
                going_down(a.2.direction, a.1.position.x, level_number)
            } else {
                strength_a > strength_b
            };
            let lying = if a_lies { &mut a } else { &mut b };
            commands.entity(lying.0).insert(LyingDown);
            lying.4 = true;
            lie_down(&mut lying.1, &mut lying.3, true);
            covered.insert(lying.0);
        }
        // The other walks over the one that lies down
        let (lying, walking) = if a.4 { (&a, &mut b) } else { (&b, &mut a) };
        if walking.4 {
            continue;
        }
        covered.insert(lying.0);
        walking.1.position.y = lying.1.position.y + f32::midpoint(lying.1.size.y, walking.1.size.y);
        walking.1.velocity.y = walking.1.velocity.y.max(0.0);
    }
    // A walker stands up again when the other has passed
    for (entity, mut body, _, mut sprite, lying) in &mut walkers {
        if lying && !covered.contains(&entity) {
            commands.entity(entity).remove::<LyingDown>();
            lie_down(&mut body, &mut sprite, false);
        }
    }
}

/// A walker enemy lies down, or stands up, keeping its bottom where it is
fn lie_down(body: &mut Body, sprite: &mut bevy::prelude::Sprite, down: bool) {
    let bottom = body.position.y - body.size.y / 2.0;
    body.size.y = if down {
        LYING_HEIGHT
    } else {
        crate::level::TILE_SIZE / 2.0
    };
    body.position.y = bottom + body.size.y / 2.0;
    sprite.custom_size = Some(body.size);
}

/// What happens when a player touches a walker enemy that walks in a direction
/// (-1.0 to the left, 1.0 to the right): the player jumps on it, is stabbed by a spike, or neither
#[must_use]
pub fn walker_contact(kind: WalkerKind, player: &Body, walker: &Body, direction: f32) -> Contact {
    let spikes = kind.spikes();
    match crate::physics::contact(player, walker) {
        Contact::None => Contact::None,
        Contact::Stomp if spikes.center => Contact::Hurt,
        Contact::Stomp => Contact::Stomp,
        Contact::Hurt => {
            // The player is at the front of the walker, or at its back
            let at_front = (player.position.x - walker.position.x) * direction >= 0.0;
            if (at_front && spikes.front) || (!at_front && spikes.back) {
                Contact::Hurt
            } else {
                Contact::None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::tests_support::{died, flat_level, set_player};
    use crate::game::{LevelPath, WalkEnemy};
    use crate::level::TILE_SIZE;
    use crate::test_utils::{count, go_to, temp_level_path, test_app};
    use bevy::prelude::*;

    /// A flat level, with the player at column 2 and a walker enemy at column 6
    fn play_with(kind: WalkerKind) -> App {
        let mut level = flat_level();
        level.set_tile(6, 12, kind.tile());
        let mut app = test_app();
        let path = temp_level_path(kind.name());
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    fn walker(app: &mut App) -> (WalkerKind, f32, Body) {
        let (walker, body) = app
            .world_mut()
            .query::<(&WalkEnemy, &Body)>()
            .single(app.world())
            .unwrap();
        (walker.kind, walker.direction, *body)
    }

    /// Put the player just above the walker, falling
    fn jump_on(app: &mut App) {
        let (_, _, body) = walker(app);
        set_player(
            app,
            body.position
                + Vec2::new(
                    0.0,
                    f32::midpoint(body.size.y, crate::game::PLAYER_SIZE.y) + 2.0,
                ),
            Vec2::new(0.0, -100.0),
        );
        app.update();
        app.update();
    }

    /// Put the player at the front (true) or back (false) of the walker, which walks left
    fn touch(app: &mut App, front: bool) {
        let (_, direction, body) = walker(app);
        assert!(direction < 0.0);
        let side = if front { direction } else { -direction };
        set_player(
            app,
            body.position
                + Vec2::new(
                    // Overlapping it by 2 pixels
                    side * (f32::midpoint(body.size.x, crate::game::PLAYER_SIZE.x) - 2.0),
                    (crate::game::PLAYER_SIZE.y - body.size.y) / 2.0,
                ),
            Vec2::ZERO,
        );
        app.update();
        app.update();
    }

    /// What happens when the player jumps on the walker, touches its front and touches its back:
    /// was the player hurt, and was the walker killed
    fn outcomes(kind: WalkerKind) -> [(bool, bool); 3] {
        let mut result = [(false, false); 3];
        for (index, result) in result.iter_mut().enumerate() {
            let mut app = play_with(kind);
            match index {
                0 => jump_on(&mut app),
                1 => touch(&mut app, true),
                _ => touch(&mut app, false),
            }
            *result = (died(&app), count::<WalkEnemy>(&mut app) == 0);
        }
        result
    }

    /// The middle of the flat side of a walker, and its radius, as `outline_segments` sees these:
    /// relative to the middle of the image, in units of its width
    const CENTER: Vec2 = Vec2::new(0.0, (4.0 - 7.75) / 16.0);
    const RADIUS: f32 = 7.25 / 16.0;

    /// The colors of the lines of the outline of a sprite, with the angle of their middle
    /// around the middle of the flat side, in degrees: 0 at the right, 180 at the left
    fn arc_colors(name: &str) -> Vec<(f32, Color)> {
        let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
        crate::outline::outline_segments(&svg)
            .into_iter()
            .filter(|segment| segment.start.y.max(segment.end.y) > CENTER.y + 0.01)
            .map(|segment| {
                let middle = (segment.start + segment.end) / 2.0 - CENTER;
                (middle.y.atan2(middle.x).to_degrees(), segment.color)
            })
            .collect()
    }

    /// Tests R12.10: There are 5 types of walker enemies. A walker enemy walks
    #[test]
    fn there_are_5_types_of_walker_enemies_that_walk() {
        assert_eq!(WalkerKind::ALL.len(), 5);
        for kind in WalkerKind::ALL {
            assert_eq!(kind.tile().name(), kind.name());
            assert_eq!(WalkerKind::of_tile(kind.tile()), Some(kind));
            assert!(std::path::Path::new(&format!("assets/sprites/{}.svg", kind.name())).exists());
            let mut app = play_with(kind);
            let (spawned, _, start) = walker(&mut app);
            assert_eq!(spawned, kind);
            for _ in 0..30 {
                app.update();
            }
            assert!(walker(&mut app).2.position.x < start.position.x, "{kind:?}");
        }
        assert_eq!(WalkerKind::of_tile(Tile::Ground), None);
    }

    /// Tests R12.10.1: all walker enemies look like half a circle, half a block high
    /// and one block wide, with the flat side at their bottom
    #[test]
    fn walker_enemies_are_half_circles() {
        for kind in WalkerKind::ALL {
            let svg =
                std::fs::read_to_string(format!("assets/sprites/{}.svg", kind.name())).unwrap();
            assert!(svg.contains(r#"width="16" height="8""#));
            let mut on_bottom = 0;
            for segment in crate::outline::outline_segments(&svg) {
                for point in [segment.start, segment.end] {
                    if (point.y - CENTER.y).abs() < 0.001 {
                        on_bottom += 1;
                    }
                    assert!((point.distance(CENTER) - RADIUS).abs() < 0.001, "{point}");
                }
            }
            assert!(on_bottom >= 2);
            let mut app = play_with(kind);
            assert_eq!(walker(&mut app).2.size, Vec2::new(16.0, 8.0));
            // Its image is as big as its body, not stretched
            let sprite = app
                .world_mut()
                .query_filtered::<&Sprite, With<WalkEnemy>>()
                .single(app.world())
                .unwrap()
                .custom_size;
            assert_eq!(sprite, Some(Vec2::new(16.0, 8.0)));
        }
    }

    /// Tests R12.10.2: a walker enemy has three compartments, like 3 pie pieces over the half
    /// circle: one at its back, one in its center and one at its front
    /// Tests R12.10.2.1: Each compartment of a walker enemy has a spike, or not
    /// Tests R12.10.2.2: The outside of a compartment of a walker enemy with a spike is red, the
    /// outside of a compartment without a spike is green
    /// Tests R12.10.2.3: A walker enemy stabs with its spikes: a spike at the back or front stabs
    /// horizontally, a spike in the center stabs upwards
    /// Tests R12.10.2.4: The player that touches a spike of a walker enemy is hurt
    /// Tests R12.10.2.5: A walker enemy that does not stab upwards can be jumped on
    #[test]
    fn the_compartments_of_a_walker_are_red_with_a_spike_and_green_without() {
        for kind in WalkerKind::ALL {
            let spikes = kind.spikes();
            // Walkers face to the left: the front is at the left
            for (angle, color) in arc_colors(kind.name()) {
                let spike = if angle > 120.0 {
                    spikes.front
                } else if angle > 60.0 {
                    spikes.center
                } else {
                    spikes.back
                };
                let color = color.to_srgba();
                if spike {
                    assert!(color.red > 2.0 * color.green, "{kind:?} {angle}");
                } else {
                    assert!(color.green > 2.0 * color.red, "{kind:?} {angle}");
                }
            }
        }
        // A spike hurts, a compartment without a spike does not
        let walker = Body::new(Vec2::new(40.0, 20.0), Vec2::new(16.0, 8.0));
        let at = |x: f32, y: f32, falling: bool| {
            let mut player = Body::new(Vec2::new(x, y), Vec2::splat(16.0));
            player.velocity.y = if falling { -100.0 } else { 0.0 };
            player
        };
        let above = at(40.0, 30.0, true);
        let left = at(30.0, 20.0, false);
        let right = at(50.0, 20.0, false);
        let far = at(100.0, 20.0, false);
        let forward = WalkerKind::Forward;
        assert_eq!(walker_contact(forward, &far, &walker, -1.0), Contact::None);
        assert_eq!(walker_contact(forward, &left, &walker, -1.0), Contact::Hurt);
        assert_eq!(
            walker_contact(forward, &right, &walker, -1.0),
            Contact::None
        );
        assert_eq!(walker_contact(forward, &right, &walker, 1.0), Contact::Hurt);
        assert_eq!(
            walker_contact(forward, &above, &walker, 1.0),
            Contact::Stomp
        );
        assert_eq!(
            walker_contact(WalkerKind::Upwards, &above, &walker, 1.0),
            Contact::Hurt
        );
    }

    /// The colors of all lines of a walker enemy, with whether these are at its underside
    fn line_colors(name: &str) -> Vec<(bool, Srgba)> {
        let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
        let mut colors: Vec<(bool, Srgba)> = crate::outline::outline_segments(&svg)
            .into_iter()
            .map(|segment| {
                let bottom = segment.start.y.max(segment.end.y) < CENTER.y + 0.01;
                (bottom, segment.color.to_srgba())
            })
            .collect();
        // The dashes of its moving outline too
        for part in svg.split("class=\"track\" stroke=\"").skip(1) {
            colors.push((false, Srgba::hex(&part[..7]).unwrap()));
        }
        colors
    }

    /// Tests R12.10.3: all red parts of a walker enemy are of the same red, not lighter or darker
    #[test]
    fn all_red_parts_of_a_walker_are_of_the_same_red() {
        let reds: std::collections::HashSet<String> = WalkerKind::ALL
            .iter()
            .flat_map(|kind| line_colors(kind.name()))
            .map(|(_, color)| color)
            .filter(|color| color.red > 2.0 * color.green)
            .map(|color| color.to_hex())
            .collect();
        assert_eq!(reds.len(), 1, "{reds:?}");
    }

    /// Tests R12.11.6: the `aggressive_walker` has a red underside
    #[test]
    fn an_aggressive_walker_has_a_red_underside() {
        for kind in WalkerKind::ALL {
            let bottom: Vec<Srgba> = line_colors(kind.name())
                .into_iter()
                .filter(|(bottom, _)| *bottom)
                .map(|(_, color)| color)
                .collect();
            assert_ne!(bottom.len(), 0);
            for color in bottom {
                let red = color.red > 2.0 * color.green;
                assert_eq!(red, kind == WalkerKind::Aggressive, "{kind:?}");
            }
        }
    }

    /// The x coordinates of a walker, while it walks for a while
    fn walk(level: &crate::level::Level, name: &str, updates: usize) -> Vec<f32> {
        let mut app = test_app();
        let path = temp_level_path(name);
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        (0..updates)
            .map(|_| {
                app.update();
                walker(&mut app).2.position.x
            })
            .collect()
    }

    #[test]
    fn a_walker_turns_around_at_a_pit_edge_but_walks_down_stairs() {
        // A lower area at columns 3 and 4, with a pit_edge block at column 5
        let mut level = flat_level();
        level.set_tile(3, 13, Tile::Empty);
        level.set_tile(4, 13, Tile::Empty);
        level.set_tile(3, 14, Tile::Quicksand);
        level.set_tile(4, 14, Tile::Quicksand);
        level.set_tile(5, 13, Tile::PitEdge);
        level.set_tile(8, 12, Tile::WalkEnemy);
        let xs = walk(&level, "pit_edge", 300);
        assert!(xs.iter().all(|&x| x > 5.0 * TILE_SIZE));
        assert!(xs.last().unwrap() > &xs[100]);
        // Without the pit_edge block, the walker walks into the lower area,
        // here without quicksand, in which it would sink
        level.set_tile(5, 13, Tile::Ground);
        level.set_tile(3, 14, Tile::Ground);
        level.set_tile(4, 14, Tile::Ground);
        let xs = walk(&level, "no_pit_edge", 300);
        assert!(xs.iter().any(|&x| x < 5.0 * TILE_SIZE));
        // Down a stair of one block, a walker walks on
        let mut level = flat_level();
        for column in 0..8 {
            level.set_tile(column, 12, Tile::Ground);
        }
        // A wall at the left
        level.set_tile(2, 11, Tile::Ground);
        level.set_tile(17, 12, Tile::PlayerStart);
        level.set_tile(5, 11, Tile::WalkEnemy);
        let xs = walk(&level, "stairs", 400);
        assert!(xs.iter().any(|&x| x > 9.0 * TILE_SIZE));
    }

    /// Tests R12.11: The types of walker enemies, by their spikes
    #[test]
    fn walker_types_are_named_by_their_spikes() {
        let names: Vec<&str> = WalkerKind::ALL.iter().map(|kind| kind.name()).collect();
        assert_eq!(
            names,
            [
                "harmless_walker",
                "forward_walker",
                "horizontal_walker",
                "upwards_walker",
                "aggressive_walker"
            ]
        );
    }

    /// Tests R12.11.1: the `harmless_walker` has no spikes. It does not harm the player
    #[test]
    fn a_harmless_walker_does_not_harm_the_player() {
        // Jumped on, front, back: (hurt, killed)
        assert_eq!(
            outcomes(WalkerKind::Harmless),
            [(false, true), (false, false), (false, false)]
        );
    }

    /// Tests R9.6: The player sprite never overlaps with an enemy sprite:
    /// the player bounces off an enemy. The only exception is when an enemy stabs the player with a spike
    #[test]
    fn the_player_bounces_off_an_enemy() {
        for front in [true, false] {
            let mut app = play_with(WalkerKind::Harmless);
            touch(&mut app, front);
            let (_, _, walker_body) = walker(&mut app);
            let player = *app
                .world_mut()
                .query_filtered::<&Body, With<crate::game::Player>>()
                .single(app.world())
                .unwrap();
            assert!(!player.overlaps(&walker_body), "front: {front}");
            assert!(!died(&app));
        }
        // A spike stabs the player
        let mut app = play_with(WalkerKind::Forward);
        touch(&mut app, true);
        assert!(died(&app));
    }

    /// Two walkers on a flat level, near the player, walking towards each other:
    /// the left one walks to the right, towards the middle of the continent, in level 1
    fn meeting_walkers(left: WalkerKind, right: WalkerKind) -> App {
        let mut level = flat_level();
        level.set_tile(6, 12, left.tile());
        level.set_tile(9, 12, right.tile());
        let mut app = test_app();
        let path = temp_level_path(&format!("meeting_{}_{}", left.name(), right.name()));
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let mut query = app.world_mut().query::<(&Body, &mut WalkEnemy)>();
        for (body, mut walk_enemy) in query.iter_mut(app.world_mut()) {
            walk_enemy.direction = if body.position.x < 7.5 * TILE_SIZE {
                1.0
            } else {
                -1.0
            };
        }
        app
    }

    /// Let two walkers meet: which kinds of walkers lay down, and did they pass each other?
    fn meet(left: WalkerKind, right: WalkerKind) -> (Vec<WalkerKind>, bool) {
        let mut app = meeting_walkers(left, right);
        let mut lay_down = Vec::new();
        // Not so long that a walker reaches the player
        for _ in 0..150 {
            app.update();
            let mut query = app
                .world_mut()
                .query_filtered::<&WalkEnemy, With<LyingDown>>();
            for walker in query.iter(app.world()) {
                if !lay_down.contains(&walker.kind) {
                    lay_down.push(walker.kind);
                }
            }
        }
        // Nobody lies down anymore
        assert_eq!(count::<LyingDown>(&mut app), 0);
        let mut query = app.world_mut().query::<(&Body, &WalkEnemy)>();
        let mut walkers: Vec<(f32, f32)> = query
            .iter(app.world())
            .map(|(body, walker)| (body.position.x, walker.direction))
            .collect();
        walkers.sort_by(|a, b| a.0.total_cmp(&b.0));
        // The one that walked to the right is now at the right
        let passed = walkers.len() == 2 && walkers[1].1 > 0.0 && walkers[0].1 < 0.0;
        (lay_down, passed)
    }

    #[test]
    fn two_walkers_that_both_lie_down_stand_up_again() {
        let mut app = meeting_walkers(WalkerKind::Harmless, WalkerKind::Harmless);
        let mut query = app
            .world_mut()
            .query_filtered::<(Entity, &mut Body), With<WalkEnemy>>();
        let walkers: Vec<Entity> = query
            .iter_mut(app.world_mut())
            .map(|(entity, mut body)| {
                body.position.x = 7.0 * TILE_SIZE;
                entity
            })
            .collect();
        for walker in walkers {
            app.world_mut().entity_mut(walker).insert(LyingDown);
        }
        // Nobody walks over them, so they stand up again; then one lies down to let the other pass
        app.update();
        assert!(count::<LyingDown>(&mut app) <= 1);
    }

    /// Tests R12.5.3: walker enemies that meet do not bounce back from each other
    /// Tests R12.5.3.1: As is the custom of Arde, when two walkers meet, one walker lies down and
    /// the other walks over it: the stronger walker, with more spikes, lies down to let the weaker
    /// pass
    /// Tests R12.5.3.2: When two walkers that meet are equally strong, the walker going down
    /// (towards the edges of the continent, where it is lower) lies down, as the walker going up
    /// already has the tougher walk
    /// Tests R12.5.3.3: When the other has passed, the walker that lay down stands up again
    #[test]
    fn walkers_that_meet_walk_over_each_other() {
        // The stronger lies down
        assert_eq!(
            meet(WalkerKind::Harmless, WalkerKind::Aggressive),
            (vec![WalkerKind::Aggressive], true)
        );
        assert_eq!(
            meet(WalkerKind::Horizontal, WalkerKind::Forward),
            (vec![WalkerKind::Horizontal], true)
        );
        // Equally strong: in level 1, going left is going down, to the edge of the continent
        assert_eq!(
            meet(WalkerKind::Harmless, WalkerKind::Harmless),
            (vec![WalkerKind::Harmless], true)
        );
        assert!(going_down(-1.0, 0.0, 1));
        assert!(!going_down(1.0, 0.0, 1));
        assert!(going_down(1.0, 0.0, 9));
        // In level 5, the middle of the level is the middle of the continent
        assert!(going_down(1.0, 150.0 * TILE_SIZE, 5));
        assert!(going_down(-1.0, 50.0 * TILE_SIZE, 5));
        assert_eq!(strength(WalkerKind::Harmless), 0);
        assert_eq!(strength(WalkerKind::Aggressive), 3);
    }

    /// Tests R12.11.2: the `forward_walker` only has a spike at its front, that stabs forwards
    #[test]
    fn a_forward_walker_stabs_forwards() {
        assert_eq!(
            outcomes(WalkerKind::Forward),
            [(false, true), (true, false), (false, false)]
        );
    }

    /// Tests R12.11.3: the `horizontal_walker` has a spike at its front and back,
    /// and stabs in both horizontal directions
    #[test]
    fn a_horizontal_walker_stabs_in_both_horizontal_directions() {
        assert_eq!(
            outcomes(WalkerKind::Horizontal),
            [(false, true), (true, false), (true, false)]
        );
    }

    /// Tests R12.11.4: the `upwards_walker` only has a spike in its center, that stabs upwards
    #[test]
    fn an_upwards_walker_stabs_upwards() {
        assert_eq!(
            outcomes(WalkerKind::Upwards),
            [(true, false), (false, false), (false, false)]
        );
    }

    /// Tests R12.11.5: the `aggressive_walker` has all three spikes, and stabs horizontally and upwards
    #[test]
    fn an_aggressive_walker_stabs_horizontally_and_upwards() {
        assert_eq!(
            outcomes(WalkerKind::Aggressive),
            [(true, false), (true, false), (true, false)]
        );
    }
}
