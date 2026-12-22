//! Images and the sprites made from them.

use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::tile_center;
use crate::svg::{SVG_SCALE, svg_to_image};
use bevy::prelude::*;

/// The images used in the game
#[derive(Resource, Debug, Clone, Default)]
pub struct GameAssets {
    pub tileset: Handle<Image>,
    pub tileset_layout: Handle<TextureAtlasLayout>,
    /// The animation frames of the player, with its track at different positions
    pub player_frames: Vec<Handle<Image>>,
    /// The animation frames of the Magic Mushroom item, with its track at different positions
    pub magic_mushroom_frames: Vec<Handle<Image>>,
    pub walk_enemy: Handle<Image>,
    /// The star item
    pub star: Handle<Image>,
    /// The fire flower item
    pub fire_flower: Handle<Image>,
    /// What a solid player shoots
    pub fire_ball: Handle<Image>,
    /// The extra life item
    pub extra_life: Handle<Image>,
    /// The `plant_enemy`, that lives in a pipe with an enemy
    pub plant_enemy: Handle<Image>,
    pub shell_enemy: Handle<Image>,
    pub shell_enemy_shell: Handle<Image>,
    pub beetle_enemy: Handle<Image>,
    pub beetle_enemy_shell: Handle<Image>,
    pub flying_shell_enemy: Handle<Image>,
    pub spike_enemy: Handle<Image>,
    pub fish_enemy: Handle<Image>,
    pub squid_enemy: Handle<Image>,
    pub bullet_enemy: Handle<Image>,
    pub lava_ball_enemy: Handle<Image>,
    pub fire_bar_enemy: Handle<Image>,
    pub hammer_enemy: Handle<Image>,
    pub cloud_enemy: Handle<Image>,
    pub boss_enemy: Handle<Image>,
    /// What enemies throw
    pub hammer: Handle<Image>,
    pub boss_fire: Handle<Image>,
    /// The sound played when a player that is invincible by a star kills an enemy
    pub star_kill_sound: Handle<AudioSource>,
    /// The music played while the player is invincible by a star
    pub star_power_music: Handle<AudioSource>,
    /// The sad music on the 'Game Over' screen
    pub game_over_music: Handle<AudioSource>,
    /// The sound played when the player takes an extra life
    pub extra_life_sound: Handle<AudioSource>,
    /// The animation frames of player 1, filled in, with its moving outline
    pub player_solid_frames: Vec<Handle<Image>>,
    /// The animation frames of player 2, Drabk, and of Drabk filled in
    pub player_2_frames: Vec<Handle<Image>>,
    pub player_2_solid_frames: Vec<Handle<Image>>,
    /// The animation frames of the enemies with a moving outline, per `MovingSprite`
    pub moving_outline_frames: Vec<Vec<Handle<Image>>>,
    /// The song played when the player died
    pub death_music: Handle<AudioSource>,
    /// The sound played when the player is hit, yet invincible
    pub hit_sound: Handle<AudioSource>,
    /// The sound played when the player takes a Magic Mushroom and grows
    pub grow_sound: Handle<AudioSource>,
    /// The sound played when the player jumps on an enemy
    pub stomp_sound: Handle<AudioSource>,
    /// The sound played when the player bumps a brick away
    pub brick_sound: Handle<AudioSource>,
    /// The song played when a level is cleared
    pub level_cleared_music: Handle<AudioSource>,
    /// The song played when the game is won
    pub game_won_music: Handle<AudioSource>,
}

/// The player and items are shown big, so their images are drawn at this many pixels per SVG unit
pub const PLAYER_SVG_SCALE: f32 = 16.0;

/// The number of animation frames of the player's track
pub const TRACK_FRAMES: usize = 48;

/// The length of one dash of the player's track, in pixels, as in `player_1.svg`
pub const TRACK_DASH: f32 = 6.0;

/// The image of player 1, Yendred, of which the outline looks like the track of a tank
const PLAYER_SVG: &str = include_str!("../assets/sprites/player_1.svg");

/// The image of the Magic Mushroom item, of which the outline looks like the track of a tank
const MAGIC_MUSHROOM_SVG: &str = include_str!("../assets/sprites/magic_mushroom.svg");

/// The image of player 1, filled in, with its moving outline
const PLAYER_SOLID_SVG: &str = include_str!("../assets/sprites/player_1_solid.svg");

/// The images of player 2, Drabk, and of Drabk filled in
const PLAYER_2_SVG: &str = include_str!("../assets/sprites/player_2.svg");
const PLAYER_2_SOLID_SVG: &str = include_str!("../assets/sprites/player_2_solid.svg");

/// The distance after which the track looks the same again, in pixels:
/// a thick dash and a thin dash
#[must_use]
pub fn track_period() -> f32 {
    2.0 * TRACK_DASH
}

/// An image with a track, with its track moved along the outline over a distance.
/// A positive distance moves the track clockwise
///
/// # Panics
///
/// When a dash offset in the image is not a number
#[must_use]
pub fn track_svg(source: &str, distance: f32) -> String {
    use std::fmt::Write;
    let mut parts = source.split("<path");
    let mut svg = parts.next().unwrap().to_string();
    for part in parts {
        let Some((before, after)) = part.split_once("stroke-dashoffset=\"") else {
            svg += "<path";
            svg += part;
            continue;
        };
        let (offset, rest) = after.split_once('"').unwrap();
        let offset: f32 = offset.parse().unwrap();
        // Adding 0.0 turns -0.0 into 0.0
        let offset = (offset - distance).rem_euclid(track_period()) + 0.0;
        // A dashed line that shows no dash is left out: drawing it gives a warning
        if !shows_a_dash(offset, path_length(part)) {
            svg += &part[part.find("/>").map_or(part.len(), |end| end + 2)..];
            continue;
        }
        let _ = write!(svg, "<path{before}stroke-dashoffset=\"{offset}\"{rest}");
    }
    svg
}

