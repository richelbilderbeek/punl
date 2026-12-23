//! The journey from Punizla to Vanizla, on the planet Arde,
//! of which the main character, eager, tells about the features of its planet.

use crate::app_state::AppState;
use bevy::prelude::*;

/// Where in a level the main character tells something
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// At the start of the level, until the player moves right
    Start,
    /// Passing the bricks: the remains of a dam
    Bricks,
    /// Passing the stationary neutral mobs of a kind
    Mobs(crate::mobs::MobKind),
    /// Near the end of the level
    End,
}

/// What the main character tells about Arde during the journey: the level, where, and the text
pub const JOURNEY_TALKS: [(usize, Place, &str); 3] = [
    (1, Place::Start, "Punl it is"),
    (
        4,
        Place::Bricks,
        "Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants",
    ),
    (
        6,
        Place::Bricks,
        "Long ago, the Vanizlans built a counter-dam on this plateau to prevent being flooded by the Punizlans. Here are its remnants",
    ),
];

/// What the main character tells about Arde during the journey
pub struct JourneyPlugin;

impl Plugin for JourneyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), start_journey_talks)
            .add_systems(
                Update,
                tell_about_arde
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<JourneyProgress>)
                    .run_if(resource_exists::<crate::game::CurrentLevel>),
            );
    }
}

/// What the main character tells in a level of the main game
#[derive(Resource, Debug, Default)]
pub struct JourneyProgress {
    /// The text that the main character tells in this level
    pub text: &'static str,
    /// Is it told at the start of the level, until the player moves right?
    pub at_start: bool,
    /// Where it is told: between these x coordinates, in pixels, if not at the start:
    /// where the bricks are. Not a number until the level is known
    pub from_x: f32,
    pub to_x: f32,
    /// Is it being told now?
    pub shown: bool,
}

/// In the main game, the main character tells about Arde: at the start of level 1,
/// and where the remains of the dams are, in levels 4 and 6
fn start_journey_talks(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    level_number: Res<crate::game::LevelNumber>,
) {
    commands.remove_resource::<JourneyProgress>();
    let Some(&(number, _, text)) = JOURNEY_TALKS
        .iter()
        .find(|(number, _, _)| *number == level_number.0)
    else {
        return;
    };
    if tutorial.is_some() {
        return;
    }
    let at_start = number == 1;
    if at_start {
        crate::tutorial::spawn_text_balloon(
            &mut commands,
            &mut images,
            vec![crate::key_text::Part::Text(text.to_string())],
            text,
        );
    }
    commands.insert_resource(JourneyProgress {
        text,
        at_start,
        from_x: f32::NAN,
        to_x: f32::NAN,
        shown: at_start,
    });
}

