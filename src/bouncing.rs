//! The bouncing enemies: half ellipses that do not walk, but jump up 3 blocks high, again and again.
//! As a floating enemy, a bouncing enemy has 4 compartments: at its top, front,
//! bottom (its flat side) and back. Each compartment has a spike, or not.
//! A compartment with a spike is magenta on the outside, one without is green.
//! Its front is at the side of the player.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/harmless_bouncer.svg" alt="harmless_bouncer" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/forward_bouncer.svg" alt="forward_bouncer" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/downward_bouncer.svg" alt="downward_bouncer" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/upwards_bouncer.svg" alt="upwards_bouncer" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/aggressive_bouncer.svg" alt="aggressive_bouncer" width="48">

use crate::floating::Compartment;
use crate::level::{TILE_SIZE, Tile};
use crate::physics::{Body, Contact, GRAVITY};

/// The types of bouncing enemies, by their spikes, with the same spikes as the floating enemies
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BouncerKind {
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

/// How long a bouncing enemy waits on the ground before it jumps again, in seconds
pub const BOUNCER_WAIT_SECONDS: f32 = 1.0;

/// How high a bouncing enemy jumps, in pixels
pub const BOUNCER_JUMP_HEIGHT: f32 = 3.0 * TILE_SIZE;

/// The upwards speed at the start of a jump of a bouncing enemy, in pixels per second,
/// so that it jumps up 3 blocks high
#[must_use]
pub fn bouncer_jump_speed() -> f32 {
    (2.0 * -GRAVITY * BOUNCER_JUMP_HEIGHT).sqrt()
}

impl BouncerKind {
    pub const ALL: [BouncerKind; 5] = [
        BouncerKind::Harmless,
        BouncerKind::Forward,
        BouncerKind::Downward,
        BouncerKind::Upwards,
        BouncerKind::Aggressive,
    ];

    /// The name of the bouncing enemy, as in the name of its image and its tile
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            BouncerKind::Harmless => "harmless_bouncer",
            BouncerKind::Forward => "forward_bouncer",
            BouncerKind::Downward => "downward_bouncer",
            BouncerKind::Upwards => "upwards_bouncer",
            BouncerKind::Aggressive => "aggressive_bouncer",
        }
    }

    /// The tile that marks where a bouncing enemy of this type starts
    #[must_use]
    pub fn tile(self) -> Tile {
        match self {
            BouncerKind::Harmless => Tile::HarmlessBouncer,
            BouncerKind::Forward => Tile::ForwardBouncer,
            BouncerKind::Downward => Tile::DownwardBouncer,
            BouncerKind::Upwards => Tile::UpwardsBouncer,
            BouncerKind::Aggressive => Tile::AggressiveBouncer,
        }
    }

    /// Does a compartment have a spike? The same as for a floating enemy
    #[must_use]
    pub fn has_spike(self, compartment: Compartment) -> bool {
        let floater = match self {
            BouncerKind::Harmless => crate::floating::FloaterKind::Harmless,
            BouncerKind::Forward => crate::floating::FloaterKind::Forward,
            BouncerKind::Downward => crate::floating::FloaterKind::Downward,
            BouncerKind::Upwards => crate::floating::FloaterKind::Upwards,
            BouncerKind::Aggressive => crate::floating::FloaterKind::Aggressive,
        };
        floater.has_spike(compartment)
    }
}

/// The compartment of a bouncing enemy at an offset from the middle of its flat bottom,
/// for a bouncing enemy that faces to the right or not:
/// below the flat bottom is its bottom, the rest of it is split like 3 pie pieces
#[must_use]
pub fn bouncer_compartment(offset: bevy::prelude::Vec2, facing_right: bool) -> Compartment {
    if offset.y <= 0.0 {
        return Compartment::Bottom;
    }
    let angle = offset.y.atan2(offset.x).to_degrees();
    let right = if facing_right {
        Compartment::Front
    } else {
        Compartment::Back
    };
    let left = if facing_right {
        Compartment::Back
    } else {
        Compartment::Front
    };
    if angle < 60.0 {
        right
    } else if angle <= 120.0 {
        Compartment::Top
    } else {
        left
    }
}

