//! The time spent in a run: only the time in the levels is counted,
//! from the moment a first key is pressed to the moment the player touches the finish line.

use bevy::prelude::*;

/// The time spent in the current level and in the whole run, in seconds
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct RunTime {
    /// The time spent in the current level, since a first key was pressed in it
    pub level: f32,
    /// The time spent in the levels that are cleared
    pub total: f32,
    /// The time spent in the level that was cleared last
    pub last_level: f32,
    /// Has a key been pressed in the current level, so that its time counts?
    pub started: bool,
}

/// Text that shows the time spent in a level and in the run, when a level is cleared
#[derive(Component)]
pub struct RunTimeText;

/// A time, such as `1:23.5`: minutes, seconds and tenths of a second
#[must_use]
pub fn format_time(_seconds: f32) -> String {
    String::new()
}

pub struct RunTimePlugin;

impl Plugin for RunTimePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunTime>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helps to test R4.3: The game tracks how much time is spent in a run
    #[test]
    fn times_are_shown_in_minutes_seconds_and_tenths() {
        assert_eq!(format_time(0.0), "0:00.0");
        assert_eq!(format_time(83.54), "1:23.5");
        assert_eq!(format_time(600.0), "10:00.0");
    }
}