/// The main character tells about Arde: at the start until the player moves right,
/// or while it passes the remains of a dam
fn tell_about_arde(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<crate::controls::KeyBindings>,
    mut progress: ResMut<JourneyProgress>,
    level: Res<crate::game::CurrentLevel>,
    players: Query<&crate::physics::Body, With<crate::game::Player>>,
    balloons: Query<Entity, With<crate::tutorial::TextBalloon>>,
) {
    if progress.from_x.is_nan() {
        let tile = crate::level::TILE_SIZE;
        let bricks: Vec<f32> = level
            .0
            .find(crate::level::Tile::Brick)
            .into_iter()
            .map(|(column, _)| column as f32 * tile)
            .collect();
        progress.from_x = bricks.iter().copied().fold(f32::INFINITY, f32::min);
        progress.to_x = bricks.iter().copied().fold(f32::NEG_INFINITY, f32::max) + tile;
    }
    let wanted = if progress.at_start {
        progress.shown && !keys.just_pressed(bindings.key(crate::controls::Action::Right))
    } else {
        players
            .iter()
            .any(|player| (progress.from_x..progress.to_x).contains(&player.position.x))
    };
    if wanted == progress.shown {
        return;
    }
    progress.shown = wanted;
    balloons
        .iter()
        .for_each(|balloon| commands.entity(balloon).despawn());
    if wanted {
        let text = progress.text;
        crate::tutorial::spawn_text_balloon(
            &mut commands,
            &mut images,
            vec![crate::key_text::Part::Text(text.to_string())],
            text,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;
    use crate::tutorial::TextBalloon;

    /// The text of the text balloon, if any
    fn balloon_text(app: &mut App) -> Option<String> {
        app.world_mut()
            .query::<&TextBalloon>()
            .iter(app.world())
            .next()
            .map(|balloon| balloon.0.clone())
    }

    fn start_level(number: usize) -> App {
        let mut app = test_app();
        press(&mut app, KeyCode::Digit1);
        app.world_mut()
            .insert_resource(crate::game::LevelNumber(number));
        app.world_mut().insert_resource(crate::game::LevelPath(
            crate::level::level_path(number).into(),
        ));
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    fn put_player_at_column(app: &mut App, column: usize) {
        let y = crate::game::tests_support::player_body(app).position.y;
        crate::game::tests_support::set_player(
            app,
            Vec2::new((column as f32 + 0.5) * crate::level::TILE_SIZE, y),
            Vec2::ZERO,
        );
        app.update();
        app.update();
    }

    /// The columns of the bricks in a level
    fn brick_columns(number: usize) -> (usize, usize) {
        let level = crate::level::Level::load(crate::level::level_path(number)).unwrap();
        let columns: Vec<usize> = level
            .find(crate::level::Tile::Brick)
            .into_iter()
            .map(|(column, _)| column)
            .collect();
        (
            *columns.iter().min().unwrap(),
            *columns.iter().max().unwrap(),
        )
    }

    /// Tests R24.1: The game is a journey from Punizla to Vanizla on the planet Arde
    #[test]
    fn the_game_is_a_journey_from_punizla_to_vanizla() {
        let requirements = std::fs::read_to_string("docs/requirements.md").unwrap();
        assert!(requirements.contains("from Punizla to Vanizla, on the continent of Ajem Kollosh"));
        assert!(
            std::fs::read_to_string("src/level_start.rs")
                .unwrap()
                .contains("Vanizla")
        );
    }

    /// Tests R24.2: The player character is eager to tell about the features of its planet
    #[test]
    fn the_main_character_tells_about_arde() {
        assert!(JOURNEY_TALKS.len() >= 3);
    }

    /// Tests R24.3: At the start of level 1, the character says 'Punl it is'
    /// until the player presses the right arrow key
    #[test]
    fn at_the_start_of_level_1_the_main_character_says_punl_it_is() {
        let mut app = start_level(1);
        assert_eq!(balloon_text(&mut app).as_deref(), Some("Punl it is"));
        press(&mut app, KeyCode::ArrowRight);
        app.update();
        assert_eq!(balloon_text(&mut app), None);
        let mut app = start_level(2);
        assert_eq!(balloon_text(&mut app), None);
    }

    /// Tests R24.4: When the character passes the remains of the dam at the Punizla side of Dahl Radam,
    /// it says: 'Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants'
    #[test]
    fn at_the_dam_of_the_punizlans_the_main_character_tells_about_it() {
        let (first, last) = brick_columns(4);
        let mut app = start_level(4);
        put_player_at_column(&mut app, first - 20);
        assert_eq!(balloon_text(&mut app), None);
        put_player_at_column(&mut app, usize::midpoint(first, last));
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some(
                "Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants"
            )
        );
        put_player_at_column(&mut app, last + 20);
        assert_eq!(balloon_text(&mut app), None);
    }

    /// Tests R24.5: When the character passes the remains of the dam at the Vanizla side of Dahl Radam,
    /// it says: 'Long ago, the Vanizlans built a counter-dam on this plateau
    /// to prevent being flooded by the Punizlans. Here are its remnants'
    #[test]
    fn at_the_dam_of_the_vanizlans_the_main_character_tells_about_it() {
        let (first, last) = brick_columns(6);
        let mut app = start_level(6);
        put_player_at_column(&mut app, usize::midpoint(first, last));
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some(
                "Long ago, the Vanizlans built a counter-dam on this plateau to prevent being flooded by the Punizlans. Here are its remnants"
            )
        );
        put_player_at_column(&mut app, last + 20);
        assert_eq!(balloon_text(&mut app), None);
    }

    /// Tests R24.6: During the journey, the character also tells about Arde, as in Table 2.
    /// A text at the start of a level is said until the player presses the right arrow key.
    /// A text at a place is said while the character passes that place
    #[test]
    fn the_main_character_tells_about_arde_as_in_table_2() {
        // Table 2 is what the game says
        let requirements = std::fs::read_to_string("docs/requirements.md").unwrap();
        for &(number, place, text) in &JOURNEY_TALKS {
            let when = match place {
                Place::Start => "At the start".to_string(),
                Place::Bricks => continue,
                Place::Mobs(crate::mobs::MobKind::BarPrala) => "Passing a Bar Prala".to_string(),
                Place::Mobs(crate::mobs::MobKind::JirriBasla) => {
                    "Passing the Jirri Basla".to_string()
                }
                Place::End => "Near the end".to_string(),
            };
            if number == 1 {
                continue;
            }
            let row = format!("| {number} | {when} | '{text}' |");
            assert!(requirements.contains(&row), "{row}");
        }
        // At the start of level 4
        let mut app = start_level(4);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("It rains every day on the slopes of Dahl Radam")
        );
        press(&mut app, KeyCode::ArrowRight);
        app.update();
        assert_eq!(balloon_text(&mut app), None);
        // Passing the Bar Prala of level 5
        let mut app = start_level(5);
        press(&mut app, KeyCode::ArrowRight);
        app.update();
        let mushroom = crate::level::Level::load(crate::level::level_path(5))
            .unwrap()
            .find(crate::level::Tile::BarPrala)[0]
            .0;
        put_player_at_column(&mut app, mushroom - 2);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("A Bar Prala: a mushroom that only grows far away from the cities")
        );
        // Near the end of level 9
        let mut app = start_level(9);
        let finish = crate::level::Level::load(crate::level::level_path(9))
            .unwrap()
            .find(crate::level::Tile::Finish)
            .iter()
            .map(|&(column, _)| column)
            .min()
            .unwrap();
        put_player_at_column(&mut app, finish - 3);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("There is Vanizla! Our journey is almost over")
        );
    }
}
