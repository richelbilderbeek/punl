//! The tutorial level, in which the main character tells the player how to play,
//! in a text balloon.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/levels/tutorial.svg" alt="The tutorial level" width="600">

use crate::app_state::AppState;
use bevy::prelude::*;

/// A text balloon of the main character, which makes it appear the main character is talking
#[derive(Component, Debug)]
pub struct TextBalloon(pub String);

/// The sound of a voice that murmurs, when a text balloon appears
pub const MURMUR_PATH: &str = "sounds/murmur.ogg";

/// The bottom of a text balloon, in percent of the height of the screen from the bottom:
/// just above the head of the main character, which is in the center of the screen
pub const TEXT_BALLOON_BOTTOM: f32 = 74.0;
/// The size of the text in a text balloon
pub const TEXT_BALLOON_FONT_SIZE: f32 = 20.0;

/// How far the player is in the tutorial
#[derive(Resource, Debug, Default)]
pub struct TutorialProgress {
    /// Where the player started, in pixels, once the player is there
    pub start_x: Option<f32>,
    /// 0 while the main character tells how to move right, after that 1 + the index in `TALKS`
    /// of the next talk
    pub step: usize,
    /// Is the text balloon of the current talk shown?
    pub shown: bool,
}

/// When a talk of the main character starts or ends
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Moment {
    /// When the player has moved this many Ardean Distances to the right
    At(f32),
    /// When a flashbang has been used
    Flashbang,
}

/// What the main character says in the tutorial, from when to when: the key of its text
/// in `assets/locales/<language>/tutorial.ftl`. In these texts, `{ $action }` is shown
/// as the symbol of the action key, `{ $up }`, `{ $down }` and `{ $right }` as those of the
/// up, down and right keys
pub const TALKS: [(&str, Moment, Moment); 12] = [
    ("tutorial-what-is-that", Moment::At(0.5), Moment::At(0.9)),
    (
        "tutorial-hold-flashbang",
        Moment::At(1.0),
        Moment::Flashbang,
    ),
    ("tutorial-jump", Moment::Flashbang, Moment::At(1.2)),
    ("tutorial-flashbang-fades", Moment::At(1.3), Moment::At(1.9)),
    ("tutorial-ardean-view", Moment::At(2.0), Moment::At(2.5)),
    ("tutorial-water-pit", Moment::At(2.5), Moment::At(2.9)),
    ("tutorial-well-done", Moment::At(3.2), Moment::At(3.7)),
    ("tutorial-crate", Moment::At(3.8), Moment::At(4.4)),
    ("tutorial-walker", Moment::At(4.5), Moment::At(5.4)),
    ("tutorial-quicksand", Moment::At(5.6), Moment::At(6.3)),
    ("tutorial-escape", Moment::At(12.5), Moment::At(13.9)),
    (
        "tutorial-finish",
        Moment::At(14.0),
        Moment::At(f32::INFINITY),
    ),
];

/// The values inserted in the texts of the tutorial: these become the symbols of keys
const KEY_VALUES: [(&str, &str); 4] = [
    ("action", "[Space]"),
    ("up", "[Up]"),
    ("down", "[Down]"),
    ("right", "[Right]"),
];

/// The text of a talk in the tutorial, in a language, as text and the symbols of keys
#[must_use]
pub fn talk_parts(
    language: crate::locale::Language,
    key: &str,
    bindings: &crate::controls::KeyBindings,
) -> (String, Vec<crate::key_text::Part>) {
    use crate::key_text::Part;
    let text = crate::locale::text(language, key, &KEY_VALUES);
    let mut parts = vec![];
    let mut rest = text.as_str();
    while let Some(start) = rest.find('[') {
        let end = rest[start..]
            .find(']')
            .map_or(rest.len(), |end| start + end);
        let action = match &rest[start..=end] {
            "[Up]" => crate::controls::Action::Up,
            "[Down]" => crate::controls::Action::Down,
            "[Right]" => crate::controls::Action::Right,
            _ => crate::controls::Action::Act,
        };
        parts.push(Part::Text(rest[..start].to_string()));
        parts.push(Part::Key(bindings.key(action)));
        rest = &rest[end + 1..];
    }
    parts.push(Part::Text(rest.to_string()));
    parts.retain(|part| *part != Part::Text(String::new()));
    (text, parts)
}

