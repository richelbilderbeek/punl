//! Waves on water, that show the wind.
//!
//! Water is flat, see R10.4.1, but the wind makes waves on it: in a westerly the waves move
//! toward the right, in an easterly toward the left, and the stronger the wind,
//! the bigger and faster the waves. Without wind, the water is calm and has no waves.
//! A wave is a light blue arc, in `assets/sprites/wave.svg`

use crate::app_state::AppState;
use crate::game::{CurrentLevel, LevelNumber, RegularView};
use crate::level::{Level, TILE_SIZE, Tile};
use bevy::prelude::*;

/// How high a wave is in the strongest wind, in pixels
pub const HIGHEST_WAVE: f32 = 0.25 * TILE_SIZE;

/// How wide a wave is, in pixels
pub const WAVE_WIDTH: f32 = 0.5 * TILE_SIZE;

/// How many times faster than the wind a wave moves
pub const WAVE_SPEED_PER_WIND: f32 = 1.0;

/// How high the waves are in a wind, in pixels: zero without wind
#[must_use]
pub fn wave_height(wind: f32) -> f32 {
    (wind.abs() / crate::wind::WIND_SPEED).min(1.0) * HIGHEST_WAVE
}

/// How fast the waves move in a wind, in pixels per second:
/// positive (to the right, eastwards) in a westerly, negative in an easterly
#[must_use]
pub fn wave_velocity(wind: f32) -> f32 {
    wind * WAVE_SPEED_PER_WIND
}

/// A wave on the water of a tile
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Wave {
    /// The left side of the water tile, in pixels
    pub left: f32,
    /// How far the wave is from the left side of its tile, from 0.0 up to `TILE_SIZE`
    pub offset: f32,
    /// How fast the wave moves, in pixels per second
    pub velocity: f32,
    /// How high the wave is, in pixels
    pub height: f32,
}

/// The regular view of a level of which the waves are there
#[derive(Component)]
pub struct HasWaves;

/// The waves on the water
pub struct WavesPlugin;

impl Plugin for WavesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (spawn_waves, move_waves)
                .chain()
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<CurrentLevel>),
        );
    }
}

/// The places at the top of the water: the centers of the tops of the water tiles
/// that have no water above them
#[must_use]
pub fn water_tops(level: &Level) -> Vec<Vec2> {
    level
        .find(Tile::Water)
        .into_iter()
        .filter(|&(column, row)| {
            row == 0 || level.tile(column as i32, row as i32 - 1) != Tile::Water
        })
        .map(|(column, row)| {
            crate::physics::tile_center(level, column, row) + Vec2::new(0.0, TILE_SIZE / 2.0)
        })
        .collect()
}

/// Where a wave is shown
fn wave_transform(wave: &Wave, top: f32) -> Transform {
    Transform::from_xyz(wave.left + wave.offset, top + wave.height / 2.0, 5.0)
}

/// In a level with wind, put a wave on the top of each water tile
fn spawn_waves(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    number: Res<LevelNumber>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    views: Query<Entity, (With<RegularView>, Without<HasWaves>)>,
    assets: Res<crate::assets::GameAssets>,
) {
    let wind = crate::wind::wind_of(number.0, tutorial.is_some());
    for view in &views {
        commands.entity(view).try_insert(HasWaves);
        let height = wave_height(wind);
        if height <= 0.0 {
            continue;
        }
        for (index, top) in water_tops(&level.0).into_iter().enumerate() {
            // Not all waves at the same place in their tile
            let wave = Wave {
                left: top.x - TILE_SIZE / 2.0,
                offset: (index as f32 * 0.618_034).fract() * TILE_SIZE,
                velocity: wave_velocity(wind),
                height,
            };
            commands.spawn((
                DespawnOnExit(AppState::Playing),
                ChildOf(view),
                wave,
                Sprite {
                    image: assets.wave.clone(),
                    custom_size: Some(Vec2::new(WAVE_WIDTH, height)),
                    ..default()
                },
                wave_transform(&wave, top.y),
            ));
        }
    }
}