/// The length of the lines of an SVG path element, of which the path data has only M and L
fn path_length(element: &str) -> f32 {
    let data = element.split(" d=\"").nth(1).unwrap_or_default();
    let numbers: Vec<f32> = data
        .split('"')
        .next()
        .unwrap()
        .replace(['M', 'L', 'Z'], " ")
        .split_whitespace()
        .filter_map(|number| number.parse().ok())
        .collect();
    let (pairs, _) = numbers.as_chunks::<2>();
    pairs
        .iter()
        .map(|&[x, y]| Vec2::new(x, y))
        .collect::<Vec<_>>()
        .windows(2)
        .map(|pair| pair[0].distance(pair[1]))
        .sum()
}

/// Does a dashed line of a moving outline show a dash?
/// Its dashes start `offset` into the pattern of a dash and a gap, each `TRACK_DASH` long
#[must_use]
pub fn shows_a_dash(offset: f32, length: f32) -> bool {
    let offset = offset.rem_euclid(track_period());
    offset < TRACK_DASH || track_period() - offset < length
}

/// The animation frame of the player's track, after it moved over a distance
#[must_use]
pub fn track_frame(distance: f32) -> usize {
    let fraction = distance.rem_euclid(track_period()) / track_period();
    (fraction * TRACK_FRAMES as f32).floor() as usize % TRACK_FRAMES
}

/// All animation frames of an image with a track, drawn
fn draw_track_frames(source: &str) -> Vec<Image> {
    draw_track_frames_at(source, PLAYER_SVG_SCALE)
}

/// All animation frames of an image with a track, drawn with `scale` pixels per SVG unit
fn draw_track_frames_at(source: &str, scale: f32) -> Vec<Image> {
    (0..TRACK_FRAMES)
        .map(|frame| {
            let distance = frame as f32 * track_period() / TRACK_FRAMES as f32;
            let svg = track_svg(source, distance);
            svg_to_image(svg.as_bytes(), scale).expect("The image is valid")
        })
        .collect()
}

/// The animation frames of the enemies with a moving outline, drawn only once
static MOVING_OUTLINE_IMAGES: std::sync::LazyLock<Vec<Vec<Image>>> =
    std::sync::LazyLock::new(|| {
        crate::enemies::MovingSprite::ALL
            .iter()
            .map(|sprite| draw_track_frames_at(sprite.svg(), SVG_SCALE))
            .collect()
    });

/// The animation frames of the player and the Magic Mushroom, drawn only once
static TRACK_FRAME_IMAGES: std::sync::LazyLock<[Vec<Image>; 5]> = std::sync::LazyLock::new(|| {
    [
        draw_track_frames(PLAYER_SVG),
        draw_track_frames(MAGIC_MUSHROOM_SVG),
        draw_track_frames(PLAYER_SOLID_SVG),
        draw_track_frames(PLAYER_2_SVG),
        draw_track_frames(PLAYER_2_SOLID_SVG),
    ]
});

/// All animation frames of an image with a track:
/// 0 is player 1, 1 is the Magic Mushroom, 2 is the solid player 1, 3 is player 2, 4 is the solid player 2
fn track_frames(which: usize, images: &mut Assets<Image>) -> Vec<Handle<Image>> {
    TRACK_FRAME_IMAGES[which]
        .iter()
        .map(|image| images.add(image.clone()))
        .collect()
}

/// Load the images
pub fn load_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut images: ResMut<Assets<Image>>,
) {
    let tile_count = (Tile::ALL.len() - 1 + GROUND_EDGES_COUNT) as u32;
    let tile_pixels = (TILE_SIZE * SVG_SCALE) as u32;
    let layout =
        TextureAtlasLayout::from_grid(UVec2::splat(tile_pixels), tile_count, 1, None, None);
    commands.insert_resource(GameAssets {
        tileset: asset_server.load("levels/tileset.svg"),
        tileset_layout: layouts.add(layout),
        player_frames: track_frames(0, &mut images),
        magic_mushroom_frames: track_frames(1, &mut images),
        walk_enemy: asset_server.load("sprites/walk_enemy.svg"),
        star: asset_server.load("sprites/star.svg"),
        fire_flower: asset_server.load("sprites/fire_flower.svg"),
        fire_ball: asset_server.load("sprites/fire_ball.svg"),
        extra_life: asset_server.load("sprites/extra_life.svg"),
        plant_enemy: asset_server.load("sprites/plant_enemy.svg"),
        shell_enemy: asset_server.load("sprites/shell_enemy.svg"),
        shell_enemy_shell: asset_server.load("sprites/shell_enemy_shell.svg"),
        beetle_enemy: asset_server.load("sprites/beetle_enemy.svg"),
        beetle_enemy_shell: asset_server.load("sprites/beetle_enemy_shell.svg"),
        flying_shell_enemy: asset_server.load("sprites/flying_shell_enemy.svg"),
        spike_enemy: asset_server.load("sprites/spike_enemy.svg"),
        fish_enemy: asset_server.load("sprites/fish_enemy.svg"),
        squid_enemy: asset_server.load("sprites/squid_enemy.svg"),
        bullet_enemy: asset_server.load("sprites/bullet_enemy.svg"),
        lava_ball_enemy: asset_server.load("sprites/lava_ball_enemy.svg"),
        fire_bar_enemy: asset_server.load("sprites/fire_bar_enemy.svg"),
        hammer_enemy: asset_server.load("sprites/hammer_enemy.svg"),
        cloud_enemy: asset_server.load("sprites/cloud_enemy.svg"),
        boss_enemy: asset_server.load("sprites/boss_enemy.svg"),
        hammer: asset_server.load("sprites/hammer.svg"),
        boss_fire: asset_server.load("sprites/boss_fire.svg"),
        star_kill_sound: asset_server.load("sounds/star_kill.ogg"),
        star_power_music: asset_server.load("music/star_power.ogg"),
        game_over_music: asset_server.load("music/game_over.ogg"),
        extra_life_sound: asset_server.load("sounds/extra_life.ogg"),
        player_solid_frames: track_frames(2, &mut images),
        player_2_frames: track_frames(3, &mut images),
        player_2_solid_frames: track_frames(4, &mut images),
        moving_outline_frames: MOVING_OUTLINE_IMAGES
            .iter()
            .map(|frames| {
                frames
                    .iter()
                    .map(|image| images.add(image.clone()))
                    .collect()
            })
            .collect(),
        death_music: asset_server.load("music/death.ogg"),
        hit_sound: asset_server.load("sounds/hit.ogg"),
        grow_sound: asset_server.load("sounds/grow.ogg"),
        stomp_sound: asset_server.load("sounds/stomp.ogg"),
        brick_sound: asset_server.load("sounds/brick.ogg"),
        level_cleared_music: asset_server.load("music/level_cleared.ogg"),
        game_won_music: asset_server.load("music/game_won.ogg"),
    });
}

