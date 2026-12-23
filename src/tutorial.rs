//! The tutorial level, in which the main character tells the player how to play,
//! in a text balloon.
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/levels/tutorial.svg" alt="The tutorial level" width="600">

use crate::app_state::AppState;
use bevy::prelude::*;

/// A text balloon of the main character, which makes it appear the main character is talking
#[derive(Component, Debug)]
pub struct TextBalloon(pub String);

/// The bottom of a text balloon, in percent of the height of the screen from the bottom:
/// just above the head of the main character, which is in the center of the screen
pub const TEXT_BALLOON_BOTTOM: f32 = 74.0;
/// The size of the text in a text balloon
pub const TEXT_BALLOON_FONT_SIZE: f32 = 20.0;

/// How far the player is in the tutorial
#[derive(Resource, Debug, Default)]
pub struct TutorialProgress {
    /// Where the player started, in pixels
    pub start_x: f32,
    /// The text balloon shown last: 0 for how to move right, 1 for none, 2 for 'what is that',
    /// 3 for how to use a flashbang, 4 for how to jump
    pub step: usize,
}

/// The number of blocks the player moves right before wondering what it sees
pub const WONDER_BLOCKS: f32 = 10.0;
/// The number of blocks the player moves right before being told how to use a flashbang
pub const FLASHBANG_BLOCKS: f32 = 20.0;

/// The text balloons of the tutorial
pub struct TutorialPlugin;

impl Plugin for TutorialPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_first_text_balloon)
            .add_systems(
                Update,
                (remove_balloon_after_moving_right, follow_progress)
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<TutorialProgress>),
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
    let text_of_balloon = text;
    let text = crate::key_text::parts_text(images, vec![parts], text, TEXT_BALLOON_FONT_SIZE);
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            TextBalloon(text_of_balloon.to_string()),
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
    level: Option<Res<crate::game::CurrentLevel>>,
) {
    if tutorial.is_none() {
        commands.remove_resource::<TutorialProgress>();
        return;
    }
    let start_x = level
        .and_then(|level| {
            level
                .0
                .find(crate::level::Tile::PlayerStart)
                .first()
                .map(|&(column, _)| (column as f32 + 0.5) * crate::level::TILE_SIZE)
        })
        .unwrap_or(0.0);
    commands.insert_resource(TutorialProgress { start_x, step: 0 });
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
    mut progress: ResMut<TutorialProgress>,
    balloons: Query<Entity, With<TextBalloon>>,
) {
    if progress.step == 0 && keys.just_pressed(bindings.key(crate::controls::Action::Right)) {
        balloons
            .iter()
            .for_each(|balloon| commands.entity(balloon).despawn());
        progress.step = 1;
    }
}

