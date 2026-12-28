//! Neutral mobs that are stationary: the Bar Prala, a mushroom, the Jirri Basla, a crop,
//! the Ra Nifid, and the shrine of Dahl Radam.
//! Players and enemies bounce off a Bar Prala, a Ra Nifid and the shrine,
//! and step onto a Jirri Basla, to walk on top of it.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/bar_prala.svg" alt="bar_prala" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/jirri_basla.svg" alt="jirri_basla" width="96">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/ra_nifid.svg" alt="ra_nifid" height="96">

use crate::app_state::AppState;
use crate::level::{Level, TILE_SIZE, Tile};
use crate::organisms::Organism;
use crate::physics::Body;
use bevy::prelude::*;

/// The kinds of stationary neutral mobs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobKind {
    /// A mushroom, found far away from the cities
    BarPrala,
    /// A crop, grown near the cities
    JirriBasla,
    /// The shrine of Dahl Radam: not a creature, but it stands still in the same way
    Shrine,
    /// A neutral mob that does not harm the player, found outside of the cities
    RaNifid,
    /// A plant that floats on the sea, as the water hyacinth on Earth
    IlmaKabosh,
}

impl MobKind {
    /// The tile that marks where a mob is, at its left
    #[must_use]
    pub fn tile(self) -> Tile {
        match self {
            MobKind::BarPrala => Tile::BarPrala,
            MobKind::JirriBasla => Tile::JirriBasla,
            MobKind::Shrine => Tile::Shrine,
            MobKind::RaNifid => Tile::RaNifid,
            MobKind::IlmaKabosh => Tile::IlmaKabosh,
        }
    }

    /// The size of a mob: a shrine is 3 by 3 blocks, the others are as in Table 3 (see
    /// `Organism`)
    #[must_use]
    pub fn size(self) -> Vec2 {
        match self {
            MobKind::BarPrala => Organism::BarPrala.size(),
            MobKind::JirriBasla => Organism::JirriBasla.size(),
            MobKind::Shrine => Vec2::splat(3.0 * TILE_SIZE),
            MobKind::RaNifid => Organism::RaNifid.size(),
            MobKind::IlmaKabosh => Organism::IlmaKabosh.size(),
        }
    }

    /// The SVG image of a mob
    #[must_use]
    pub fn svg(self) -> &'static str {
        match self {
            MobKind::BarPrala => include_str!("../assets/sprites/bar_prala.svg"),
            MobKind::JirriBasla => include_str!("../assets/sprites/jirri_basla.svg"),
            MobKind::Shrine => include_str!("../assets/sprites/shrine.svg"),
            MobKind::RaNifid => include_str!("../assets/sprites/ra_nifid.svg"),
            MobKind::IlmaKabosh => include_str!("../assets/sprites/ilma_kabosh.svg"),
        }
    }

    /// All kinds of stationary neutral mobs
    pub const ALL: [MobKind; 5] = [
        MobKind::BarPrala,
        MobKind::JirriBasla,
        MobKind::Shrine,
        MobKind::RaNifid,
        MobKind::IlmaKabosh,
    ];
}

/// A stationary neutral mob
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Mob(pub MobKind);

/// Spawn the stationary neutral mobs of a level, as children of the view of the level,
/// and take their tiles out of the level
pub fn spawn_mobs(
    commands: &mut Commands,
    assets: &crate::assets::GameAssets,
    level: &mut Level,
    parent: Entity,
    state: AppState,
) {
    for kind in MobKind::ALL {
        for (column, row) in level.find(kind.tile()) {
            let size = kind.size();
            // A mob stands on the bottom of its tile, which is at its left
            let position = crate::physics::tile_center(level, column, row)
                + Vec2::new((size.x - TILE_SIZE) / 2.0, (size.y - TILE_SIZE) / 2.0);
            let image = match kind {
                MobKind::BarPrala => assets.bar_prala.clone(),
                MobKind::JirriBasla => assets.jirri_basla.clone(),
                MobKind::Shrine => assets.shrine.clone(),
                MobKind::RaNifid => assets.ra_nifid.clone(),
                MobKind::IlmaKabosh => assets.ilma_kabosh.clone(),
            };
            let entity = commands
                .spawn((
                    DespawnOnExit(state),
                    ChildOf(parent),
                    Mob(kind),
                    Body::new(position, size),
                    Sprite {
                        image,
                        custom_size: Some(size),
                        ..default()
                    },
                    Transform::from_translation(position.extend(0.9)),
                ))
                .id();
            if kind == MobKind::RaNifid {
                // A Ra Nifid waits in its burrow, see `crate::ra_nifid`
                commands
                    .entity(entity)
                    .insert(crate::ra_nifid::RaNifidWalk {
                        direction: -1.0,
                        state: crate::ra_nifid::RaNifidState::Waiting,
                        home: position,
                        seconds: 0.0,
                    });
            }
            level.set_tile(column, row, Tile::Empty);
        }
    }
}

