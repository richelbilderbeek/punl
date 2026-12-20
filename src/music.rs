//! The music of the game: one retro game song,
//! created by `scripts/create_music.py`

use bevy::prelude::*;

/// The path of the song, in the assets folder
pub const MUSIC_PATH: &str = "music/theme.ogg";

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
}
