//! Images and the sprites made from them.

use crate::app_state::AppState;
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::tile_center;
use crate::svg::SVG_SCALE;
use bevy::prelude::*;

/// The images used in the game
#[derive(Resource, Debug, Clone, Default)]
pub struct GameAssets {
    pub tileset: Handle<Image>,
    pub tileset_layout: Handle<TextureAtlasLayout>,
    pub player: Handle<Image>,
    pub walk_enemy: Handle<Image>,
}

/// Load the images
pub fn load_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let tile_count = Tile::ALL.len() as u32 - 1;
    let tile_pixels = (TILE_SIZE * SVG_SCALE) as u32;
    let layout =
        TextureAtlasLayout::from_grid(UVec2::splat(tile_pixels), tile_count, 1, None, None);
    commands.insert_resource(GameAssets {
        tileset: asset_server.load("levels/tileset.svg"),
        tileset_layout: layouts.add(layout),
        player: asset_server.load("sprites/player.svg"),
        walk_enemy: asset_server.load("sprites/walk_enemy.svg"),
    });
}

/// The position of a tile in a level
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct TileCell {
    pub column: usize,
    pub row: usize,
}

/// A sprite of an image, shown at the size of one tile
pub fn sprite_of(image: &Handle<Image>) -> Sprite {
    Sprite {
        custom_size: Some(Vec2::splat(TILE_SIZE)),
        ..Sprite::from_image(image.clone())
    }
}

/// The sprite of a tile. Empty tiles get the first image, but are hidden.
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
pub fn tile_visibility(tile: Tile) -> Visibility {
    if tile == Tile::Empty {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    }
}

/// Spawn a sprite for every cell of the level, removed when leaving the state
pub fn spawn_tiles(commands: &mut Commands, level: &Level, assets: &GameAssets, state: AppState) {
    for row in 0..level.height() {
        for column in 0..level.width() {
            let tile = level.tile(column as i32, row as i32);
            commands.spawn((
                DespawnOnExit(state),
                TileCell { column, row },
                tile_sprite(assets, tile),
                tile_visibility(tile),
                Transform::from_translation(tile_center(level, column, row).extend(0.0)),
            ));
        }
    }
}

/// Make the tile sprites show the tiles of the level
pub fn refresh_tiles(level: &Level, tiles: &mut Query<(&TileCell, &mut Sprite, &mut Visibility)>) {
    for (cell, mut sprite, mut visibility) in tiles.iter_mut() {
        let tile = level.tile(cell.column as i32, cell.row as i32);
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = tile.atlas_index().unwrap_or(0);
        }
        *visibility = tile_visibility(tile);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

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

    #[test]
    fn every_tile_has_its_own_color() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let colors: std::collections::HashSet<_> =
            attribute_values(&svg, "stroke").into_iter().collect();
        assert_eq!(colors.len(), Tile::ALL.len() - 1);
    }

    #[test]
    fn sprites_have_thick_outlines() {
        for path in [
            "assets/levels/tileset.svg",
            "assets/sprites/player.svg",
            "assets/sprites/walk_enemy.svg",
        ] {
            let svg = std::fs::read_to_string(path).unwrap();
            let widths = attribute_values(&svg, "stroke-width");
            assert!(!widths.is_empty());
            for width in widths {
                assert!(width.parse::<f32>().unwrap() >= 1.5, "{path}");
            }
        }
    }

    #[test]
    fn every_tile_is_one_outline() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let tiles: Vec<&str> = svg.split("<g ").skip(1).collect();
        assert_eq!(tiles.len(), Tile::ALL.len() - 1);
        for tile in tiles {
            let content = tile
                .split_once('>')
                .unwrap()
                .1
                .split("</g>")
                .next()
                .unwrap();
            // One shape, which is one line: a path does not start a second line
            assert_eq!(content.matches('<').count(), 1, "{tile}");
            assert!(content.matches('M').count() <= 1, "{tile}");
        }
    }
}
