//! The music of the game: one retro game song,
//! created by `scripts/create_music.py`

use bevy::prelude::*;

/// The path of the song, in the assets folder
pub const MUSIC_PATH: &str = "music/theme.ogg";

/// The path of the song of a level, in the assets folder
pub fn level_music_path(_number: usize) -> String {
    String::new()
}

/// Marks the music
#[derive(Component)]
pub struct Music;

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, start_music);
    }
}

/// Start playing the song when the game starts, over and over again.
/// The music stops when the game quits
fn start_music(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Music,
        AudioPlayer::<AudioSource>::new(asset_server.load(MUSIC_PATH)),
        PlaybackSettings::LOOP,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    #[test]
    fn music_starts_when_the_game_starts() {
        let mut app = test_app();
        assert_eq!(count::<Music>(&mut app), 1);
    }

    #[test]
    fn music_plays_over_and_over() {
        let mut app = test_app();
        let mut query = app
            .world_mut()
            .query_filtered::<&PlaybackSettings, With<Music>>();
        let mode = query.single(app.world()).unwrap().mode;
        assert!(matches!(mode, bevy::audio::PlaybackMode::Loop));
    }

    #[test]
    fn music_file_exists() {
        assert!(std::path::Path::new("assets").join(MUSIC_PATH).exists());
    }

    /// The path of the song that the music plays
    fn music_path(app: &mut App) -> String {
        let mut query = app
            .world_mut()
            .query_filtered::<&AudioPlayer<AudioSource>, With<Music>>();
        let players: Vec<_> = query.iter(app.world()).collect();
        assert_eq!(players.len(), 1);
        players[0].0.path().unwrap().to_string()
    }

    #[test]
    fn every_level_has_its_own_song() {
        let mut app = test_app();
        assert_eq!(music_path(&mut app), MUSIC_PATH);
        app.world_mut().insert_resource(crate::game::LevelNumber(5));
        let path = temp_level_path("music");
        crate::level::Level::new(10, 15).save(&path).unwrap();
        app.insert_resource(crate::game::LevelPath(path));
        go_to(&mut app, crate::app_state::AppState::Playing);
        app.update();
        assert_eq!(music_path(&mut app), level_music_path(5));
        // Back in the menu, the menu song plays
        go_to(&mut app, crate::app_state::AppState::Menu);
        app.update();
        assert_eq!(music_path(&mut app), MUSIC_PATH);
    }

    #[test]
    fn the_songs_of_the_levels_exist_and_differ() {
        let mut songs = std::collections::HashSet::new();
        for number in 1..=crate::level::LEVEL_COUNT {
            let path = std::path::Path::new("assets").join(level_music_path(number));
            songs.insert(std::fs::read(&path).unwrap());
        }
        songs.insert(std::fs::read(std::path::Path::new("assets").join(MUSIC_PATH)).unwrap());
        assert_eq!(songs.len(), crate::level::LEVEL_COUNT + 1);
    }
}
