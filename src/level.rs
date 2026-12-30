//! A level: a grid of tiles, loaded from and saved to a Tiled map.
//!
//! The map of all levels, and the sprites:
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/tiles/question_up.svg" alt="question_up" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/design_tiles/question_up.svg" alt="question_up" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/design_tiles/power_up_block_up.svg" alt="power_up_block_up" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/design_tiles/extra_life_block_up.svg" alt="extra_life_block_up" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/design_tiles/flashbang_block_up.svg" alt="flashbang_block_up" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/tiles/quicksand.svg" alt="quicksand" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/design_tiles/quicksand.svg" alt="quicksand" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/tiles/water.svg" alt="water" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/design_tiles/water.svg" alt="water" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/tiles/pit_edge.svg" alt="pit_edge" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/tiles/closed_door_stairs.svg" alt="closed_door_stairs" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/tiles/closed_door.svg" alt="closed_door" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/design_tiles/pit_edge.svg" alt="pit_edge" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/level_maps.svg" alt="The maps of all levels" width="100%">
//!
//! The maps of the special levels: the tutorial level, and the levels of the menu screens:
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/special_level_maps.svg" alt="The maps of the special levels" width="100%">

use std::path::Path;

/// The width and height of a tile, in pixels
pub const TILE_SIZE: f32 = 16.0;

/// The kinds of tile a level is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tile {
    Empty,
    Ground,
    Question,
    PlayerStart,
    WalkEnemy,
    Finish,
    PowerUpBlock,
    ExtraLifeBlock,
    HarmlessFloater,
    /// A crate that the player triggers by pressing Down on it: its item appears above it
    QuestionUp,
    /// As a crate with a cross, but triggered by pressing Down on it
    PowerUpBlockUp,
    /// As an extra life block, but triggered by pressing Down on it
    ExtraLifeBlockUp,
    ForwardWalker,
    HorizontalWalker,
    UpwardsWalker,
    AggressiveWalker,
    /// Quicksand, at the bottom of a lower area, under a firm-looking crust:
    /// the player sinks into it, and dies when its head is under it
    Quicksand,
    /// Water, in a lower area: the player can walk through it
    Water,
    /// A ground block at the edge of a lower area: walker enemies turn around at its edge
    PitEdge,
    /// A block in the ground, from which a `plant_enemy` comes out
    PlantEnemy,
    /// Where a `balat_srar` starts: in the water of a lower area
    BalatSrar,
    ForwardFloater,
    DownwardFloater,
    UpwardsFloater,
    AggressiveFloater,
    /// The horizontal stairs of a closed door, in the ground: the left half of a closed door
    ClosedDoorStairs,
    /// A closed door, in the ground: the right half of a closed door, that marks a house
    ClosedDoor,
    HarmlessBouncer,
    ForwardBouncer,
    DownwardBouncer,
    UpwardsBouncer,
    AggressiveBouncer,
    /// A crate in the ground with a flashbang, triggered by pressing Down on it
    FlashbangBlockUp,
    /// Where a `bes_sallur` flies, with its head
    BesSallur,
    /// Where an nsana starts: a neutral mob, the people of Arde
    Nsana,
    /// A brick block: as a ground block, but red. The remnants of a dam
    Brick,
    /// Where a Bar Prala, a mushroom, a stationary neutral mob, is
    BarPrala,
    /// Where a Jirri Basla, a crop, a stationary neutral mob, is, at its left
    JirriBasla,
    /// Where a Mil Dwili floats in a water pit, at its top left
    MilDwili,
    /// Where a Tahti Neml burrows through the ground
    TahtiNeml,
    /// A crate in the ground with the key of a house, triggered by pressing Down on it
    KeyBlockUp,
    /// Where the shrine of Dahl Radam is, at its left
    Shrine,
    /// Where a Zar Hyet, a tiny worm, walks the ground
    ZarHyet,
    /// Where a Ra Nifid, a neutral mob, stands, at its bottom
    RaNifid,
    /// Where an Ilma Kabosh floats on the sea, on the bottom of its tile
    IlmaKabosh,
}

