//! The organisms of Arde, at their sizes, as in Table 3 of
//! [the requirements](https://richelbilderbeek.github.io/punl/requirements/#30-organisms).
//! An nsana is 2 blocks high, so 1 block is 0.5 meters

use crate::level::TILE_SIZE;
use bevy::prelude::*;

/// How many meters a block is: an nsana, 1 meter high, is 2 blocks high
pub const METERS_PER_BLOCK: f32 = 0.5;

/// How many pixels of the game a meter is
pub const PIXELS_PER_METER: f32 = TILE_SIZE / METERS_PER_BLOCK;

/// How many pixels of the screen a meter is, at the regular zoom: then the screen of
/// 720 pixels high shows 18.75 blocks
pub const SCREEN_PIXELS_PER_METER: f32 = crate::ardean_view::WINDOW_HEIGHT_PIXELS
    / (crate::game::VIEW_HEIGHT * crate::game::REGULAR_ZOOM)
    * PIXELS_PER_METER;

/// An organism of Arde, as in Table 3
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Organism {
    Ardean,
    JirriBasla,
    IlmaKabosh,
    MilDwili,
    KoborHoot,
    AraHoot,
    TahtiNeml,
    BesSallur,
    RaNifid,
    BalatSrar,
    ZarHyet,
    HadmshHab,
    BarPrala,
}

impl Organism {
    /// All organisms, as in Table 3
    pub const ALL: [Organism; 13] = [
        Organism::Ardean,
        Organism::JirriBasla,
        Organism::IlmaKabosh,
        Organism::MilDwili,
        Organism::KoborHoot,
        Organism::AraHoot,
        Organism::TahtiNeml,
        Organism::BesSallur,
        Organism::RaNifid,
        Organism::BalatSrar,
        Organism::ZarHyet,
        Organism::HadmshHab,
        Organism::BarPrala,
    ];