/// The sides of a ground block that show a line: those without ground next to it
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // One for every side
pub struct GroundEdges {
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
    pub left: bool,
}

/// The number of kinds of ground blocks in the game: one for every combination of sides
pub const GROUND_EDGES_COUNT: usize = 16;

impl GroundEdges {
    /// The index of the image of this kind of ground block, in the tileset of the game:
    /// after the tiles, where the bits of the index are 1 top, 2 right, 4 bottom, 8 left
    #[must_use]
    pub fn atlas_index(self) -> usize {
        Tile::ALL.len() - 1
            + usize::from(self.top)
            + 2 * usize::from(self.right)
            + 4 * usize::from(self.bottom)
            + 8 * usize::from(self.left)
    }
}

/// The sides of a ground block that show a line: those without ground next to it.
/// The sides of the level and what is below the level count as ground
#[must_use]
pub fn ground_edges(level: &Level, column: i32, row: i32) -> GroundEdges {
    let width = level.width() as i32;
    let height = level.height() as i32;
    let ground = |column: i32, row: i32| {
        if row < 0 {
            return false;
        }
        if column < 0 || column >= width || row >= height {
            return true;
        }
        level.tile(column, row) == Tile::Ground
    };
    GroundEdges {
        top: !ground(column, row - 1),
        right: !ground(column + 1, row),
        bottom: !ground(column, row + 1),
        left: !ground(column - 1, row),
    }
}

/// Empty tiles are hidden, and so is the inside of the ground, which shows no lines
#[must_use]
pub fn visibility_at(level: &Level, column: i32, row: i32) -> Visibility {
    let tile = level.tile(column, row);
    if tile == Tile::Ground && ground_edges(level, column, row) == GroundEdges::default() {
        Visibility::Hidden
    } else {
        tile_visibility(tile)
    }
}

/// The index in the tileset of the game of the image of a tile at a place in a level
#[must_use]
pub fn atlas_index_at(level: &Level, column: i32, row: i32) -> usize {
    let tile = level.tile(column, row);
    if tile == Tile::Ground {
        ground_edges(level, column, row).atlas_index()
    } else {
        tile.atlas_index().unwrap_or(0)
    }
}

/// The position of a tile in a level
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct TileCell {
    pub column: usize,
    pub row: usize,
}

/// A sprite of an image, shown at the size of one tile
#[must_use]
pub fn sprite_of(image: &Handle<Image>) -> Sprite {
    Sprite {
        custom_size: Some(Vec2::splat(TILE_SIZE)),
        ..Sprite::from_image(image.clone())
    }
}

/// The sprite of a tile. Empty tiles get the first image, but are hidden.
#[must_use]
pub fn tile_sprite(assets: &GameAssets, tile: Tile) -> Sprite {
    Sprite {
        custom_size: Some(Vec2::splat(TILE_SIZE)),
        ..Sprite::from_atlas_image(
            assets.tileset.clone(),
            TextureAtlas {
                layout: assets.tileset_layout.clone(),
                index: tile.atlas_index().unwrap_or(0),
            },
        )
    }
}

/// Empty tiles are hidden
#[must_use]
pub fn tile_visibility(tile: Tile) -> Visibility {
    if tile == Tile::Empty {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    }
}

/// Spawn a sprite for every cell of the level, as children of a parent
pub fn spawn_tiles(commands: &mut Commands, level: &Level, assets: &GameAssets, parent: Entity) {
    for row in 0..level.height() {
        for column in 0..level.width() {
            let tile = level.tile(column as i32, row as i32);
            let mut sprite = tile_sprite(assets, tile);
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = atlas_index_at(level, column as i32, row as i32);
            }
            commands.spawn((
                ChildOf(parent),
                TileCell { column, row },
                sprite,
                visibility_at(level, column as i32, row as i32),
                Transform::from_translation(tile_center(level, column, row).extend(0.0)),
            ));
        }
    }
}