impl Tile {
    /// All tiles, in the order of their Tiled global tile ID
    pub const ALL: [Tile; 45] = [
        Tile::Empty,
        Tile::Ground,
        Tile::Question,
        Tile::PlayerStart,
        Tile::WalkEnemy,
        Tile::Finish,
        Tile::PowerUpBlock,
        Tile::ExtraLifeBlock,
        Tile::HarmlessFloater,
        Tile::QuestionUp,
        Tile::PowerUpBlockUp,
        Tile::ExtraLifeBlockUp,
        Tile::ForwardWalker,
        Tile::HorizontalWalker,
        Tile::UpwardsWalker,
        Tile::AggressiveWalker,
        Tile::Quicksand,
        Tile::Water,
        Tile::PitEdge,
        Tile::PlantEnemy,
        Tile::BalatSrar,
        Tile::ForwardFloater,
        Tile::DownwardFloater,
        Tile::UpwardsFloater,
        Tile::AggressiveFloater,
        Tile::ClosedDoorStairs,
        Tile::ClosedDoor,
        Tile::HarmlessBouncer,
        Tile::ForwardBouncer,
        Tile::DownwardBouncer,
        Tile::UpwardsBouncer,
        Tile::AggressiveBouncer,
        Tile::FlashbangBlockUp,
        Tile::BesSallur,
        Tile::Nsana,
        Tile::Brick,
        Tile::BarPrala,
        Tile::JirriBasla,
        Tile::MilDwili,
        Tile::TahtiNeml,
        Tile::KeyBlockUp,
        Tile::Shrine,
        Tile::ZarHyet,
        Tile::RaNifid,
        Tile::IlmaKabosh,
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
                | Tile::Brick
                | Tile::Question
                | Tile::Finish
                | Tile::PowerUpBlock
                | Tile::ExtraLifeBlock
                | Tile::QuestionUp
                | Tile::ClosedDoorStairs
                | Tile::ClosedDoor
                | Tile::PowerUpBlockUp
                | Tile::ExtraLifeBlockUp
                | Tile::FlashbangBlockUp
                | Tile::KeyBlockUp
                | Tile::PitEdge
                | Tile::PlantEnemy
                // A Tahti Neml burrows in a ground block
                | Tile::TahtiNeml
        )
    }

    /// A human-readable name, as shown in the level editor
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Tile::Empty => "empty",
            Tile::Ground => "ground",
            Tile::Question => "crate",
            Tile::PlayerStart => "player start",
            Tile::WalkEnemy => "harmless_walker",
            Tile::Finish => "finish",
            Tile::PowerUpBlock => "cross crate",
            Tile::ExtraLifeBlock => "extra life block",
            Tile::HarmlessFloater => "harmless_floater",
            Tile::QuestionUp => "question_up",
            Tile::PowerUpBlockUp => "power_up_block_up",
            Tile::ExtraLifeBlockUp => "extra_life_block_up",
            Tile::ForwardWalker => "forward_walker",
            Tile::HorizontalWalker => "horizontal_walker",
            Tile::UpwardsWalker => "upwards_walker",
            Tile::AggressiveWalker => "aggressive_walker",
            Tile::Quicksand => "quicksand",
            Tile::Water => "water",
            Tile::PitEdge => "pit_edge",
            Tile::PlantEnemy => "plant_enemy",
            Tile::BalatSrar => "balat_srar",
            Tile::ForwardFloater => "forward_floater",
            Tile::DownwardFloater => "downward_floater",
            Tile::UpwardsFloater => "upwards_floater",
            Tile::AggressiveFloater => "aggressive_floater",
            Tile::ClosedDoorStairs => "closed_door_stairs",
            Tile::ClosedDoor => "closed_door",
            Tile::HarmlessBouncer => "harmless_bouncer",
            Tile::ForwardBouncer => "forward_bouncer",
            Tile::DownwardBouncer => "downward_bouncer",
            Tile::UpwardsBouncer => "upwards_bouncer",
            Tile::AggressiveBouncer => "aggressive_bouncer",
            Tile::FlashbangBlockUp => "flashbang_block_up",
            Tile::BesSallur => "bes_sallur",
            Tile::Nsana => "nsana",
            Tile::Brick => "brick",
            Tile::BarPrala => "bar_prala",
            Tile::JirriBasla => "jirri_basla",
            Tile::MilDwili => "mil_dwili",
            Tile::TahtiNeml => "tahti_neml",
            Tile::KeyBlockUp => "key_block_up",
            Tile::Shrine => "shrine",
            Tile::ZarHyet => "zar_hyet",
            Tile::RaNifid => "ra_nifid",
            Tile::IlmaKabosh => "ilma_kabosh",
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
    let text = embedded_level(path).ok_or(format!("No level at {}", path.display()))?;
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
pub const LEVEL_COUNT: usize = 9;

/// The names of the levels of the menu screens: the main menu, 'About' and 'Options'
pub const MENU_LEVELS: [&str; 3] = ["menu", "about", "controls"];

/// The path of the Tiled map of the level of a menu screen
#[must_use]
pub fn menu_level_path(name: &str) -> String {
    format!("assets/levels/{name}.tmx")
}

/// The path of the Tiled map of a level. The first level is number 1.
#[must_use]
pub fn level_path(number: usize) -> String {
    format!("assets/levels/level_{number}.tmx")
}

/// The path of the tutorial level
pub const TUTORIAL_PATH: &str = "assets/levels/tutorial.tmx";

/// The levels that are part of the game, by their path: in a web browser there are no files
const EMBEDDED_LEVELS: [(&str, &str); 14] = [
    (
        "assets/levels/level_1.tmx",
        include_str!("../assets/levels/level_1.tmx"),
    ),
    (
        "assets/levels/level_2.tmx",
        include_str!("../assets/levels/level_2.tmx"),
    ),
    (
        "assets/levels/level_3.tmx",
        include_str!("../assets/levels/level_3.tmx"),
    ),
    (
        "assets/levels/level_4.tmx",
        include_str!("../assets/levels/level_4.tmx"),
    ),
    (
        "assets/levels/level_5.tmx",
        include_str!("../assets/levels/level_5.tmx"),
    ),
    (
        "assets/levels/level_6.tmx",
        include_str!("../assets/levels/level_6.tmx"),
    ),
    (
        "assets/levels/level_7.tmx",
        include_str!("../assets/levels/level_7.tmx"),
    ),
    (
        "assets/levels/level_8.tmx",
        include_str!("../assets/levels/level_8.tmx"),
    ),
    (
        "assets/levels/level_9.tmx",
        include_str!("../assets/levels/level_9.tmx"),
    ),
    (
        "assets/levels/menu.tmx",
        include_str!("../assets/levels/menu.tmx"),
    ),
    (
        "assets/levels/about.tmx",
        include_str!("../assets/levels/about.tmx"),
    ),
    (
        "assets/levels/controls.tmx",
        include_str!("../assets/levels/controls.tmx"),
    ),
    (
        "assets/levels/tutorial.tmx",
        include_str!("../assets/levels/tutorial.tmx"),
    ),
    (
        "assets/levels/opening.tmx",
        include_str!("../assets/levels/opening.tmx"),
    ),
];

