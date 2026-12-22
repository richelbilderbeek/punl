//! A level: a grid of tiles, loaded from and saved to a Tiled map.
//!
//! The map of all levels, and the sprites:
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/question.svg" alt="question" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/question.svg" alt="question" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/power_up_block.svg" alt="power_up_block" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/power_up_block.svg" alt="power_up_block" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/extra_life_block.svg" alt="extra_life_block" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/extra_life_block.svg" alt="extra_life_block" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/pipe_top_left.svg" alt="pipe_top_left" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/pipe_top_left.svg" alt="pipe_top_left" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/pipe_top_right.svg" alt="pipe_top_right" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/pipe_top_right.svg" alt="pipe_top_right" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/pipe_left.svg" alt="pipe_left" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/pipe_left.svg" alt="pipe_left" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/pipe_right.svg" alt="pipe_right" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/pipe_right.svg" alt="pipe_right" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/enemy_pipe_top_left.svg" alt="enemy_pipe_top_left" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/enemy_pipe_top_left.svg" alt="enemy_pipe_top_left" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/enemy_pipe_top_right.svg" alt="enemy_pipe_top_right" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/enemy_pipe_top_right.svg" alt="enemy_pipe_top_right" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/enemy_pipe_left.svg" alt="enemy_pipe_left" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/enemy_pipe_left.svg" alt="enemy_pipe_left" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/tiles/enemy_pipe_right.svg" alt="enemy_pipe_right" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/design_tiles/enemy_pipe_right.svg" alt="enemy_pipe_right" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/balloon.svg" alt="balloon" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/level_maps.svg" alt="The maps of all levels" width="100%">

use std::path::Path;

/// The width and height of a tile, in pixels
pub const TILE_SIZE: f32 = 16.0;

/// The kinds of tile a level is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tile {
    Empty,
    Ground,
    Question,
    PipeTopLeft,
    PipeTopRight,
    PipeLeft,
    PipeRight,
    PlayerStart,
    WalkEnemy,
    Finish,
    PowerUpBlock,
    ExtraLifeBlock,
    EnemyPipeTopLeft,
    EnemyPipeTopRight,
    EnemyPipeLeft,
    EnemyPipeRight,
    ShellEnemy,
    BeetleEnemy,
    FlyingShellEnemy,
    SpikeEnemy,
    FishEnemy,
    SquidEnemy,
    BulletEnemy,
    LavaBallEnemy,
    FireBarEnemy,
    HammerEnemy,
    CloudEnemy,
    BossEnemy,
    /// The top half of a balloon, that holds a block in the air
    BalloonTop,
    /// The bottom half of a balloon, with its rope, right above the block it holds
    BalloonBottom,
    /// A cannon block that points to the right: bullets fly out of its right side
    BulletEnemyRight,
    /// A question block that the player triggers by pressing Down on it: its item appears above it
    QuestionUp,
    /// As a power-up block, but triggered by pressing Down on it
    PowerUpBlockUp,
    /// As an extra life block, but triggered by pressing Down on it
    ExtraLifeBlockUp,
}

impl Tile {
    /// All tiles, in the order of their Tiled global tile ID
    pub const ALL: [Tile; 34] = [
        Tile::Empty,
        Tile::Ground,
        Tile::Question,
        Tile::PipeTopLeft,
        Tile::PipeTopRight,
        Tile::PipeLeft,
        Tile::PipeRight,
        Tile::PlayerStart,
        Tile::WalkEnemy,
        Tile::Finish,
        Tile::PowerUpBlock,
        Tile::ExtraLifeBlock,
        Tile::EnemyPipeTopLeft,
        Tile::EnemyPipeTopRight,
        Tile::EnemyPipeLeft,
        Tile::EnemyPipeRight,
        Tile::ShellEnemy,
        Tile::BeetleEnemy,
        Tile::FlyingShellEnemy,
        Tile::SpikeEnemy,
        Tile::FishEnemy,
        Tile::SquidEnemy,
        Tile::BulletEnemy,
        Tile::LavaBallEnemy,
        Tile::FireBarEnemy,
        Tile::HammerEnemy,
        Tile::CloudEnemy,
        Tile::BossEnemy,
        Tile::BalloonTop,
        Tile::BalloonBottom,
        Tile::BulletEnemyRight,
        Tile::QuestionUp,
        Tile::PowerUpBlockUp,
        Tile::ExtraLifeBlockUp,
    ];

    /// The Tiled global tile ID, where 0 means 'no tile'
    #[must_use]
    pub fn gid(self) -> u32 {
        // The tiles are in the same order as in `Tile::ALL`
        self as u32
    }

    /// The tile with the Tiled global tile ID. Unknown IDs give an empty tile.
    #[must_use]
    pub fn from_gid(gid: u32) -> Tile {
        Tile::ALL.get(gid as usize).copied().unwrap_or(Tile::Empty)
    }

    /// The index of the tile in the tileset image, if it has an image
    #[must_use]
    pub fn atlas_index(self) -> Option<usize> {
        match self.gid() {
            0 => None,
            gid => Some(gid as usize - 1),
        }
    }

    /// Can a player or enemy stand on this tile?
    #[must_use]
    pub fn is_solid(self) -> bool {
        matches!(
            self,
            Tile::Ground
                | Tile::Question
                | Tile::PipeTopLeft
                | Tile::PipeTopRight
                | Tile::PipeLeft
                | Tile::PipeRight
                | Tile::Finish
                | Tile::PowerUpBlock
                | Tile::ExtraLifeBlock
                | Tile::EnemyPipeTopLeft
                | Tile::EnemyPipeTopRight
                | Tile::EnemyPipeLeft
                | Tile::EnemyPipeRight
                | Tile::BulletEnemy
                | Tile::BulletEnemyRight
                | Tile::QuestionUp
                | Tile::PowerUpBlockUp
                | Tile::ExtraLifeBlockUp
        )
    }