/// What happens when a player touches a bouncing enemy, that faces to the right or not:
/// the player is stabbed by a spike, jumps on it, or neither
#[must_use]
pub fn bouncer_contact(
    kind: BouncerKind,
    player: &Body,
    bouncer: &Body,
    facing_right: bool,
) -> Contact {
    let touch = crate::physics::contact(player, bouncer);
    if touch == Contact::None {
        return touch;
    }
    let bottom = bouncer.position - bevy::prelude::Vec2::Y * bouncer.size.y / 2.0;
    let touched = bouncer_compartment(player.position - bottom, facing_right);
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

    fn svg(kind: BouncerKind) -> String {
        std::fs::read_to_string(format!("assets/sprites/{}.svg", kind.name())).unwrap()
    }

    /// The middle of the flat bottom of the image of a bouncing enemy, as `outline_segments` sees it:
    /// relative to the middle of the image, in units of its width
    const BOTTOM: Vec2 = Vec2::new(0.0, (8.0 - 15.25) / 16.0);

    /// The colors of the compartments of the image of a bouncing enemy, that faces to the left
    fn compartment_colors(kind: BouncerKind) -> Vec<(Compartment, Srgba)> {
        crate::outline::outline_segments(&svg(kind))
            .into_iter()
            .map(|segment| {
                let middle = (segment.start + segment.end) / 2.0 - BOTTOM;
                // The flat bottom is the bottom compartment
                let offset = if middle.y.abs() < 0.001 {
                    Vec2::new(middle.x, -1.0)
                } else {
                    middle
                };
                (bouncer_compartment(offset, false), segment.color.to_srgba())
            })
            .collect()
    }

    fn is_magenta(color: Srgba) -> bool {
        color.red > 2.0 * color.green && color.blue > 2.0 * color.green
    }

    fn is_green(color: Srgba) -> bool {
        color.green > 2.0 * color.red.max(color.blue)
    }

    /// What happens when the player touches the top, front, bottom and back of a bouncing enemy
    /// that faces to the right
    fn outcomes(kind: BouncerKind) -> [Contact; 4] {
        let bouncer = Body::new(Vec2::new(40.0, 40.0), Vec2::splat(16.0));
        let at = |x: f32, y: f32, falling: bool| {
            let mut player = Body::new(Vec2::new(x, y), Vec2::splat(16.0));
            player.velocity.y = if falling { -100.0 } else { 0.0 };
            player
        };
        [
            bouncer_contact(kind, &at(40.0, 54.0, true), &bouncer, true),
            bouncer_contact(kind, &at(54.0, 40.0, false), &bouncer, true),
            bouncer_contact(kind, &at(40.0, 26.0, false), &bouncer, true),
            bouncer_contact(kind, &at(26.0, 40.0, false), &bouncer, true),
        ]
    }

    /// Tests R12.16.1: all bouncing enemies look like half an ellipse, with the flat side at the bottom,
    /// one block wide and one block high
    #[test]
    fn a_bouncing_enemy_is_half_an_ellipse() {
        for kind in BouncerKind::ALL {
            let svg = svg(kind);
            assert!(svg.contains(r#"width="16" height="16""#));
            let segments = crate::outline::outline_segments(&svg);
            assert!(segments.len() >= 12);
            let mut flat = 0;
            for segment in segments {
                if (segment.start.y - BOTTOM.y).abs() < 0.001
                    && (segment.end.y - BOTTOM.y).abs() < 0.001
                {
                    flat += 1;
                    continue;
                }
                for point in [segment.start, segment.end] {
                    let relative = point - BOTTOM;
                    let ellipse =
                        (relative.x / (7.25 / 16.0)).powi(2) + (relative.y / (14.5 / 16.0)).powi(2);
                    assert!((ellipse - 1.0).abs() < 0.01, "{point}");
                    assert!(relative.y >= -0.001);
                }
            }
            assert_eq!(flat, 1);
        }
    }

    /// Tests R12.16.2: a bouncing enemy has 4 compartments, as a floating enemy: at its top, front,
    /// bottom (its flat side) and back
    /// Tests R12.16.2.1: The outside of a compartment of a bouncing enemy with a spike is magenta,
    /// the outside of a compartment without a spike is green
    /// Tests R12.16.2.2: The player that touches a compartment of a bouncing enemy with a spike is
    /// hurt
    /// Tests R12.16.2.3: The player that jumps on a compartment of a bouncing enemy without a spike
    /// kills the bouncing enemy
    #[test]
    fn the_compartments_of_a_bouncing_enemy_are_magenta_with_a_spike_and_green_without() {
        for kind in BouncerKind::ALL {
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
        // The front is where the bouncing enemy faces to
        assert_eq!(
            bouncer_compartment(Vec2::new(1.0, 0.1), true),
            Compartment::Front
        );
        assert_eq!(
            bouncer_compartment(Vec2::new(-1.0, 0.1), true),
            Compartment::Back
        );
        // Far away, nothing happens
        let bouncer = Body::new(Vec2::new(40.0, 40.0), Vec2::splat(16.0));
        let far = Body::new(Vec2::new(100.0, 40.0), Vec2::splat(16.0));
        assert_eq!(
            bouncer_contact(BouncerKind::Aggressive, &far, &bouncer, true),
            Contact::None
        );
        // Jumping on a top without a spike kills it, on a spike hurts
        assert_eq!(outcomes(BouncerKind::Forward)[0], Contact::Stomp);
        assert_eq!(outcomes(BouncerKind::Upwards)[0], Contact::Hurt);
        // It jumps 3 blocks high
        let speed = bouncer_jump_speed();
        assert!((speed * speed / (2.0 * -GRAVITY) - 3.0 * TILE_SIZE).abs() < 0.01);
    }

    /// Tests R12.16.3: the `harmless_bouncer` has no spikes. It does not harm the player.
    /// It is completely green
    #[test]
    fn a_harmless_bouncer_does_not_harm_the_player() {
        assert_eq!(
            outcomes(BouncerKind::Harmless),
            [Contact::Stomp, Contact::None, Contact::None, Contact::None]
        );
        for (_, color) in compartment_colors(BouncerKind::Harmless) {
            assert!(is_green(color));
        }
    }

    /// Tests R12.16.4: the `forward_bouncer` only has a spike at its front, that stabs forwards
    #[test]
    fn a_forward_bouncer_stabs_forwards() {
        assert_eq!(
            outcomes(BouncerKind::Forward),
            [Contact::Stomp, Contact::Hurt, Contact::None, Contact::None]
        );
    }

    /// Tests R12.16.5: the `downward_bouncer` only has a spike at its bottom, that stabs downwards
    #[test]
    fn a_downward_bouncer_stabs_downwards() {
        assert_eq!(
            outcomes(BouncerKind::Downward),
            [Contact::Stomp, Contact::None, Contact::Hurt, Contact::None]
        );
    }

    /// Tests R12.16.6: the `upwards_bouncer` only has a spike at its top, that stabs upwards
    #[test]
    fn an_upwards_bouncer_stabs_upwards() {
        assert_eq!(
            outcomes(BouncerKind::Upwards),
            [Contact::Hurt, Contact::None, Contact::None, Contact::None]
        );
    }

    /// Tests R12.16.7: the `aggressive_bouncer` has all four spikes,
    /// and stabs in all horizontal and vertical directions
    #[test]
    fn an_aggressive_bouncer_stabs_in_all_directions() {
        assert_eq!(outcomes(BouncerKind::Aggressive), [Contact::Hurt; 4]);
    }
}