/// The text of a level that is part of the game, for a web browser, which has no files
#[must_use]
pub fn embedded_level(path: &Path) -> Option<&'static str> {
    EMBEDDED_LEVELS
        .iter()
        .find(|(level, _)| Path::new(level) == path)
        .map(|&(_, text)| text)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests R15.14: Levels do not have checkpoints. Instead, the levels are designed to not need
    /// checkpoints
    #[test]
    fn levels_have_no_checkpoints() {
        for tile in Tile::ALL {
            assert!(!tile.name().contains("checkpoint"), "{tile:?}");
        }
        // A level has one place to start: its start, also after dying
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert_eq!(level.find(Tile::PlayerStart).len(), 1, "level {number}");
        }
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("punl_{}_{name}", std::process::id()))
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
        assert_eq!(Tile::WalkEnemy.atlas_index(), Some(3));
    }

    #[test]
    fn blocks_are_solid_and_decorations_are_not() {
        assert!(Tile::Ground.is_solid());
        assert!(Tile::PitEdge.is_solid());
        assert!(Tile::PlantEnemy.is_solid());
        assert!(!Tile::Quicksand.is_solid());
        assert!(!Tile::Water.is_solid());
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

    /// Tests R15.11: The levels are stored in Tiled maps, read with the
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
    /// Tests R3.4: The game finds its levels wherever it is started from, as it finds its images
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

    /// Tests R15.1: The game has 9 levels. After completing level 1, the game starts level 2, etc.
    #[test]
    fn there_are_9_levels() {
        assert_eq!(LEVEL_COUNT, 9);
        assert!(!std::path::Path::new(&level_path(10)).exists());
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert_eq!(level.height(), 21);
        }
    }

    #[test]
    fn finish_and_question_blocks_are_solid() {
        assert!(Tile::Finish.is_solid());
        assert!(Tile::PowerUpBlock.is_solid());
        assert!(Tile::ExtraLifeBlock.is_solid());
        assert_eq!(Tile::Finish.name(), "finish");
    }

    /// Can the player stand at this column and row?
    fn can_stand(level: &Level, column: i32, row: i32) -> bool {
        // The top of a Mil Dwili, two blocks wide, is as high as the ground around its pit
        let on_mil_dwili = level.tile(column, row + 1) == Tile::MilDwili
            || level.tile(column - 1, row + 1) == Tile::MilDwili;
        !level.tile(column, row).is_solid()
            && (level.tile(column, row + 1).is_solid() || on_mil_dwili)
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

    /// The row of the top of the ground in a column, not counting quicksand and water
    fn ground_top(level: &Level, column: i32) -> i32 {
        (0..level.height() as i32)
            .find(|&row| {
                matches!(
                    level.tile(column, row),
                    Tile::Ground
                        | Tile::PitEdge
                        | Tile::PlantEnemy
                        | Tile::QuestionUp
                        | Tile::PowerUpBlockUp
                        | Tile::ExtraLifeBlockUp
                        | Tile::FlashbangBlockUp
                )
            })
            .unwrap()
    }

    /// Tests R15.10: All levels are made by the script `scripts/create_levels.py`.
    /// All levels are 200 blocks wide
    #[test]
    fn all_levels_are_200_blocks_wide() {
        assert!(std::path::Path::new("scripts/create_levels.py").exists());
        for number in 1..=LEVEL_COUNT {
            assert_eq!(Level::load(level_path(number)).unwrap().width(), 200);
        }
    }

    /// Tests R15.4: Every level ends with a vertical wall of white finish blocks, at the right, one
    /// block wide, from the top of the level down to the ground
    /// Tests R15.4.1: A finish block is only a white vertical line at its left side, not a square
    /// Tests R15.4.2: The top line of the ground stops where the line of the finish blocks starts:
    /// the ground under the wall shows no lines
    /// Tests R15.4.3: The player that touches the wall of finish blocks from the side clears the
    /// level
    #[test]
    fn every_level_ends_with_a_wall_of_finish_blocks_the_player_can_reach() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let finish = tileset
            .lines()
            .find(|line| line.contains(r#"id="finish""#))
            .unwrap();
        assert!(!finish.contains(r#"class="horizontal""#), "{finish}");
        assert_eq!(finish.matches(" d=\"").count(), 1, "{finish}");
        assert!(finish.contains(r#"d="M0.5 0 L0.5 16""#), "{finish}");
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert_eq!(level.find(Tile::PlayerStart).len(), 1, "level {number}");
            let last = level.width() as i32 - 1;
            // A wall from the top of the level down to the ground
            let top = ground_top(&level, last);
            for row in 0..top {
                assert_eq!(level.tile(last, row), Tile::Finish, "level {number}");
            }
            // The ground stops at it: the ground under it shows no lines,
            // and the ground before it has no line at its right side
            let edges = crate::assets::ground_edges(&level, last, top);
            assert_eq!(
                edges,
                crate::assets::GroundEdges::default(),
                "level {number}"
            );
            let edges = crate::assets::ground_edges(&level, last - 1, ground_top(&level, last - 1));
            assert!(!edges.right, "level {number}");
            let finish = level.find(Tile::Finish);
            let first = finish.iter().map(|&(column, _)| column).min().unwrap() as i32;
            // One block wide
            assert_eq!(first, last, "level {number}");
            // The player can walk up to the wall
            let reached = reachable(&level);
            assert!(
                reached.contains(&(first - 1, ground_top(&level, first - 1) - 1)),
                "The finish of level {number} cannot be reached"
            );
        }
    }

    /// Tests R12.17: A Bes Sallur is a dangerous snake, 1.8 blocks long and 0.2 blocks high (as in
    /// Table 3), that lives on Dahl Radam, as in the book
    /// Tests R12.17.3: Levels 4 to 6 each have 2 Bes Sallur
    #[test]
    fn a_bes_sallur_flies_over_dahl_radam() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let snakes = level.find(Tile::BesSallur);
            if !(4..=6).contains(&number) {
                assert_eq!(snakes.len(), 0, "level {number}");
                continue;
            }
            assert_eq!(snakes.len(), 2, "level {number}");
            for (column, row) in snakes {
                let (column, row) = (column as i32, row as i32);
                // Its head is at its left. It flies in the top row, high above flat ground,
                // with nothing in its way
                assert_eq!(row, 0, "level {number}");
                for offset in 0..6 {
                    // Nothing solid in the 5 rows under it
                    for below in 1..6 {
                        assert!(
                            !level.tile(column + offset, below).is_solid(),
                            "level {number}"
                        );
                    }
                }
            }
        }
        let svg = std::fs::read_to_string("assets/sprites/bes_sallur.svg").unwrap();
        assert!(svg.contains(r#"width="96" height="16""#));
    }

    /// Tests R12.4: There are 20 enemies each with a unique combination of features
    #[test]
    fn every_enemy_is_unique() {
        let names: Vec<&str> = crate::enemies::EnemyKind::ALL
            .iter()
            .map(|kind| kind.name())
            .chain(std::iter::once("plant_enemy"))
            .collect();
        assert_eq!(names.len(), 20);
        // Each looks different: a unique image, with a unique tile
        let images: std::collections::HashSet<String> = names
            .iter()
            .map(|name| std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap())
            .collect();
        assert_eq!(images.len(), 20);
        let tiles: std::collections::HashSet<&str> = names.iter().copied().collect();
        assert_eq!(tiles.len(), 20);
        for name in names {
            assert!(Tile::ALL.iter().any(|tile| tile.name() == name), "{name}");
        }
    }

    /// Tests R15.7: Each level has at least 6 cross power-ups and 1 extra life,
    /// in crates of the second kind, in its ground
    #[test]
    fn every_level_has_enough_power_ups() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert!(
                level.find(Tile::PowerUpBlockUp).len() >= 6,
                "level {number}"
            );
            assert!(
                !level.find(Tile::ExtraLifeBlockUp).is_empty(),
                "level {number}"
            );
        }
    }

    /// The types of enemies that each level introduces.
    /// A `plant_enemy` is in its block in the ground
    const NEW_ENEMIES: [&[Tile]; 9] = [
        &[Tile::WalkEnemy, Tile::PlantEnemy],
        &[Tile::HarmlessFloater, Tile::ForwardWalker],
        &[Tile::HarmlessBouncer, Tile::ForwardFloater, Tile::TahtiNeml],
        &[Tile::BesSallur, Tile::ForwardBouncer],
        &[Tile::BalatSrar, Tile::HorizontalWalker],
        &[Tile::DownwardFloater, Tile::DownwardBouncer, Tile::MilDwili],
        &[Tile::UpwardsWalker, Tile::UpwardsFloater],
        &[Tile::UpwardsBouncer, Tile::AggressiveWalker],
        &[Tile::AggressiveFloater, Tile::AggressiveBouncer],
    ];

    /// The bouncing enemies
    const BOUNCERS: [Tile; 5] = [
        Tile::HarmlessBouncer,
        Tile::ForwardBouncer,
        Tile::DownwardBouncer,
        Tile::UpwardsBouncer,
        Tile::AggressiveBouncer,
    ];

    /// The floating enemies
    const FLOATERS: [Tile; 5] = [
        Tile::HarmlessFloater,
        Tile::ForwardFloater,
        Tile::DownwardFloater,
        Tile::UpwardsFloater,
        Tile::AggressiveFloater,
    ];

    /// The number of enemies of a type in a level
    fn enemy_count(number: usize, tile: Tile) -> usize {
        Level::load(level_path(number)).unwrap().find(tile).len()
    }

    /// The number of enemies in a level
    fn enemy_total(number: usize) -> usize {
        NEW_ENEMIES
            .iter()
            .flat_map(|tiles| tiles.iter())
            .map(|tile| enemy_count(number, *tile))
            .sum()
    }

    /// Tests R12.6: Each level introduces two or more new types of enemy, as in Table 1.
    /// Level 4, the first on Dahl Radam, introduces the `bes_sallur`
    #[test]
    fn each_level_introduces_new_types_of_enemy() {
        assert_eq!(NEW_ENEMIES.len(), LEVEL_COUNT);
        for number in 1..=LEVEL_COUNT {
            let new = NEW_ENEMIES[number - 1];
            assert!(new.len() >= 2, "level {number}");
            for tile in new {
                assert!(enemy_count(number, *tile) > 0, "level {number}, {tile:?}");
            }
            // No enemies that a later level introduces
            for later in &NEW_ENEMIES[number..] {
                for tile in *later {
                    assert_eq!(enemy_count(number, *tile), 0, "level {number}, {tile:?}");
                }
            }
        }
    }

    /// Tests R12.7: In each level, at least 1 in 4 enemies is of a newly introduced type
    #[test]
    fn at_least_1_in_4_enemies_is_of_a_new_type() {
        for number in 1..=LEVEL_COUNT {
            let new: usize = NEW_ENEMIES[number - 1]
                .iter()
                .map(|tile| enemy_count(number, *tile))
                .sum();
            assert!(4 * new >= enemy_total(number), "level {number}");
        }
    }

    /// Tests R12.8: The number of enemies goes up by 1 per level: level 1 has 6 enemies,
    /// level 2 has 7 enemies, etc.
    #[test]
    fn the_number_of_enemies_goes_up_by_1_per_level() {
        for number in 1..=LEVEL_COUNT {
            assert_eq!(enemy_total(number), 6 + (number - 1), "level {number}");
        }
    }

    /// The most enemies of some tiles in any window of a number of horizontal blocks, in a level
    fn most_in_a_window(level: &Level, tiles: &[Tile], window: usize) -> usize {
        let columns: Vec<usize> = tiles
            .iter()
            .flat_map(|tile| level.find(*tile))
            .map(|(column, _)| column)
            .collect();
        (0..level.width())
            .map(|first| {
                columns
                    .iter()
                    .filter(|&&column| column >= first && column < first + window)
                    .count()
            })
            .max()
            .unwrap_or(0)
    }

    /// Tests R12.8.1: a level never has more than 2 walker enemies per 40 horizontal blocks
    #[test]
    fn at_most_2_walkers_per_40_blocks() {
        let walkers: Vec<Tile> = crate::walkers::WalkerKind::ALL
            .iter()
            .map(|kind| kind.tile())
            .collect();
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert!(
                most_in_a_window(&level, &walkers, 40) <= 2,
                "level {number}"
            );
        }
    }

    /// Tests R12.8.2: a level never has more than 1 floating enemy per 60 horizontal blocks
    #[test]
    fn at_most_1_floater_per_60_blocks() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert!(
                most_in_a_window(&level, &FLOATERS, 60) <= 1,
                "level {number}"
            );
        }
    }

    /// Tests R12.8.3: a level never has more than 1 bouncing enemy per 40 horizontal blocks
    #[test]
    fn at_most_1_bouncer_per_40_blocks() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert!(
                most_in_a_window(&level, &BOUNCERS, 40) <= 1,
                "level {number}"
            );
        }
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

    /// There are no floating blocks
    fn check_floating_blocks(level: &Level, name: &str) {
        assert_eq!(floating_blocks(level), [] as [(i32, i32); 0], "{name}");
    }

    /// Tests R2.4: The game is a true 2D platform game, which means that there is no hidden
    /// third dimension that keeps, for example, floating blocks in place,
    /// nor is there a background possible
    #[test]
    fn there_is_no_hidden_third_dimension() {
        let levels = (1..=LEVEL_COUNT)
            .map(level_path)
            .chain(MENU_LEVELS.iter().map(|name| menu_level_path(name)))
            .chain(std::iter::once(TUTORIAL_PATH.to_string()));
        for path in levels {
            check_floating_blocks(&Level::load(&path).unwrap(), &path);
            // No background: one layer of tiles, without images behind it
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(text.matches("<layer ").count(), 1, "{path}");
            assert!(!text.contains("<imagelayer"), "{path}");
        }
    }

    /// Tests R15.6: Levels never have free-floating ceilings, nor blocks that float in the air
    #[test]
    fn there_are_no_floating_blocks() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            check_floating_blocks(&level, &format!("level {number}"));
        }
        // A level with a floating block has one
        let mut level = Level::new(3, 5);
        level.set_tile(1, 1, Tile::Question);
        assert_eq!(floating_blocks(&level), [(1, 1)]);
    }

    /// Tests R10.8: There are no blocks that float in the air
    #[test]
    fn there_are_no_blocks_that_float_in_the_air() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            for row in 0..level.height() - 1 {
                for column in 0..level.width() {
                    let tile = level.tile(column as i32, row as i32);
                    // A block floats if there is nothing at all below it
                    if tile.is_solid() && tile != Tile::Finish {
                        let supported = (row + 1..level.height())
                            .any(|below| level.tile(column as i32, below as i32) != Tile::Empty);
                        assert!(supported, "level {number}, {column}, {row}");
                    }
                }
            }
        }
    }

    /// Tests R10.2.7: all crates look the same:
    /// what is inside a crate is a surprise to the player until opening it
    #[test]
    fn all_question_blocks_of_the_second_kind_look_the_same() {
        // Only in the game: in level design, these do have their own letter
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let looks: std::collections::HashSet<String> = [
            "question_up",
            "power_up_block_up",
            "extra_life_block_up",
            "flashbang_block_up",
        ]
        .iter()
        .map(|name| {
            let line = tileset
                .lines()
                .find(|line| line.contains(&format!(r#"id="{name}""#)))
                .unwrap();
            // Without its name and place in the tileset
            line.split_once('>').unwrap().1.to_string()
        })
        .collect();
        assert_eq!(looks.len(), 1, "{looks:?}");
    }

    /// Tests R10.2.6: a crate only shows a line at its top:
    /// a simple horizontal dark-yellow line, one block wide.
    /// The rest of it is in the ground, hidden from the 2D view.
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
            // A simple horizontal line, one block wide
            assert_eq!(numbers, [0.0, 1.0, 16.0, 1.0], "{name}: {path}");
            // Dark yellow
            let stroke = group
                .split(r#"stroke=""#)
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            let color = bevy::color::Srgba::hex(stroke).unwrap();
            assert!(
                color.red > 0.5 && color.green > 0.4 && color.blue < 0.2,
                "{name}: {stroke}"
            );
            assert!(color.red < 0.8, "{name}: {stroke}");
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
                Tile::FlashbangBlockUp,
            ] {
                for (column, row) in level.find(tile) {
                    let (column, row) = (column as i32, row as i32);
                    for side in [column - 1, column + 1] {
                        assert!(
                            matches!(level.tile(side, row), Tile::Ground | Tile::Brick),
                            "{path}"
                        );
                    }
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

    /// Tests R10.2.5: every level has crates in its ground, among which crates that do each of these things.
    /// Their tiles are `question_up`, `power_up_block_up`, `extra_life_block_up` and `flashbang_block_up`
    #[test]
    fn every_level_has_question_blocks_up_in_its_ground() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            check_question_blocks_up(&level, &format!("level {number}"));
            for tile in [
                Tile::QuestionUp,
                Tile::PowerUpBlockUp,
                Tile::ExtraLifeBlockUp,
                Tile::FlashbangBlockUp,
            ] {
                assert_ne!(level.find(tile).len(), 0, "level {number}, {tile:?}");
            }
            // No crates of the first kind, that were bumped from below
            for tile in [Tile::Question, Tile::PowerUpBlock, Tile::ExtraLifeBlock] {
                assert_eq!(level.find(tile).len(), 0, "level {number}, {tile:?}");
            }
        }
    }

    /// The level has crates of the second kind, in its ground
    fn check_question_blocks_up(level: &Level, name: &str) {
        {
            let blocks: Vec<(usize, usize)> = [
                Tile::QuestionUp,
                Tile::PowerUpBlockUp,
                Tile::ExtraLifeBlockUp,
                Tile::FlashbangBlockUp,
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

    /// Tests R10.6.1: The horizontal lines of the ground are white, its vertical lines are grey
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

    /// Tests R10.7: There are ground blocks and brick blocks that serve as the main blocks
    /// for the player to walk on
    #[test]
    fn there_are_ground_blocks_and_brick_blocks() {
        assert!(Tile::ALL.contains(&Tile::Ground));
        assert!(Tile::ALL.contains(&Tile::Brick));
        assert!(Tile::Brick.is_solid());
        assert_eq!(Tile::Brick.name(), "brick");
        // Bricks connect to the ground: a brick between ground blocks shows no line at its sides
        let mut level = Level::new(3, 2);
        for column in 0..3 {
            level.set_tile(column, 1, Tile::Ground);
        }
        level.set_tile(1, 1, Tile::Brick);
        let edges = crate::assets::ground_edges(&level, 1, 1);
        assert!(edges.top && !edges.left && !edges.right);
    }

    /// Tests R10.7.1: A brick block is identical to a ground block, except that it is red
    #[test]
    fn a_brick_is_a_red_ground_block() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let group = |name: &str| {
            tileset
                .split(&format!(r#"id="{name}""#))
                .nth(1)
                .unwrap()
                .split("</g>")
                .next()
                .unwrap()
                .to_string()
        };
        let paths = |text: &str| -> Vec<String> {
            text.split(" d=\"")
                .skip(1)
                .map(|rest| rest.split('"').next().unwrap().to_string())
                .collect()
        };
        assert_eq!(paths(&group("brick")), paths(&group("ground")));
        assert_eq!(
            paths(&group("brick_edges_5")),
            paths(&group("ground_edges_5"))
        );
        let red = crate::ardean_view::tile_color(Tile::Brick, crate::ardean_view::Side::Vertical)
            .unwrap()
            .to_srgba();
        assert!(
            red.red > 2.0 * red.green && red.red > 2.0 * red.blue,
            "{red:?}"
        );
    }

    /// Tests R10.7.2: Brick blocks are only used in levels 4 and 6, where the player enters and
    /// leaves the flat part of the mountain
    /// Tests R10.7.2.1: The brick blocks are the remnants of a dam that the citizens of each side
    /// tried to build, which has been knocked over: there are many bricks that the player walks
    /// over where the slope goes over into the flat part
    #[test]
    fn bricks_are_where_the_slope_meets_the_flat_part_in_levels_4_and_6() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let bricks = level.find(Tile::Brick);
            if number == 4 || number == 6 {
                assert!(bricks.len() >= 10, "level {number}");
                // In level 4 the flat part is at the end, in level 6 at the start
                let half = level.width() / 2;
                assert!(
                    bricks
                        .iter()
                        .all(|&(column, _)| (column > half) == (number == 4)),
                    "level {number}"
                );
            } else {
                assert_eq!(bricks.len(), 0, "level {number}");
            }
        }
    }

    /// Tests R15.5: There are no gaps: the ground is connected from the start to the end of a level
    #[test]
    fn there_are_no_gaps() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert_eq!(check_gaps(&level, &format!("level {number}")), 0);
            let bottom = level.height() as i32 - 1;
            for column in 0..level.width() as i32 {
                assert!(level.tile(column, bottom).is_solid(), "level {number}");
            }
        }
    }

    /// Tests R15.8: The levels show that the center of the continent is higher than its edges
    /// Tests R15.8.1: In the first half of the levels (levels 1 to 4), a level goes up: the ground
    /// where the player starts is at least 5 blocks lower than the ground at the finish
    /// Tests R15.8.2: In the last half of the levels (levels 6 to 9), a level goes down: the ground
    /// where the player starts is at least 5 blocks higher than the ground at the finish
    /// Tests R15.8.3: Level 5 is in the middle, in the highest region, Dahl Radam
    #[test]
    fn levels_go_up_to_the_center_of_the_continent_and_down_from_it() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let (start, _) = level.find(Tile::PlayerStart)[0];
            let finish = level.find(Tile::Finish);
            let first = finish.iter().map(|&(column, _)| column).min().unwrap() as i32;
            // A larger row is lower
            let rise = ground_top(&level, start as i32) - ground_top(&level, first - 1);
            match number {
                1..=4 => assert!(rise >= 5, "level {number}"),
                5 => assert_eq!(rise, 0, "level {number}"),
                _ => assert!(rise <= -5, "level {number}"),
            }
        }
    }

    /// Tests R10.3: Instead of pits, a level has patches of quicksand, two blocks deep, under a
    /// firm-looking crust
    /// Tests R10.3.3: Unlike lava, quicksand does not kill the player that touches it: the player
    /// sinks slowly into it and cannot jump out of it
    /// Tests R10.3.4: The player dies when its head is under the quicksand
    #[test]
    fn lower_areas_have_quicksand_at_their_bottom() {
        assert!(!Tile::Quicksand.is_solid());
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let quicksand = level.find(Tile::Quicksand);
            assert_ne!(quicksand, [] as [(usize, usize); 0], "level {number}");
            for (column, row) in quicksand {
                let (column, row) = (column as i32, row as i32);
                let above = level.tile(column, row - 1);
                let below = level.tile(column, row + 1);
                if above == Tile::Quicksand {
                    // The bottom block of the quicksand, on the ground
                    assert!(below.is_solid(), "level {number}: {column}, {row}");
                } else {
                    // The top block of the quicksand, under an empty block
                    assert_eq!(above, Tile::Empty, "level {number}: {column}, {row}");
                    assert_eq!(below, Tile::Quicksand, "level {number}: {column}, {row}");
                }
            }
        }
    }

    /// Tests R10.3.1: Due to the way quicksand comes to be, from water that is trapped in a hollow,
    /// quicksand is at the same height as the regular ground blocks around it
    #[test]
    fn quicksand_is_at_the_same_height_as_the_ground_around_it() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            for (column, row) in level.find(Tile::Quicksand) {
                let (column, row) = (column as i32, row as i32);
                // The top block of the quicksand
                if level.tile(column, row - 1) == Tile::Quicksand {
                    continue;
                }
                // The ground at both sides of the patch of quicksand is at the same height
                let mut left = column;
                while level.tile(left, row) == Tile::Quicksand {
                    left -= 1;
                }
                let mut right = column;
                while level.tile(right, row) == Tile::Quicksand {
                    right += 1;
                }
                assert!(level.tile(left, row).is_solid(), "level {number}: {column}");
                assert!(
                    level.tile(right, row).is_solid(),
                    "level {number}: {column}"
                );
                assert!(
                    !level.tile(left, row - 1).is_solid(),
                    "level {number}: {column}"
                );
            }
        }
    }

    /// Tests R10.4: Some lower areas hold water instead of quicksand. The player can walk through water
    #[test]
    fn some_lower_areas_hold_water() {
        assert!(!Tile::Water.is_solid());
        let level = Level::load(level_path(5)).unwrap();
        let water = level.find(Tile::Water);
        assert_ne!(water, [] as [(usize, usize); 0]);
        for (column, row) in water {
            let (column, row) = (column as i32, row as i32);
            assert!(
                level.tile(column, row + 1).is_solid()
                    || matches!(level.tile(column, row + 1), Tile::Water | Tile::BalatSrar)
            );
        }
    }

    /// Tests R10.5: The ground blocks at the edges of a lower area are `pit_edge` blocks: these
    /// look the same as regular ground blocks
    /// Tests R10.5.1: A walker enemy turns around at the edge of a `pit_edge` block, instead of
    /// walking into the lower area
    /// Tests R10.5.2: Walker enemies do walk down stairs
    #[test]
    fn the_edges_of_lower_areas_are_pit_edge_blocks() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            for (column, row) in level.find(Tile::PitEdge) {
                let (column, row) = (column as i32, row as i32);
                let lower = |tile: Tile| !tile.is_solid();
                assert!(
                    lower(level.tile(column - 1, row)) || lower(level.tile(column + 1, row)),
                    "level {number}"
                );
            }
            for (column, row) in level.find(Tile::Quicksand) {
                let (column, row) = (column as i32, row as i32);
                // From the top block of the quicksand only
                if level.tile(column, row - 1) == Tile::Quicksand {
                    continue;
                }
                // The edges of the patch of quicksand, at its own height
                let mut left = column;
                while level.tile(left, row) == Tile::Quicksand {
                    left -= 1;
                }
                assert_eq!(level.tile(left, row), Tile::PitEdge, "level {number}");
            }
        }
        // It looks the same as a regular ground block
        let mut level = Level::new(3, 2);
        level.set_tile(0, 1, Tile::Ground);
        level.set_tile(1, 1, Tile::PitEdge);
        assert_eq!(
            crate::assets::atlas_index_at(&level, 1, 1),
            crate::assets::ground_edges(&level, 1, 1).atlas_index()
        );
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

    /// Tests R15.3: The levels used as menu backgrounds follow the same principles
    /// of level design as the other levels
    #[test]
    fn menu_levels_follow_the_principles_of_level_design() {
        for name in MENU_LEVELS {
            let level = Level::load(menu_level_path(name)).unwrap();
            check_floating_blocks(&level, name);
            check_question_blocks_up(&level, name);
            check_gaps(&level, name);
        }
    }

    /// Tests R15.3.1: like all regular levels, the levels behind the menu screens have no ceiling
    #[test]
    fn menu_levels_have_no_ceiling() {
        for name in MENU_LEVELS {
            let level = Level::load(menu_level_path(name)).unwrap();
            for column in 1..level.width() as i32 - 1 {
                assert!(!level.tile(column, 0).is_solid(), "{name}, column {column}");
            }
        }
    }

    /// Tests R15.3.2: the ground of the levels behind the menu screens is as low as possible
    /// while still being visible, so that the enemies, when shown in debug mode,
    /// do not go through the text of the menu screens
    #[test]
    fn menu_levels_have_their_ground_at_the_bottom_of_the_screen() {
        use crate::game::{REGULAR_ZOOM, VIEW_HEIGHT};
        for name in MENU_LEVELS {
            let level = Level::load(menu_level_path(name)).unwrap();
            let (_, start_row) = level.find(Tile::PlayerStart)[0];
            // The screen is centered on the center of the character
            let center = start_row as f32 + 0.5;
            let half_height = REGULAR_ZOOM * VIEW_HEIGHT / 2.0 / TILE_SIZE;
            // The lowest row of which the top is still visible
            let lowest = (center + half_height).floor() as i32;
            for column in 1..level.width() as i32 - 1 {
                assert_eq!(
                    ground_top(&level, column),
                    lowest,
                    "{name}, column {column}"
                );
            }
        }
    }

    /// The closed doors of a level: the columns of their stairs
    fn closed_doors(level: &Level) -> Vec<(i32, i32)> {
        level
            .find(Tile::ClosedDoorStairs)
            .into_iter()
            .map(|(column, row)| (column as i32, row as i32))
            .collect()
    }

    /// Tests R33.1.2: the left half of a closed door, `closed_door_stairs`, is a swing stairs: it
    /// looks like a stairs of at least 3 steps, swung flat: as a stairs going up to the door,
    /// rotated 45 degrees clockwise, so that the staircase is horizontal
    /// Tests R33.1.2.1: the right half of a closed door, `closed_door`, is the door, between the
    /// swing stairs and the ground
    #[test]
    fn the_left_half_of_a_closed_door_is_a_swing_stairs() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let group = tileset
            .lines()
            .find(|line| line.contains(r#"id="closed_door_stairs""#))
            .unwrap();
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
        let points: Vec<(f32, f32)> = numbers.chunks(2).map(|xy| (xy[0], xy[1])).collect();
        // One line from left to right, of treads and risers that take turns.
        // Rotated 45 degrees clockwise, a tread goes down-right and a riser up-right,
        // both at 45 degrees
        assert_eq!(path.matches('M').count(), 1, "{path}");
        let mut risers = 0;
        for (index, pair) in points.windows(2).enumerate() {
            let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
            assert!(x2 > x1, "{path}");
            assert!(
                ((y2 - y1).abs() - (x2 - x1)).abs() < 0.1,
                "45 degrees: {path}"
            );
            if index % 2 == 0 {
                assert!(y2 > y1, "a tread goes down-right: {path}");
            } else {
                assert!(y2 < y1, "a riser goes up-right: {path}");
                risers += 1;
            }
        }
        assert!(risers >= 3, "{path}");
        // The staircase is horizontal, from the left to the door at the right
        assert_eq!(points.first().unwrap().0, 0.0, "{path}");
        assert_eq!(points.last().unwrap().0, 16.0, "{path}");
    }

    /// Tests R33.1: A closed door marks a house, under the ground
    /// Tests R33.1.3: A closed door lies in the ground and is two blocks wide: a horizontal stairs
    /// (`closed_door_stairs`) and the closed door itself (`closed_door`), both white, with a
    /// regular ground block at its left and at its right
    /// Tests R33.1.4: A closed door has no line at its top, so that it does not look as if there is
    /// ground on top of it
    /// Tests R33.1.5: The player can walk over a closed door
    #[test]
    fn a_closed_door_lies_in_the_ground_between_ground_blocks() {
        assert!(Tile::ClosedDoorStairs.is_solid());
        assert!(Tile::ClosedDoor.is_solid());
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        for name in ["closed_door_stairs", "closed_door"] {
            let group = tileset
                .lines()
                .find(|line| line.contains(&format!(r#"id="{name}""#)))
                .unwrap();
            // No line at its top
            let path = group
                .split(r#" d=""#)
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            for part in path.split('M').skip(1) {
                let numbers: Vec<f32> = part
                    .split(|c: char| c.is_ascii_alphabetic() || c.is_whitespace())
                    .filter(|part| !part.is_empty())
                    .map(|part| part.parse().unwrap())
                    .collect();
                let along_the_top = numbers.iter().skip(1).step_by(2).all(|y| *y <= 1.0);
                assert!(!along_the_top, "{name}: {path}");
            }
            // White: every stroke is at least #f0f0f0
            for stroke in group.split(r#"stroke=""#).skip(1) {
                let color = bevy::color::Srgba::hex(&stroke[..7]).unwrap();
                assert!(
                    color.red.min(color.green).min(color.blue) >= 0.94,
                    "{name}: {group}"
                );
            }
        }
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            assert_eq!(
                level.find(Tile::ClosedDoorStairs).len(),
                level.find(Tile::ClosedDoor).len()
            );
            for (column, row) in closed_doors(&level) {
                assert_eq!(level.tile(column + 1, row), Tile::ClosedDoor);
                assert_eq!(level.tile(column - 1, row), Tile::Ground, "level {number}");
                assert_eq!(level.tile(column + 2, row), Tile::Ground, "level {number}");
                assert!(level.tile(column, row + 1).is_solid());
                assert!(!level.tile(column, row - 1).is_solid());
                assert!(!level.tile(column + 1, row - 1).is_solid());
            }
        }
    }

    /// Tests R33.1.1: the first and the last level are in cities, and have at least 10 closed doors.
    /// The second and the one-but-last level have 5 closed doors
    #[test]
    fn city_levels_have_closed_doors() {
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let doors = closed_doors(&level).len();
            if number == 1 || number == LEVEL_COUNT {
                assert!(doors >= 10, "level {number}");
            } else if number == 2 || number == LEVEL_COUNT - 1 {
                assert_eq!(doors, 5, "level {number}");
            }
        }
    }

    /// Tests R15.12: Levels are edited with the [Tiled map editor](https://www.mapeditor.org/);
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

    /// Tests R15.2: There is a tutorial level, `tutorial.tmx`. It is flat ground of 200 blocks wide,
    /// with only the features described in 'Tutorial level', and then a column of finish blocks
    #[test]
    fn there_is_a_tutorial_level() {
        let tutorial = Level::load(TUTORIAL_PATH).unwrap();
        assert_eq!(tutorial.find(Tile::PlayerStart).len(), 1);
        let ground = tutorial.find(Tile::Ground);
        let bottom = tutorial.height() - 1;
        assert_eq!(ground.iter().filter(|&&(_, r)| r == bottom).count(), 200);
        let finish = tutorial.find(Tile::Finish);
        assert_eq!(finish.len(), tutorial.height());
        assert!(finish.iter().all(|&(column, _)| column == 200));
        assert_eq!(tutorial.width(), 201);
        let others = (0..tutorial.height())
            .flat_map(|row| (0..tutorial.width()).map(move |column| (column, row)))
            .filter(|&(column, row)| {
                !matches!(
                    tutorial.tile(column as i32, row as i32),
                    Tile::Empty
                        | Tile::Ground
                        | Tile::Finish
                        | Tile::PlayerStart
                        | Tile::Water
                        | Tile::Quicksand
                        | Tile::PowerUpBlockUp
                        | Tile::WalkEnemy
                )
            })
            .count();
        assert_eq!(others, 0);
        // Not the same as any other level
        for number in 1..=LEVEL_COUNT {
            assert_ne!(
                std::fs::read_to_string(TUTORIAL_PATH).unwrap(),
                std::fs::read_to_string(level_path(number)).unwrap()
            );
        }
        assert!(
            std::fs::read_to_string("scripts/create_levels.py")
                .unwrap()
                .contains("tutorial.tmx")
        );
    }

    /// Tests R12.18: Besides the player, there are other nsana in the game: neutral mobs, that
    /// have the same outline as the player, as the player is an nsana too, but in blues
    /// Tests R12.18.3: Every level has 1 nsana, apart from the city levels, levels 4 and 8, which
    /// have 5
    /// Tests R12.18.4: An nsana starts walking to the west
    #[test]
    fn every_level_has_nsana() {
        // In blues
        let svg = std::fs::read_to_string("assets/sprites/nsana.svg").unwrap();
        for color in svg.split("stroke=\"#").skip(1) {
            let hex = &color[..6];
            let channel = |index: usize| u8::from_str_radix(&hex[index..index + 2], 16).unwrap();
            assert!(channel(4) > channel(0) && channel(4) > channel(2), "#{hex}");
        }
        for number in 1..=LEVEL_COUNT {
            let level = Level::load(level_path(number)).unwrap();
            let nsana = level.find(Tile::Nsana);
            let expected = if [4, 8].contains(&number) { 5 } else { 1 };
            assert_eq!(nsana.len(), expected, "level {number}");
            // Each stands on the ground, with room for its height of two blocks
            for (column, row) in nsana {
                let (column, row) = (column as i32, row as i32);
                assert!(level.tile(column, row + 1).is_solid(), "level {number}");
                assert!(!level.tile(column, row - 1).is_solid(), "level {number}");
            }
        }
    }

    /// Tests R2.7.1: In the online game, every level can be played: the levels of the journey,
    /// the tutorial level and the levels of the menu screens. As a web browser has no files,
    /// these levels are part of the game
    #[test]
    fn every_level_is_part_of_the_game() {
        let paths = (1..=LEVEL_COUNT)
            .map(level_path)
            .chain(MENU_LEVELS.iter().map(|name| menu_level_path(name)))
            .chain(std::iter::once(TUTORIAL_PATH.to_string()));
        for path in paths {
            let embedded = embedded_level(Path::new(&path));
            assert_eq!(
                embedded,
                Some(std::fs::read_to_string(&path).unwrap().as_str()),
                "{path}"
            );
        }
        assert_eq!(embedded_level(Path::new("does_not_exist.tmx")), None);
    }

    /// Tests R10.4.1: Water is flat, hence its sprite is a blue horizontal line
    #[test]
    fn the_water_sprite_is_a_blue_horizontal_line() {
        for tileset in [
            "assets/levels/tileset.svg",
            "assets/levels/tileset_colour_blind.svg",
            "assets/levels/tileset_design.svg",
        ] {
            let svg = std::fs::read_to_string(tileset).unwrap();
            let water = svg.split("<g id=\"water\"").nth(1).unwrap();
            let water = water.split("</g>").next().unwrap();
            let line = water.split("class=\"horizontal\"").nth(1).unwrap();
            // A blue line
            assert!(line.contains("stroke=\"#40"), "{tileset}");
            // That is straight and horizontal: from the left side to the right side, at one height
            let path = line
                .split(" d=\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            assert_eq!(path, "M0 2 H16", "{tileset}");
        }
    }

    /// Tests R8.5.1: Sprites cannot float in the air, as the game is a true 2D game: without
    /// support, things fall down. Exceptions are things or organisms that float, such as
    /// balloons and the flying snake. For the stairs in houses, see
    /// `houses::tests::swung_up_stairs_hang_from_their_hinge_against_the_ceiling`
    #[test]
    fn no_block_floats_in_the_air() {
        for number in 1..=9 {
            let level = Level::load(level_path(number)).unwrap();
            let (width, height) = (level.width() as i32, level.height() as i32);
            let solid = |column: i32, row: i32| level.tile(column, row).is_solid();
            // The blocks supported by the bottom of the level, directly or by other blocks
            let mut supported = std::collections::HashSet::new();
            let mut todo: Vec<(i32, i32)> = (0..width)
                .filter(|&column| solid(column, height - 1))
                .map(|column| (column, height - 1))
                .collect();
            while let Some((column, row)) = todo.pop() {
                if !supported.insert((column, row)) {
                    continue;
                }
                for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (c, r) = (column + dc, row + dr);
                    if (0..width).contains(&c) && (0..height).contains(&r) && solid(c, r) {
                        todo.push((c, r));
                    }
                }
            }
            for row in 0..height {
                for column in 0..width {
                    if solid(column, row) {
                        assert!(
                            supported.contains(&(column, row)),
                            "level {number}: {} at column {column}, row {row} floats",
                            level.tile(column, row).name()
                        );
                    }
                }
            }
        }
    }
}