    /// A human-readable name, as shown in the level editor
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Tile::Empty => "empty",
            Tile::Ground => "ground",
            Tile::Question => "question block",
            Tile::PipeTopLeft => "pipe top left",
            Tile::PipeTopRight => "pipe top right",
            Tile::PipeLeft => "pipe left",
            Tile::PipeRight => "pipe right",
            Tile::PlayerStart => "player start",
            Tile::WalkEnemy => "walk_enemy",
            Tile::Finish => "finish",
            Tile::PowerUpBlock => "power-up block",
            Tile::ExtraLifeBlock => "extra life block",
            Tile::EnemyPipeTopLeft => "pipe with an enemy top left",
            Tile::EnemyPipeTopRight => "pipe with an enemy top right",
            Tile::EnemyPipeLeft => "pipe with an enemy left",
            Tile::EnemyPipeRight => "pipe with an enemy right",
            Tile::ShellEnemy => "shell_enemy",
            Tile::BeetleEnemy => "beetle_enemy",
            Tile::FlyingShellEnemy => "flying_shell_enemy",
            Tile::SpikeEnemy => "spike_enemy",
            Tile::FishEnemy => "fish_enemy",
            Tile::SquidEnemy => "squid_enemy",
            Tile::BulletEnemy => "bullet_enemy",
            Tile::LavaBallEnemy => "lava_ball_enemy",
            Tile::FireBarEnemy => "fire_bar_enemy",
            Tile::HammerEnemy => "hammer_enemy",
            Tile::CloudEnemy => "cloud_enemy",
            Tile::BossEnemy => "boss_enemy",
            Tile::BalloonTop => "balloon top",
            Tile::BalloonBottom => "balloon bottom",
            Tile::BulletEnemyRight => "bullet_enemy_right",
            Tile::QuestionUp => "question_up",
            Tile::PowerUpBlockUp => "power_up_block_up",
            Tile::ExtraLifeBlockUp => "extra_life_block_up",
        }
    }
}

/// A level: a grid of tiles. Row 0 is the top row, as in Tiled.
#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}

impl Level {
    /// Create an empty level
    #[must_use]
    pub fn new(width: usize, height: usize) -> Self {
        Level {
            width,
            height,
            tiles: vec![Tile::Empty; width * height],
        }
    }

    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }

    #[must_use]
    pub fn height(&self) -> usize {
        self.height
    }

    /// The tile at a column and row. Outside of the level, tiles are empty.
    #[must_use]
    pub fn tile(&self, column: i32, row: i32) -> Tile {
        if column < 0 || row < 0 || column as usize >= self.width || row as usize >= self.height {
            return Tile::Empty;
        }
        self.tiles[row as usize * self.width + column as usize]
    }

    /// Set the tile at a column and row. Outside of the level, nothing happens.
    pub fn set_tile(&mut self, column: usize, row: usize, tile: Tile) {
        if column < self.width && row < self.height {
            self.tiles[row * self.width + column] = tile;
        }
    }

    /// The columns and rows of all tiles of a kind, row by row
    #[must_use]
    pub fn find(&self, tile: Tile) -> Vec<(usize, usize)> {
        let mut positions = Vec::new();
        for row in 0..self.height {
            for column in 0..self.width {
                if self.tiles[row * self.width + column] == tile {
                    positions.push((column, row));
                }
            }
        }
        positions
    }

    /// Load a level from a Tiled map file
    ///
    /// # Errors
    ///
    /// When the file cannot be read, or has no tile layer
    pub fn load(path: impl AsRef<Path>) -> Result<Level, String> {
        let map = read_map(&game_path(path.as_ref()))?;
        let layer = map
            .layers()
            .find_map(tiled::Layer::as_tile_layer)
            .ok_or("The Tiled map has no tile layer")?;
        let mut level = Level::new(map.width as usize, map.height as usize);
        for row in 0..level.height {
            for column in 0..level.width {
                if let Some(tile) = layer.get_tile(column as i32, row as i32) {
                    level.set_tile(column, row, Tile::from_gid(tile.id() + 1));
                }
            }
        }
        Ok(level)
    }

    /// The level as a Tiled map, using the tileset image for level design, `tileset_design.svg`
    #[must_use]
    pub fn to_tmx(&self) -> String {
        let tile_count = Tile::ALL.len() - 1;
        let rows: Vec<String> = (0..self.height)
            .map(|row| {
                (0..self.width)
                    .map(|column| self.tile(column as i32, row as i32).gid().to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .collect();
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<map version="1.10" tiledversion="1.11.0" orientation="orthogonal" renderorder="right-down" width="{width}" height="{height}" tilewidth="16" tileheight="16" infinite="0" nextlayerid="2" nextobjectid="1">
 <tileset firstgid="1" name="tileset" tilewidth="16" tileheight="16" tilecount="{tile_count}" columns="{tile_count}">
  <image source="tileset_design.svg" width="{image_width}" height="16"/>
 </tileset>
 <layer id="1" name="level" width="{width}" height="{height}">
  <data encoding="csv">
{data}
</data>
 </layer>
</map>
"#,
            width = self.width,
            height = self.height,
            image_width = tile_count * 16,
            data = rows.join(",\n"),
        )
    }

    /// Save the level as a Tiled map file
    ///
    /// # Errors
    ///
    /// When the file cannot be written
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), String> {
        std::fs::write(path, self.to_tmx()).map_err(|error| error.to_string())
    }
}

