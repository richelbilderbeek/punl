//! The sounds of the enemies: every kind of enemy makes its own sound,
//! which is louder when the enemy is closer to the player.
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

/// An enemy further away from the player than this cannot be heard
pub const HEARING_DISTANCE: f32 = 16.0 * TILE_SIZE;

/// The time between two sounds of an enemy, in seconds
pub const SOUND_SECONDS: f32 = 3.0;

/// How loud the sound of an enemy is, from 0.0 (silent) to 1.0 (loudest),
/// for an enemy at a distance from the player
#[must_use]
pub fn enemy_sound_volume(distance: f32) -> f32 {
    (1.0 - distance / HEARING_DISTANCE).clamp(0.0, 1.0)
}

/// Marks the sound of an enemy, with how loud it is
#[derive(Component)]
pub struct EnemySound {
    pub name: &'static str,
    pub volume: f32,
}

/// The time until an enemy makes its next sound, in seconds
#[derive(Component)]
pub struct SoundTimer(pub f32);

pub struct EnemySoundsPlugin;

impl Plugin for EnemySoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            make_enemy_sounds.run_if(in_state(AppState::Playing)),
        );
    }
}

/// Every few seconds, every enemy near a player makes its own sound:
/// the closer to a player, the louder
fn make_enemy_sounds(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    players: Query<&Body, With<Player>>,
    mut enemies: Query<
        (
            Entity,
            &Body,
            Option<&Enemy>,
            Has<PlantEnemy>,
            Option<&mut SoundTimer>,
        ),
        Or<(With<Enemy>, With<WalkEnemy>, With<PlantEnemy>)>,
    >,
) {
    for (entity, body, enemy, is_plant, timer) in &mut enemies {
        let Some(mut timer) = timer else {
            // Enemies do not all make their sound at the same time
            let first = (entity.index_u32() % 30) as f32 / 10.0;
            commands.entity(entity).try_insert(SoundTimer(first));
            continue;
        };
        timer.0 -= time.delta_secs();
        if timer.0 > 0.0 {
            continue;
        }
        timer.0 += SOUND_SECONDS;
        let distance = players
            .iter()
            .map(|player| player.position.distance(body.position))
            .fold(f32::INFINITY, f32::min);
        let volume = enemy_sound_volume(distance);
        if volume <= 0.0 {
            continue;
        }
        let name = match (enemy, is_plant) {
            (Some(enemy), _) => enemy.kind.name(),
            (None, true) => "plant_enemy",
            (None, false) => "walk_enemy",
        };
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            EnemySound { name, volume },
            AudioPlayer::<AudioSource>::new(asset_server.load(enemy_sound_path(name))),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::LevelPath;
    use crate::game::tests_support::flat_level;
    use crate::level::Tile;
    use crate::test_utils::{go_to, temp_level_path, test_app};

    /// The sounds made while playing a level, after some seconds
    fn sounds_made(level: &crate::level::Level, name: &str, seconds: f32) -> Vec<(String, f32)> {
        let mut app = test_app();
        let path = temp_level_path(name);
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let mut sounds = Vec::new();
        for _ in 0..((seconds / 0.02) as usize) {
            app.update();
            let mut query = app.world_mut().query::<&EnemySound>();
            for sound in query.iter(app.world()) {
                let made = (sound.name.to_string(), sound.volume);
                if !sounds.contains(&made) {
                    sounds.push(made);
                }
            }
        }
        sounds
    }

    /// Tests R12.3: every kind of enemy makes its own sound, different from the sounds of the other enemies
    #[test]
    fn every_kind_of_enemy_makes_its_own_sound() {
        let names = enemy_sound_names();
        assert_eq!(names.len(), EnemyKind::ALL.len() + 2);
        let sounds: Vec<Vec<u8>> = names
            .iter()
            .map(|name| std::fs::read(format!("assets/{}", enemy_sound_path(name))).unwrap())
            .collect();
        for (i, a) in sounds.iter().enumerate() {
            for b in &sounds[i + 1..] {
                assert_ne!(a, b);
            }
        }
        // An enemy near the player makes its sound
        let mut level = flat_level();
        level.set_tile(6, 12, Tile::WalkEnemy);
        let sounds = sounds_made(&level, "walk_enemy_sound", SOUND_SECONDS + 3.5);
        assert!(sounds.iter().any(|(name, _)| name == "walk_enemy"));
        let mut level = flat_level();
        level.set_tile(6, 12, Tile::ShellEnemy);
        let sounds = sounds_made(&level, "shell_enemy_sound", SOUND_SECONDS + 3.5);
        assert!(sounds.iter().any(|(name, _)| name == "shell_enemy"));
        let mut level = flat_level();
        level.set_tile(6, 11, Tile::EnemyPipeTopLeft);
        level.set_tile(7, 11, Tile::EnemyPipeTopRight);
        level.set_tile(6, 12, Tile::EnemyPipeLeft);
        level.set_tile(7, 12, Tile::EnemyPipeRight);
        let sounds = sounds_made(&level, "plant_enemy_sound", SOUND_SECONDS + 3.5);
        assert!(sounds.iter().any(|(name, _)| name == "plant_enemy"));
    }

    /// Tests R12.3.1: the closer an enemy is to the player, the louder its sound
    #[test]
    fn closer_enemies_are_louder() {
        assert!((enemy_sound_volume(0.0) - 1.0).abs() < f32::EPSILON);
        assert!(enemy_sound_volume(TILE_SIZE) > enemy_sound_volume(4.0 * TILE_SIZE));
        assert!(enemy_sound_volume(HEARING_DISTANCE).abs() < f32::EPSILON);
        assert!(enemy_sound_volume(2.0 * HEARING_DISTANCE).abs() < f32::EPSILON);
        // A plant enemy far away from the player cannot be heard
        let mut level = flat_level();
        level.set_tile(36, 11, Tile::EnemyPipeTopLeft);
        level.set_tile(37, 11, Tile::EnemyPipeTopRight);
        level.set_tile(36, 12, Tile::EnemyPipeLeft);
        level.set_tile(37, 12, Tile::EnemyPipeRight);
        let far = sounds_made(&level, "far_enemy_sound", SOUND_SECONDS + 3.5);
        assert_eq!(far, []);
    }
}