/// Further in the tutorial, the main character says what to do next,
/// in a text balloon that replaces the one before
fn follow_progress(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    bindings: Res<crate::controls::KeyBindings>,
    flashbang: Option<Res<crate::flashbang::FlashbangShown>>,
    mut progress: ResMut<TutorialProgress>,
    players: Query<&crate::physics::Body, With<crate::game::Player>>,
    balloons: Query<Entity, With<TextBalloon>>,
) {
    use crate::key_text::Part;
    let Some(player) = players.iter().next() else {
        return;
    };
    let moved = (player.position.x - progress.start_x) / crate::level::TILE_SIZE;
    let jump = bindings.key(crate::controls::Action::Jump);
    let next = match progress.step {
        1 if moved >= WONDER_BLOCKS => Some((
            vec![Part::Text(
                "Hey, what is that? Keep moving to the right".to_string(),
            )],
            "Hey, what is that? Keep moving to the right",
        )),
        2 if moved >= FLASHBANG_BLOCKS => Some((
            vec![
                Part::Text("Hold ".to_string()),
                Part::Key(jump),
                Part::Text(" to use a flashbang".to_string()),
            ],
            "Hold [Space] to use a flashbang",
        )),
        3 if flashbang.is_some_and(|shown| shown.0) => Some((
            vec![
                Part::Text("Press ".to_string()),
                Part::Key(jump),
                Part::Text(" to jump".to_string()),
            ],
            "Press [Space] to jump",
        )),
        _ => None,
    };
    if let Some((parts, text)) = next {
        balloons
            .iter()
            .for_each(|balloon| commands.entity(balloon).despawn());
        spawn_text_balloon(&mut commands, &mut images, parts, text);
        progress.step += 1;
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

    /// The text of the text balloon, if any
    fn balloon_text(app: &mut App) -> Option<String> {
        app.world_mut()
            .query::<&TextBalloon>()
            .iter(app.world())
            .next()
            .map(|balloon| balloon.0.clone())
    }

    /// Move the player this many blocks right of where it started, on the ground
    fn move_right(app: &mut App, blocks: f32) {
        let start = app.world().resource::<TutorialProgress>().start_x;
        let y = crate::game::tests_support::player_body(app).position.y;
        crate::game::tests_support::set_player(
            app,
            Vec2::new(start + blocks * crate::level::TILE_SIZE, y),
            Vec2::ZERO,
        );
        app.update();
        app.update();
    }

    /// Tests R20.3: The tutorial level has 1 ground block that is higher than the main ground.
    /// It is placed to the right, to be just outside of the Ardean View distance from where the player starts
    #[test]
    fn the_tutorial_has_one_higher_block_just_out_of_sight() {
        use crate::level::{Level, TILE_SIZE, TUTORIAL_PATH, Tile};
        let level = Level::load(TUTORIAL_PATH).unwrap();
        let higher: Vec<_> = level
            .find(Tile::Ground)
            .into_iter()
            .filter(|&(_, row)| row + 1 < level.height())
            .collect();
        assert_eq!(higher.len(), 1);
        let (column, row) = higher[0];
        assert_eq!(row + 2, level.height());
        let start = level.find(Tile::PlayerStart)[0].0;
        let distance = (column - start) as f32 * TILE_SIZE - TILE_SIZE / 2.0;
        let sight = crate::ardean_view::SIGHT_DISTANCE;
        assert!(distance > sight && distance < sight + 2.0 * TILE_SIZE);
    }

    /// Tests R20.4: When the player has moved 10 blocks to the right, the main character says
    /// 'Hey, what is that? Keep moving to the right', until the player has moved 20 blocks to the right
    #[test]
    fn after_10_blocks_the_main_character_wonders_what_that_is() {
        let mut app = start_tutorial();
        press(&mut app, KeyCode::ArrowRight);
        app.update();
        move_right(&mut app, 9.0);
        assert_eq!(balloon_text(&mut app), None);
        move_right(&mut app, 10.5);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Hey, what is that? Keep moving to the right")
        );
        move_right(&mut app, 15.0);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Hey, what is that? Keep moving to the right")
        );
    }

    /// Tests R20.5: When the player has moved 20 blocks to the right, the main character says
    /// 'Hold [Space] to use a flashbang', with the symbol of the jump key.
    /// This text is visible until a flashbang has been used
    #[test]
    fn after_20_blocks_the_main_character_tells_how_to_use_a_flashbang() {
        let mut app = start_tutorial();
        press(&mut app, KeyCode::ArrowRight);
        move_right(&mut app, 10.5);
        move_right(&mut app, 20.5);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Hold [Space] to use a flashbang")
        );
        move_right(&mut app, 30.0);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Hold [Space] to use a flashbang")
        );
    }

    /// Tests R20.6: When the player has used a flashbang, the main character says
    /// 'Press [Space] to jump', with the symbol of the jump key
    #[test]
    fn after_a_flashbang_the_main_character_tells_how_to_jump() {
        let mut app = start_tutorial();
        press(&mut app, KeyCode::ArrowRight);
        move_right(&mut app, 10.5);
        move_right(&mut app, 20.5);
        app.world_mut()
            .insert_resource(crate::flashbang::FlashbangTime(
                crate::flashbang::FLASHBANG_SECONDS,
            ));
        app.update();
        app.update();
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Press [Space] to jump")
        );
    }
}
