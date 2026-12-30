//! The sounds of the enemies and the neutral mobs: every kind makes its own sound, continuously,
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
    let mut names: Vec<&'static str> = vec!["plant_enemy"];
    names.extend(EnemyKind::ALL.iter().map(|kind| kind.name()));
    names
}

/// The names of the neutral mobs that make a sound, each its own sound
#[must_use]
pub fn mob_sound_names() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = crate::mobs::MobKind::ALL
        .iter()
        .map(|kind| kind.tile().name())
        .collect();
    names.extend(["nsana", "zar_hyet"]);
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
        app.add_systems(
            Update,
            (
                start_enemy_sounds,
                set_enemy_sound_volumes,
                apply_enemy_sound_volumes,
            )
                .chain()
                .run_if(in_state(AppState::Playing)),
        );
    }
}

/// Every enemy plays its own sound, over and over again, starting silent
fn start_enemy_sounds(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    enemies: Query<
        (
            Entity,
            Option<&Enemy>,
            Option<&WalkEnemy>,
            Option<&crate::mobs::Mob>,
            Has<crate::nsana::Nsana>,
            Has<crate::zar_hyet::ZarHyet>,
        ),
        (
            Or<(
                With<Enemy>,
                With<WalkEnemy>,
                With<PlantEnemy>,
                With<crate::mobs::Mob>,
                With<crate::nsana::Nsana>,
                With<crate::zar_hyet::ZarHyet>,
            )>,
            Without<MakesSound>,
        ),
    >,
) {
    for (entity, enemy, walker, mob, nsana, zar_hyet) in &enemies {
        // The neutral mobs make their sounds too, in the same way
        let name = match (enemy, walker, mob) {
            (Some(enemy), _, _) => enemy.kind.name(),
            (None, Some(walker), _) => walker.kind.name(),
            (None, None, Some(mob)) => mob.0.tile().name(),
            (None, None, None) if nsana => "nsana",
            (None, None, None) if zar_hyet => "zar_hyet",
            (None, None, None) => "plant_enemy",
        };
        commands.entity(entity).insert(MakesSound);
        commands.spawn((
            ChildOf(entity),
            EnemySound { name, volume: 0.0 },
            AudioPlayer::<AudioSource>::new(asset_server.load(enemy_sound_path(name))),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
        ));
    }
}

/// The sound of an enemy is louder when the enemy is closer to a player
fn set_enemy_sound_volumes(
    players: Query<&Body, With<Player>>,
    enemies: Query<&Body, With<MakesSound>>,
    mut sounds: Query<(&ChildOf, &mut EnemySound)>,
) {
    for (parent, mut sound) in &mut sounds {
        if let Ok(body) = enemies.get(parent.parent()) {
            let distance = players
                .iter()
                .map(|player| player.position.distance(body.position))
                .fold(f32::INFINITY, f32::min);
            sound.volume = enemy_sound_volume(distance);
        }
    }
}

/// The sounds that are playing get their volume, times the sound volume of the game,
/// see `crate::volume`
fn apply_enemy_sound_volumes(
    mut sinks: Query<(&EnemySound, &mut AudioSink)>,
    sound_volume: Option<Res<crate::volume::SoundVolume>>,
) {
    let sound_volume = sound_volume.as_deref().copied().unwrap_or_default().0;
    sinks.iter_mut().for_each(|(sound, mut sink)| {
        sink.set_volume(Volume::Linear(sound.volume * sound_volume));
    });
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

    /// Tests R18.4: every kind of enemy makes its own sound, continuously.
    /// The sound of an enemy is different from the sounds of the other kinds of enemies
    #[test]
    fn every_kind_of_enemy_makes_its_own_sound() {
        let names = enemy_sound_names();
        assert_eq!(names.len(), EnemyKind::ALL.len() + 1);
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
        level.set_tile(9, 12, Tile::AggressiveWalker);
        level.set_tile(12, 13, Tile::PlantEnemy);
        let mut app = play(&level, "enemy_sounds");
        let mut names: Vec<&str> = sounds(&mut app).iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            ["aggressive_walker", "harmless_walker", "plant_enemy"]
        );
        let mut query = app
            .world_mut()
            .query_filtered::<&PlaybackSettings, With<EnemySound>>();
        for settings in query.iter(app.world()) {
            assert!(matches!(settings.mode, bevy::audio::PlaybackMode::Loop));
        }
    }

    /// Tests R18.5: Every kind of neutral mob makes its own soft sound, continuously, in the same
    /// way as an enemy: the Bar Prala, the Jirri Basla, the Ra Nifid, the Ilma Kabosh, the nsana,
    /// the Zar Hyet and the shrine of Dahl Radam
    #[test]
    fn every_kind_of_neutral_mob_makes_its_own_sound() {
        let names = mob_sound_names();
        assert_eq!(
            names,
            [
                "bar_prala",
                "jirri_basla",
                "shrine",
                "ra_nifid",
                "ilma_kabosh",
                "nsana",
                "zar_hyet"
            ]
        );
        // Each has its own sound, different from the others and from the enemies
        let mut all = names.clone();
        all.extend(enemy_sound_names());
        let files: Vec<Vec<u8>> = all
            .iter()
            .map(|name| std::fs::read(format!("assets/{}", enemy_sound_path(name))).unwrap())
            .collect();
        for (i, a) in files.iter().enumerate() {
            for b in &files[i + 1..] {
                assert_ne!(a, b);
            }
        }
        // The neutral mobs play their sounds, over and over again, louder when closer
        let mut level = flat_level();
        level.set_tile(6, 12, Tile::BarPrala);
        level.set_tile(10, 12, Tile::Nsana);
        level.set_tile(14, 12, Tile::ZarHyet);
        let mut app = play(&level, "mob_sounds");
        let mut names: Vec<&str> = sounds(&mut app).iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        assert_eq!(names, ["bar_prala", "nsana", "zar_hyet"]);
        assert!(sounds(&mut app).iter().any(|(_, volume)| *volume > 0.0));
    }

    /// Tests R18.4.1: the sound of an enemy becomes audible when the player is within 10 blocks of it.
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
        level.set_tile(30, 13, Tile::PlantEnemy);
        let mut app = play(&level, "plant_sound");
        let mut query = app.world_mut().query_filtered::<&Body, With<Player>>();
        let height = query.single(app.world()).unwrap().position.y;
        let mut volume_at = |column: f32| {
            set_player(&mut app, Vec2::new(column * TILE_SIZE, height), Vec2::ZERO);
            app.update();
            sounds(&mut app)[0].1
        };
        let far = volume_at(5.0);
        let near = volume_at(24.0);
        let nearer = volume_at(28.0);
        assert!(far.abs() < f32::EPSILON);
        assert!(near > 0.0);
        assert!(nearer > near);
        // A sound that plays gets the volume of its enemy
        let sound = app
            .world_mut()
            .spawn((
                EnemySound {
                    name: "walk_enemy",
                    volume: 0.5,
                },
                AudioSink::new(rodio::Player::new().0),
            ))
            .id();
        app.update();
        let sink = app.world().get::<AudioSink>(sound).unwrap();
        assert!((sink.volume().to_linear() - 0.5).abs() < 0.001);
    }
}
