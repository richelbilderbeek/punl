//! The Ardean View in the menu screens: the main menu, 'About' and 'Options'.
//!
//! Each menu screen shows its own level, as big as the screen at the regular zoom,
//! made by `scripts/create_menu_levels.py`. The Ardean View works the same as in the game,
//! except that the character is invisible and flies in the middle of the level.
//! Each level has enemies that move, so that the Ardean View changes.
//! As in the game, the regular view is only shown in debug mode.
//!
//! The level of a menu screen is shown by the same code as the levels of the game:
//! see `game::MENU_SCENES` and `game::SCENES`.

#[cfg(test)]
mod tests {
    use crate::app_state::AppState;
    use crate::ardean_view::ArdeanView;
    use crate::enemies::Enemy;
    use crate::game::{CurrentLevel, Flying, Player, RegularView, WalkEnemy};
    use crate::level::{Level, MENU_LEVELS, Tile, menu_level_path};
    use crate::physics::Body;
    use crate::test_utils::*;
    use bevy::prelude::*;

    /// The positions of all enemies
    fn enemy_positions(app: &mut App) -> Vec<Vec2> {
        let mut query = app
            .world_mut()
            .query_filtered::<&Body, Or<(With<Enemy>, With<WalkEnemy>)>>();
        query.iter(app.world()).map(|body| body.position).collect()
    }

    /// Tests R13.1: There are three menu screens: [the main menu](#main-menu), the 'About' screen
    /// and the 'Options' screen
    /// Tests R13.1.1: All menu screens show an Ardean View at the same size as in the game
    /// Tests R13.1.3: In each menu screen, [the Ardean View](#6-ardean-view) works the same as in
    /// the game, except that in a menu screen, the character is invisible and flies
    #[test]
    fn every_menu_screen_shows_its_level_with_an_invisible_flying_character() {
        let mut app = test_app();
        for state in [AppState::Menu, AppState::About, AppState::Options] {
            if state != AppState::Menu {
                go_to(&mut app, state);
            }
            app.update();
            let level = &app.world().resource::<CurrentLevel>().0;
            assert_eq!((level.width(), level.height()), (20, 20));
            assert_eq!(count::<ArdeanView>(&mut app), 1, "{state:?}");
            assert_eq!(count::<Player>(&mut app), 1);
            assert_eq!(count::<Flying>(&mut app), 1);
            let visibility = *app
                .world_mut()
                .query_filtered::<&Visibility, With<Player>>()
                .single(app.world())
                .unwrap();
            assert_eq!(visibility, Visibility::Hidden);
        }
    }

    /// Tests R13.1.6: Each menu screen has its own level, that matches its size,
    /// with multiple enemies and friendly mobs that move, so that the Ardean View changes
    #[test]
    fn every_menu_level_has_moving_enemies_and_friendly_mobs() {
        let mut app = test_app();
        for state in [AppState::Menu, AppState::About, AppState::Options] {
            if state != AppState::Menu {
                go_to(&mut app, state);
            }
            app.update();
            let before = enemy_positions(&mut app);
            assert!(before.len() >= 2, "{state:?}");
            let nsana_before = nsana_positions(&mut app);
            assert!(!nsana_before.is_empty(), "{state:?}");
            for _ in 0..30 {
                app.update();
            }
            assert_ne!(enemy_positions(&mut app), before, "{state:?}");
            assert_ne!(nsana_positions(&mut app), nsana_before, "{state:?}");
        }
    }

    /// Tests R13.1.2: In each menu screen, the menu items fit within the circle of
    /// [the Ardean View](#6-ardean-view)
    #[test]
    fn menu_items_fit_within_the_circle() {
        for screen in ["menu", "options", "about"] {
            let path = format!("docs/screenshots/2026-12-26_menu_items/{screen}.png");
            let image = Image::from_buffer(
                &std::fs::read(&path).unwrap(),
                bevy::image::ImageType::Extension("png"),
                bevy::image::CompressedImageFormats::NONE,
                true,
                bevy::image::ImageSampler::Default,
                bevy::asset::RenderAssetUsages::default(),
            )
            .unwrap();
            let (width, height) = (image.width() as f32, image.height() as f32);
            let center = Vec2::new(width, height) / 2.0;
            // The inner edge of the circle of the Ardean View is this far from the center
            let circle = 0.47 * height;
            // Between the menu items and the circle, there is a black margin
            let margin = 15.0;
            let data = image.data.as_ref().unwrap();
            let mut touching = 0;
            for (index, pixel) in data.chunks(4).enumerate() {
                let x = (index % image.width() as usize) as f32 + 0.5;
                let y = (index / image.width() as usize) as f32 + 0.5;
                let distance = Vec2::new(x, y).distance(center);
                if distance > circle - margin
                    && distance < circle
                    && pixel[..3].iter().any(|&c| c > 60)
                {
                    touching += 1;
                }
            }
            assert_eq!(touching, 0, "{path}");
        }
    }

