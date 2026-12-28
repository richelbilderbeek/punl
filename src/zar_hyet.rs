//! The Zar Hyet: a tiny worm, as the roundworm on Earth, a neutral mob
//! that walks the ground in the levels with rain.
//! Most Zar Hyet are found close to the fields of Jirri Basla.
//! Players and enemies walk over it.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/zar_hyet.svg" alt="zar_hyet" width="48">

use crate::app_state::AppState;
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::Body;
use bevy::prelude::*;

/// The size of a Zar Hyet, as in Table 3 (see `Organism`)
pub const ZAR_HYET_SIZE: Vec2 = crate::organisms::Organism::ZarHyet.size();

/// How fast a Zar Hyet crawls, in pixels per second: slowly
pub const ZAR_HYET_SPEED: f32 = 4.0;

/// A Zar Hyet, crawling in a direction: -1.0 is west, 1.0 is east
#[derive(Component, Debug)]
pub struct ZarHyet {
    pub direction: f32,
}

/// Spawn the Zar Hyet of a level, as children of the view of the level,
/// and take their tiles out of the level
pub fn spawn_zar_hyets(
    commands: &mut Commands,
    assets: &crate::assets::GameAssets,
    level: &mut Level,
    parent: Entity,
    state: AppState,
) {
    for (column, row) in level.find(Tile::ZarHyet) {
        // On the bottom of its tile
        let position = crate::physics::tile_center(level, column, row)
            - Vec2::new(0.0, (TILE_SIZE - ZAR_HYET_SIZE.y) / 2.0);
        commands.spawn((
            DespawnOnExit(state),
            ChildOf(parent),
            ZarHyet {
                direction: if column % 2 == 0 { 1.0 } else { -1.0 },
            },
            Body::new(position, ZAR_HYET_SIZE),
            Sprite {
                image: assets.zar_hyet.clone(),
                custom_size: Some(ZAR_HYET_SIZE),
                ..default()
            },
            Transform::from_translation(position.extend(0.9)),
            // It is too small to be shown
            crate::organisms::Organism::ZarHyet.visibility(),
        ));
        level.set_tile(column, row, Tile::Empty);
    }
}

/// A Zar Hyet crawls slowly over the ground. It turns around at a wall, and before an edge:
/// it is too small for physics, so it stays on the surface of the ground
fn crawl(
    time: Res<Time>,
    level: Res<crate::game::CurrentLevel>,
    mut zar_hyets: Query<(&mut Body, &mut ZarHyet)>,
) {
    for (mut body, mut zar_hyet) in &mut zar_hyets {
        let next = body.position.x + zar_hyet.direction * ZAR_HYET_SPEED * time.delta_secs();
        let front = next + zar_hyet.direction * body.size.x / 2.0;
        let bottom = body.position.y - body.size.y / 2.0;
        let ground_ahead = crate::physics::tile_below(&level.0, front, bottom).is_solid();
        let wall_ahead = crate::physics::tile_below(&level.0, front, bottom + 1.0).is_solid();
        if ground_ahead && !wall_ahead {
            body.position.x = next;
        } else {
            zar_hyet.direction = -zar_hyet.direction;
        }
    }
}

pub struct ZarHyetPlugin;

impl Plugin for ZarHyetPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            crawl
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<crate::game::CurrentLevel>),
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

    fn play_with_zar_hyet() -> App {
        let mut level = flat_level();
        level.set_tile(10, 12, Tile::ZarHyet);
        let mut app = test_app();
        let path = temp_level_path("zar_hyet");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    fn zar_hyet(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<ZarHyet>>()
            .single(app.world())
            .unwrap()
    }

    /// Tests R12.23: A Zar Hyet is a neutral mob with the size of a roundworm: 0.01 blocks wide
    /// and 0.001 blocks high (as in Table 3), too small to be shown
    #[test]
    fn a_zar_hyet_has_the_size_of_a_roundworm() {
        let mut app = play_with_zar_hyet();
        assert_eq!(zar_hyet(&mut app).size, ZAR_HYET_SIZE);
        assert_eq!(ZAR_HYET_SIZE, Vec2::new(0.01, 0.001) * TILE_SIZE);
        let mut visibilities = app
            .world_mut()
            .query_filtered::<&Visibility, With<ZarHyet>>();
        assert!(
            visibilities
                .iter(app.world())
                .all(|visibility| *visibility == Visibility::Hidden)
        );
        // It is neutral: it does not harm the player
        let position = zar_hyet(&mut app).position;
        let y = player_body(&mut app).position.y;
        set_player(&mut app, Vec2::new(position.x, y), Vec2::ZERO);
        for _ in 0..50 {
            app.update();
        }
        assert!(!crate::game::tests_support::died(&app));
    }

    /// Tests R12.23.1: Like the roundworm on Earth, a Zar Hyet walks the ground in levels with rain
    #[test]
    fn a_zar_hyet_walks_the_ground_in_levels_with_rain() {
        let mut app = play_with_zar_hyet();
        let start = zar_hyet(&mut app);
        for _ in 0..100 {
            app.update();
        }
        let later = zar_hyet(&mut app);
        assert!((later.position.x - start.position.x).abs() > 1.0);
        // On the ground
        assert_eq!(later.position.y, start.position.y);
        // It turns around at a wall
        let mut level = flat_level();
        level.set_tile(10, 12, Tile::ZarHyet);
        level.set_tile(9, 12, Tile::Ground);
        level.set_tile(11, 12, Tile::Ground);
        let path = temp_level_path("zar_hyet_wall");
        level.save(&path).unwrap();
        let mut app = test_app();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        let start = zar_hyet(&mut app);
        for _ in 0..1000 {
            app.update();
        }
        let later = zar_hyet(&mut app);
        assert!((later.position.x - start.position.x).abs() < TILE_SIZE);
        for number in 1..=LEVEL_COUNT {
            let count = Level::load(level_path(number))
                .unwrap()
                .find(Tile::ZarHyet)
                .len();
            let rain = crate::rain::RAIN_LEVELS.contains(&number);
            assert_eq!(count > 0, rain, "level {number}");
        }
    }

    /// Tests R12.23.2: Most Zar Hyet are found close to the fields of Jirri Basla
    #[test]
    fn most_zar_hyet_are_close_to_the_fields_of_jirri_basla() {
        let (mut close, mut far) = (0, 0);
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let crops = level.find(Tile::JirriBasla);
            for (column, _) in level.find(Tile::ZarHyet) {
                if crops.iter().any(|&(crop, _)| column.abs_diff(crop) <= 5) {
                    close += 1;
                } else {
                    far += 1;
                }
            }
        }
        assert!(close > far, "{close} close, {far} far");
    }

    /// Tests R12.23.3: The player and enemies walk over a Zar Hyet
    #[test]
    fn players_and_enemies_walk_over_a_zar_hyet() {
        let mut app = play_with_zar_hyet();
        let worm = zar_hyet(&mut app);
        let y = player_body(&mut app).position.y;
        set_player(
            &mut app,
            Vec2::new(worm.position.x - 3.0 * TILE_SIZE, y),
            Vec2::ZERO,
        );
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..300 {
            app.update();
            if player_body(&mut app).position.x > worm.position.x + 2.0 * TILE_SIZE {
                break;
            }
        }
        assert!(player_body(&mut app).position.x > worm.position.x + 2.0 * TILE_SIZE);
        assert!(!crate::game::tests_support::died(&app));
        // The worm is still there: nothing collides with it
        assert_eq!(count::<ZarHyet>(&mut app), 1);
    }
}
