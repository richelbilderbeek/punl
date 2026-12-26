//! The time spent in a run: only the time in the levels is counted,
//! from the moment a first key is pressed to the moment the player touches the finish line.

use crate::app_state::AppState;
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
pub fn format_time(seconds: f32) -> String {
    let tenths = (seconds * 10.0).round() as u64;
    format!("{}:{:02}.{}", tenths / 600, (tenths / 10) % 60, tenths % 10)
}

pub struct RunTimePlugin;

impl Plugin for RunTimePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunTime>()
            .add_systems(OnEnter(AppState::Menu), start_a_new_run)
            .add_systems(
                Update,
                (
                    count_time
                        .run_if(in_state(AppState::Playing))
                        .run_if(not(resource_exists::<crate::game::LevelCleared>)),
                    show_times
                        .run_if(in_state(AppState::Playing))
                        .run_if(resource_added::<crate::game::LevelCleared>),
                ),
            );
    }
}

/// At the main menu, a new run starts
fn start_a_new_run(mut run_time: ResMut<RunTime>) {
    *run_time = RunTime::default();
}

/// The time in a level counts from the first key pressed in it
fn count_time(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mut run_time: ResMut<RunTime>) {
    if keys.get_just_pressed().next().is_some() {
        run_time.started = true;
    }
    if run_time.started {
        run_time.level += time.delta_secs();
    }
}

/// When the level is cleared, its time is added to the run, and both are shown
fn show_times(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut run_time: ResMut<RunTime>,
    language: Res<crate::locale::Language>,
) {
    run_time.last_level = run_time.level;
    run_time.total += run_time.level;
    run_time.level = 0.0;
    run_time.started = false;
    let text = format!(
        "{}\n{}",
        crate::locale::text(
            *language,
            "level-time",
            &[("time", &format_time(run_time.last_level))]
        ),
        crate::locale::text(
            *language,
            "total-time",
            &[("time", &format_time(run_time.total))]
        ),
    );
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Node {
                position_type: PositionType::Absolute,
                top: px(TIMES_TOP),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|parent| {
            // At the size of its image, as otherwise the layout may stretch it to many times its size
            let image = crate::svg::outlined_text_image(&text, 32.0, crate::svg::TEXT_COLOR);
            let size = image.size_f32();
            parent.spawn((
                RunTimeText,
                crate::svg::OutlinedText(text.clone()),
                ImageNode::new(images.add(image)),
                Node {
                    width: px(size.x),
                    height: px(size.y),
                    ..default()
                },
            ));
        });
}

/// How far from the top of the screen the times are shown
const TIMES_TOP: f32 = 200.0;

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