    /// The name of the organism, as in Table 3
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Organism::Ardean => "Ardean",
            Organism::JirriBasla => "Jirri Basla",
            Organism::IlmaKabosh => "Ilma Kabosh",
            Organism::MilDwili => "Mil Dwili",
            Organism::KoborHoot => "Kobor Hoot",
            Organism::AraHoot => "Ara Hoot",
            Organism::TahtiNeml => "Tahti Neml",
            Organism::BesSallur => "Bes Sallur",
            Organism::RaNifid => "Ra Nifid",
            Organism::BalatSrar => "Balat Srar",
            Organism::ZarHyet => "Zar Hyet",
            Organism::HadmshHab => "Hadmsh Hab",
            Organism::BarPrala => "Bar Prala",
        }
    }

    /// The size of the organism, width and height, in meters, as in Table 3
    #[must_use]
    pub const fn meters(self) -> Vec2 {
        match self {
            Organism::Ardean => Vec2::new(0.4, 1.0),
            Organism::JirriBasla => Vec2::new(1.0, 0.1),
            Organism::IlmaKabosh => Vec2::new(0.6, 0.15),
            Organism::MilDwili => Vec2::new(1.5, 3.0),
            Organism::KoborHoot => Vec2::new(0.5, 0.15),
            Organism::AraHoot => Vec2::new(0.2, 0.05),
            Organism::TahtiNeml => Vec2::new(0.1, 0.04),
            Organism::BesSallur => Vec2::new(0.9, 0.1),
            Organism::RaNifid => Vec2::new(1.0, 0.8),
            Organism::BalatSrar => Vec2::new(0.03, 0.1),
            Organism::ZarHyet => Vec2::new(0.005, 0.0005),
            Organism::HadmshHab => Vec2::new(0.05, 0.01),
            Organism::BarPrala => Vec2::new(0.03, 0.04),
        }
    }

    /// The size of the organism in the game, in pixels
    #[must_use]
    pub const fn size(self) -> Vec2 {
        let meters = self.meters();
        Vec2::new(meters.x * PIXELS_PER_METER, meters.y * PIXELS_PER_METER)
    }

    /// Is the organism shown in the game? Not when it would be 1 pixel of the screen or smaller,
    /// in width or height, at the regular zoom
    #[must_use]
    pub fn is_shown(self) -> bool {
        self.meters().min_element() * SCREEN_PIXELS_PER_METER > 1.0
    }

    /// The visibility of the sprite of the organism: hidden when it is too small to be shown
    #[must_use]
    pub fn visibility(self) -> Visibility {
        if self.is_shown() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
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

    /// The size of an organism in the game
    fn size_in_the_game(organism: Organism) -> Vec2 {
        use crate::enemies::EnemyKind;
        use crate::mobs::MobKind;
        match organism {
            Organism::Ardean => crate::game::PLAYER_SIZE,
            Organism::JirriBasla => MobKind::JirriBasla.size(),
            Organism::IlmaKabosh => MobKind::IlmaKabosh.size(),
            Organism::MilDwili => EnemyKind::MilDwili.size(),
            Organism::KoborHoot => crate::opening::sea_life_size("kobor_hoot"),
            Organism::AraHoot => crate::opening::sea_life_size("ara_hoot"),
            Organism::TahtiNeml => EnemyKind::TahtiNeml.size(),
            Organism::BesSallur => EnemyKind::BesSallur.size(),
            Organism::RaNifid => MobKind::RaNifid.size(),
            Organism::BalatSrar => EnemyKind::BalatSrar.size(),
            Organism::ZarHyet => crate::zar_hyet::ZAR_HYET_SIZE,
            Organism::HadmshHab => crate::opening::sea_life_size("hadmsh_hab"),
            Organism::BarPrala => MobKind::BarPrala.size(),
        }
    }

    /// Tests R30.4: The game displays the organisms at the correct size, as in Table 3. An
    /// organism that would be 1 pixel or smaller is not displayed in the game, but is mentioned
    /// during the journey, see R17.9, from [#143](https://github.com/richelbilderbeek/punl/issues/143)
    #[test]
    fn the_game_displays_the_organisms_at_their_size() {
        for organism in Organism::ALL {
            let size = size_in_the_game(organism);
            let wanted = organism.meters() * PIXELS_PER_METER;
            assert!(
                (size - wanted).abs().max_element() < 0.001,
                "{}",
                organism.name()
            );
        }
    }

    /// Helps to test R30.4: an organism that would be 1 pixel or smaller is not displayed in the
    /// game. On the screen, at the regular zoom, a block is 38.4 pixels
    #[test]
    fn only_the_zar_hyet_and_the_hadmsh_hab_are_too_small_to_show() {
        assert!((SCREEN_PIXELS_PER_METER - 2.0 * 38.4).abs() < 0.01);
        let hidden: Vec<Organism> = Organism::ALL
            .into_iter()
            .filter(|organism| !organism.is_shown())
            .collect();
        assert_eq!(hidden, [Organism::ZarHyet, Organism::HadmshHab]);
        assert_eq!(Organism::ZarHyet.visibility(), Visibility::Hidden);
        assert_eq!(Organism::BarPrala.visibility(), Visibility::Inherited);
    }

    /// Helps to test R30.4.1: a block is 0.5 meters, as an nsana is 1 meter and 2 blocks high
    #[test]
    fn a_meter_is_two_blocks() {
        assert_eq!(PIXELS_PER_METER, 2.0 * TILE_SIZE);
    }

    /// Tests R30.5: Plants do not have hearts, nor brains. The 2D sprites of plants show neither,
    /// from [#168](https://github.com/richelbilderbeek/punl/issues/168)
    #[test]
    fn plants_have_no_hearts_nor_brains() {
        // The colors of a heart, a brain and a nerve center, as in scripts/sprite_insides.py
        let heart = "#e02040";
        let brain = "#e8a0b0";
        let nerve = "#f0d060";
        // The plants of Table 3, and the plant enemy
        for plant in [
            "jirri_basla",
            "ilma_kabosh",
            "mil_dwili",
            "mil_dwili_striking",
            "hadmsh_hab",
            "bar_prala",
            "plant_enemy",
        ] {
            let svg = std::fs::read_to_string(format!("assets/sprites_2d/{plant}.svg")).unwrap();
            assert!(!svg.contains(heart), "{plant} has a heart");
            assert!(!svg.contains(brain), "{plant} has a brain");
            assert!(!svg.contains(nerve), "{plant} has nerves");
        }
    }
}
