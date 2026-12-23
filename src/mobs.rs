//! Neutral mobs that are stationary: the Bar Prala, a mushroom, and the Jirri Basla, a crop.
//! Players and enemies bounce off these.
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/bar_prala.svg" alt="bar_prala" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/jirri_basla.svg" alt="jirri_basla" width="96">

use bevy::prelude::*;

/// The kinds of stationary neutral mobs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobKind {
    /// A mushroom, found far away from the cities
    BarPrala,
    /// A crop, grown near the cities
    JirriBasla,
}

/// A stationary neutral mob
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Mob(pub MobKind);

/// Players and enemies bounce off the stationary neutral mobs
pub struct MobsPlugin;

impl Plugin for MobsPlugin {
    fn build(&self, _app: &mut App) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::LevelPath;
    use crate::game::tests_support::{flat_level, player_body, set_player};
    use crate::level::{LEVEL_COUNT, Level, TILE_SIZE, Tile, level_path};
    use crate::physics::Body;
    use crate::test_utils::*;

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

    /// Tests R11.19: a Bar Prala is a mushroom: a neutral mob that is stationary.
    /// Players and enemies bounce off it
    #[test]
    fn players_and_enemies_bounce_off_a_bar_prala() {
        bounce_off(Tile::BarPrala);
        let mut app = play_with(Tile::BarPrala);
        assert_eq!(mob(&mut app).size, Vec2::splat(TILE_SIZE));
    }

    /// The number of a tile in a level
    fn count_in(number: usize, tile: Tile) -> usize {
        Level::load(level_path(number)).unwrap().find(tile).len()
    }

    /// Tests R11.19.1: a Bar Prala is only found far away from the cities:
    /// level 5, the middle level, has 3 of these, the other levels have none
    #[test]
    fn bar_prala_are_only_in_level_5() {
        for number in 1..=LEVEL_COUNT {
            let expected = if number == 5 { 3 } else { 0 };
            assert_eq!(count_in(number, Tile::BarPrala), expected, "level {number}");
        }
    }

    /// Tests R11.20: a Jirri Basla is a crop: a neutral mob that is stationary, three blocks wide.
    /// Players and enemies bounce off it
    #[test]
    fn players_and_enemies_bounce_off_a_jirri_basla() {
        bounce_off(Tile::JirriBasla);
        let mut app = play_with(Tile::JirriBasla);
        assert_eq!(mob(&mut app).size, Vec2::new(3.0 * TILE_SIZE, TILE_SIZE));
    }

    /// Tests R11.20.1: Jirri Basla grow in the levels adjacent to the cities, levels 3 and 7,
    /// in a crop field of 9 that are all on the same height. The other levels have none
    #[test]
    fn jirri_basla_grow_in_a_field_in_levels_3_and_7() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let crops = level.find(Tile::JirriBasla);
            if number == 3 || number == 7 {
                assert_eq!(crops.len(), 9, "level {number}");
                assert!(crops.iter().all(|&(_, row)| row == crops[0].1), "level {number}");
            } else {
                assert_eq!(crops.len(), 0, "level {number}");
            }
        }
    }
}