/// The text balloons of the tutorial
pub struct TutorialPlugin;

/// When a text balloon appears, a short sound plays, as of a voice that murmurs
fn murmur_at_new_text_balloons(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    balloons: Query<(), Added<TextBalloon>>,
) {
    if !balloons.is_empty() {
        commands.spawn((
            AudioPlayer::<AudioSource>::new(asset_server.load(MURMUR_PATH)),
            PlaybackSettings::DESPAWN,
        ));
    }
}

impl Plugin for TutorialPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            murmur_at_new_text_balloons.run_if(resource_exists::<AssetServer>),
        )
        .add_systems(OnEnter(AppState::Playing), spawn_first_text_balloon)
        .add_systems(
            Update,
            (remove_balloon_after_moving_right, follow_progress)
                .chain()
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<TutorialProgress>),
        );
    }
}

/// The most characters on a line of a text balloon
pub const BALLOON_LINE_LENGTH: usize = 40;

/// The lines of a text balloon: a long text is split over multiple lines, at spaces.
/// A key takes as much space as two characters
#[must_use]
pub fn balloon_lines(parts: Vec<crate::key_text::Part>) -> Vec<Vec<crate::key_text::Part>> {
    use crate::key_text::Part;
    // The words and keys, one by one, and how long these are
    let pieces: Vec<(Part, usize)> = parts
        .iter()
        .flat_map(|part| match part {
            Part::Text(text) => text
                .split_whitespace()
                .map(|word| (Part::Text(word.to_string()), word.chars().count()))
                .collect(),
            Part::Key(key) => vec![(Part::Key(*key), 2)],
        })
        .collect();
    let total: usize = pieces.iter().map(|(_, length)| length + 1).sum();
    if total <= BALLOON_LINE_LENGTH + 1 {
        return vec![parts];
    }
    let mut lines = vec![];
    let mut line: Vec<Part> = vec![];
    let mut line_length = 0;
    for (piece, length) in pieces {
        if line_length > 0 && line_length + 1 + length > BALLOON_LINE_LENGTH {
            lines.push(std::mem::take(&mut line));
            line_length = 0;
        }
        line_length += length + usize::from(line_length > 0);
        // Words next to each other are one text
        if let (Some(Part::Text(text)), Part::Text(word)) = (line.last_mut(), &piece) {
            text.push(' ');
            text.push_str(word);
        } else {
            line.push(piece);
        }
    }
    lines.push(line);
    lines
}

/// A text balloon above the main character, which is in the center of the screen,
/// with a line from the balloon down to the main character
pub fn spawn_text_balloon(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    parts: Vec<crate::key_text::Part>,
    text: &str,
) {
    spawn_text_balloon_in(
        commands,
        images,
        parts,
        text,
        AppState::Playing,
        Node {
            bottom: percent(TEXT_BALLOON_BOTTOM),
            ..default()
        },
    );
}