/// In a web browser there are no files: the levels are part of the game
#[cfg(target_arch = "wasm32")]
const EMBEDDED_LEVELS: [&str; LEVEL_COUNT] = [
    include_str!("../assets/levels/level_1.tmx"),
    include_str!("../assets/levels/level_2.tmx"),
    include_str!("../assets/levels/level_3.tmx"),
    include_str!("../assets/levels/level_4.tmx"),
    include_str!("../assets/levels/level_5.tmx"),
    include_str!("../assets/levels/level_6.tmx"),
    include_str!("../assets/levels/level_7.tmx"),
    include_str!("../assets/levels/level_8.tmx"),
    include_str!("../assets/levels/level_9.tmx"),
    include_str!("../assets/levels/level_10.tmx"),
    include_str!("../assets/levels/level_11.tmx"),
    include_str!("../assets/levels/level_12.tmx"),
    include_str!("../assets/levels/level_13.tmx"),
    include_str!("../assets/levels/level_14.tmx"),
    include_str!("../assets/levels/level_15.tmx"),
    include_str!("../assets/levels/level_16.tmx"),
];

/// Read a Tiled map from a file
#[cfg(not(target_arch = "wasm32"))]
fn read_map(path: &Path) -> Result<tiled::Map, String> {
    tiled::Loader::new()
        .load_tmx_map(path)
        .map_err(|error| error.to_string())
}

/// Read a Tiled map that is part of the game, in a web browser
#[cfg(target_arch = "wasm32")]
fn read_map(path: &Path) -> Result<tiled::Map, String> {
    let text = (1..=LEVEL_COUNT)
        .find(|&number| Path::new(&level_path(number)) == path)
        .map(|number| EMBEDDED_LEVELS[number - 1])
        .or_else(|| {
            MENU_LEVELS
                .iter()
                .position(|name| Path::new(&menu_level_path(name)) == path)
                .map(|index| EMBEDDED_MENU_LEVELS[index])
        })
        .ok_or(format!("No level at {}", path.display()))?;
    let reader = move |_: &Path| -> std::io::Result<std::io::Cursor<&'static [u8]>> {
        Ok(std::io::Cursor::new(text.as_bytes()))
    };
    tiled::Loader::with_reader(reader)
        .load_tmx_map(path)
        .map_err(|error| error.to_string())
}

/// Where a file of the game is: a relative path is relative to the folder of the game,
/// as Bevy uses for its assets, so that the game works wherever it is started from
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn game_path(path: &Path) -> std::path::PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        bevy::asset::io::file::FileAssetReader::get_base_path().join(path)
    }
}

/// In a web browser, the levels are part of the game, at their own paths
#[cfg(target_arch = "wasm32")]
pub fn game_path(path: &Path) -> std::path::PathBuf {
    path.to_path_buf()
}

/// The number of levels in the game
pub const LEVEL_COUNT: usize = 16;

/// The names of the levels of the menu screens: the main menu, 'About' and 'Controls'
pub const MENU_LEVELS: [&str; 3] = ["menu", "about", "controls"];

/// The path of the Tiled map of the level of a menu screen
#[must_use]
pub fn menu_level_path(name: &str) -> String {
    format!("assets/levels/{name}.tmx")
}

/// The levels of the menu screens, part of the game in a web browser
#[cfg(target_arch = "wasm32")]
const EMBEDDED_MENU_LEVELS: [&str; 3] = [
    include_str!("../assets/levels/menu.tmx"),
    include_str!("../assets/levels/about.tmx"),
    include_str!("../assets/levels/controls.tmx"),
];

