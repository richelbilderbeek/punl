//! The `floating_enemy`: a circle that floats through the air, as a squid swims.
//! It has 6 compartments, like 6 pie pieces, that each have a spike, or not.
//! A compartment with a spike is blue on the outside, one without is green.
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/floating_enemy.svg" alt="floating_enemy" width="48">

use crate::physics::{Body, Contact};

/// Which of the 6 compartments have a spike, counter-clockwise from the right:
/// the first is from 0 to 60 degrees (at the top right), the second from 60 to 120 degrees
/// (at the top), and so on
pub const FLOATING_SPIKES: [bool; 6] = [false, true, false, true, false, true];

/// The compartment of a floating enemy at an angle around its center, in degrees,
/// counter-clockwise from the right
#[must_use]
pub fn compartment(angle: f32) -> usize {
    (angle.rem_euclid(360.0) / 60.0) as usize % 6
}

/// What happens when a player touches a floating enemy: the player is stabbed by a spike,
/// jumps on it, or neither
#[must_use]
pub fn floating_contact(player: &Body, floating: &Body) -> Contact {
    let touch = crate::physics::contact(player, floating);
    if touch == Contact::None {
        return touch;
    }
    let offset = player.position - floating.position;
    if FLOATING_SPIKES[compartment(offset.y.atan2(offset.x).to_degrees())] {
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

    fn svg() -> String {
        std::fs::read_to_string("assets/sprites/floating_enemy.svg").unwrap()
    }

    /// Tests R9.16.1: a `floating_enemy` looks like a circle, one block wide
    #[test]
    fn a_floating_enemy_is_a_circle() {
        let svg = svg();
        assert!(svg.contains(r#"width="16" height="16""#));
        let segments = crate::outline::outline_segments(&svg);
        assert!(segments.len() >= 12);
        for segment in segments {
            for point in [segment.start, segment.end] {
                assert!((point.length() - 7.25 / 16.0).abs() < 0.001, "{point}");
            }
        }
    }

    /// Tests R9.16.2: a `floating_enemy` has 6 compartments, like 6 pie pieces of the circle.
    /// The outside of a compartment with a spike is blue, the outside of one without is green.
    /// Touching a spike hurts, jumping on a compartment without a spike kills it
    #[test]
    fn the_compartments_of_a_floating_enemy_are_blue_with_a_spike_and_green_without() {
        let mut seen = [false; 6];
        for segment in crate::outline::outline_segments(&svg()) {
            let middle = (segment.start + segment.end) / 2.0;
            let index = compartment(middle.y.atan2(middle.x).to_degrees());
            seen[index] = true;
            let color = segment.color.to_srgba();
            if FLOATING_SPIKES[index] {
                assert!(color.blue > 2.0 * color.green.max(color.red), "{index}");
            } else {
                assert!(color.green > 2.0 * color.blue.max(color.red), "{index}");
            }
        }
        assert_eq!(seen, [true; 6]);
        assert_eq!(compartment(30.0), 0);
        assert_eq!(compartment(-30.0), 5);
        assert_eq!(compartment(390.0), 0);
        let floating = Body::new(Vec2::new(40.0, 40.0), Vec2::splat(16.0));
        let at = |x: f32, y: f32, falling: bool| {
            let mut player = Body::new(Vec2::new(x, y), Vec2::splat(16.0));
            player.velocity.y = if falling { -100.0 } else { 0.0 };
            player
        };
        // Far away, at the top (a spike), at the top right (no spike), at the left
        assert_eq!(
            floating_contact(&at(100.0, 40.0, false), &floating),
            Contact::None
        );
        assert_eq!(
            floating_contact(&at(40.0, 54.0, true), &floating),
            Contact::Hurt
        );
        assert_eq!(
            floating_contact(&at(52.0, 49.0, true), &floating),
            Contact::Stomp
        );
        assert_eq!(
            floating_contact(&at(28.0, 41.0, false), &floating),
            Contact::None
        );
        assert_eq!(
            floating_contact(&at(29.0, 33.0, false), &floating),
            Contact::Hurt
        );
    }

    /// Tests R9.16.3: a `floating_enemy` has a spike in every other compartment:
    /// at its top, at its bottom left and at its bottom right
    #[test]
    fn a_floating_enemy_has_a_spike_in_every_other_compartment() {
        assert_eq!(FLOATING_SPIKES, [false, true, false, true, false, true]);
    }
}
