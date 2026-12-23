//! The nsana: the people of Arde, as neutral mobs.
//!
//! Besides the players, there are other nsana in the game, that use the same sprite as the player,
//! as the player is an nsana too. An nsana walks to the west.
//! When the player meets an nsana, they pass each other following the rules of nsana culture,
//! as in Punizla in the book: the one traveling east walks over the one traveling west, who lies down.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::{LevelPath, PLAYER_SIZE, Player, tests_support::*};
    use crate::level::{TILE_SIZE, Tile};
    use crate::physics::Body;
    use crate::test_utils::*;
    use bevy::prelude::*;

    /// A flat level, with the player at column 2 and an nsana at column 10
    fn play_with_an_nsana() -> App {
        let mut level = flat_level();
        level.set_tile(10, 12, Tile::Nsana);
        let mut app = test_app();
        let path = temp_level_path("nsana");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    fn nsana(app: &mut App) -> (Nsana, Body) {
        let (nsana, body) = app
            .world_mut()
            .query::<(&Nsana, &Body)>()
            .single(app.world())
            .unwrap();
        (*nsana, *body)
    }

    fn player(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    /// The player, on the ground, at a column, walking with a speed
    fn walk(app: &mut App, column: f32, speed: f32) {
        set_player(
            app,
            Vec2::new(column * TILE_SIZE, 2.0 * TILE_SIZE + PLAYER_SIZE.y / 2.0),
            Vec2::new(speed, 0.0),
        );
    }

    #[test]
    fn an_nsana_walks_to_the_west_and_stands_still_at_the_end() {
        let mut app = play_with_an_nsana();
        let (_, start) = nsana(&mut app);
        assert_eq!(start.size, PLAYER_SIZE);
        // The player far to the east, so that they do not meet
        walk(&mut app, 30.0, 0.0);
        for _ in 0..10 {
            app.update();
        }
        assert!(nsana(&mut app).1.position.x < start.position.x);
        // At the invisible wall at the left of the level, it stands still
        for _ in 0..1000 {
            walk(&mut app, 30.0, 0.0);
            app.update();
        }
        let (_, end) = nsana(&mut app);
        assert!((end.position.x - end.size.x / 2.0).abs() < 1.0);
        assert!(!died(&app));
    }

    /// Tests R11.18.1: When the player meets an nsana, they pass each other following the rules
    /// of nsana culture, as in Punizla in the book: the one traveling east walks over the one
    /// traveling west, who lies down. When the player walks east into an nsana, the nsana lies down,
    /// two blocks wide and one block high, and the player walks over it.
    /// When the player has passed, the nsana stands up again.
    /// When the player walks west into an nsana, nothing happens: the player cannot walk through it
    #[test]
    fn the_player_traveling_east_walks_over_an_nsana_that_lies_down() {
        let mut app = play_with_an_nsana();
        let (_, start) = nsana(&mut app);
        // The player walks east into it
        walk(&mut app, start.position.x / TILE_SIZE - 1.0, crate::physics::WALK_SPEED);
        app.update();
        let (lying, body) = nsana(&mut app);
        assert!(lying.lying);
        assert_eq!(body.size, Vec2::new(2.0 * TILE_SIZE, TILE_SIZE));
        // The player walks over it, never overlapping it
        for _ in 0..60 {
            let mut body = player(&mut app);
            body.velocity.x = crate::physics::WALK_SPEED;
            set_player(&mut app, body.position, body.velocity);
            app.update();
            assert!(!player(&mut app).overlaps(&nsana(&mut app).1));
        }
        assert!(player(&mut app).position.x > nsana(&mut app).1.position.x + TILE_SIZE);
        // When the player has passed, it stands up again
        for _ in 0..60 {
            app.update();
        }
        let (standing, body) = nsana(&mut app);
        assert!(!standing.lying);
        assert_eq!(body.size, PLAYER_SIZE);
        assert!(!died(&app));
        // The player walking west into it: nothing happens
        let mut app = play_with_an_nsana();
        let (_, start) = nsana(&mut app);
        walk(&mut app, start.position.x / TILE_SIZE + 1.0, -crate::physics::WALK_SPEED);
        for _ in 0..10 {
            app.update();
            assert!(!nsana(&mut app).0.lying);
            assert!(!player(&mut app).overlaps(&nsana(&mut app).1));
        }
        assert!(!died(&app));
    }
}
