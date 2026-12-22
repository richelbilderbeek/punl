//! The sounds of the enemies: every kind of enemy makes its own sound, continuously,
//! which is audible when the player is within 10 blocks, and louder when the enemy is closer.
//! The sounds are created by `scripts/create_music.py`

use crate::app_state::AppState;
use crate::enemies::{Enemy, EnemyKind};
use crate::game::{Player, WalkEnemy};
use crate::level::TILE_SIZE;
use crate::physics::Body;
use crate::plant_enemy::PlantEnemy;
use bevy::audio::Volume;
use bevy::prelude::*;

/// The names of the enemies that make a sound, each its own sound
#[must_use]
pub fn enemy_sound_names() -> Vec<&'static str> {
    let mut names = vec!["walk_enemy", "plant_enemy"];
    names.extend(EnemyKind::ALL.iter().map(|kind| kind.name()));
    names
}

/// The path of the sound of an enemy, in the assets folder
#[must_use]
pub fn enemy_sound_path(name: &str) -> String {
    format!("sounds/{name}.ogg")
}

/// An enemy at this distance from the player, or further away, cannot be heard
pub const HEARING_DISTANCE: f32 = 10.0 * TILE_SIZE;

/// How loud the sound of an enemy is, from 0.0 (silent) to 1.0 (loudest),
/// for an enemy at a distance from the player
#[must_use]
pub fn enemy_sound_volume(distance: f32) -> f32 {
    (1.0 - distance / HEARING_DISTANCE).clamp(0.0, 1.0)
}

/// The sound of an enemy, that plays over and over again, with how loud it is now
#[derive(Component)]
pub struct EnemySound {
    pub name: &'static str,
    pub volume: f32,
}

/// Marks an enemy that makes its sound
#[derive(Component)]
pub struct MakesSound;

pub struct EnemySoundsPlugin;

impl Plugin for EnemySoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, ().run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::LevelPath;
    use crate::game::tests_support::{flat_level, set_player};
    use crate::level::{Level, Tile};
    use crate::test_utils::{go_to, temp_level_path, test_app};

    /// Play a level, for a few updates
    fn play(level: &Level, name: &str) -> App {
        let mut app = test_app();
        let path = temp_level_path(name);
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        for _ in 0..3 {
            app.update();
        }
        app
    }

    /// The sounds that play, with how loud these are
    fn sounds(app: &mut App) -> Vec<(&'static str, f32)> {
        app.world_mut()
            .query::<&EnemySound>()
            .iter(app.world())
            .map(|sound| (sound.name, sound.volume))
            .collect()
    }

    /// Tests R12.3: every kind of enemy makes its own sound, continuously.
    /// The sound of an enemy is different from the sounds of the other kinds of enemies
    #[test]
    fn every_kind_of_enemy_makes_its_own_sound() {
        let names = enemy_sound_names();
        assert_eq!(names.len(), EnemyKind::ALL.len() + 2);
        let files: Vec<Vec<u8>> = names
            .iter()
            .map(|name| std::fs::read(format!("assets/{}", enemy_sound_path(name))).unwrap())
            .collect();
        for (i, a) in files.iter().enumerate() {
            for b in &files[i + 1..] {
                assert_ne!(a, b);
            }
        }
        // Every enemy plays its own sound, over and over again
        let mut level = flat_level();
        level.set_tile(6, 12, Tile::WalkEnemy);
        level.set_tile(9, 12, Tile::ShellEnemy);
        level.set_tile(12, 11, Tile::EnemyPipeTopLeft);
        level.set_tile(13, 11, Tile::EnemyPipeTopRight);
        level.set_tile(12, 12, Tile::EnemyPipeLeft);
        level.set_tile(13, 12, Tile::EnemyPipeRight);
        let mut app = play(&level, "enemy_sounds");
        let mut names: Vec<&str> = sounds(&mut app).iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        assert_eq!(names, ["plant_enemy", "shell_enemy", "walk_enemy"]);
        let mut query = app
            .world_mut()
            .query_filtered::<&PlaybackSettings, With<EnemySound>>();
        for settings in query.iter(app.world()) {
            assert_eq!(settings.mode, bevy::audio::PlaybackMode::Loop);
        }
    }

    /// Tests R12.3.1: the sound of an enemy becomes audible when the player is within 10 blocks of it.
    /// The closer the enemy is, the louder its sound
    #[test]
    fn enemies_are_heard_within_10_blocks_and_louder_when_closer() {
        assert!((enemy_sound_volume(0.0) - 1.0).abs() < f32::EPSILON);
        assert!(enemy_sound_volume(9.9 * TILE_SIZE) > 0.0);
        assert!(enemy_sound_volume(10.0 * TILE_SIZE).abs() < f32::EPSILON);
        assert!(enemy_sound_volume(20.0 * TILE_SIZE).abs() < f32::EPSILON);
        assert!(enemy_sound_volume(TILE_SIZE) > enemy_sound_volume(4.0 * TILE_SIZE));
        // A plant enemy, which stays where it is
        let mut level = flat_level();
        level.set_tile(30, 11, Tile::EnemyPipeTopLeft);
        level.set_tile(31, 11, Tile::EnemyPipeTopRight);
        level.set_tile(30, 12, Tile::EnemyPipeLeft);
        level.set_tile(31, 12, Tile::EnemyPipeRight);
        let mut app = play(&level, "plant_sound");
        let ground = 13.0 * TILE_SIZE;
        let mut volume_at = |column: f32| {
            set_player(&mut app, Vec2::new(column * TILE_SIZE, ground), Vec2::ZERO);
            app.update();
            sounds(&mut app)[0].1
        };
        let far = volume_at(5.0);
        let near = volume_at(24.0);
        let nearer = volume_at(28.0);
        assert!(far.abs() < f32::EPSILON);
        assert!(near > 0.0);
        assert!(nearer > near);
    }
}
