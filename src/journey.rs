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
    /// Passing the first tile of a kind in the level, such as an organism
    Near(crate::level::Tile),
    /// Near the end of the level
    End,
}

/// What the main character tells about Arde during the journey: the level, where,
/// and the key of the text in `assets/locales/<language>/journey.ftl`
pub const JOURNEY_TALKS: [(usize, Place, &str); 18] = [
    (1, Place::Start, "journey-punl-it-is"),
    (1, Place::Near(crate::level::Tile::Nsana), "journey-nsana"),
    (
        1,
        Place::Near(crate::level::Tile::RaNifid),
        "journey-ra-nifid",
    ),
    (1, Place::End, "journey-sea"),
    (
        3,
        Place::Near(crate::level::Tile::TahtiNeml),
        "journey-tahti-neml",
    ),
    (
        3,
        Place::Mobs(crate::mobs::MobKind::JirriBasla),
        "journey-jirri-basla",
    ),
    (4, Place::Start, "journey-rain"),
    (4, Place::Bricks, "journey-dam"),
    (
        4,
        Place::Near(crate::level::Tile::ZarHyet),
        "journey-zar-hyet",
    ),
    (
        4,
        Place::Near(crate::level::Tile::BesSallur),
        "journey-bes-sallur",
    ),
    (5, Place::Start, "journey-dahl-radam"),
    (
        5,
        Place::Mobs(crate::mobs::MobKind::BarPrala),
        "journey-bar-prala",
    ),
    (
        5,
        Place::Mobs(crate::mobs::MobKind::Shrine),
        "journey-shrine",
    ),
    (
        5,
        Place::Near(crate::level::Tile::BalatSrar),
        "journey-balat-srar",
    ),
    (6, Place::Bricks, "journey-counter-dam"),
    (
        6,
        Place::Near(crate::level::Tile::MilDwili),
        "journey-mil-dwili",
    ),
    (
        7,
        Place::Mobs(crate::mobs::MobKind::JirriBasla),
        "journey-more-jirri-basla",
    ),
    (9, Place::End, "journey-vanizla"),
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

/// A talk of the main character in this level
#[derive(Debug, Clone, PartialEq)]
pub struct Talk {
    pub place: Place,
    pub text: &'static str,
    /// Where it is told: between these x coordinates, in pixels, if not at the start.
    /// Not a number until the level is known
    pub from_x: f32,
    pub to_x: f32,
    /// Has the talk at the start ended?
    pub done: bool,
}

/// What the main character tells in a level of the main game
#[derive(Resource, Debug, Default)]
pub struct JourneyProgress {
    /// The talks in this level
    pub talks: Vec<Talk>,
    /// The text that is being told now, if any
    pub shown: Option<&'static str>,
}

/// In the main game, the main character tells about Arde, as in `JOURNEY_TALKS`
fn start_journey_talks(
    mut commands: Commands,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    level_number: Res<crate::game::LevelNumber>,
    level_path: Option<Res<crate::game::LevelPath>>,
) {
    // The level as it is in its file: the tiles of the organisms are still there
    let level = level_path.and_then(|path| crate::level::Level::load(&path.0).ok());
    commands.remove_resource::<JourneyProgress>();
    if tutorial.is_some() {
        return;
    }
    let talks: Vec<Talk> = JOURNEY_TALKS
        .iter()
        .filter(|(number, _, _)| *number == level_number.0)
        .map(|&(_, place, text)| {
            let (from_x, to_x) = match (place, &level) {
                (Place::Near(tile), Some(level)) => near(level, tile),
                _ => (f32::NAN, f32::NAN),
            };
            Talk {
                place,
                text,
                from_x,
                to_x,
                done: false,
            }
        })
        .collect();
    if !talks.is_empty() {
        commands.insert_resource(JourneyProgress { talks, shown: None });
    }
}

/// Where a talk is told when passing the first tile of a kind in a level: from 3 blocks before
/// it to 2 blocks after it, in pixels. Nowhere, if the level does not have that tile
fn near(level: &crate::level::Level, tile: crate::level::Tile) -> (f32, f32) {
    let size = crate::level::TILE_SIZE;
    level
        .find(tile)
        .into_iter()
        .map(|(column, _)| column as f32 * size)
        .reduce(f32::min)
        .map_or((f32::INFINITY, f32::NEG_INFINITY), |x| {
            (x - 3.0 * size, x + 2.0 * size)
        })
}

/// Where a talk at a place is told: from the left to the right of that place, in pixels
fn place_of(
    place: Place,
    level: &crate::level::Level,
    mobs: &Query<(&crate::physics::Body, &crate::mobs::Mob)>,
) -> (f32, f32) {
    let tile = crate::level::TILE_SIZE;
    let columns = |kind: crate::level::Tile| -> Vec<f32> {
        level
            .find(kind)
            .into_iter()
            .map(|(column, _)| column as f32 * tile)
            .collect()
    };
    let (lefts, rights): (Vec<f32>, Vec<f32>) = match place {
        // Passing a tile is found at the start, see `near`
        Place::Start | Place::Near(_) => (vec![], vec![]),
        Place::Bricks => {
            let bricks = columns(crate::level::Tile::Brick);
            (bricks.clone(), bricks.iter().map(|x| x + tile).collect())
        }
        Place::Mobs(kind) => mobs
            .iter()
            .filter(|(_, mob)| mob.0 == kind)
            .map(|(body, _)| {
                (
                    body.position.x - body.size.x / 2.0 - 3.0 * tile,
                    body.position.x + body.size.x / 2.0 + tile,
                )
            })
            .unzip(),
        Place::End => {
            let finish = columns(crate::level::Tile::Finish)
                .into_iter()
                .fold(f32::INFINITY, f32::min);
            (vec![finish - 8.0 * tile], vec![finish])
        }
    };
    (
        lefts.into_iter().fold(f32::INFINITY, f32::min),
        rights.into_iter().fold(f32::NEG_INFINITY, f32::max),
    )
}

/// The main character tells about Arde: at the start until the player moves right,
/// or while it passes a place
#[allow(clippy::too_many_arguments)]
fn tell_about_arde(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<crate::controls::KeyBindings>,
    mut progress: ResMut<JourneyProgress>,
    level: Res<crate::game::CurrentLevel>,
    players: Query<&crate::physics::Body, With<crate::game::Player>>,
    mobs: Query<(&crate::physics::Body, &crate::mobs::Mob)>,
    balloons: Query<Entity, With<crate::tutorial::TextBalloon>>,
    language: Res<crate::locale::Language>,
) {
    let moved_right = keys.just_pressed(bindings.key(crate::controls::Action::Right));
    let x = players.iter().map(|player| player.position.x).next();
    for talk in &mut progress.talks {
        if talk.from_x.is_nan() {
            (talk.from_x, talk.to_x) = place_of(talk.place, &level.0, &mobs);
        }
        if talk.place == Place::Start && moved_right {
            talk.done = true;
        }
    }
    let wanted = progress
        .talks
        .iter()
        .find(|talk| {
            if talk.place == Place::Start {
                !talk.done
            } else {
                x.is_some_and(|x| (talk.from_x..talk.to_x).contains(&x))
            }
        })
        .map(|talk| talk.text);
    if wanted == progress.shown {
        return;
    }
    progress.shown = wanted;
    balloons
        .iter()
        .for_each(|balloon| commands.entity(balloon).despawn());
    if let Some(key) = wanted {
        let text = crate::locale::text(*language, key, &[]);
        crate::tutorial::spawn_text_balloon(
            &mut commands,
            &mut images,
            vec![crate::key_text::Part::Text(text.clone())],
            &text,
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

    /// When a talk is told, for passing a tile, as in Table 2
    fn passing(tile: crate::level::Tile) -> &'static str {
        match tile {
            crate::level::Tile::Nsana => "Passing an nsana",
            crate::level::Tile::RaNifid => "Passing a Ra Nifid",
            crate::level::Tile::TahtiNeml => "Passing a Tahti Neml",
            crate::level::Tile::ZarHyet => "Passing a Zar Hyet",
            crate::level::Tile::BesSallur => "Passing a Bes Sallur",
            crate::level::Tile::BalatSrar => "Passing a Balat Srar",
            _ => "Passing a Mil Dwili",
        }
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

    /// Tests R17.1: The game is a journey from Punizla to Vanizla on the planet Arde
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

    /// Tests R17.2: The player character is eager to tell about the features of its planet.
    /// The features that are described, as well as their exact texts can be found at the
    /// requirement section 'Geological events encountered in the journey'
    #[test]
    fn the_main_character_tells_about_arde() {
        assert!(JOURNEY_TALKS.len() >= 3);
        assert!(
            std::fs::read_to_string("docs/requirements.md")
                .unwrap()
                .contains("### Geological events encountered in the journey")
        );
    }

    /// Tests R17.3: At the start of level 1, the character says 'Punl it is'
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

    /// Tests R17.4: When the character passes the remains of the dam at the Punizla side of Dahl Radam,
    /// it says: 'Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants'
    #[test]
    fn at_the_dam_of_the_punizlans_the_main_character_tells_about_it() {
        let (first, last) = brick_columns(4);
        let mut app = start_level(4);
        // After the talk at the start of the level
        press(&mut app, KeyCode::ArrowRight);
        app.update();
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

    /// Tests R17.5: When the character passes the remains of the dam at the Vanizla side of Dahl Radam,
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

    /// Tests R17.9: All organisms are mentioned during the journey, including the organisms that
    /// are too small to be displayed in the game, from
    /// [#143](https://github.com/richelbilderbeek/punl/issues/143)
    #[test]
    fn all_organisms_are_mentioned_during_the_journey() {
        let said: Vec<String> = JOURNEY_TALKS
            .iter()
            .map(|&(_, _, key)| crate::locale::text(crate::locale::Language::English, key, &[]))
            .collect();
        // The organisms of Table 3, by their names
        let requirements = std::fs::read_to_string("docs/requirements.md").unwrap();
        let table = requirements.split("Table 3:").nth(1).unwrap();
        let names: Vec<&str> = table
            .lines()
            .filter(|line| line.starts_with("| ["))
            .map(|line| line[3..].split([']', ' ']).next().unwrap())
            .collect();
        assert!(names.len() >= 13);
        // A name such as 'Jirri Basla' is found by its first word
        for name in names {
            assert!(said.iter().any(|text| text.contains(name)), "{name}");
        }
        // Passing the first nsana of level 1, the character tells about it
        let mut app = start_level(1);
        press(&mut app, KeyCode::ArrowRight);
        app.update();
        let nsana = crate::level::Level::load(crate::level::level_path(1))
            .unwrap()
            .find(crate::level::Tile::Nsana)[0]
            .0;
        put_player_at_column(&mut app, nsana);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some("An nsana: an Ardean, like me")
        );
    }

    /// Tests R17.6: During the journey, the character also tells about Arde, as in Table 2.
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
                Place::Mobs(_) => "Passing the shrine".to_string(),
                Place::Near(tile) => passing(tile).to_string(),
                Place::End => "Near the end".to_string(),
            };
            if place == Place::Start && number == 1 {
                continue;
            }
            let text = crate::locale::text(crate::locale::Language::English, text, &[]);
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

    /// Tests R17.8.1: When the character reaches the shrine, it says: 'This is the shrine of Dahl Radam.
    /// Punizla and Vanizla have a long history of conflict over Dahl Radam and its shrine'
    #[test]
    fn at_the_shrine_the_main_character_tells_its_history() {
        let mut app = start_level(5);
        // After the talk at the start of the level
        press(&mut app, KeyCode::ArrowRight);
        app.update();
        let shrine = crate::level::Level::load(crate::level::level_path(5))
            .unwrap()
            .find(crate::level::Tile::Shrine)[0]
            .0;
        put_player_at_column(&mut app, shrine + 1);
        assert_eq!(
            balloon_text(&mut app).as_deref(),
            Some(
                "This is the shrine of Dahl Radam. Punizla and Vanizla have a long history of conflict over Dahl Radam and its shrine"
            )
        );
    }

    /// Does the main character tell about this nsana during the journey, in any language?
    fn the_journey_tells_about(nsana: &str) -> bool {
        [
            crate::locale::Language::English,
            crate::locale::Language::Swedish,
        ]
        .iter()
        .flat_map(|&language| {
            JOURNEY_TALKS
                .iter()
                .map(move |&(_, _, key)| crate::locale::text(language, key, &[]))
        })
        .any(|said| {
            said.match_indices(nsana).any(|(at, _)| {
                let before = said[..at].chars().next_back();
                let after = said[at + nsana.len()..].chars().next();
                !before.is_some_and(char::is_alphanumeric)
                    && !after.is_some_and(char::is_alphanumeric)
            })
        })
    }

    #[test]
    fn the_journey_tells_about_whole_names_only() {
        assert!(the_journey_tells_about("Mil Dwili"));
        assert!(!the_journey_tells_about("Mil Dwil"));
    }

    /// The nsana in the requirement section 'Nsana encountered in the journey'
    const NSANA_IN_THE_BOOK: [&str; 14] = [
        "Yendred",
        "Yendred's father",
        "Tssil",
        "Drabk",
        "Tba Kryd",
        "Ladrd",
        "Tba Shrin",
        "Tba Hlyak",
        "Rdidn",
        "Na",
        "Trab",
        "Dar Jisbo",
        "Fls Bwit",
        "Ajemsana",
    ];

    /// Tests R17.10: The player character is eager to tell about his fellow nsana. The nsana that
    /// are described, as well as their exact texts can be found at the requirement section 'Nsana
    /// encountered in the journey', from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_tells_only_about_the_nsana_encountered_in_the_journey() {
        let requirements = std::fs::read_to_string("docs/requirements.md").unwrap();
        let section = requirements
            .split("### Nsana encountered in the journey")
            .nth(1)
            .unwrap();
        let section = section.split("\n## ").next().unwrap();
        let rows: Vec<&str> = section
            .lines()
            .filter(|line| line.starts_with("| R17.10."))
            .collect();
        assert_eq!(rows.len(), NSANA_IN_THE_BOOK.len());
        for (row, nsana) in rows.iter().zip(NSANA_IN_THE_BOOK) {
            if row.contains("this nsana is not encountered yet") {
                assert!(!the_journey_tells_about(nsana), "{nsana}");
            }
        }
    }

    /// Tests R17.10.1: Yendred: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_yendred_yet() {
        assert!(!the_journey_tells_about("Yendred"));
    }

    /// Tests R17.10.2: Yendred's father: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_yendreds_father_yet() {
        assert!(!the_journey_tells_about("Yendred's father"));
    }

    /// Tests R17.10.3: Tssil: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_tssil_yet() {
        assert!(!the_journey_tells_about("Tssil"));
    }

    /// Tests R17.10.4: Drabk: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_drabk_yet() {
        assert!(!the_journey_tells_about("Drabk"));
    }

    /// Tests R17.10.5: Tba Kryd: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_tba_kryd_yet() {
        assert!(!the_journey_tells_about("Tba Kryd"));
    }

    /// Tests R17.10.6: Ladrd: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_ladrd_yet() {
        assert!(!the_journey_tells_about("Ladrd"));
    }

    /// Tests R17.10.7: Tba Shrin: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_tba_shrin_yet() {
        assert!(!the_journey_tells_about("Tba Shrin"));
    }

    /// Tests R17.10.8: Tba Hlyak: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_tba_hlyak_yet() {
        assert!(!the_journey_tells_about("Tba Hlyak"));
    }

    /// Tests R17.10.9: The Rdidn brothers: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_the_rdidn_brothers_yet() {
        assert!(!the_journey_tells_about("Rdidn"));
    }

    /// Tests R17.10.10: Na: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_na_yet() {
        assert!(!the_journey_tells_about("Na"));
    }

    /// Tests R17.10.11: Trab: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_trab_yet() {
        assert!(!the_journey_tells_about("Trab"));
    }

    /// Tests R17.10.12: Dar Jisbo: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_dar_jisbo_yet() {
        assert!(!the_journey_tells_about("Dar Jisbo"));
    }

    /// Tests R17.10.13: Fls Bwit: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_fls_bwit_yet() {
        assert!(!the_journey_tells_about("Fls Bwit"));
    }

    /// Tests R17.10.14: Ajemsana: this nsana is not encountered yet, from
    /// [#148](https://github.com/richelbilderbeek/punl/issues/148)
    #[test]
    fn the_main_character_does_not_tell_about_ajemsana_yet() {
        assert!(!the_journey_tells_about("Ajemsana"));
    }
}
