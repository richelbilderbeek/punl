//! The floating enemies: circles that float through the air, as a squid swims.
//! A floating enemy has 4 compartments, like 4 pie pieces: at its top, front, bottom and back.
//! Each compartment has a spike, or not.
//! A compartment with a spike is magenta on the outside, one without is green.
//! Its front is at the side of the player.
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/harmless_floater.svg" alt="harmless_floater" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/forward_floater.svg" alt="forward_floater" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/downward_floater.svg" alt="downward_floater" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/upwards_floater.svg" alt="upwards_floater" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/aggressive_floater.svg" alt="aggressive_floater" width="48">

use crate::level::Tile;
use crate::physics::{Body, Contact};

/// The types of floating enemies, by their spikes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloaterKind {
    /// No spikes: it does not harm the player
    Harmless,
    /// A spike at its front, that stabs forwards
    Forward,
    /// A spike at its bottom, that stabs downwards
    Downward,
    /// A spike at its top, that stabs upwards
    Upwards,
    /// All four spikes: it stabs in all horizontal and vertical directions
    Aggressive,
}

/// Which compartments of a floating enemy have a spike
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FloaterSpikes {
    pub top: bool,
    pub front: bool,
    pub bottom: bool,
    pub back: bool,
}

/// A compartment of a floating enemy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compartment {
    Top,
    Front,
    Bottom,
    Back,
}

impl FloaterKind {
    pub const ALL: [FloaterKind; 5] = [
        FloaterKind::Harmless,
        FloaterKind::Forward,
        FloaterKind::Downward,
        FloaterKind::Upwards,
        FloaterKind::Aggressive,
    ];

    /// The name of the floating enemy, as in the name of its image and its tile
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            FloaterKind::Harmless => "harmless_floater",
            FloaterKind::Forward => "forward_floater",
            FloaterKind::Downward => "downward_floater",
            FloaterKind::Upwards => "upwards_floater",
            FloaterKind::Aggressive => "aggressive_floater",
        }
    }

    /// The tile that marks where a floating enemy of this type starts
    #[must_use]
    pub fn tile(self) -> Tile {
        match self {
            FloaterKind::Harmless => Tile::HarmlessFloater,
            FloaterKind::Forward => Tile::ForwardFloater,
            FloaterKind::Downward => Tile::DownwardFloater,
            FloaterKind::Upwards => Tile::UpwardsFloater,
            FloaterKind::Aggressive => Tile::AggressiveFloater,
        }
    }

    /// Which compartments have a spike
    #[must_use]
    pub fn spikes(self) -> FloaterSpikes {
        let (top, front, bottom, back) = match self {
            FloaterKind::Harmless => (false, false, false, false),
            FloaterKind::Forward => (false, true, false, false),
            FloaterKind::Downward => (false, false, true, false),
            FloaterKind::Upwards => (true, false, false, false),
            FloaterKind::Aggressive => (true, true, true, true),
        };
        FloaterSpikes {
            top,
            front,
            bottom,
            back,
        }
    }

    /// Does a compartment have a spike?
    #[must_use]
    pub fn has_spike(self, compartment: Compartment) -> bool {
        let spikes = self.spikes();
        match compartment {
            Compartment::Top => spikes.top,
            Compartment::Front => spikes.front,
            Compartment::Bottom => spikes.bottom,
            Compartment::Back => spikes.back,
        }
    }
}

/// The compartment of a floating enemy at an angle around its center, in degrees,
/// counter-clockwise from the right, for a floating enemy that faces to the right or not
#[must_use]
pub fn compartment(angle: f32, facing_right: bool) -> Compartment {
    match ((angle + 45.0).rem_euclid(360.0) / 90.0) as usize {
        0 if facing_right => Compartment::Front,
        0 => Compartment::Back,
        1 => Compartment::Top,
        2 if facing_right => Compartment::Back,
        2 => Compartment::Front,
        _ => Compartment::Bottom,
    }
}