/// The path of the Tiled map of a level. The first level is number 1.
#[must_use]
pub fn level_path(number: usize) -> String {
    format!("assets/levels/level_{number}.tmx")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "super_ardean_brothers_{}_{name}",
            std::process::id()
        ))
    }

    /// Tests R5.5: There are no flag and castle sprites: they are not used in this game
    #[test]
    fn there_are_no_flag_and_castle_tiles() {
        let names: Vec<_> = Tile::ALL.iter().map(|tile| tile.name()).collect();
        assert!(
            !names
                .iter()
                .any(|name| name.contains("flag") || name.contains("castle"))
        );
        assert_eq!(Tile::ALL.len(), 34);
    }

    #[test]
    fn empty_tile_has_gid_zero() {
        assert_eq!(Tile::Empty.gid(), 0);
    }

    #[test]
    fn gid_round_trips() {
        for tile in Tile::ALL {
            assert_eq!(Tile::from_gid(tile.gid()), tile);
        }
    }

    #[test]
    fn unknown_gid_gives_empty_tile() {
        assert_eq!(Tile::from_gid(1000), Tile::Empty);
    }

    #[test]
    fn empty_tile_has_no_image() {
        assert_eq!(Tile::Empty.atlas_index(), None);
        assert_eq!(Tile::Ground.atlas_index(), Some(0));
        assert_eq!(Tile::WalkEnemy.atlas_index(), Some(7));
    }

    #[test]
    fn blocks_are_solid_and_decorations_are_not() {
        assert!(Tile::Ground.is_solid());
        assert!(Tile::PipeRight.is_solid());
        assert!(!Tile::Empty.is_solid());
        assert!(!Tile::PlayerStart.is_solid());
        assert!(!Tile::WalkEnemy.is_solid());
    }

    #[test]
    fn every_tile_has_a_unique_name() {
        let names: std::collections::HashSet<_> = Tile::ALL.iter().map(|t| t.name()).collect();
        assert_eq!(names.len(), Tile::ALL.len());
    }

    #[test]
    fn new_level_is_empty() {
        let level = Level::new(3, 2);
        assert_eq!(level.width(), 3);
        assert_eq!(level.height(), 2);
        assert_eq!(level.find(Tile::Empty).len(), 6);
    }

    #[test]
    fn set_tile_changes_tile() {
        let mut level = Level::new(3, 2);
        level.set_tile(2, 1, Tile::Question);
        assert_eq!(level.tile(2, 1), Tile::Question);
        assert_eq!(level.find(Tile::Question), vec![(2, 1)]);
    }

    #[test]
    fn outside_the_level_is_empty_and_cannot_be_set() {
        let mut level = Level::new(3, 2);
        level.set_tile(3, 0, Tile::Question);
        level.set_tile(0, 2, Tile::Question);
        assert_eq!(level.find(Tile::Question), [] as [(usize, usize); 0]);
        assert_eq!(level.tile(-1, 0), Tile::Empty);
        assert_eq!(level.tile(0, -1), Tile::Empty);
        assert_eq!(level.tile(3, 0), Tile::Empty);
        assert_eq!(level.tile(0, 2), Tile::Empty);
    }

    #[test]
    fn level_1_is_170_blocks_long_and_has_10_finish_blocks() {
        let level = Level::load(level_path(1)).unwrap();
        assert_eq!(level.width(), 170 + 10);
        assert_eq!(level.height(), 15);
    }

    #[test]
    fn level_1_has_one_player_start() {
        let level = Level::load(level_path(1)).unwrap();
        assert_eq!(level.find(Tile::PlayerStart).len(), 1);
        assert_ne!(level.find(Tile::WalkEnemy), [] as [(usize, usize); 0]);
        assert_eq!(level.tile(0, 14), Tile::Ground);
    }

    #[test]
    fn loading_a_missing_file_fails() {
        assert!(Level::load("does_not_exist.tmx").is_err());
    }

    #[test]
    fn loading_a_map_without_tile_layer_fails() {
        let path = temp_path("no_tile_layer.tmx");
        let tmx = r#"<?xml version="1.0" encoding="UTF-8"?>
<map version="1.10" orientation="orthogonal" renderorder="right-down" width="2" height="2" tilewidth="16" tileheight="16" infinite="0">
 <objectgroup id="1" name="objects"/>
</map>
"#;
        std::fs::write(&path, tmx).unwrap();
        assert!(Level::load(&path).is_err());
    }

    /// Tests R11.4: The levels are stored in Tiled maps, read with the
    #[test]
    fn saved_level_loads_the_same() {
        let mut level = Level::new(4, 3);
        level.set_tile(0, 2, Tile::Ground);
        level.set_tile(3, 0, Tile::WalkEnemy);
        let path = temp_path("round_trip.tmx");
        level.save(&path).unwrap();
        assert_eq!(Level::load(&path).unwrap(), level);
    }

    #[test]
    fn saving_to_a_missing_folder_fails() {
        let level = Level::new(1, 1);
        assert!(level.save("missing_folder/level.tmx").is_err());
    }
    /// Tests R2.12: The game finds its levels wherever it is started from, as it finds its images
    #[test]
    fn levels_are_found_relative_to_the_game() {
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(
            game_path(Path::new("assets/levels/menu.tmx")),
            base.join("assets/levels/menu.tmx")
        );
        let absolute = base.join("x.tmx");
        assert_eq!(game_path(&absolute), absolute);
    }

    #[test]
    fn level_paths_are_numbered_from_one() {
        assert_eq!(level_path(1), "assets/levels/level_1.tmx");
        assert_eq!(level_path(32), "assets/levels/level_32.tmx");
    }

    /// Tests R11.1: The game has 16 levels. After completing level 1, the game starts level 2, etc.
    #[test]
    fn there_are_16_levels() {
        assert_eq!(LEVEL_COUNT, 16);
        assert!(!std::path::Path::new(&level_path(17)).exists());
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert_eq!(level.height(), 15);
        }
    }

    #[test]
    fn below_the_space_for_the_plant_a_pipe_with_an_enemy_is_an_empty_pipe() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            for (column, row) in level.find(Tile::EnemyPipeTopLeft) {
                let (column, row) = (column as i32, row as i32);
                assert_eq!(level.tile(column, row + 1), Tile::EnemyPipeLeft);
                assert_eq!(level.tile(column + 1, row + 1), Tile::EnemyPipeRight);
                assert_ne!(level.tile(column, row + 2), Tile::EnemyPipeLeft);
                assert_ne!(level.tile(column + 1, row + 2), Tile::EnemyPipeRight);
            }
        }
    }

    #[test]
    fn level_1_ends_with_10_white_finish_blocks() {
        let level = Level::load(level_path(1)).unwrap();
        assert_eq!(level.width(), 180);
        for column in 170..180 {
            assert_eq!(level.tile(column, 13), Tile::Finish);
        }
        assert_ne!(level.tile(169, 13), Tile::Finish);
        assert!(Tile::Finish.is_solid());
        assert!(Tile::PowerUpBlock.is_solid());
        assert!(Tile::ExtraLifeBlock.is_solid());
        for tile in [
            Tile::EnemyPipeTopLeft,
            Tile::EnemyPipeTopRight,
            Tile::EnemyPipeLeft,
            Tile::EnemyPipeRight,
        ] {
            assert!(tile.is_solid());
        }
        assert_eq!(Tile::Finish.name(), "finish");
    }

    /// Can the player stand at this column and row?
    fn can_stand(level: &Level, column: i32, row: i32) -> bool {
        !level.tile(column, row).is_solid() && level.tile(column, row + 1).is_solid()
    }

    /// The places where the player can stand, that the player can reach from the start,
    /// with jumps of at most 4 tiles up, and 3 tiles to the left or right
    /// (or 4 tiles when jumping down)
    fn reachable(level: &Level) -> std::collections::HashSet<(i32, i32)> {
        let (start_column, start_row) = level.find(Tile::PlayerStart)[0];
        let mut row = start_row as i32;
        while !can_stand(level, start_column as i32, row) {
            row += 1;
        }
        let mut reached = std::collections::HashSet::new();
        let mut todo = vec![(start_column as i32, row)];
        while let Some((column, row)) = todo.pop() {
            if !reached.insert((column, row)) {
                continue;
            }
            for to_column in (column - 4)..=(column + 4) {
                for to_row in (row - 4)..=(row + 15) {
                    let up = to_row < row;
                    let across = (to_column - column).abs();
                    if (up && across > 3) || !can_stand(level, to_column, to_row) {
                        continue;
                    }
                    todo.push((to_column, to_row));
                }
            }
        }
        reached
    }

    /// Tests R11.3: Every level ends with a row of 10 white finish blocks at the right,
    #[test]
    fn every_level_ends_with_10_finish_blocks_the_player_can_reach() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert_eq!(level.find(Tile::PlayerStart).len(), 1, "level {number}");
            let width = level.width() as i32;
            let finish = level.find(Tile::Finish);
            let columns: std::collections::HashSet<usize> =
                finish.iter().map(|&(column, _)| column).collect();
            assert_eq!(columns.len(), 10, "level {number}");
            for (column, _) in &finish {
                assert!(*column as i32 >= width - 10, "level {number}");
            }
            let reached = reachable(&level);
            assert!(
                finish
                    .iter()
                    .any(|&(column, row)| reached.contains(&(column as i32, row as i32 - 1))),
                "The finish of level {number} cannot be reached"
            );
        }
    }

    #[test]
    fn level_1_has_no_pipes_with_an_enemy_and_level_2_has() {
        let level_1 = Level::load(level_path(1)).unwrap();
        assert_eq!(
            level_1.find(Tile::EnemyPipeTopLeft),
            [] as [(usize, usize); 0]
        );
        assert_ne!(level_1.find(Tile::PipeTopLeft), [] as [(usize, usize); 0]);
        let level_2 = Level::load(level_path(2)).unwrap();
        assert_ne!(
            level_2.find(Tile::EnemyPipeTopLeft),
            [] as [(usize, usize); 0]
        );
    }

    /// Tests R9.4: There are 10 enemies, based on the enemies of a famous platform game.
    /// There is no `shell_enemy`, `beetle_enemy`, `flying_shell_enemy` or `hammer_enemy`
    #[test]
    fn every_level_has_enemies_and_question_blocks() {
        // The walk_enemy and the plant_enemy are no EnemyKind
        assert_eq!(crate::enemies::EnemyKind::ALL.len() + 2, 10);
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        for name in [
            "shell_enemy",
            "beetle_enemy",
            "flying_shell_enemy",
            "hammer_enemy",
        ] {
            assert!(!tileset.contains(&format!(r#"id="{name}""#)), "{name}");
            assert!(
                !std::path::Path::new(&format!("assets/sprites/{name}.svg")).exists(),
                "{name}"
            );
        }
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert!(!level.find(Tile::WalkEnemy).is_empty(), "level {number}");
            assert!(!level.find(Tile::Question).is_empty(), "level {number}");
        }
        // All enemies are in the levels: a spike_enemy is thrown by a cloud_enemy
        for kind in crate::enemies::EnemyKind::ALL {
            if kind == crate::enemies::EnemyKind::Spike {
                continue;
            }
            assert!(
                (1..=LEVEL_COUNT).any(|number| !Level::load(level_path(number))
                    .unwrap()
                    .find(kind.tile())
                    .is_empty()),
                "{kind:?}"
            );
        }
    }

    /// Tests R11.8: Each level has at least 6 Magic Mushroom power-ups and 1 extra life
    #[test]
    fn every_level_has_enough_power_ups() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert!(level.find(Tile::PowerUpBlock).len() >= 6, "level {number}");
            assert!(
                !level.find(Tile::ExtraLifeBlock).is_empty(),
                "level {number}"
            );
        }
    }

    /// The types of enemies, in the order that the levels introduce these.
    /// A `plant_enemy` is in a pipe with an enemy
    const ENEMY_ORDER: [Tile; 14] = [
        Tile::WalkEnemy,
        Tile::EnemyPipeTopLeft,
        Tile::ShellEnemy,
        Tile::BeetleEnemy,
        Tile::FlyingShellEnemy,
        Tile::SpikeEnemy,
        Tile::FishEnemy,
        Tile::SquidEnemy,
        Tile::BulletEnemy,
        Tile::LavaBallEnemy,
        Tile::FireBarEnemy,
        Tile::HammerEnemy,
        Tile::CloudEnemy,
        Tile::BossEnemy,
    ];

    /// The number of enemies of each type in a level, in the order of `ENEMY_ORDER`
    fn enemy_counts(number: usize) -> Vec<usize> {
        let level = Level::load(level_path(number)).unwrap();
        ENEMY_ORDER
            .iter()
            .map(|tile| {
                // A cannon block points to the left or to the right
                level.find(*tile).len()
                    + if *tile == Tile::BulletEnemy {
                        level.find(Tile::BulletEnemyRight).len()
                    } else {
                        0
                    }
            })
            .collect()
    }

    /// Tests R9.6: Each level introduces one new type of enemy
    #[test]
    fn each_level_introduces_one_new_type_of_enemy() {
        for number in 1..=LEVEL_COUNT {
            let counts = enemy_counts(number);
            for (index, count) in counts.iter().enumerate() {
                if index + 1 > number {
                    assert_eq!(*count, 0, "level {number}, {:?}", ENEMY_ORDER[index]);
                }
            }
            if number <= ENEMY_ORDER.len() {
                assert!(counts[number - 1] > 0, "level {number}");
            }
        }
    }

    /// Tests R9.7: In each level, at least 1 in 3 enemies is of the newly introduced type
    #[test]
    fn at_least_1_in_3_enemies_is_of_the_new_type() {
        for number in 1..=ENEMY_ORDER.len() {
            let counts = enemy_counts(number);
            let total: usize = counts.iter().sum();
            assert!(3 * counts[number - 1] >= total, "level {number}");
        }
    }

    /// The numbers of the city levels, as in `scripts/create_levels.py`
    fn city_levels() -> Vec<usize> {
        std::fs::read_to_string("scripts/create_levels.py")
            .unwrap()
            .lines()
            .filter(|line| line.contains(": (\"city\","))
            .map(|line| line.trim().split(':').next().unwrap().parse().unwrap())
            .collect()
    }

    /// Tests R9.8: In the levels that cannot introduce a new type of enemy anymore,
    /// use random amounts of each enemy that may be in that level
    #[test]
    fn the_last_levels_have_enemies_of_every_type() {
        for number in ENEMY_ORDER.len() + 1..=LEVEL_COUNT {
            let counts = enemy_counts(number);
            for (tile, count) in ENEMY_ORDER.iter().zip(&counts) {
                // Fire bars are only in cities
                if *tile != Tile::FireBarEnemy || city_levels().contains(&number) {
                    assert!(*count > 0, "level {number}, {tile:?}");
                }
            }
            let different: std::collections::HashSet<_> = counts.iter().collect();
            assert!(different.len() > 2, "level {number}");
        }
    }

    /// Tests R9.9: The number of enemies goes up by 5 per level
    #[test]
    fn the_number_of_enemies_goes_up_by_5_per_level() {
        for number in 1..=LEVEL_COUNT {
            let total: usize = enemy_counts(number).iter().sum();
            assert_eq!(total, 20 + 5 * (number - 1), "level {number}");
        }
    }

    /// Tests R7.7: In a level, a balloon is two tiles, `balloon_top` and `balloon_bottom`,
    /// that show the top and bottom half of the balloon. Players and enemies go through balloons
    #[test]
    fn a_balloon_is_two_tiles_that_are_not_solid() {
        assert!(!Tile::BalloonTop.is_solid());
        assert!(!Tile::BalloonBottom.is_solid());
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        assert!(tileset.contains(r#"id="balloon_top""#));
        assert!(tileset.contains(r#"id="balloon_bottom""#));
    }

    /// The blocks of a level that are not connected to the bottom of the level by other blocks
    fn floating_blocks(level: &Level) -> Vec<(i32, i32)> {
        let (width, height) = (level.width() as i32, level.height() as i32);
        let mut connected = std::collections::HashSet::new();
        let mut todo: Vec<(i32, i32)> = (0..width)
            .map(|column| (column, height - 1))
            .filter(|&(column, row)| level.tile(column, row).is_solid())
            .collect();
        while let Some((column, row)) = todo.pop() {
            if !level.tile(column, row).is_solid() || !connected.insert((column, row)) {
                continue;
            }
            todo.extend([
                (column - 1, row),
                (column + 1, row),
                (column, row - 1),
                (column, row + 1),
            ]);
        }
        (0..width)
            .flat_map(|column| (0..height).map(move |row| (column, row)))
            .filter(|&(column, row)| {
                level.tile(column, row).is_solid() && !connected.contains(&(column, row))
            })
            .collect()
    }

    /// Floating blocks hang on a balloon, with 4 empty tiles below them
    fn check_floating_blocks(level: &Level, name: &str) {
        let floating = floating_blocks(level);
        assert!(floating.len() <= 30, "{name}");
        for &(column, row) in &floating {
            let place = format!("{name}, column {column}, row {row}");
            assert_eq!(level.tile(column, row - 1), Tile::BalloonBottom, "{place}");
            assert_eq!(level.tile(column, row - 2), Tile::BalloonTop, "{place}");
            // No walkable tile in the 4 rows below it, also not up to two columns to its side
            for side in column - 2..=column + 2 {
                for below in row + 1..=row + 4 {
                    assert!(!level.tile(side, below).is_solid(), "{place}, {side}");
                }
            }
            assert!(level.tile(column, row + 5).is_solid(), "{place}");
            // There is never a floating block above a floating block
            assert!(
                !floating
                    .iter()
                    .any(|&(other, above)| other == column && above < row),
                "{place}"
            );
        }
    }

    /// Tests R11.7: Levels never have free-floating ceilings. Instead, there will only be blocks
    /// floating on a balloon at a height that the player can pounce into it by jumping,
    /// but cannot jump on top of
    #[test]
    fn floating_blocks_hang_on_a_balloon_4_tiles_above_the_ground() {
        let level = Level::load(level_path(1)).unwrap();
        assert_ne!(floating_blocks(&level), [] as [(i32, i32); 0]);
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            check_floating_blocks(&level, &format!("level {number}"));
        }
        // A jump is high enough to bump a block 4 tiles above the ground with the head,
        // but not to land on it
        let jump_height = crate::physics::JUMP_SPEED.powi(2) / (-2.0 * crate::physics::GRAVITY);
        assert!(jump_height + TILE_SIZE >= 4.0 * TILE_SIZE);
        assert!(jump_height < 5.0 * TILE_SIZE);
    }

    /// Tests R9.21.2: there are two kinds of cannon blocks: one that points to the left,
    /// the tile `bullet_enemy`, and one that points to the right, the tile `bullet_enemy_right`.
    /// A cannon block is a solid block, that looks like a cannon
    #[test]
    fn there_are_cannon_blocks_pointing_left_and_right() {
        assert!(Tile::BulletEnemy.is_solid());
        assert!(Tile::BulletEnemyRight.is_solid());
        assert_eq!(Tile::BulletEnemy.name(), "bullet_enemy");
        assert_eq!(Tile::BulletEnemyRight.name(), "bullet_enemy_right");
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        assert!(tileset.contains(r#"id="bullet_enemy_right""#));
        // Both kinds are used in the levels
        let used = |tile: Tile| {
            (1..=LEVEL_COUNT).any(|number| {
                !Level::load(level_path(number))
                    .unwrap()
                    .find(tile)
                    .is_empty()
            })
        };
        assert!(used(Tile::BulletEnemy));
        assert!(used(Tile::BulletEnemyRight));
    }

    /// Tests R9.23.1: the flying block of a `fire_bar_enemy` has a balloon, as other floating blocks do
    #[test]
    fn the_block_of_a_fire_bar_has_a_balloon() {
        let mut found = 0;
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            for (column, row) in level.find(Tile::FireBarEnemy) {
                let (column, row) = (column as i32, row as i32);
                assert_eq!(
                    level.tile(column, row - 1),
                    Tile::BalloonBottom,
                    "level {number}"
                );
                assert_eq!(
                    level.tile(column, row - 2),
                    Tile::BalloonTop,
                    "level {number}"
                );
                found += 1;
            }
        }
        assert!(found > 0);
    }

    /// Tests R9.23.3: the `fire_bar_enemy` is only present in cities
    #[test]
    fn fire_bars_are_only_in_cities() {
        assert!(city_levels().contains(&11));
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            if !city_levels().contains(&number) {
                assert!(level.find(Tile::FireBarEnemy).is_empty(), "level {number}");
            }
        }
    }

    /// Tests R7.2.7: a question block of the second kind only shows a line at its top:
    /// the rest of it is in the ground, hidden from the 2D view.
    /// It always has a regular ground block at its left and at its right
    #[test]
    fn a_question_block_up_shows_its_top_only_between_ground_blocks() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        for name in ["question_up", "power_up_block_up", "extra_life_block_up"] {
            let group = tileset
                .lines()
                .find(|line| line.contains(&format!(r#"id="{name}""#)))
                .unwrap();
            assert!(!group.contains(r#"class="vertical""#), "{group}");
            // Every point of the line is at the top of the block
            let path = group
                .split(r#" d=""#)
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            let numbers: Vec<f32> = path
                .split(|c: char| c.is_ascii_alphabetic() || c.is_whitespace())
                .filter(|part| !part.is_empty())
                .map(|part| part.parse().unwrap())
                .collect();
            for y in numbers.iter().skip(1).step_by(2) {
                assert!(*y <= 2.0, "{name}: {path}");
            }
        }
        let levels = (1..=LEVEL_COUNT)
            .map(level_path)
            .chain(MENU_LEVELS.iter().map(|name| menu_level_path(name)));
        for path in levels {
            let level = Level::load(&path).unwrap();
            for tile in [
                Tile::QuestionUp,
                Tile::PowerUpBlockUp,
                Tile::ExtraLifeBlockUp,
            ] {
                for (column, row) in level.find(tile) {
                    let (column, row) = (column as i32, row as i32);
                    assert_eq!(level.tile(column - 1, row), Tile::Ground, "{path}");
                    assert_eq!(level.tile(column + 1, row), Tile::Ground, "{path}");
                }
            }
        }
        // The ground around it shows no lines at its sides
        let mut level = Level::new(5, 3);
        for column in 0..5 {
            level.set_tile(column, 1, Tile::Ground);
            level.set_tile(column, 2, Tile::Ground);
        }
        level.set_tile(2, 1, Tile::QuestionUp);
        let edges = |column: i32, row: i32| crate::assets::ground_edges(&level, column, row);
        assert!(!edges(1, 1).right);
        assert!(!edges(3, 1).left);
        assert!(!edges(2, 2).top);
    }

    /// Tests R7.2.6: every level has question blocks of the second kind, in its ground
    #[test]
    fn every_level_has_question_blocks_up_in_its_ground() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            check_question_blocks_up(&level, &format!("level {number}"));
        }
    }

    /// The level has question blocks of the second kind, in its ground
    fn check_question_blocks_up(level: &Level, name: &str) {
        {
            let blocks: Vec<(usize, usize)> = [
                Tile::QuestionUp,
                Tile::PowerUpBlockUp,
                Tile::ExtraLifeBlockUp,
            ]
            .iter()
            .flat_map(|tile| level.find(*tile))
            .collect();
            assert_ne!(blocks, [] as [(usize, usize); 0], "{name}");
            for (column, row) in blocks {
                let (column, row) = (column as i32, row as i32);
                // In the ground: ground below it, and nothing above it to stand in the way
                assert!(level.tile(column, row + 1).is_solid(), "{name}");
                assert!(!level.tile(column, row - 1).is_solid(), "{name}");
            }
        }
    }

    /// Tests R7.8.1: The horizontal lines of the ground are white, its vertical lines are grey
    #[test]
    fn horizontal_ground_lines_are_white_and_vertical_ones_grey() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let mut horizontal = 0;
        let mut vertical = 0;
        for line in tileset
            .lines()
            .filter(|line| line.contains("ground_edges_"))
        {
            for path in line.split("<path").skip(1) {
                if path.contains(r#"class="horizontal""#) {
                    assert!(path.contains(r##"stroke="#ffffff""##), "{line}");
                    horizontal += 1;
                }
                if path.contains(r#"class="vertical""#) {
                    assert!(path.contains(r##"stroke="#808080""##), "{line}");
                    vertical += 1;
                }
            }
        }
        assert_eq!(horizontal, 12);
        assert_eq!(vertical, 12);
    }

    /// Tests R7.9: There are no brick blocks and no hard blocks: ground blocks are used instead
    #[test]
    fn there_are_no_brick_blocks_and_no_hard_blocks() {
        assert!(
            !Tile::ALL
                .iter()
                .any(|tile| matches!(tile.name(), "brick" | "hard block" | "hard_block"))
        );
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        assert!(!tileset.contains(r#"id="brick""#));
        assert!(!tileset.contains(r#"id="hard_block""#));
    }

    /// Tests R11.12: The left side of a gap is never higher than its right side
    #[test]
    fn the_left_side_of_a_gap_is_never_higher_than_its_right_side() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let gaps = check_gaps(&level, &format!("level {number}"));
            assert!(gaps > 0 || number > 1, "level {number}");
        }
    }

    /// The left side of every gap is not higher than its right side.
    /// Returns the number of gaps
    fn check_gaps(level: &Level, name: &str) -> usize {
        {
            let height = level.height() as i32;
            let floating = floating_blocks(level);
            // The highest row with a block in a column, if any, apart from floating blocks
            let top = |column: i32| {
                (0..height).find(|&row| {
                    level.tile(column, row).is_solid() && !floating.contains(&(column, row))
                })
            };
            let mut gaps = 0;
            for column in 1..level.width() as i32 - 1 {
                if top(column).is_some() || top(column - 1).is_none() {
                    continue;
                }
                // The start of a gap: find its end
                let mut end = column;
                while top(end).is_none() {
                    end += 1;
                }
                gaps += 1;
                // A larger row is lower
                assert!(
                    top(column - 1).unwrap() >= top(end).unwrap(),
                    "{name}, gap from column {column} to {end}"
                );
            }
            gaps
        }
    }

    /// Tests R11.13: The levels used as menu backgrounds follow the same principles
    /// of level design as the other levels
    #[test]
    fn menu_levels_follow_the_principles_of_level_design() {
        for name in MENU_LEVELS {
            let level = Level::load(menu_level_path(name)).unwrap();
            check_floating_blocks(&level, name);
            check_question_blocks_up(&level, name);
            check_gaps(&level, name);
            // Floating blocks on balloons, as in the other levels
            assert_ne!(floating_blocks(&level), [] as [(i32, i32); 0], "{name}");
        }
    }

    /// Tests R11.9: A level never has more than 30 floating blocks
    #[test]
    fn a_level_has_at_most_30_floating_blocks() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert!(floating_blocks(&level).len() <= 30, "level {number}");
        }
    }

    /// Tests R11.10: Floating blocks may touch each other horizontally
    #[test]
    fn floating_blocks_may_touch_each_other_horizontally() {
        let level = Level::load(level_path(1)).unwrap();
        let floating = floating_blocks(&level);
        assert!(
            floating
                .iter()
                .any(|&(column, row)| floating.contains(&(column + 1, row)))
        );
    }

    /// Tests R11.11: There is never a floating block above a floating block
    #[test]
    fn there_is_never_a_floating_block_above_a_floating_block() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let floating = floating_blocks(&level);
            for &(column, row) in &floating {
                assert!(
                    !floating
                        .iter()
                        .any(|&(other, above)| other == column && above < row),
                    "level {number}, column {column}"
                );
            }
        }
    }

    /// Tests R11.6: Levels are edited with the [Tiled map editor](https://www.mapeditor.org/);
    #[test]
    fn saved_levels_use_the_tileset_for_level_design() {
        assert!(
            Level::new(2, 2)
                .to_tmx()
                .contains(r#"source="tileset_design.svg""#)
        );
        for number in 1..=LEVEL_COUNT {
            let text = std::fs::read_to_string(level_path(number)).unwrap();
            assert!(
                text.contains(r#"source="tileset_design.svg""#),
                "level {number}"
            );
        }
        for name in MENU_LEVELS {
            let text = std::fs::read_to_string(menu_level_path(name)).unwrap();
            assert!(text.contains(r#"source="tileset_design.svg""#), "{name}");
        }
    }

    /// Tests R7.2: A question block, when bumped from below, does one of four things.
    /// Level 1 has blocks that do each of these
    #[test]
    fn level_1_has_blocks_that_do_each_of_the_four_things() {
        let level = Level::load(level_path(1)).unwrap();
        for tile in [Tile::Question, Tile::PowerUpBlock, Tile::ExtraLifeBlock] {
            assert_ne!(level.find(tile), [] as [(usize, usize); 0], "{tile:?}");
        }
    }
}