/// Make the tile sprites show the tiles of the level
pub fn refresh_tiles(level: &Level, tiles: &mut Query<(&TileCell, &mut Sprite, &mut Visibility)>) {
    for (cell, mut sprite, mut visibility) in tiles.iter_mut() {
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = atlas_index_at(level, cell.column as i32, cell.row as i32);
        }
        *visibility = visibility_at(level, cell.column as i32, cell.row as i32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    /// Tests R7.8: The ground is shown as its outline only, not its insides:
    /// a ground block shows a line only at its sides where there is no ground next to it
    #[test]
    fn the_ground_is_shown_as_its_outline_only() {
        let mut level = Level::new(5, 4);
        for column in 0..5 {
            for row in 2..4 {
                level.set_tile(column, row, Tile::Ground);
            }
        }
        level.set_tile(2, 1, Tile::Ground);
        // A ground block with ground at its left, right and below: only a line at its top
        assert_eq!(
            ground_edges(&level, 1, 2),
            GroundEdges {
                top: true,
                right: false,
                bottom: false,
                left: false
            }
        );
        // A ground block on top of the hill: lines at its top, left and right
        assert_eq!(
            ground_edges(&level, 2, 1),
            GroundEdges {
                top: true,
                right: true,
                bottom: false,
                left: true
            }
        );
        // Below the hill, inside the ground, and at the sides and the bottom of the level: no lines
        assert_eq!(ground_edges(&level, 2, 2), GroundEdges::default());
        assert_eq!(ground_edges(&level, 0, 3), GroundEdges::default());
        // Above the level is no ground
        level.set_tile(4, 0, Tile::Ground);
        assert!(ground_edges(&level, 4, 0).top);
        // Each kind of ground block has its own image
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        for index in 0..16 {
            assert!(tileset.contains(&format!(r#"id="ground_edges_{index}""#)));
        }
        let a = ground_edges(&level, 1, 2).atlas_index();
        let b = ground_edges(&level, 2, 1).atlas_index();
        assert_ne!(a, b);
        assert!(a >= Tile::ALL.len() - 1);
    }

    /// Tests R8.5: There are only two power-ups: the Magic Mushroom and the extra life.
    /// There is no fire flower and no star
    #[test]
    fn there_is_no_fire_flower_and_no_star() {
        for path in [
            "assets/sprites/fire_flower.svg",
            "assets/sprites/fire_ball.svg",
            "assets/sprites/star.svg",
            "assets/sprites/player_1_solid.svg",
            "assets/sprites/player_2_solid.svg",
            "assets/music/star_power.ogg",
        ] {
            assert!(!std::path::Path::new(path).exists(), "{path}");
        }
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        assert!(!tileset.contains("star_block"));
    }

    #[test]
    fn assets_are_loaded_at_startup() {
        let app = test_app();
        assert!(app.world().get_resource::<GameAssets>().is_some());
    }

    #[test]
    fn empty_tiles_are_hidden() {
        assert_eq!(tile_visibility(Tile::Empty), Visibility::Hidden);
        assert_eq!(tile_visibility(Tile::Brick), Visibility::Inherited);
    }

    #[test]
    fn tile_sprite_uses_the_atlas_index() {
        let sprite = tile_sprite(&GameAssets::default(), Tile::Brick);
        assert_eq!(sprite.custom_size, Some(Vec2::splat(TILE_SIZE)));
        assert_eq!(sprite.texture_atlas.unwrap().index, 1);
    }

    #[test]
    fn sprites_have_the_size_of_a_tile() {
        let sprite = sprite_of(&Handle::default());
        assert_eq!(sprite.custom_size, Some(Vec2::splat(TILE_SIZE)));
    }
    /// The values of an attribute in an SVG file, such as all stroke colors
    fn attribute_values(svg: &str, attribute: &str) -> Vec<String> {
        svg.split(&format!(" {attribute}=\""))
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap().to_string())
            .collect()
    }

    /// The part of the tileset of the tile with an id, such as 'ground'
    fn tile_group(svg: &str, id: &str) -> String {
        let start = svg.find(&format!("<g id=\"{id}\"")).unwrap();
        svg[start..].split("</g>").next().unwrap().to_string()
    }

    /// The brightness of a color such as '#c06020'
    fn brightness(color: &str) -> f32 {
        let color = Srgba::hex(color).unwrap();
        color.red + color.green + color.blue
    }

    /// Tests R7.1: Different tiles have different colors, to distinguish them
    #[test]
    fn every_tile_has_its_own_colors() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let groups: std::collections::HashSet<_> = svg
            .split("<g ")
            .skip(1)
            // The kinds of ground blocks are all ground
            .filter(|group| !group.starts_with(r#"id="ground_edges_"#))
            .map(|group| {
                let content = group.split_once(' ').unwrap().1;
                attribute_values(content, "stroke").join(",")
            })
            .collect();
        assert_eq!(groups.len(), Tile::ALL.len() - 1);
    }

    /// Tests R5.3: Vertical lines are always darker than horizontal lines, in every sprite and tile,
    #[test]
    fn horizontal_outlines_of_blocks_are_lighter() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        for id in [
            "ground",
            "brick",
            "question",
            "hard_block",
            "pipe_top_left",
            "pipe_top_right",
            "finish",
        ] {
            let group = tile_group(&svg, id);
            let strokes = attribute_values(&group, "stroke");
            let (vertical, horizontal) = (&strokes[0], &strokes[1]);
            assert!(group.contains(r#"class="horizontal""#), "{id}");
            assert!(brightness(horizontal) > brightness(vertical), "{id}");
        }
    }

    /// Tests R7.5: The lower vertical part of a pipe is a bit darker than its upper part
    #[test]
    fn lower_part_of_a_pipe_is_darker() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        for (top, lower) in [
            ("pipe_top_left", "pipe_left"),
            ("pipe_top_right", "pipe_right"),
        ] {
            let top_color = attribute_values(&tile_group(&svg, top), "stroke")[0].clone();
            let lower_color = attribute_values(&tile_group(&svg, lower), "stroke")[0].clone();
            assert!(brightness(&lower_color) < brightness(&top_color), "{lower}");
        }
    }

    #[test]
    fn sprites_have_thick_outlines() {
        // The player has a thin track instead
        {
            let path = "assets/levels/tileset.svg";
            let svg = std::fs::read_to_string(path).unwrap();
            let widths: Vec<f32> = attribute_values(&svg, "stroke-width")
                .iter()
                .map(|width| width.parse().unwrap())
                .collect();
            assert!(widths.iter().any(|&width| width >= 1.5), "{path}");
        }
    }

    /// Tests R5.2: Every sprite and tile is only an outline, without lines inside it
    #[test]
    fn every_tile_is_only_an_outline() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let tiles: Vec<&str> = svg.split("<g ").skip(1).collect();
        // The tiles, and the kinds of ground blocks of the game
        assert_eq!(tiles.len(), Tile::ALL.len() - 1 + GROUND_EDGES_COUNT);
        for tile in tiles {
            let content = tile
                .split_once('>')
                .unwrap()
                .1
                .split("</g>")
                .next()
                .unwrap();
            // At most a horizontal and a vertical part, without anything filled.
            // The tiles of enemies are their outlines, of which every line has its own color
            if !content.contains("class=\"segment\"") {
                assert!(content.matches('<').count() <= 2, "{tile}");
            }
            assert!(tile.contains(r#"fill="none""#), "{tile}");
        }
    }

    /// Tests R2.14: The game runs without warnings
    #[test]
    fn every_dashed_line_of_a_moving_outline_shows_a_dash() {
        // A dashed line that shows no dash gives a warning when it is drawn
        let sources: Vec<&str> = crate::enemies::MovingSprite::ALL
            .iter()
            .map(|sprite| sprite.svg())
            .chain([
                PLAYER_SVG,
                PLAYER_SOLID_SVG,
                PLAYER_2_SVG,
                PLAYER_2_SOLID_SVG,
                MAGIC_MUSHROOM_SVG,
            ])
            .collect();
        for source in sources {
            for frame in 0..TRACK_FRAMES {
                let distance = frame as f32 * track_period() / TRACK_FRAMES as f32;
                let svg = track_svg(source, distance);
                for path in svg.split("<path").skip(1) {
                    let Some(offset) = path.split("stroke-dashoffset=\"").nth(1) else {
                        continue;
                    };
                    let offset: f32 = offset.split('"').next().unwrap().parse().unwrap();
                    let numbers: Vec<f32> = path
                        .split(" d=\"")
                        .nth(1)
                        .unwrap()
                        .split('"')
                        .next()
                        .unwrap()
                        .replace(['M', 'L'], " ")
                        .split_whitespace()
                        .map(|number| number.parse().unwrap())
                        .collect();
                    let length = Vec2::new(numbers[0], numbers[1])
                        .distance(Vec2::new(numbers[2], numbers[3]));
                    assert!(shows_a_dash(offset, length), "{offset} {length}");
                }
            }
        }
    }

    #[test]
    fn track_dashes_are_long_and_move_smoothly() {
        assert_eq!(TRACK_DASH, 6.0);
        // A frame for every 0.25 pixel that the track moves
        assert_eq!(track_period() / TRACK_FRAMES as f32, 0.25);
    }

    #[test]
    fn track_frames_repeat() {
        assert_eq!(track_frame(0.0), 0);
        assert_eq!(track_frame(track_period() / 2.0), TRACK_FRAMES / 2);
        assert_eq!(track_frame(track_period()), 0);
        assert_eq!(
            track_frame(-track_period() / TRACK_FRAMES as f32),
            TRACK_FRAMES - 1
        );
    }

    #[test]
    fn all_track_frames_are_loaded() {
        let app = test_app();
        let assets = app.world().resource::<GameAssets>();
        assert_eq!(assets.player_frames.len(), TRACK_FRAMES);
        let images = app.world().resource::<Assets<Image>>();
        assert_eq!(
            images.get(&assets.player_frames[0]).unwrap().width(),
            16 * PLAYER_SVG_SCALE as u32
        );
    }

    #[test]
    fn walk_enemy_is_purple_darker_vertically_and_darker_than_blocks() {
        let svg = std::fs::read_to_string("assets/sprites/walk_enemy.svg").unwrap();
        let strokes = attribute_values(&svg, "stroke");
        let (vertical, horizontal) = (&strokes[0], &strokes[1]);
        let color = Srgba::hex(vertical).unwrap();
        assert!(
            color.blue > color.green && color.red > color.green,
            "{vertical}"
        );
        assert!(brightness(vertical) < brightness(horizontal));
        // Darker than the lighter color of every block
        assert!(brightness(horizontal) < brightness("#59eb59"));
    }

    #[test]
    fn all_magic_mushroom_frames_are_loaded() {
        let app = test_app();
        let assets = app.world().resource::<GameAssets>();
        assert_eq!(assets.magic_mushroom_frames.len(), TRACK_FRAMES);
        assert_ne!(assets.magic_mushroom_frames[0], assets.player_frames[0]);
    }

    #[test]
    fn sound_files_exist() {
        for path in [
            "music/death.ogg",
            "sounds/hit.ogg",
            "sounds/grow.ogg",
            "sounds/stomp.ogg",
            "sounds/brick.ogg",
            "sounds/extra_life.ogg",
            "sounds/star_kill.ogg",
            "music/star_power.ogg",
            "music/game_over.ogg",
            "music/level_cleared.ogg",
            "music/game_won.ogg",
        ] {
            assert!(std::path::Path::new("assets").join(path).exists(), "{path}");
        }
    }

    #[test]
    fn finish_blocks_are_white() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let strokes = attribute_values(&tile_group(&svg, "finish"), "stroke");
        assert!(
            strokes.iter().all(|color| brightness(color) > 2.4),
            "{strokes:?}"
        );
    }

    /// Tests R2.7: There are two players: Yendred (player 1, in reds) and Drabk (player 2, in greens)
    #[test]
    fn player_2_drabk_is_green_and_player_1_yendred_is_red() {
        let colors = |path: &str| -> Vec<Srgba> {
            let svg = std::fs::read_to_string(path).unwrap();
            attribute_values(&svg, "stroke")
                .iter()
                .map(|color| Srgba::hex(color).unwrap())
                .collect()
        };
        for color in colors("assets/sprites/player_1.svg") {
            assert!(color.red > color.green && color.red > color.blue);
        }
        for color in colors("assets/sprites/player_2.svg") {
            assert!(color.green > color.red && color.green > color.blue);
        }
    }

    /// The enemies
    const ENEMIES: [&str; 13] = [
        "shell_enemy",
        "beetle_enemy",
        "flying_shell_enemy",
        "plant_enemy",
        "hammer_enemy",
        "cloud_enemy",
        "spike_enemy",
        "fish_enemy",
        "squid_enemy",
        "bullet_enemy",
        "lava_ball_enemy",
        "fire_bar_enemy",
        "boss_enemy",
    ];

    /// The colors of an outline, flattest line first
    fn colors_by_steepness(name: &str) -> Vec<Srgba> {
        let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
        let mut segments = crate::outline::outline_segments(&svg);
        segments.sort_by(|a, b| a.steepness().total_cmp(&b.steepness()));
        segments
            .iter()
            .map(|segment| segment.color.to_srgba())
            .collect()
    }

    /// Tests R5.4: The players and the items (the Magic Mushroom, the fire flower, the star and the extra life)
    #[test]
    fn players_and_items_are_outlines_at_any_angle_darker_when_steeper() {
        for name in [
            "player_1",
            "player_2",
            "magic_mushroom",
            "fire_flower",
            "star",
            "extra_life",
        ] {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            let segments = crate::outline::outline_segments(&svg);
            assert!(segments.len() > 4, "{name}");
            for (previous, segment) in segments.iter().zip(segments.iter().cycle().skip(1)) {
                assert!(previous.end.distance(segment.start) < 0.001, "{name}");
            }
            assert!(
                segments
                    .iter()
                    .any(|segment| segment.steepness() > 0.1 && segment.steepness() < 0.9),
                "{name}"
            );
            let shade = |segment: &crate::outline::Segment| {
                let color = segment.color.to_srgba();
                color.red + color.green + color.blue
            };
            for a in &segments {
                for b in &segments {
                    if a.steepness() > b.steepness() + 0.01 {
                        assert!(shade(a) <= shade(b) + 0.001, "{name}");
                    }
                }
            }
        }
        // Yendred is in reds, Drabk in greens, the Magic Mushroom is red, the extra life green
        for name in ["player_1", "magic_mushroom"] {
            for color in colors_by_steepness(name) {
                assert!(color.red > color.green && color.red > color.blue, "{name}");
            }
        }
        for name in ["player_2", "extra_life"] {
            for color in colors_by_steepness(name) {
                assert!(
                    color.green > color.red && color.green > color.blue,
                    "{name}"
                );
            }
        }
        // The fire flower goes from yellow to red, the star from white to light red
        let flower = colors_by_steepness("fire_flower");
        let (flattest, steepest) = (flower[0], *flower.last().unwrap());
        assert!(flattest.red == 1.0 && flattest.green > 0.6 && flattest.blue < 0.2);
        assert!(steepest.red == 1.0 && steepest.green < 0.4);
        let star = colors_by_steepness("star");
        assert!(star[0].red > 0.95 && star[0].green > 0.85 && star[0].blue > 0.85);
        let steepest = star.last().unwrap();
        assert!(steepest.red == 1.0 && steepest.green < 0.75 && steepest.green > 0.4);
    }

    /// The dash offsets of the dashed lines of an image, by their path data
    fn dash_offsets(svg: &str) -> std::collections::HashMap<String, f32> {
        svg.split("<path")
            .skip(1)
            .filter_map(|path| {
                let offset = path
                    .split("stroke-dashoffset=\"")
                    .nth(1)?
                    .split('"')
                    .next()?;
                let data = path.split(" d=\"").nth(1)?.split('"').next()?;
                Some((data.to_string(), offset.parse().unwrap()))
            })
            .collect()
    }

    /// Moving clockwise lowers the offset of every dashed line that is still drawn,
    /// within one period
    fn assert_moved_along(svg: &str, distance: f32) {
        let before = dash_offsets(svg);
        let after = dash_offsets(&track_svg(svg, distance));
        assert!(!after.is_empty());
        for (data, after) in after {
            let before = before[&data];
            assert!(((before - distance).rem_euclid(track_period()) - after).abs() < 0.001);
        }
    }

    /// Tests R7.6: There is a sprite of a balloon, two blocks high and one block wide,
    /// with a rope at the bottom
    #[test]
    fn the_balloon_is_two_blocks_high_and_one_wide_with_a_rope_at_the_bottom() {
        let svg = std::fs::read_to_string("assets/sprites/balloon.svg").unwrap();
        assert_eq!(attribute_values(&svg, "width")[0], "16");
        assert_eq!(attribute_values(&svg, "height")[0], "32");
        let segments = crate::outline::outline_segments(&svg);
        // One outline, at any angle
        for (previous, segment) in segments.iter().zip(segments.iter().cycle().skip(1)) {
            assert!(previous.end.distance(segment.start) < 0.001);
        }
        // The bottom quarter is the rope: thin, in the middle
        for segment in &segments {
            for point in [segment.start, segment.end] {
                if point.y < -0.25 {
                    assert!(point.x.abs() < 0.1, "{point}");
                }
            }
        }
        // The balloon is as wide as a block
        let width = segments
            .iter()
            .map(|segment| segment.start.x)
            .fold(f32::MIN, f32::max)
            - segments
                .iter()
                .map(|segment| segment.start.x)
                .fold(f32::MAX, f32::min);
        assert!(width > 0.8 * 0.5, "{width}");
    }

    /// Tests R8.3: The Magic Mushroom is the outline of a mushroom: a round cap on a stem
    #[test]
    fn the_magic_mushroom_is_a_round_cap_on_a_stem() {
        let svg = std::fs::read_to_string("assets/sprites/magic_mushroom.svg").unwrap();
        let points: Vec<Vec2> = crate::outline::outline_segments(&svg)
            .iter()
            .map(|segment| segment.start)
            .collect();
        let width = |low: f32, high: f32| {
            let xs: Vec<f32> = points
                .iter()
                .filter(|point| (low..=high).contains(&point.y))
                .map(|point| point.x)
                .collect();
            xs.iter().copied().fold(f32::MIN, f32::max)
                - xs.iter().copied().fold(f32::MAX, f32::min)
        };
        // The cap, at the top, is much wider than the stem, at the bottom
        assert!(width(0.0, 0.5) > 1.5 * width(-0.5, -0.2));
        // The cap is round: it has lines at many angles
        let steepness: std::collections::HashSet<i32> = crate::outline::outline_segments(&svg)
            .iter()
            .filter(|segment| segment.start.y > 0.0)
            .map(|segment| (segment.steepness() * 10.0).round() as i32)
            .collect();
        assert!(steepness.len() >= 5);
    }

    #[test]
    fn the_players_and_the_magic_mushroom_have_a_moving_outline() {
        for name in [
            "player_1",
            "player_2",
            "player_1_solid",
            "player_2_solid",
            "magic_mushroom",
        ] {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            let offsets = attribute_values(&svg, "stroke-dashoffset");
            assert_eq!(
                offsets.len(),
                crate::outline::outline_segments(&svg).len(),
                "{name}"
            );
            assert!(svg.contains("stroke-width=\"0.75\""), "{name}");
        }
        // Moving clockwise lowers every offset, which stays within one period
        let player = std::fs::read_to_string("assets/sprites/player_1.svg").unwrap();
        assert_moved_along(&player, 0.5);
    }

    /// Tests R9.1: Every enemy, and what enemies throw, is an original outline,
    #[test]
    fn enemies_are_original_outlines_at_any_angle_darker_when_steeper_and_darker_than_blocks() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        // The lighter color of every block
        let block_brightness = tileset
            .split("<g ")
            .skip(1)
            .filter(|group| group.contains("class=\"horizontal\""))
            .map(|group| brightness(&attribute_values(group, "stroke")[1]))
            .fold(f32::MAX, f32::min);
        let names = ENEMIES.into_iter().chain([
            "walk_enemy",
            "shell_enemy_shell",
            "beetle_enemy_shell",
            "hammer",
            "boss_fire",
        ]);
        for name in names {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            let segments = crate::outline::outline_segments(&svg);
            assert!(segments.len() > 4, "{name}");
            // One outline: every line starts where the previous one ends
            for (previous, segment) in segments.iter().zip(segments.iter().cycle().skip(1)) {
                assert!(previous.end.distance(segment.start) < 0.001, "{name}");
            }
            // Lines at any angle, not only horizontal and vertical
            assert!(
                segments
                    .iter()
                    .any(|segment| segment.steepness() > 0.1 && segment.steepness() < 0.9),
                "{name}"
            );
            // The steeper the line, the darker, and all darker than blocks
            let shade = |segment: &crate::outline::Segment| {
                let color = segment.color.to_srgba();
                color.red + color.green + color.blue
            };
            for a in &segments {
                assert!(shade(a) < block_brightness, "{name}");
                for b in &segments {
                    if a.steepness() > b.steepness() + 0.01 {
                        assert!(shade(a) <= shade(b) + 0.001, "{name}");
                    }
                }
            }
        }
    }

    #[test]
    fn walking_enemies_have_a_moving_outline_that_moves_like_the_track_of_the_player() {
        for name in [
            "walk_enemy",
            "shell_enemy",
            "beetle_enemy",
            "spike_enemy",
            "hammer_enemy",
            "boss_enemy",
            "shell_enemy_shell",
            "beetle_enemy_shell",
        ] {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            let offsets = attribute_values(&svg, "stroke-dashoffset");
            assert_eq!(
                offsets.len(),
                crate::outline::outline_segments(&svg).len(),
                "{name}"
            );
            // Moving the track moves every dash along the outline
            assert_moved_along(&svg, 1.0);
        }
        // Enemies that fly, float or swim do not have a moving outline
        for name in [
            "flying_shell_enemy",
            "fish_enemy",
            "squid_enemy",
            "cloud_enemy",
            "bullet_enemy",
            "lava_ball_enemy",
            "fire_bar_enemy",
            "plant_enemy",
        ] {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            assert!(!svg.contains("stroke-dashoffset"), "{name}");
        }
    }

    #[test]
    fn solid_players_are_filled_in_and_keep_their_moving_outlines() {
        for (number, solid) in [(1, "player_1_solid.svg"), (2, "player_2_solid.svg")] {
            let svg = std::fs::read_to_string(format!("assets/sprites/{solid}")).unwrap();
            let outline =
                std::fs::read_to_string(format!("assets/sprites/player_{number}.svg")).unwrap();
            assert!(svg.contains("fill=\"#"), "{solid}");
            assert_eq!(
                attribute_values(&svg, "stroke-dasharray"),
                attribute_values(&outline, "stroke-dasharray"),
                "{solid}"
            );
            assert_eq!(
                attribute_values(&svg, "stroke"),
                attribute_values(&outline, "stroke")
            );
        }
    }

    /// The x coordinates of the start and end of every horizontal line in a tile
    fn horizontal_lines(tileset: &str, id: &str) -> Vec<(f32, f32)> {
        let group = tile_group(tileset, id);
        let path = group
            .split("class=\"horizontal\"")
            .nth(1)
            .unwrap()
            .split("d=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .to_string();
        path.split('M')
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let numbers: Vec<f32> = line
                    .replace('L', " ")
                    .split_whitespace()
                    .map(|number| number.parse().unwrap())
                    .collect();
                (numbers[0].min(numbers[2]), numbers[0].max(numbers[2]))
            })
            .collect()
    }

    /// Tests R7.3: There are two kinds of pipes: empty pipes and pipes with an enemy
    #[test]
    fn a_pipe_with_an_enemy_has_a_hole_in_the_middle_for_the_plant_enemy() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        // The top line of the pipe, at y = 1, ends left of the hole and starts right of it
        let left_end = horizontal_lines(&tileset, "enemy_pipe_top_left")[0].1;
        let right_start = 16.0 + horizontal_lines(&tileset, "enemy_pipe_top_right")[0].0;
        let plant = std::fs::read_to_string("assets/sprites/plant_enemy.svg").unwrap();
        let plant_width: f32 = attribute_values(&plant, "width")[0].parse().unwrap();
        // The pipe's lines are 1.5 pixels wide
        assert!(right_start - left_end - 1.5 >= plant_width);
        assert_eq!(f32::midpoint(left_end, right_start), 16.0);
        // The pipe without an enemy has no hole
        assert!(horizontal_lines(&tileset, "pipe_top_left")[0].1 >= 16.0);
    }

    /// The vertical lines of a tile, as (x, top, bottom)
    fn vertical_lines(tileset: &str, id: &str) -> Vec<(f32, f32, f32)> {
        let group = tile_group(tileset, id);
        let path = group
            .split("class=\"vertical\"")
            .nth(1)
            .unwrap()
            .split("d=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .to_string();
        path.split('M')
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let numbers: Vec<f32> = line
                    .replace('L', " ")
                    .split_whitespace()
                    .map(|number| number.parse().unwrap())
                    .collect();
                (
                    numbers[0],
                    numbers[1].min(numbers[3]),
                    numbers[1].max(numbers[3]),
                )
            })
            .collect()
    }

    /// Tests R7.4: Below the hole, a pipe with an enemy has a space for the `plant_enemy`, as deep as the plant
    #[test]
    fn a_pipe_with_an_enemy_has_a_space_for_the_plant_enemy() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let left_end = horizontal_lines(&tileset, "enemy_pipe_top_left")[0].1;
        let right_start = horizontal_lines(&tileset, "enemy_pipe_top_right")[0].0;
        // The sides of the space go down from the sides of the hole, through the top tiles
        assert!(vertical_lines(&tileset, "enemy_pipe_top_left").contains(&(left_end, 1.0, 16.0)));
        assert!(vertical_lines(&tileset, "enemy_pipe_top_right").contains(&(
            right_start,
            1.0,
            16.0
        )));
        // Below the top tiles, the sides go on until the bottom of the space
        let depth = crate::plant_enemy::PLANT_HEIGHT + crate::plant_enemy::PLANT_SINK - 16.0;
        let left = vertical_lines(&tileset, "enemy_pipe_left");
        let side = left.iter().find(|line| line.0 == left_end).unwrap();
        assert_eq!(side.1, 0.0);
        assert!(side.2 > depth);
        let right = vertical_lines(&tileset, "enemy_pipe_right");
        assert!(
            right
                .iter()
                .any(|line| line.0 == right_start && line.2 == side.2)
        );
        // The bottom of the space is a horizontal line, from side to side
        assert_eq!(
            horizontal_lines(&tileset, "enemy_pipe_left"),
            vec![(left_end, 16.0)]
        );
        assert_eq!(
            horizontal_lines(&tileset, "enemy_pipe_right"),
            vec![(0.0, right_start)]
        );
    }

    /// The ids of the tiles of a tileset, in order
    fn tile_ids(svg: &str) -> Vec<String> {
        attribute_values(svg, "id")
    }

    /// Tests R11.5: In level design, with Tiled, the tiles show what they will be in the game
    #[test]
    fn the_tileset_for_level_design_has_the_same_tiles_with_information_inside() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let design = std::fs::read_to_string("assets/levels/tileset_design.svg").unwrap();
        // The game has kinds of ground blocks too, after the tiles
        let game_tiles: Vec<String> = tile_ids(&tileset)
            .into_iter()
            .filter(|id| !id.starts_with("ground_edges_"))
            .collect();
        assert_eq!(tile_ids(&design), game_tiles);
        // Blocks are filled in
        for id in ["ground", "hard_block", "brick"] {
            assert!(tile_group(&design, id).contains("fill-opacity"), "{id}");
            assert!(!tile_group(&tileset, id).contains("fill-opacity"), "{id}");
        }
        // The kinds of question blocks look different
        let mut letters = std::collections::HashSet::new();
        for id in [
            "question",
            "power_up_block",
            "star_block",
            "extra_life_block",
        ] {
            let group = tile_group(&design, id);
            let letter = group
                .split("<text")
                .nth(1)
                .unwrap()
                .split('>')
                .nth(1)
                .unwrap();
            letters.insert(letter.split('<').next().unwrap().to_string());
        }
        assert_eq!(letters.len(), 4);
        // Enemies are fully filled in, in their own color
        for id in [
            "walk_enemy",
            "shell_enemy",
            "beetle_enemy",
            "flying_shell_enemy",
            "spike_enemy",
            "fish_enemy",
            "squid_enemy",
            "bullet_enemy",
            "lava_ball_enemy",
            "fire_bar_enemy",
            "hammer_enemy",
            "cloud_enemy",
            "boss_enemy",
        ] {
            let group = tile_group(&design, id);
            let color = attribute_values(&group, "stroke")[0].clone();
            assert!(group.contains(&format!("fill=\"{color}\"")), "{id}");
            assert!(
                !tile_group(&tileset, id).contains(&format!("fill=\"{color}\"")),
                "{id}"
            );
        }
    }
}
