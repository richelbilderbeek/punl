//! Colour-blind support: the colours of the game remapped to a spectrum
//! that colour-blind players can tell apart.
//!
//! With red-green colour blindness, the most common kind, green and red look alike,
//! but blue and orange are easy to tell apart. So, the colours are remapped:
//! dangerous colours (magenta, red and orange) become orange,
//! harmless colours (green and cyan) become cyan, blues stay blue,
//! and greys stay the same.
//! The script `scripts/create_colour_blind_sprites.py` makes the colour-blind sprites
//! with the same remapping.

use bevy::prelude::*;

/// Are the colour-blind colours used, instead of the regular ones?
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ColourBlind(pub bool);

/// The hue of a colour, from 0 to 360 degrees, remapped to the colour-blind spectrum
#[must_use]
pub fn colour_blind_hue(hue: f32) -> f32 {
    let hue = hue.rem_euclid(360.0);
    if hue >= 280.0 {
        // Magenta and red: vermilion
        20.0 + (hue - 280.0) / 80.0 * 10.0
    } else if hue < 60.0 {
        // Red, orange and yellow: orange to a yellowish orange
        30.0 + hue / 60.0 * 20.0
    } else if hue < 200.0 {
        // Green and cyan: cyan
        170.0 + (hue - 60.0) / 140.0 * 25.0
    } else {
        // Blue and purple: blue
        210.0 + (hue - 200.0) / 80.0 * 40.0
    }
}

/// A colour, remapped to the colour-blind spectrum: its hue changes,
/// its saturation and brightness stay the same
#[must_use]
pub fn colour_blind(color: Color) -> Color {
    let hsva = Hsva::from(color);
    if hsva.saturation == 0.0 {
        return color;
    }
    Color::from(Hsva {
        hue: colour_blind_hue(hsva.hue),
        ..hsva
    })
}

/// The folder of the colour-blind version of a folder of sprites
#[must_use]
pub fn colour_blind_folder(folder: &str) -> String {
    format!("{folder}_colour_blind")
}

/// Uses the colour-blind colours, or the regular ones
pub struct ColourBlindPlugin;

impl Plugin for ColourBlindPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ColourBlind>().add_systems(
            PostUpdate,
            use_colour_blind_sprites.after(crate::game::use_2d_view_sprites),
        );
    }
}

/// The tiles, with the regular colours
pub const REGULAR_TILESET: &str = "levels/tileset.svg";

/// The tiles, with the colour-blind colours
pub const COLOUR_BLIND_TILESET: &str = "levels/tileset_colour_blind.svg";

/// The path of a sprite, in the colour-blind folder or in the regular one
#[must_use]
pub fn sprite_path(path: &str, colour_blind: bool) -> String {
    let regular =
        path.replacen("_colour_blind/", "/", 1)
            .replacen(COLOUR_BLIND_TILESET, REGULAR_TILESET, 1);
    if !colour_blind {
        return regular;
    }
    if regular == REGULAR_TILESET {
        return COLOUR_BLIND_TILESET.to_string();
    }
    for folder in ["sprites_2d", "sprites"] {
        if let Some(name) = regular.strip_prefix(&format!("{folder}/")) {
            return format!("{}/{name}", colour_blind_folder(folder));
        }
    }
    regular
}

