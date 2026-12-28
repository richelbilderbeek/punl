//! The organisms of Arde, at their sizes, as in Table 3 of
//! [the requirements](https://richelbilderbeek.github.io/punl/requirements/#30-organisms).
//! An nsana is 2 blocks high, so 1 block is 0.5 meters

use crate::level::TILE_SIZE;
use bevy::prelude::*;

/// How many meters a block is: an nsana, 1 meter high, is 2 blocks high
pub const METERS_PER_BLOCK: f32 = 0.5;

/// How many pixels of the game a meter is
pub const PIXELS_PER_METER: f32 = TILE_SIZE / METERS_PER_BLOCK;

/// An organism of Arde, as in Table 3
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Organism {
    JirriBasla,
    IlmaKabosh,
    MilDwili,
    KoborHoot,
    AraHoot,
    TahtiNeml,
    BesSallur,
    RaNifid,
}

impl Organism {
    /// All organisms that are shown at their size
    pub const ALL: [Organism; 8] = [
        Organism::JirriBasla,
        Organism::IlmaKabosh,
        Organism::MilDwili,
        Organism::KoborHoot,
        Organism::AraHoot,
        Organism::TahtiNeml,
        Organism::BesSallur,
        Organism::RaNifid,
    ];

    /// The name of the organism, as in Table 3
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Organism::JirriBasla => "Jirri Basla",
            Organism::IlmaKabosh => "Ilma Kabosh",
            Organism::MilDwili => "Mil Dwili",
            Organism::KoborHoot => "Kobor Hoot",
            Organism::AraHoot => "Ara Hoot",
            Organism::TahtiNeml => "Tahti Neml",
            Organism::BesSallur => "Bes Sallur",
            Organism::RaNifid => "Ra Nifid",
        }
    }

    /// The size of the organism, width and height, in meters, as in Table 3
    #[must_use]
    pub const fn meters(self) -> Vec2 {
        match self {
            Organism::JirriBasla => Vec2::new(1.0, 0.1),
            Organism::IlmaKabosh => Vec2::new(0.6, 0.15),
            Organism::MilDwili => Vec2::new(1.5, 3.0),
            Organism::KoborHoot => Vec2::new(0.5, 0.15),
            Organism::AraHoot => Vec2::new(0.2, 0.05),
            Organism::TahtiNeml => Vec2::new(0.1, 0.04),
            Organism::BesSallur => Vec2::new(0.9, 0.1),
            Organism::RaNifid => Vec2::new(1.0, 0.8),
        }
    }

    /// The size of the organism in the game, in pixels
    #[must_use]
    pub const fn size(self) -> Vec2 {
        let meters = self.meters();
        Vec2::new(meters.x * PIXELS_PER_METER, meters.y * PIXELS_PER_METER)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sizes in Table 3 of the requirements, in meters, by name
    fn table_3_sizes() -> Vec<(String, Vec2)> {
        let text = std::fs::read_to_string("docs/requirements.md").unwrap();
        let table = text.split("Table 3:").nth(1).unwrap();
        table
            .lines()
            .filter(|line| line.starts_with("| ["))
            .map(|line| {
                let cells: Vec<&str> = line.split('|').map(str::trim).collect();
                let name = cells[1].trim_start_matches('[').split(']').next().unwrap();
                let numbers: Vec<f32> = cells[4]
                    .split(|c: char| !(c.is_ascii_digit() || c == '.'))
                    .filter_map(|word| word.parse().ok())
                    .collect();
                (name.to_string(), Vec2::new(numbers[0], numbers[1]))
            })
            .collect()
    }

    /// Helps to test R30.4: the sizes of the organisms are those of Table 3
    #[test]
    fn the_sizes_are_those_of_table_3() {
        let table = table_3_sizes();
        for organism in Organism::ALL {
            let (_, meters) = table
                .iter()
                .find(|(name, _)| name.starts_with(organism.name()))
                .unwrap();
            assert_eq!(*meters, organism.meters(), "{}", organism.name());
        }
    }

    /// Helps to test R30.4.1: a block is 0.5 meters, as an nsana is 1 meter and 2 blocks high
    #[test]
    fn a_meter_is_two_blocks() {
        assert_eq!(PIXELS_PER_METER, 2.0 * TILE_SIZE);
    }
}