    /// Tests R13.1.9: The menu screens do not display the (infinite) number of flashbangs
    /// the player has
    #[test]
    fn menu_screens_do_not_show_the_number_of_flashbangs() {
        let mut app = test_app();
        for state in [AppState::Menu, AppState::About, AppState::Options] {
            if state != AppState::Menu {
                go_to(&mut app, state);
            }
            app.update();
            assert_eq!(
                count::<crate::game::FlashbangText>(&mut app),
                0,
                "{state:?}"
            );
        }
        // In the game, it is shown
        go_to(&mut app, AppState::Playing);
        app.update();
        assert_eq!(count::<crate::game::FlashbangText>(&mut app), 1);
    }

    /// The positions of the friendly mobs that move: the nsana
    fn nsana_positions(app: &mut App) -> Vec<Vec2> {
        let mut query = app
            .world_mut()
            .query_filtered::<&Body, With<crate::nsana::Nsana>>();
        query.iter(app.world()).map(|body| body.position).collect()
    }

    /// Helps to test R6.10: The Ardean View updates when the character moves
    #[test]
    fn the_character_does_not_move() {
        let mut app = test_app();
        app.update();
        let mut query = app.world_mut().query_filtered::<&Body, With<Player>>();
        let start = *query.single(app.world()).unwrap();
        for _ in 0..30 {
            app.update();
        }
        let mut query = app.world_mut().query_filtered::<&Body, With<Player>>();
        assert_eq!(query.single(app.world()).unwrap().position, start.position);
    }

    #[test]
    fn the_controls_level_has_a_plant_in_the_ground() {
        let level = Level::load(menu_level_path("controls")).unwrap();
        let plants = level.find(Tile::PlantEnemy);
        assert_eq!(plants.len(), 1);
        let (column, row) = plants[0];
        assert!(column >= level.width() - 4 && row >= level.height() - 5);
        for name in MENU_LEVELS {
            let level = Level::load(menu_level_path(name)).unwrap();
            assert_eq!(level.find(Tile::PlayerStart).len(), 1);
        }
    }

    /// Tests R13.1.7: Each menu screen, as in the game, has [the 2D view](#7-the-2d-view) only
    /// shown in [developer mode](#20-developer-mode) or when the player uses a flashbang
    #[test]
    fn the_regular_view_is_only_shown_in_two_d_view() {
        let mut app = test_app();
        app.update();
        let shown = |app: &mut App| {
            *app.world_mut()
                .query_filtered::<&Visibility, With<RegularView>>()
                .single(app.world())
                .unwrap()
                != Visibility::Hidden
        };
        assert!(!shown(&mut app));
        press(&mut app, KeyCode::F1);
        app.update();
        assert!(shown(&mut app));
    }

    /// Tests R13.1.8: The menu screens have no enemies outside their level:
    /// the Ardean View shows the enemies of the level only
    #[test]
    fn menu_screens_have_no_enemies_outside_their_level() {
        let mut app = test_app();
        for state in [AppState::Menu, AppState::About, AppState::Options] {
            if state != AppState::Menu {
                go_to(&mut app, state);
            }
            app.update();
            let mut query = app.world_mut().query::<&ImageNode>();
            let enemy_images = query
                .iter(app.world())
                .filter(|image| {
                    image
                        .image
                        .path()
                        .is_some_and(|path| path.to_string().contains("enemy"))
                })
                .count();
            assert_eq!(enemy_images, 0, "{state:?}");
        }
    }
}