/// The sprites in the world use the colour-blind colours, or the regular ones
fn use_colour_blind_sprites(
    asset_server: Res<AssetServer>,
    colour_blind: Res<ColourBlind>,
    mut sprites: Query<&mut Sprite, Changed<Sprite>>,
) {
    for mut sprite in &mut sprites {
        let Some(path) = sprite.image.path().map(ToString::to_string) else {
            continue;
        };
        let wanted = sprite_path(&path, colour_blind.0);
        if wanted != path {
            sprite.image = asset_server.load(wanted);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hue of a colour, from 0 to 360 degrees
    fn hue(color: Color) -> f32 {
        Hsva::from(color).hue
    }

    /// Tests R28.1: Punl provides colour-blind support: the colours of the game, including those
    /// of the Ardean View, can be remapped from the full spectrum (red-green-blue) to a spectrum
    /// that colour-blind players can tell apart (orange-blue)
    /// Tests R28.4: With the colour-blind colours, dangerous colours (magenta, red and orange)
    /// become orange, harmless colours (green and cyan) become cyan, blues stay blue, and greys
    /// stay the same
    #[test]
    fn colours_are_remapped_to_orange_and_blue() {
        let orange = 15.0..=50.0;
        let cyan = 170.0..=195.0;
        let blue = 210.0..=250.0;
        for dangerous in [0.0, 15.0, 30.0, 290.0, 325.0, 345.0] {
            let remapped = hue(colour_blind(Color::hsv(dangerous, 0.9, 1.0)));
            assert!(orange.contains(&remapped), "{dangerous} becomes {remapped}");
        }
        for harmless in [100.0, 120.0, 135.0, 180.0] {
            let remapped = hue(colour_blind(Color::hsv(harmless, 0.9, 1.0)));
            assert!(cyan.contains(&remapped), "{harmless} becomes {remapped}");
        }
        for blueish in [220.0, 225.0, 240.0] {
            let remapped = hue(colour_blind(Color::hsv(blueish, 0.9, 1.0)));
            assert!(blue.contains(&remapped), "{blueish} becomes {remapped}");
        }
        // Greys, black and white stay the same
        for grey in [Color::BLACK, Color::WHITE, Color::srgb(0.5, 0.5, 0.5)] {
            assert_eq!(colour_blind(grey).to_srgba(), grey.to_srgba());
        }
        // Brightness and saturation stay the same
        let remapped = Hsva::from(colour_blind(Color::hsv(120.0, 0.7, 0.6)));
        assert!((remapped.saturation - 0.7).abs() < 0.01);
        assert!((remapped.value - 0.6).abs() < 0.01);
        // Dangerous and harmless are far apart
        let difference = (colour_blind_hue(0.0) - colour_blind_hue(120.0)).abs();
        assert!(difference >= 120.0);
    }

    /// Tests R28.2: In the 'Options' screen, the player can select regular colours or colour-blind
    /// friendly ones
    #[test]
    fn the_options_screen_selects_the_colours() {
        use crate::app_state::AppState;
        use crate::test_utils::*;
        let mut app = test_app();
        go_to(&mut app, AppState::Options);
        app.update();
        let texts = |app: &mut App| -> Vec<String> {
            app.world_mut()
                .query::<&crate::svg::OutlinedText>()
                .iter(app.world())
                .map(|text| text.0.clone())
                .collect()
        };
        assert!(texts(&mut app).contains(&"Colours: Regular".to_string()));
        assert_eq!(*app.world().resource::<ColourBlind>(), ColourBlind(false));
        // The line of the colours is the last line
        for _ in 0..=crate::controls::Action::ALL.len() {
            press(&mut app, KeyCode::ArrowDown);
        }
        press(&mut app, KeyCode::Enter);
        assert_eq!(*app.world().resource::<ColourBlind>(), ColourBlind(true));
        app.update();
        assert!(texts(&mut app).contains(&"Colours: Colour-blind".to_string()));
        press(&mut app, KeyCode::Enter);
        assert_eq!(*app.world().resource::<ColourBlind>(), ColourBlind(false));
    }

    /// Tests R28.5: With the colour-blind colours, the Ardean View shows the colour-blind colours
    #[test]
    fn the_ardean_view_shows_the_colour_blind_colours() {
        use crate::ardean_view::{SIGHT_DISTANCE, Thing, view_colors_with};
        use crate::level::{Level, TILE_SIZE};
        let level = Level::new(20, 20);
        let origin = Vec2::new(5.5, 10.0) * TILE_SIZE;
        let walker = (
            Vec2::new(8.5, 10.0) * TILE_SIZE,
            Thing::Walker(crate::walkers::WalkerKind::Harmless, false),
        );
        let sun = crate::ardean_view::sun_angle(5, false);
        let regular = view_colors_with(&level, &[walker], &[], origin, SIGHT_DISTANCE, sun, false);
        let colour_blind_colors =
            view_colors_with(&level, &[walker], &[], origin, SIGHT_DISTANCE, sun, true);
        // To the right is the harmless walker: green, or cyan for the colour-blind
        assert_eq!(colour_blind_colors[0], colour_blind(regular[0]));
        assert_ne!(colour_blind_colors[0], regular[0]);
    }

    /// Tests R28.6: With the colour-blind colours, the 2D view shows the colour-blind sprites of the
    /// tiles, the enemies, the mobs and the items
    #[test]
    fn the_2d_view_shows_the_colour_blind_sprites() {
        use crate::app_state::AppState;
        use crate::test_utils::*;
        let mut app = test_app();
        app.insert_resource(ColourBlind(true));
        go_to(&mut app, AppState::Playing);
        for _ in 0..3 {
            app.update();
        }
        let paths: Vec<String> = app
            .world_mut()
            .query::<&Sprite>()
            .iter(app.world())
            .filter_map(|sprite| sprite.image.path().map(ToString::to_string))
            .collect();
        assert!(
            paths.iter().any(|path| path.contains("_colour_blind/")),
            "{paths:?}"
        );
        assert!(
            !paths.iter().any(|path| path.starts_with("sprites_2d/")),
            "{paths:?}"
        );
    }

    #[test]
    fn sprite_paths_go_to_and_from_the_colour_blind_folders() {
        assert_eq!(
            sprite_path("sprites/arde.svg", true),
            "sprites_colour_blind/arde.svg"
        );
        assert_eq!(
            sprite_path("sprites_2d/nsana.svg", true),
            "sprites_2d_colour_blind/nsana.svg"
        );
        assert_eq!(
            sprite_path("sprites_2d_colour_blind/nsana.svg", false),
            "sprites_2d/nsana.svg"
        );
        assert_eq!(sprite_path("sounds/beep.ogg", true), "sounds/beep.ogg");
        assert_eq!(sprite_path(REGULAR_TILESET, true), COLOUR_BLIND_TILESET);
        assert_eq!(sprite_path(COLOUR_BLIND_TILESET, false), REGULAR_TILESET);
    }

    /// Tests R28.7: With the colour-blind colours, the 2D view also shows the players and the cross
    /// in the colour-blind colours
    #[test]
    fn the_players_are_shown_in_the_colour_blind_colours() {
        use crate::app_state::AppState;
        use crate::assets::GameAssets;
        use crate::game::{Player, PlayerInsides};
        use crate::test_utils::*;
        let mut app = test_app();
        app.insert_resource(ColourBlind(true));
        app.insert_resource(crate::developer::TwoDView(true));
        go_to(&mut app, AppState::Playing);
        for _ in 0..3 {
            app.update();
        }
        let assets = app.world().resource::<GameAssets>().clone();
        let outline = app
            .world_mut()
            .query_filtered::<&Sprite, With<Player>>()
            .single(app.world())
            .unwrap()
            .image
            .clone();
        assert!(assets.player_colour_blind_frames[0].contains(&outline));
        let insides = app
            .world_mut()
            .query_filtered::<&Sprite, With<PlayerInsides>>()
            .single(app.world())
            .unwrap()
            .image
            .clone();
        assert_eq!(insides, assets.player_insides[2]);
        assert_eq!(
            assets.cross_colour_blind_frames.len(),
            assets.cross_frames.len()
        );
    }

    /// Tests R28.3: Sprites are provided for both visual spectra
    #[test]
    fn sprites_are_provided_for_both_spectra() {
        for folder in ["sprites", "sprites_2d"] {
            let regular: Vec<String> = std::fs::read_dir(format!("assets/{folder}"))
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
                .filter(|name| {
                    std::path::Path::new(name)
                        .extension()
                        .is_some_and(|extension| extension == "svg")
                })
                .collect();
            assert_ne!(regular.len(), 0);
            for name in regular {
                let path = format!("assets/{}/{name}", colour_blind_folder(folder));
                let svg = std::fs::read_to_string(&path).unwrap_or_default();
                assert!(svg.starts_with("<svg"), "{path}");
                // Every colour of the regular sprite is remapped in the colour-blind one
                let original = std::fs::read_to_string(format!("assets/{folder}/{name}")).unwrap();
                let colors = |text: &str| -> Vec<String> {
                    text.split('#')
                        .skip(1)
                        .filter(|part| {
                            part.len() >= 6 && part[..6].chars().all(|c| c.is_ascii_hexdigit())
                        })
                        .map(|part| part[..6].to_lowercase())
                        .collect()
                };
                let expected: Vec<String> = colors(&original)
                    .iter()
                    .map(|hex| {
                        let color = Color::Srgba(Srgba::hex(hex).unwrap());
                        colour_blind(color).to_srgba().to_hex()[1..7].to_lowercase()
                    })
                    .collect();
                let actual = colors(&svg);
                assert_eq!(expected.len(), actual.len(), "{path}");
                for (expected, actual) in expected.iter().zip(&actual) {
                    let channels = |hex: &str| {
                        (0..3)
                            .map(|index| {
                                i32::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap()
                            })
                            .collect::<Vec<_>>()
                    };
                    let difference: i32 = channels(expected)
                        .iter()
                        .zip(channels(actual))
                        .map(|(a, b)| (a - b).abs())
                        .max()
                        .unwrap();
                    assert!(difference <= 2, "{path}: {expected} {actual}");
                }
            }
        }
    }
}