/// Waves move along with the wind, and come back at the other side of their tile
fn move_waves(time: Res<Time>, mut waves: Query<(&mut Wave, &mut Transform)>) {
    for (mut wave, mut transform) in &mut waves {
        wave.offset = (wave.offset + wave.velocity * time.delta_secs()).rem_euclid(TILE_SIZE);
        transform.translation.x = wave.left + wave.offset;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::LevelPath;
    use crate::game::tests_support::flat_level;
    use crate::test_utils::*;

    /// The waves in a level with water, after it has started
    fn waves_in(level_number: usize) -> (App, Vec<Wave>) {
        let mut app = test_app();
        let mut level = flat_level();
        for column in 20..24 {
            level.set_tile(column, 13, Tile::Water);
        }
        let path = temp_level_path(&format!("waves_{level_number}"));
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path))
            .insert_resource(LevelNumber(level_number));
        go_to(&mut app, AppState::Playing);
        app.update();
        app.update();
        let waves = waves_of(&mut app);
        (app, waves)
    }

    /// The waves of a running app
    fn waves_of(app: &mut App) -> Vec<Wave> {
        let mut query = app.world_mut().query::<&Wave>();
        query.iter(app.world()).copied().collect()
    }

    /// Tests R17.7.23: Water indicates the direction and speed of the wind, by displaying waves
    /// of matching sizes and direction: in a westerly the waves move toward the right, in an
    /// easterly toward the left, and the stronger the wind, the bigger and faster the waves.
    /// Without wind, the water is calm
    #[test]
    fn water_shows_the_wind_by_its_waves() {
        let strong = crate::wind::WIND_SPEED;
        let mild = crate::wind::MILD_WIND_SPEED;
        // In a westerly, to the right; in an easterly, to the left
        assert!(wave_velocity(strong) > 0.0);
        assert!(wave_velocity(-strong) < 0.0);
        // The stronger the wind, the bigger and faster the waves
        assert!(wave_height(strong) > wave_height(mild));
        assert!(wave_velocity(strong) > wave_velocity(mild));
        // Without wind, the water is calm
        assert!(wave_height(0.0).abs() < f32::EPSILON);
        assert!(wave_velocity(0.0).abs() < f32::EPSILON);

        // In level 6, a strong westerly: big waves on each water tile, that move to the right
        let (mut app, strong_waves) = waves_in(6);
        assert_eq!(strong_waves.len(), 4);
        assert!(strong_waves.iter().all(|wave| wave.velocity > 0.0));
        let before: Vec<f32> = strong_waves.iter().map(|wave| wave.offset).collect();
        app.update();
        let after = waves_of(&mut app);
        assert!(
            before
                .iter()
                .zip(&after)
                .any(|(before, after)| after.offset != *before)
        );
        // In level 1, a mild easterly: smaller waves, that move to the left
        let (_, mild_waves) = waves_in(1);
        assert_eq!(mild_waves.len(), 4);
        assert!(mild_waves.iter().all(|wave| wave.velocity < 0.0));
        assert!(mild_waves[0].height < strong_waves[0].height);
        // In level 9, after sunset, there is no wind: no waves
        let (_, calm) = waves_in(9);
        assert_eq!(calm.len(), 0);
    }

    #[test]
    fn waves_are_only_seen_in_the_2d_view() {
        assert!(!crate::game::has_a_2d_view_version("sprites/wave.svg"));
    }

    #[test]
    fn the_top_of_deep_water_has_one_wave_per_column() {
        let mut level = flat_level();
        level.set_tile(20, 13, Tile::Water);
        level.set_tile(20, 14, Tile::Water);
        level.set_tile(21, 0, Tile::Water);
        assert_eq!(water_tops(&level).len(), 2);
    }

    #[test]
    fn a_wave_comes_back_at_the_other_side_of_its_tile() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Update, move_waves);
        let wave = Wave {
            left: 0.0,
            offset: 0.1,
            velocity: -1000.0,
            height: 1.0,
        };
        let entity = app.world_mut().spawn((wave, Transform::default())).id();
        app.update();
        app.update();
        let offset = app.world().get::<Wave>(entity).unwrap().offset;
        assert!((0.0..TILE_SIZE).contains(&offset));
    }
}