/// A text balloon of an nsana, in a screen, placed by the bottom and margin of `place`,
/// with a line from the balloon down to the nsana
pub fn spawn_text_balloon_in(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    parts: Vec<crate::key_text::Part>,
    text: &str,
    state: AppState,
    place: Node,
) -> Entity {
    let text_of_balloon = text;
    let text =
        crate::key_text::parts_text(images, balloon_lines(parts), text, TEXT_BALLOON_FONT_SIZE);
    commands
        .spawn((
            DespawnOnExit(state),
            TextBalloon(text_of_balloon.to_string()),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..place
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
            // The line from the balloon to the nsana
            balloon.spawn((
                Node {
                    width: px(2),
                    height: px(16),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
        })
        .id()
}

/// At the start of the tutorial level, the main character says how to move right
fn spawn_first_text_balloon(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    bindings: Res<crate::controls::KeyBindings>,
    language: Res<crate::locale::Language>,
) {
    if tutorial.is_none() {
        commands.remove_resource::<TutorialProgress>();
        return;
    }
    commands.insert_resource(TutorialProgress::default());
    let (text, parts) = talk_parts(*language, "tutorial-move-right", &bindings);
    spawn_text_balloon(&mut commands, &mut images, parts, &text);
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
    language: Res<crate::locale::Language>,
    mut progress: ResMut<TutorialProgress>,
    players: Query<&crate::physics::Body, With<crate::game::Player>>,
    balloons: Query<Entity, With<TextBalloon>>,
) {
    let x = players.iter().map(|player| player.position.x).next();
    let start_x = *progress.start_x.get_or_insert(x.unwrap_or_default());
    let moved = (x.unwrap_or(start_x) - start_x) / crate::ardean_view::ARDEAN_DISTANCE;
    let flashbang_used = flashbang.is_some_and(|shown| shown.0);
    let reached = |moment: Moment| match moment {
        Moment::At(distance) => moved >= distance,
        Moment::Flashbang => flashbang_used,
    };
    if progress.step == 0 {
        return;
    }
    let (key, start, end) = TALKS[progress.step - 1];
    if progress.shown && reached(end) {
        balloons
            .iter()
            .for_each(|balloon| commands.entity(balloon).despawn());
        progress.shown = false;
        progress.step += 1;
    } else if !progress.shown && reached(start) {
        let (text, parts) = talk_parts(*language, key, &bindings);
        spawn_text_balloon(&mut commands, &mut images, parts, &text);
        progress.shown = true;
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

    /// Tests R16.1: In both the tutorial level and the main game, text is displayed via a text balloon
    /// from the main character, making it appear the main character is talking
    /// Tests R18.6: When a text balloon appears, a short sound plays, as of a voice that murmurs
    #[test]
    fn a_text_balloon_plays_a_murmur() {
        let mut app = crate::test_utils::test_app();
        crate::test_utils::go_to(&mut app, AppState::Opening);
        for _ in 0..3 {
            app.update();
        }
        let murmurs = app
            .world_mut()
            .query::<&AudioPlayer<AudioSource>>()
            .iter(app.world())
            .filter(|player| {
                player
                    .0
                    .path()
                    .is_some_and(|path| path.to_string() == crate::tutorial::MURMUR_PATH)
            })
            .count();
        // Yendred in the opening sequence
        assert_eq!(murmurs, 1);
        assert!(std::path::Path::new(&format!("assets/{}", crate::tutorial::MURMUR_PATH)).exists());
    }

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
        // In the main game too
        let mut app = start_level_1();
        assert_eq!(count::<TextBalloon>(&mut app), 1);
    }

    /// Tests R16.2: At the start of the tutorial level, the main character says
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

    /// Move the player this many Ardean Distances right of where it started, high above the ground
    fn move_right(app: &mut App, distances: f32) {
        let blocks = distances * crate::ardean_view::ARDEAN_DISTANCE / crate::level::TILE_SIZE;
        let start = app.world().resource::<TutorialProgress>().start_x.unwrap();
        // Above the ground, so that the player never touches the quicksand nor the walker
        let y = 12.0 * crate::level::TILE_SIZE;
        crate::game::tests_support::set_player(
            app,
            Vec2::new(start + blocks * crate::level::TILE_SIZE, y),
            Vec2::ZERO,
        );
        app.update();
        app.update();
    }

    /// Tests R16.3: The tutorial level has a minimal set of features to introduce the player to the
    /// most important game mechanics
    /// Tests R16.3.1: The tutorial level has 1 ground block that is higher than the main ground,
    /// 1.1 AD right from the player's starting position
    /// Tests R16.3.2: The tutorial level has a 2-block wide 3-block deep pit with water, 3 AD right
    /// from the player's starting position
    #[test]
    fn the_tutorial_has_a_higher_block_and_a_pit_with_water() {
        use crate::level::{Level, TILE_SIZE, TUTORIAL_PATH, Tile};
        let level = Level::load(TUTORIAL_PATH).unwrap();
        let (start, start_row) = level.find(Tile::PlayerStart)[0];
        let surface = start_row + 1;
        let ad = crate::ardean_view::ARDEAN_DISTANCE / TILE_SIZE;
        // (1) One higher ground block
        let higher: Vec<_> = level
            .find(Tile::Ground)
            .into_iter()
            .filter(|&(_, row)| row < surface)
            .collect();
        assert_eq!(higher.len(), 1);
        let (column, row) = higher[0];
        assert_eq!(row + 1, surface);
        assert!(((column - start) as f32 - 1.1 * ad).abs() <= 0.5);
        // (2) A pit with water, 2 blocks wide and 3 blocks deep
        let water = level.find(Tile::Water);
        assert_eq!(water.len(), 6);
        let left = water.iter().map(|&(column, _)| column).min().unwrap();
        let right = water.iter().map(|&(column, _)| column).max().unwrap();
        assert_eq!(right - left + 1, 2);
        let top = water.iter().map(|&(_, row)| row).min().unwrap();
        let bottom = water.iter().map(|&(_, row)| row).max().unwrap();
        assert_eq!((top, bottom - top + 1), (surface, 3));
        assert_eq!(level.tile(left as i32, bottom as i32 + 1), Tile::Ground);
        assert!(((left - start) as f32 - 3.0 * ad).abs() <= 0.5);
    }

    /// Tests R16.4: When the player has moved 0.5 AD to the right, the main character says
    /// 'Hey, what is that? Keep moving to the right', until the player has moved 0.9 AD to the right
    #[test]
    fn after_10_blocks_the_main_character_wonders_what_that_is() {
        let mut app = start_tutorial();
        press(&mut app, KeyCode::ArrowRight);
        app.update();
        move_right(&mut app, 0.45);
        assert_eq!(balloon_text(&mut app), None);
        move_right(&mut app, 0.55);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Hey, what is that? Keep moving to the right")
        );
        move_right(&mut app, 0.85);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Hey, what is that? Keep moving to the right")
        );
        move_right(&mut app, 0.95);
        assert_eq!(balloon_text(&mut app), None);
    }

    /// Tests R16.5: When the player has moved 1.0 AD to the right, the main character says
    /// 'Hold [Space] to use a flashbang', with the symbol of the action key.
    /// This text is visible until a flashbang has been used
    #[test]
    fn after_20_blocks_the_main_character_tells_how_to_use_a_flashbang() {
        let mut app = start_tutorial();
        press(&mut app, KeyCode::ArrowRight);
        move_right(&mut app, 0.55);
        move_right(&mut app, 1.05);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Hold [Space] to use a flashbang")
        );
        move_right(&mut app, 1.5);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Hold [Space] to use a flashbang")
        );
    }

    /// Tests R16.6: When the player has used a flashbang, the main character says
    /// 'Press [Up] to jump', with the symbol of the up key, until the player has progressed to 1.2 AD
    #[test]
    fn after_a_flashbang_the_main_character_tells_how_to_jump() {
        let mut app = start_tutorial();
        press(&mut app, KeyCode::ArrowRight);
        move_right(&mut app, 0.55);
        move_right(&mut app, 0.95);
        move_right(&mut app, 1.05);
        app.world_mut()
            .insert_resource(crate::flashbang::FlashbangTime(
                crate::flashbang::FLASHBANG_SECONDS,
            ));
        // One update ends a talk, the next starts the following one
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("Press [Up] to jump")
        );
        move_right(&mut app, 1.25);
        assert_eq!(balloon_text(&mut app), None);
    }

    /// Walk through the tutorial, using a flashbang on the way, to this many Ardean Distances
    fn walk_to(app: &mut App, distance: f32) {
        press(app, KeyCode::ArrowRight);
        for step in [0.55, 0.95, 1.05] {
            move_right(app, step);
        }
        app.world_mut()
            .insert_resource(crate::flashbang::FlashbangTime(
                crate::flashbang::FLASHBANG_SECONDS,
            ));
        app.update();
        let mut at = 1.05;
        while at < distance {
            at = (at + 0.05_f32).min(distance);
            move_right(app, at);
        }
    }

    /// The text balloon at these Ardean Distances in the tutorial
    fn texts_at(distances: &[f32]) -> Vec<Option<String>> {
        let mut app = start_tutorial();
        let mut texts = vec![];
        for &distance in distances {
            walk_to(&mut app, distance);
            texts.push(balloon_text(&mut app));
        }
        texts
    }

    /// Tests R16.7: When the player has progressed to 1.3 AD, the main character says
    /// 'A flashbang only lasts a couple of seconds, before it fades out', until the player reaches 1.9 AD
    #[test]
    fn the_main_character_tells_that_a_flashbang_fades_out() {
        let text =
            Some("A flashbang only lasts a couple of seconds, before it fades out".to_string());
        assert_eq!(
            texts_at(&[1.35, 1.85, 1.95]),
            vec![text.clone(), text, None]
        );
    }

    /// Tests R16.8: When the player has progressed to 2.0 AD, the main character says
    /// 'The circle, called the Ardean View, shows how I see the world', until the player reaches 2.5 AD
    #[test]
    fn the_main_character_tells_what_the_ardean_view_is() {
        let text =
            Some("The circle, called the Ardean View, shows how I see the world".to_string());
        assert_eq!(texts_at(&[2.05, 2.45]), vec![text.clone(), text]);
    }

    /// Tests R16.9: When the player has progressed to 2.5 AD, the main character says
    /// 'We are approaching a pit with water. It is harmless. Try to jump over it using the Ardean View',
    /// until the player reaches 2.9 AD
    #[test]
    fn the_main_character_warns_for_the_pit_with_water() {
        let text = Some(
            "We are approaching a pit with water. It is harmless. Try to jump over it using the Ardean View"
                .to_string(),
        );
        assert_eq!(
            texts_at(&[2.55, 2.85, 2.95]),
            vec![text.clone(), text, None]
        );
    }

    /// Tests R16.10: When the player has progressed to 3.2 AD, the main character says
    /// 'Well done! Understanding the Ardean View makes a beginner into an expert', until the player reaches 3.7 AD
    #[test]
    fn the_main_character_says_well_done() {
        let text = Some(
            "Well done! Understanding the Ardean View makes a beginner into an expert".to_string(),
        );
        assert_eq!(
            texts_at(&[3.25, 3.65, 3.75]),
            vec![text.clone(), text, None]
        );
    }

    /// Tests R16.1.1: A long text is split over multiple lines, so that the text balloon fits on the screen
    #[test]
    fn a_long_text_is_split_over_lines() {
        let long = crate::locale::text(
            crate::locale::Language::English,
            crate::journey::JOURNEY_TALKS[3].2,
            &[],
        );
        let lines = balloon_lines(vec![Part::Text(long.clone())]);
        assert!(lines.len() > 1);
        let line_text = |line: &Vec<Part>| -> String {
            line.iter()
                .map(|part| match part {
                    Part::Text(text) => text.clone(),
                    Part::Key(_) => "[]".to_string(),
                })
                .collect()
        };
        assert!(
            lines
                .iter()
                .all(|line| line_text(line).len() <= BALLOON_LINE_LENGTH)
        );
        let joined: Vec<String> = lines.iter().map(line_text).collect();
        assert_eq!(joined.join(" "), long);
        // A short text with a key stays on one line
        let words = |text: &str| Part::Text(text.to_string());
        let key = Part::Key(KeyCode::ArrowDown);
        let short = vec![words("Press "), key.clone(), words(" to jump")];
        assert_eq!(balloon_lines(short.clone()), vec![short]);
        // A long text with a key is split too, also when it has Swedish letters
        let long = vec![
            words("En låda i marken! Stå på den och tryck på "),
            key.clone(),
            words(" för att öppna den"),
        ];
        assert_eq!(
            balloon_lines(long),
            vec![
                vec![words("En låda i marken! Stå på den och tryck")],
                vec![words("på"), key, words("för att öppna den")],
            ]
        );
    }

    /// Tests R16.11: To introduce the other most important features of the game, the tutorial level
    /// has a crate with a cross in the ground, 4 AD right from the player's starting position
    /// Tests R16.11.1: The tutorial level has a harmless walker, 5 AD right from the player's
    /// starting position
    /// Tests R16.11.2: The tutorial level has a pit with quicksand, 2 blocks wide and 2 blocks
    /// deep, 6 AD right from the player's starting position
    #[test]
    fn the_tutorial_has_a_crate_a_walker_and_quicksand() {
        use crate::level::{Level, TILE_SIZE, TUTORIAL_PATH, Tile};
        let level = Level::load(TUTORIAL_PATH).unwrap();
        let (start, start_row) = level.find(Tile::PlayerStart)[0];
        let surface = start_row + 1;
        let ad = crate::ardean_view::ARDEAN_DISTANCE / TILE_SIZE;
        let at =
            |column: usize, distance: f32| ((column - start) as f32 - distance * ad).abs() <= 0.5;
        let crates = level.find(Tile::PowerUpBlockUp);
        assert_eq!(crates.len(), 1);
        assert!(at(crates[0].0, 4.0) && crates[0].1 == surface);
        let walkers = level.find(Tile::WalkEnemy);
        assert_eq!(walkers.len(), 1);
        assert!(at(walkers[0].0, 5.0) && walkers[0].1 + 1 == surface);
        let quicksand = level.find(Tile::Quicksand);
        assert_eq!(quicksand.len(), 4);
        assert!(
            quicksand
                .iter()
                .all(|&(_, row)| row == surface || row == surface + 1)
        );
        assert!(at(
            quicksand.iter().map(|&(column, _)| column).min().unwrap(),
            6.0
        ));
    }

    /// Tests R16.12: When the player has progressed to 3.8 AD, the main character says
    /// 'A crate in the ground! Stand on it and press [Down] to open it', with the symbol of the down key,
    /// until the player reaches 4.4 AD
    #[test]
    fn the_main_character_tells_how_to_open_a_crate() {
        let text =
            Some("A crate in the ground! Stand on it and press [Down] to open it".to_string());
        assert_eq!(
            texts_at(&[3.85, 4.35, 4.45]),
            vec![text.clone(), text, None]
        );
    }

    /// Tests R16.13: When the player has progressed to 4.5 AD, the main character says
    /// 'A walker: harmless, without spikes. Jump on it to defeat it', until the player reaches 5.4 AD
    #[test]
    fn the_main_character_tells_how_to_defeat_a_walker() {
        let text = Some("A walker: harmless, without spikes. Jump on it to defeat it".to_string());
        assert_eq!(
            texts_at(&[4.55, 5.35, 5.45]),
            vec![text.clone(), text, None]
        );
    }

    /// Tests R16.14: When the player has progressed to 5.6 AD, the main character says
    /// 'Quicksand! It is deadly: jump over it', until the player reaches 6.3 AD
    #[test]
    fn the_main_character_warns_for_quicksand() {
        let text = Some("Quicksand! It is deadly: jump over it".to_string());
        assert_eq!(
            texts_at(&[5.65, 6.25, 6.35]),
            vec![text.clone(), text, None]
        );
    }

    /// Tests R16.15: When the player has progressed to 14 AD, the main character says
    /// 'Touch the white finish blocks to end the tutorial'
    #[test]
    fn the_main_character_tells_how_to_end_the_tutorial() {
        let text = Some("Touch the white finish blocks to end the tutorial".to_string());
        assert_eq!(texts_at(&[14.05]), vec![text]);
    }

    /// Tests R16.17: When the player has progressed to 12.5 AD, near the end of the tutorial
    /// level, the main character says 'You can always press Escape to end the tutorial', until
    /// the player reaches 13.9 AD
    #[test]
    fn the_main_character_tells_that_escape_ends_the_tutorial() {
        let text = Some("You can always press Escape to end the tutorial".to_string());
        assert_eq!(
            texts_at(&[12.55, 13.85, 13.95]),
            vec![text.clone(), text, None]
        );
    }

    /// Helps to test R4.4: The game supports multiple languages: English, which is the default, and Swedish
    #[test]
    fn the_main_character_talks_in_the_chosen_language() {
        let mut app = test_app();
        app.insert_resource(crate::locale::Language::Swedish);
        press(&mut app, KeyCode::KeyT);
        press(&mut app, KeyCode::KeyS);
        go_to(&mut app, AppState::Playing);
        app.update();
        let parts: Vec<Part> = app
            .world_mut()
            .query::<&Part>()
            .iter(app.world())
            .cloned()
            .collect();
        assert!(
            parts.contains(&Part::Text("Tryck på ".to_string())),
            "{parts:?}"
        );
    }
}
