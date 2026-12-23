//! The tutorial level, in which the main character tells the player how to play,
//! in a text balloon.
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/levels/tutorial.svg" alt="The tutorial level" width="600">

use crate::app_state::AppState;
use bevy::prelude::*;

/// A text balloon of the main character, which makes it appear the main character is talking
#[derive(Component, Debug)]
pub struct TextBalloon;

/// The bottom of a text balloon, in percent of the height of the screen from the bottom:
/// just above the head of the main character, which is in the center of the screen
pub const TEXT_BALLOON_BOTTOM: f32 = 74.0;
/// The size of the text in a text balloon
pub const TEXT_BALLOON_FONT_SIZE: f32 = 20.0;

/// The text balloons of the tutorial
pub struct TutorialPlugin;

impl Plugin for TutorialPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_first_text_balloon)
            .add_systems(
                Update,
                remove_balloon_after_moving_right.run_if(in_state(AppState::Playing)),
            );
    }
}

/// A text balloon above the main character, which is in the center of the screen,
/// with a line from the balloon down to the main character
fn spawn_text_balloon(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    parts: Vec<crate::key_text::Part>,
    text: &str,
) {
    let text = crate::key_text::parts_text(images, vec![parts], text, TEXT_BALLOON_FONT_SIZE);
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            TextBalloon,
            Node {
                position_type: PositionType::Absolute,
                bottom: percent(TEXT_BALLOON_BOTTOM),
                left: px(0),
                right: px(0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|balloon| {
            balloon
                .spawn((
                    Node {
                        padding: UiRect::axes(px(12), px(6)),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BorderColor::all(Color::WHITE),
                    BackgroundColor(Color::BLACK),
                ))
                .with_children(|inside| {
                    inside.spawn(text);
                });
            // The line from the balloon to the main character
            balloon.spawn((
                Node {
                    width: px(2),
                    height: px(16),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
        });
}

/// At the start of the tutorial level, the main character says how to move right
fn spawn_first_text_balloon(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    bindings: Res<crate::controls::KeyBindings>,
) {
    if tutorial.is_none() {
        return;
    }
    let right = bindings.key(crate::controls::Action::Right);
    spawn_text_balloon(
        &mut commands,
        &mut images,
        vec![
            crate::key_text::Part::Text("Press ".to_string()),
            crate::key_text::Part::Key(right),
            crate::key_text::Part::Text(" to move right".to_string()),
        ],
        "Press [→] to move right",
    );
}

/// The text balloon goes away when the player pressed the key to move right
fn remove_balloon_after_moving_right(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<crate::controls::KeyBindings>,
    balloons: Query<Entity, With<TextBalloon>>,
) {
    if keys.just_pressed(bindings.key(crate::controls::Action::Right)) {
        balloons
            .iter()
            .for_each(|balloon| commands.entity(balloon).despawn());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Action;
    use crate::key_text::Part;
    use crate::test_utils::*;

    fn start_tutorial() -> App {
        let mut app = test_app();
        press(&mut app, KeyCode::KeyT);
        press(&mut app, KeyCode::KeyS);
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    fn start_level_1() -> App {
        let mut app = test_app();
        press(&mut app, KeyCode::Digit1);
        press(&mut app, KeyCode::KeyS);
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    /// Tests R20.1: In the tutorial level, text is displayed via a text balloon from the main character,
    /// making it appear the main character is talking
    #[test]
    fn in_the_tutorial_the_main_character_talks_in_a_text_balloon() {
        let mut app = start_tutorial();
        assert_eq!(count::<TextBalloon>(&mut app), 1);
        // Above the main character, which is in the center of the screen
        let node = app
            .world_mut()
            .query_filtered::<&Node, With<TextBalloon>>()
            .single(app.world())
            .unwrap()
            .clone();
        let Val::Percent(bottom) = node.bottom else {
            panic!("The bottom of a text balloon is a percentage");
        };
        assert!(bottom > 50.0);
        let mut app = start_level_1();
        assert_eq!(count::<TextBalloon>(&mut app), 0);
    }

    /// Tests R20.2: At the start of the tutorial level, the main character says
    /// 'Press [→] to move right', with the symbol of the key to move right.
    /// The text balloon goes away when the player pressed the key to move right
    #[test]
    fn at_the_start_of_the_tutorial_the_main_character_says_how_to_move_right() {
        let mut app = start_tutorial();
        let right = app
            .world()
            .resource::<crate::controls::KeyBindings>()
            .key(Action::Right);
        let parts: Vec<Part> = app
            .world_mut()
            .query::<&Part>()
            .iter(app.world())
            .cloned()
            .collect();
        assert!(parts.contains(&Part::Key(right)));
        assert!(parts.contains(&Part::Text("Press ".to_string())));
        assert!(parts.contains(&Part::Text(" to move right".to_string())));
        press(&mut app, right);
        app.update();
        assert_eq!(count::<TextBalloon>(&mut app), 0);
    }
}
