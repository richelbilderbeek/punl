//! Rain, on the slopes of Dahl Radam.
//!
//! As in the book, on the slopes of Dahl Radam it rains every day, all year round:
//! in levels 4 and 6, which go up to and down from the plateau, raindrops fall over the screen.
//! It also rains in levels 3 and 7, where the fields of Jirri Basla are.

use crate::app_state::AppState;
use crate::game::LevelNumber;
use bevy::prelude::*;

/// The levels where it rains: on the slopes of Dahl Radam, and near the fields of Jirri Basla
pub const RAIN_LEVELS: [usize; 4] = [3, 4, 6, 7];
/// The number of raindrops on the screen
pub const RAINDROP_COUNT: usize = 60;
/// How fast a raindrop falls, in percent of the height of the screen per second
pub const RAIN_SPEED: f32 = 60.0;

/// A raindrop, at a place on the screen, in percent of its width and height
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Raindrop {
    pub x: f32,
    pub y: f32,
    /// How far a raindrop moves to the east as it falls down: zero without wind
    pub slant: f32,
}

pub struct RainPlugin;

impl Plugin for RainPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), start_rain)
            .add_systems(Update, fall.run_if(in_state(AppState::Playing)));
    }
}

/// The node of a raindrop: a short, thin, soft blue line
fn raindrop_node(drop: Raindrop) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(drop.x),
        top: percent(drop.y),
        width: px(2),
        height: px(14),
        ..default()
    }
}

/// In a level where it rains, spread the raindrops over the screen
fn start_rain(
    mut commands: Commands,
    level: Res<LevelNumber>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
) {
    if !RAIN_LEVELS.contains(&level.0) {
        return;
    }
    // In the wind, raindrops slant toward the east
    let slant = crate::wind::rain_slant(crate::wind::wind_of(level.0, tutorial.is_some()));
    for index in 0..RAINDROP_COUNT {
        // Spread evenly, yet not in a grid nor in lines: the R2 sequence
        let drop = Raindrop {
            x: (index as f32 * 0.754_877_7).fract() * 100.0,
            y: (index as f32 * 0.569_840_3).fract() * 100.0,
            slant,
        };
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            drop,
            raindrop_node(drop),
            UiTransform::from_rotation(Rot2::radians(-slant.atan())),
            BackgroundColor(Color::srgba(0.4, 0.6, 1.0, 0.5)),
        ));
    }
}

/// Raindrops fall down, slanting toward the east in the wind, and start again at the top
fn fall(time: Res<Time>, mut drops: Query<(&mut Raindrop, &mut Node, &mut UiTransform)>) {
    for (mut drop, mut node, mut transform) in &mut drops {
        let distance = RAIN_SPEED * time.delta_secs();
        drop.y = (drop.y + distance) % 100.0;
        drop.x = (drop.x + drop.slant * distance) % 100.0;
        *node = raindrop_node(*drop);
        // A slanting raindrop leans toward where it goes
        *transform = UiTransform::from_rotation(Rot2::radians(-drop.slant.atan()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    fn drops(app: &mut App) -> Vec<Raindrop> {
        app.world_mut()
            .query::<&Raindrop>()
            .iter(app.world())
            .copied()
            .collect()
    }

    /// Tests R15.9: On the slopes of Dahl Radam it rains every day, all year round, as in the book:
    /// in levels 4 and 6, which go up to and down from the plateau, raindrops fall over the screen
    #[test]
    fn it_rains_on_the_slopes_of_dahl_radam() {
        for number in 1..=crate::level::LEVEL_COUNT {
            let mut app = test_app();
            app.insert_resource(LevelNumber(number));
            go_to(&mut app, AppState::Playing);
            let before = drops(&mut app);
            if !RAIN_LEVELS.contains(&number) {
                assert_eq!(before.len(), 0, "level {number}");
                continue;
            }
            assert_eq!(before.len(), RAINDROP_COUNT);
            for _ in 0..5 {
                app.update();
            }
            // The raindrops fall, and stay on the screen
            let after = drops(&mut app);
            assert_ne!(before, after);
            for drop in after {
                assert!((0.0..100.0).contains(&drop.y));
            }
            // When the level is left, the rain stops
            go_to(&mut app, AppState::Menu);
            assert_eq!(drops(&mut app).len(), 0);
        }
    }

    /// Tests R15.9.1: It also rains in levels 3 and 7, where the fields of Jirri Basla are,
    /// so that the Zar Hyet, which walks the ground in levels with rain, is found close to these fields
    #[test]
    fn it_also_rains_in_levels_3_and_7() {
        for number in [3, 7] {
            let mut app = test_app();
            app.insert_resource(LevelNumber(number));
            go_to(&mut app, AppState::Playing);
            assert_eq!(drops(&mut app).len(), RAINDROP_COUNT, "level {number}");
            let level = crate::level::Level::load(crate::level::level_path(number)).unwrap();
            assert_ne!(level.find(crate::level::Tile::JirriBasla).len(), 0);
        }
    }
}