/// What happens when a player touches a floating enemy, that faces to the right or not:
/// the player is stabbed by a spike, jumps on it, or neither
#[must_use]
pub fn floater_contact(
    kind: FloaterKind,
    player: &Body,
    floater: &Body,
    facing_right: bool,
) -> Contact {
    let touch = crate::physics::contact(player, floater);
    if touch == Contact::None {
        return touch;
    }
    let offset = player.position - floater.position;
    let touched = compartment(offset.y.atan2(offset.x).to_degrees(), facing_right);
    if kind.has_spike(touched) {
        Contact::Hurt
    } else if touch == Contact::Stomp {
        Contact::Stomp
    } else {
        Contact::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;

    fn svg(kind: FloaterKind) -> String {
        std::fs::read_to_string(format!("assets/sprites/{}.svg", kind.name())).unwrap()
    }

    /// The colors of the compartments of the image of a floating enemy, that faces to the left
    fn compartment_colors(kind: FloaterKind) -> Vec<(Compartment, Srgba)> {
        crate::outline::outline_segments(&svg(kind))
            .into_iter()
            .map(|segment| {
                let middle = (segment.start + segment.end) / 2.0;
                let angle = middle.y.atan2(middle.x).to_degrees();
                (compartment(angle, false), segment.color.to_srgba())
            })
            .collect()
    }

    fn is_magenta(color: Srgba) -> bool {
        color.red > 2.0 * color.green && color.blue > 2.0 * color.green
    }

    fn is_green(color: Srgba) -> bool {
        color.green > 2.0 * color.red.max(color.blue)
    }

    /// What happens when the player touches the top, front, bottom and back of a floating enemy
    /// that faces to the right
    fn outcomes(kind: FloaterKind) -> [Contact; 4] {
        let floater = Body::new(Vec2::new(40.0, 40.0), Vec2::splat(16.0));
        let at = |x: f32, y: f32, falling: bool| {
            let mut player = Body::new(Vec2::new(x, y), Vec2::splat(16.0));
            player.velocity.y = if falling { -100.0 } else { 0.0 };
            player
        };
        [
            floater_contact(kind, &at(40.0, 54.0, true), &floater, true),
            floater_contact(kind, &at(54.0, 40.0, false), &floater, true),
            floater_contact(kind, &at(40.0, 26.0, false), &floater, true),
            floater_contact(kind, &at(26.0, 40.0, false), &floater, true),
        ]
    }

    /// Tests R9.16.1: all floating enemies look like a circle, one block wide
    #[test]
    fn a_floating_enemy_is_a_circle() {
        for kind in FloaterKind::ALL {
            let svg = svg(kind);
            assert!(svg.contains(r#"width="16" height="16""#));
            let segments = crate::outline::outline_segments(&svg);
            assert!(segments.len() >= 12);
            for segment in segments {
                for point in [segment.start, segment.end] {
                    assert!((point.length() - 7.25 / 16.0).abs() < 0.001, "{point}");
                }
            }
        }
    }

    /// Tests R9.16.2: a floating enemy has 4 compartments, like 4 pie pieces of the circle:
    /// at its top, front, bottom and back. The outside of a compartment with a spike is magenta,
    /// the outside of a compartment without a spike is green. Touching a spike hurts,
    /// jumping on a compartment without a spike kills the floating enemy
    #[test]
    fn the_compartments_of_a_floating_enemy_are_magenta_with_a_spike_and_green_without() {
        for kind in FloaterKind::ALL {
            let colors = compartment_colors(kind);
            for compartment in [
                Compartment::Top,
                Compartment::Front,
                Compartment::Bottom,
                Compartment::Back,
            ] {
                let seen: Vec<Srgba> = colors
                    .iter()
                    .filter(|(at, _)| *at == compartment)
                    .map(|(_, color)| *color)
                    .collect();
                assert!(!seen.is_empty(), "{kind:?} {compartment:?}");
                for color in seen {
                    if kind.has_spike(compartment) {
                        assert!(is_magenta(color), "{kind:?} {compartment:?}");
                    } else {
                        assert!(is_green(color), "{kind:?} {compartment:?}");
                    }
                }
            }
        }
        // The front is where the floating enemy faces to
        assert_eq!(compartment(0.0, true), Compartment::Front);
        assert_eq!(compartment(0.0, false), Compartment::Back);
        assert_eq!(compartment(180.0, true), Compartment::Back);
        assert_eq!(compartment(180.0, false), Compartment::Front);
        assert_eq!(compartment(90.0, false), Compartment::Top);
        assert_eq!(compartment(-90.0, false), Compartment::Bottom);
        // Far away, nothing happens
        let floater = Body::new(Vec2::new(40.0, 40.0), Vec2::splat(16.0));
        let far = Body::new(Vec2::new(100.0, 40.0), Vec2::splat(16.0));
        assert_eq!(
            floater_contact(FloaterKind::Aggressive, &far, &floater, true),
            Contact::None
        );
        // Jumping on a top without a spike kills it, on a spike hurts
        assert_eq!(outcomes(FloaterKind::Forward)[0], Contact::Stomp);
        assert_eq!(outcomes(FloaterKind::Upwards)[0], Contact::Hurt);
    }

    /// Tests R9.16.3: the `harmless_floater` has no spikes. It does not harm the player.
    /// It is completely green
    #[test]
    fn a_harmless_floater_does_not_harm_the_player() {
        assert_eq!(
            outcomes(FloaterKind::Harmless),
            [Contact::Stomp, Contact::None, Contact::None, Contact::None]
        );
        for (_, color) in compartment_colors(FloaterKind::Harmless) {
            assert!(is_green(color));
        }
    }

    /// Tests R9.16.4: the `forward_floater` only has a spike at its front, that stabs forwards
    #[test]
    fn a_forward_floater_stabs_forwards() {
        assert_eq!(
            outcomes(FloaterKind::Forward),
            [Contact::Stomp, Contact::Hurt, Contact::None, Contact::None]
        );
    }

    /// Tests R9.16.5: the `downward_floater` only has a spike at its bottom, that stabs downwards
    #[test]
    fn a_downward_floater_stabs_downwards() {
        assert_eq!(
            outcomes(FloaterKind::Downward),
            [Contact::Stomp, Contact::None, Contact::Hurt, Contact::None]
        );
    }

    /// Tests R9.16.6: the `upwards_floater` only has a spike at its top, that stabs upwards
    #[test]
    fn an_upwards_floater_stabs_upwards() {
        assert_eq!(
            outcomes(FloaterKind::Upwards),
            [Contact::Hurt, Contact::None, Contact::None, Contact::None]
        );
    }

    /// Tests R9.16.7: the `aggressive_floater` has all four spikes,
    /// and stabs in all horizontal and vertical directions
    #[test]
    fn an_aggressive_floater_stabs_in_all_directions() {
        assert_eq!(outcomes(FloaterKind::Aggressive), [Contact::Hurt; 4]);
    }
}