/// A body that walks into a Jirri Basla, a crop of one block high, steps onto it.
/// Returns whether it stands on the crop
fn step_onto(body: &mut Body, crop: &Body) -> bool {
    if !body.overlaps(crop) {
        return false;
    }
    let top = crop.position.y + crop.size.y / 2.0;
    body.position.y = top + body.size.y / 2.0 + 0.01;
    body.velocity.y = body.velocity.y.max(0.0);
    true
}

/// Players and enemies bounce off the stationary neutral mobs, which do not move,
/// such as the shrine of Dahl Radam, except for a Jirri Basla, a crop, which they walk on top of.
/// A walking or flying enemy turns around
fn bounce_off_mobs(
    mobs: Query<(&Body, &Mob)>,
    mut players: Query<(&mut Body, &mut crate::game::Player), Without<Mob>>,
    mut walkers: Query<
        (&mut Body, &mut crate::game::WalkEnemy),
        (Without<Mob>, Without<crate::game::Player>),
    >,
    mut enemies: Query<
        (&mut Body, &mut crate::enemies::Enemy),
        (
            Without<Mob>,
            Without<crate::game::Player>,
            Without<crate::game::WalkEnemy>,
        ),
    >,
) {
    for (mob, kind) in &mobs {
        if kind.0 == MobKind::JirriBasla {
            for (mut body, mut player) in &mut players {
                player.on_ground |= step_onto(&mut body, mob);
            }
            for (mut body, _) in &mut walkers {
                step_onto(&mut body, mob);
            }
            for (mut body, _) in &mut enemies {
                step_onto(&mut body, mob);
            }
            continue;
        }
        for (mut player, _) in &mut players {
            crate::physics::bounce_off(&mut player, mob);
        }
        for (mut body, mut walker) in &mut walkers {
            let away = crate::physics::bounce_off(&mut body, mob);
            if away != 0.0 {
                walker.direction = away;
            }
        }
        for (mut body, mut enemy) in &mut enemies {
            let away = crate::physics::bounce_off(&mut body, mob);
            if away != 0.0 {
                enemy.direction = away;
            }
        }
    }
}

/// Players and enemies bounce off the stationary neutral mobs
pub struct MobsPlugin;

