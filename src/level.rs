//! A level: a grid of tiles, loaded from and saved to a Tiled map.

/// The kinds of tile a level is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tile {
    Empty,
    Ground,
    Brick,
    Question,
    HardBlock,
    PipeTopLeft,
    PipeTopRight,
    PipeLeft,
    PipeRight,
    FlagPole,
    FlagTop,
    Castle,
    PlayerStart,
    Goomba,
}

impl Tile {
    /// All tiles, in the order of their Tiled global tile ID
    pub const ALL: [Tile; 14] = [
        Tile::Empty,
        Tile::Ground,
        Tile::Brick,
        Tile::Question,
        Tile::HardBlock,
        Tile::PipeTopLeft,
        Tile::PipeTopRight,
        Tile::PipeLeft,
        Tile::PipeRight,
        Tile::FlagPole,
        Tile::FlagTop,
        Tile::Castle,
        Tile::PlayerStart,
        Tile::Goomba,
    ];

    /// The Tiled global tile ID, where 0 means 'no tile'
    pub fn gid(self) -> u32 {
        Tile::ALL
            .iter()
            .position(|&tile| tile == self)
            .expect("Every tile is in Tile::ALL") as u32
    }

    /// The tile with the Tiled global tile ID. Unknown IDs give an empty tile.
    pub fn from_gid(gid: u32) -> Tile {
        Tile::ALL.get(gid as usize).copied().unwrap_or(Tile::Empty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