impl Plugin for MobsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            bounce_off_mobs
                .after(crate::game::move_player)
                .after(crate::game::move_walk_enemies)
                .run_if(in_state(AppState::Playing)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::LevelPath;
    use crate::game::tests_support::{flat_level, player_body, set_player};
    use crate::level::{LEVEL_COUNT, level_path};
    use crate::test_utils::*;

    /// Every kind of mob has an image with an outline
    #[test]
    fn every_mob_has_an_outline() {
        for kind in MobKind::ALL {
            assert!(!crate::outline::outline_segments(kind.svg()).is_empty());
        }
    }

    fn play_with(tile: Tile) -> App {
        let mut level = flat_level();
        level.set_tile(10, 12, tile);
        level.set_tile(20, 12, Tile::WalkEnemy);
        let mut app = test_app();
        let path = temp_level_path(&format!("mob_{}", tile.name()));
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    fn mob(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Mob>>()
            .single(app.world())
            .unwrap()
    }

    /// A player walks into the mob from the left, and a walker from the right: neither overlaps it,
    /// and the mob does not move
    fn bounce_off(tile: Tile) {
        let mut app = play_with(tile);
        app.update();
        let start = mob(&mut app);
        let y = player_body(&mut app).position.y;
        set_player(&mut app, Vec2::new(4.0 * TILE_SIZE, y), Vec2::ZERO);
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..600 {
            app.update();
            assert!(!player_body(&mut app).overlaps(&mob(&mut app)), "{tile:?}");
            let walkers: Vec<Body> = app
                .world_mut()
                .query_filtered::<&Body, With<crate::game::WalkEnemy>>()
                .iter(app.world())
                .copied()
                .collect();
            for walker in walkers {
                assert!(!walker.overlaps(&mob(&mut app)), "{tile:?}");
            }
        }
        assert_eq!(mob(&mut app).position, start.position);
        assert!(!crate::game::tests_support::died(&app));
    }

    /// Tests R12.19: A Bar Prala is a mushroom: a neutral mob that is stationary. As it is only
    /// 0.08 blocks high (as in Table 3), the player steps over it. A walker enemy turns around at
    /// it, as at any obstacle. Neither overlaps it
    #[test]
    fn players_and_enemies_step_over_a_bar_prala() {
        let mut app = play_with(Tile::BarPrala);
        app.update();
        let mushroom = mob(&mut app);
        assert_eq!(mushroom.size, Vec2::new(0.06, 0.08) * TILE_SIZE);
        let y = player_body(&mut app).position.y;
        set_player(&mut app, Vec2::new(4.0 * TILE_SIZE, y), Vec2::ZERO);
        hold(&mut app, KeyCode::ArrowRight);
        // The player walks from the left of it to the right of it
        while player_body(&mut app).position.x < mushroom.position.x + TILE_SIZE {
            app.update();
            assert!(!player_body(&mut app).overlaps(&mob(&mut app)));
        }
        assert_eq!(mob(&mut app).position, mushroom.position);
        // A walker walks towards it from the right, while the player stands still, at its left,
        // and turns around at it
        let mut app = play_with(Tile::BarPrala);
        let mut turned = false;
        for _ in 0..600 {
            set_player(&mut app, Vec2::new(6.0 * TILE_SIZE, y), Vec2::ZERO);
            app.update();
            let walkers: Vec<(Body, f32)> = app
                .world_mut()
                .query::<(&Body, &crate::game::WalkEnemy)>()
                .iter(app.world())
                .map(|(body, walker)| (*body, walker.direction))
                .collect();
            for (walker, direction) in walkers {
                assert!(!walker.overlaps(&mob(&mut app)));
                assert!(walker.position.x > mushroom.position.x);
                turned |= direction > 0.0;
            }
        }
        assert!(turned);
        assert_eq!(mob(&mut app).position, mushroom.position);
    }

    /// Tests R12.20.2: Similar to most sprites, a player or enemy sprite never overlaps
    /// with a Jirri Basla sprite
    #[test]
    fn players_and_enemies_never_overlap_with_a_jirri_basla() {
        let mut app = play_with(Tile::JirriBasla);
        app.update();
        let crop = mob(&mut app);
        let y = player_body(&mut app).position.y;
        set_player(&mut app, Vec2::new(4.0 * TILE_SIZE, y), Vec2::ZERO);
        hold(&mut app, KeyCode::ArrowRight);
        // Until the player has walked past the crop, and the walker has walked onto it
        for _ in 0..300 {
            app.update();
            assert!(!player_body(&mut app).overlaps(&crop));
            let walkers: Vec<Body> = app
                .world_mut()
                .query_filtered::<&Body, With<crate::game::WalkEnemy>>()
                .iter(app.world())
                .copied()
                .collect();
            for walker in walkers {
                assert!(!walker.overlaps(&crop));
            }
            if player_body(&mut app).position.x > crop.position.x + crop.size.x {
                break;
            }
        }
        assert!(player_body(&mut app).position.x > crop.position.x + crop.size.x);
        // Neither do other enemies, such as a floating one
        let assets = app.world().resource::<crate::assets::GameAssets>().clone();
        let kind = crate::enemies::EnemyKind::Floater(crate::floating::FloaterKind::Harmless);
        crate::enemies::spawn_enemy(
            &mut app.world_mut().commands(),
            &assets,
            kind,
            crop.position,
        );
        app.world_mut().flush();
        app.update();
        let enemy = *app
            .world_mut()
            .query_filtered::<&Body, With<crate::enemies::Enemy>>()
            .single(app.world())
            .unwrap();
        assert!(!enemy.overlaps(&crop));
    }

    /// Tests R8.6: The shrine of Dahl Radam cannot be walked through, neither by the player nor the enemy.
    /// Instead, they either bounce against it and/or have to travel over it
    #[test]
    fn players_and_enemies_cannot_walk_through_the_shrine() {
        bounce_off(Tile::Shrine);
    }

    /// Tests R12.27: As in the book, a Ra Nifid is a dangerous animal: touching it hurts the
    /// player
    #[test]
    fn a_ra_nifid_hurts_the_player() {
        let mut level = Level::new(40, 18);
        for column in 0..40 {
            for row in 13..18 {
                level.set_tile(column, row, Tile::Ground);
            }
        }
        level.set_tile(2, 12, Tile::PlayerStart);
        for row in 13..15 {
            level.set_tile(20, row, Tile::Empty);
        }
        level.set_tile(20, 15, Tile::RaNifid);
        let mut app = test_app();
        let path = temp_level_path("ra_nifid_hurts");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        let y = player_body(&mut app).position.y;
        let mut died = false;
        for _ in 0..300 {
            if !died {
                set_player(&mut app, Vec2::new(23.0 * TILE_SIZE, y), Vec2::ZERO);
            }
            app.update();
            died |= crate::game::tests_support::died(&app);
        }
        assert!(died);
    }

    /// Tests R12.27.1: Ra Nifid are present in the levels outside of the cities
    #[test]
    fn ra_nifid_are_in_the_levels_outside_of_the_cities() {
        for number in 1..=LEVEL_COUNT {
            let city = number == 4 || number == 8;
            assert_eq!(count_in(number, Tile::RaNifid) > 0, !city, "level {number}");
        }
    }

    /// Tests R12.27.2: A Ra Nifid is 2 blocks wide and 1.6 blocks high (as in Table 3)
    #[test]
    fn a_ra_nifid_is_as_big_as_in_table_3() {
        let mut app = play_with(Tile::RaNifid);
        app.update();
        assert_eq!(mob(&mut app).size, Vec2::new(2.0, 1.6) * TILE_SIZE);
    }

    /// A floating or bouncing enemy that bumps into a mob bounces back
    #[test]
    fn a_flying_enemy_bounces_off_a_mob() {
        let mut app = play_with(Tile::Shrine);
        app.update();
        let mushroom = mob(&mut app);
        let assets = app.world().resource::<crate::assets::GameAssets>().clone();
        let kind = crate::enemies::EnemyKind::Floater(crate::floating::FloaterKind::Harmless);
        let position = mushroom.position + Vec2::new(TILE_SIZE / 2.0, 0.0);
        crate::enemies::spawn_enemy(&mut app.world_mut().commands(), &assets, kind, position);
        app.world_mut().flush();
        app.update();
        let (body, enemy) = app
            .world_mut()
            .query::<(&Body, &crate::enemies::Enemy)>()
            .iter(app.world())
            .map(|(body, enemy)| (*body, enemy.direction))
            .next()
            .unwrap();
        assert!(!body.overlaps(&mob(&mut app)));
        assert!(enemy > 0.0);
    }

    /// The number of a tile in a level
    fn count_in(number: usize, tile: Tile) -> usize {
        Level::load(level_path(number)).unwrap().find(tile).len()
    }

    /// Tests R12.19.1: a Bar Prala is only found far away from the cities:
    /// level 5, the middle level, has 3 of these, the other levels have none
    #[test]
    fn bar_prala_are_only_in_level_5() {
        for number in 1..=LEVEL_COUNT {
            let expected = if number == 5 { 3 } else { 0 };
            assert_eq!(count_in(number, Tile::BarPrala), expected, "level {number}");
        }
    }

    /// Tests R12.20: A Jirri Basla is a crop: a neutral mob that is stationary, 2 blocks wide and
    /// 0.2 blocks high (as in Table 3). The player and enemies walk on top of it
    #[test]
    fn players_and_enemies_walk_on_top_of_a_jirri_basla() {
        let mut app = play_with(Tile::JirriBasla);
        app.update();
        // A walker on the crop is not pushed away, and does not turn around
        let crop_position = mob(&mut app).position;
        let (start, direction) = {
            let mut query = app
                .world_mut()
                .query::<(&mut Body, &crate::game::WalkEnemy)>();
            let (mut body, walker) = query.single_mut(app.world_mut()).unwrap();
            body.position.x = crop_position.x;
            (body.position.x, walker.direction)
        };
        app.update();
        let (x, new_direction) = app
            .world_mut()
            .query::<(&Body, &crate::game::WalkEnemy)>()
            .single(app.world())
            .map(|(body, walker)| (body.position.x, walker.direction))
            .unwrap();
        assert!((x - start).abs() < TILE_SIZE / 2.0);
        assert_eq!(new_direction, direction);
        for entity in app
            .world_mut()
            .query_filtered::<Entity, With<crate::game::WalkEnemy>>()
            .iter(app.world())
            .collect::<Vec<_>>()
        {
            app.world_mut().despawn(entity);
        }
        let crop = mob(&mut app);
        assert_eq!(crop.size, Organism::JirriBasla.size());
        // The player walks from the left of the crop to the right of it
        let y = player_body(&mut app).position.y;
        set_player(&mut app, Vec2::new(4.0 * TILE_SIZE, y), Vec2::ZERO);
        hold(&mut app, KeyCode::ArrowRight);
        let mut on_top = false;
        for _ in 0..600 {
            app.update();
            let player = player_body(&mut app);
            let bottom = player.position.y - player.size.y / 2.0;
            let top = crop.position.y + crop.size.y / 2.0;
            on_top |= (player.position.x - crop.position.x).abs() < TILE_SIZE
                && (bottom - top).abs() < 1.0;
            if player_body(&mut app).position.x > crop.position.x + crop.size.x {
                break;
            }
        }
        assert!(on_top);
        assert!(player_body(&mut app).position.x > crop.position.x + crop.size.x);
        assert_eq!(mob(&mut app).position, crop.position);
        assert!(!crate::game::tests_support::died(&app));
    }

    /// Tests R12.20.1: Jirri Basla grow in the levels adjacent to the cities, levels 3 and 7,
    /// in a crop field of 9 that are all on the same height. The other levels have none
    #[test]
    fn jirri_basla_grow_in_a_field_in_levels_3_and_7() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let crops = level.find(Tile::JirriBasla);
            if number == 3 || number == 7 {
                assert_eq!(crops.len(), 9, "level {number}");
                assert!(
                    crops.iter().all(|&(_, row)| row == crops[0].1),
                    "level {number}"
                );
            } else {
                assert_eq!(crops.len(), 0, "level {number}");
            }
        }
    }

    /// Tests R17.8: There is a shrine in the center of Dahl Radam, which is level 5
    #[test]
    fn there_is_a_shrine_in_the_center_of_dahl_radam() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let shrines = level.find(Tile::Shrine);
            if number != 5 {
                assert!(shrines.is_empty(), "level {number}");
                continue;
            }
            assert_eq!(shrines.len(), 1);
            let (column, row) = shrines[0];
            let center = level.width() / 2;
            assert!(column.abs_diff(center) <= 10, "{column}");
            // On the ground
            assert!(level.tile(column as i32, row as i32 + 1).is_solid());
        }
        assert_eq!(MobKind::Shrine.size(), Vec2::splat(3.0 * TILE_SIZE));
    }

    /// Tests R17.8.2: The shrine looks as drawn in the book: two pillars of bricks, with between
    /// them an opening that is wide at the top and narrow at the bottom, like a vase, open at
    /// the top
    #[test]
    fn the_shrine_looks_as_in_the_book() {
        let segments = crate::outline::outline_segments(MobKind::Shrine.svg());
        // The left side of the opening, at a height, from -0.5 at the bottom to 0.5 at the top
        let opening_at = |y: f32| {
            segments
                .iter()
                .filter(|segment| (segment.start.y - y) * (segment.end.y - y) <= 0.0)
                .filter(|segment| segment.start.y != segment.end.y)
                .map(|segment| {
                    let fraction = (y - segment.start.y) / (segment.end.y - segment.start.y);
                    segment.start.x + fraction * (segment.end.x - segment.start.x)
                })
                .filter(|&x| x < 0.0 && x > -0.45)
                .fold(f32::MIN, f32::max)
        };
        // Open at the top: no line crosses the middle there
        assert!(!segments.iter().any(|segment| {
            segment.start.y > 0.45
                && segment.end.y > 0.45
                && segment.start.x.min(segment.end.x) < 0.0
                && segment.start.x.max(segment.end.x) > 0.0
        }));
        // Wide high up, narrow at the bottom
        assert!(opening_at(0.1) < opening_at(-0.35));
    }
}
