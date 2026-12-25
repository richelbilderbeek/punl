//! The Balat Srar: a harmless animal in a shell, that lies on the bottom of the water of a lower area.
//! The first time the player touches it, it gives the player energy, to walk faster for 30 seconds,
//! and triggers a flashbang that lasts for 30 seconds, which does not use up a flashbang of the player.
//! In Expert mode, there are no flashbangs: it only gives energy.
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/balat_srar.svg" alt="balat_srar" width="48">

use crate::flashbang::{FlashbangTime, GameMode};
use bevy::prelude::*;

/// How long the energy of a Balat Srar lasts, in seconds
pub const ENERGY_SECONDS: f32 = 30.0;
/// How much faster a player with energy walks
pub const ENERGY_SPEEDUP: f32 = 1.5;
/// How long the 2D view is shown after touching a Balat Srar, in seconds, including fading out
pub const BALAT_SRAR_FLASHBANG_SECONDS: f32 = 30.0;

/// A player that has energy from a Balat Srar, for as long as the timer runs
#[derive(Component, Debug)]
pub struct Energized(pub Timer);

/// A player that touches a Balat Srar: this one
#[derive(Component, Debug)]
pub struct TouchesBalatSrar(pub Entity);

/// A Balat Srar that has given its energy: touching it again does nothing
#[derive(Component, Debug)]
pub struct Spent;

pub struct BalatSrarPlugin;

impl Plugin for BalatSrarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (wear_off_energy, give_energy)
                .chain()
                .run_if(crate::game::in_a_scene),
        );
    }
}

/// A Balat Srar gives the player that touches it energy and a flashbang, once
fn give_energy(
    mut commands: Commands,
    asset_server: Option<Res<AssetServer>>,
    mode: Res<GameMode>,
    mut flashbang_time: ResMut<FlashbangTime>,
    players: Query<(Entity, &TouchesBalatSrar)>,
    spent: Query<(), With<Spent>>,
) {
    for (player, touches) in &players {
        commands.entity(player).try_remove::<TouchesBalatSrar>();
        if spent.contains(touches.0) {
            continue;
        }
        commands.entity(touches.0).try_insert(Spent);
        commands
            .entity(player)
            .try_insert(Energized(Timer::from_seconds(
                ENERGY_SECONDS,
                TimerMode::Once,
            )));
        if *mode == GameMode::Beginner {
            flashbang_time.0 = BALAT_SRAR_FLASHBANG_SECONDS;
            crate::flashbang::bang(&mut commands, asset_server.as_deref());
        }
    }
}

/// After 30 seconds, the energy wears off
fn wear_off_energy(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<(Entity, &mut Energized)>,
) {
    for (entity, mut energized) in &mut players {
        if energized.0.tick(time.delta()).is_finished() {
            commands.entity(entity).try_remove::<Energized>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::enemies::Enemy;
    use crate::flashbang::{FlashbangFlash, FlashbangShown, START_FLASHBANGS};
    use crate::game::tests_support::{died, flat_level, player_body, set_player};
    use crate::game::{LevelPath, Player};
    use crate::level::Tile;
    use crate::physics::Body;
    use crate::players::Players;
    use crate::test_utils::*;

    /// A flat level with a Balat Srar on the ground, at column 10
    fn play_with_a_balat_srar(mode: GameMode) -> App {
        let mut level = flat_level();
        level.set_tile(10, 12, Tile::BalatSrar);
        let mut app = test_app();
        app.insert_resource(mode);
        let path = temp_level_path("balat_srar");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    /// Put the player against the left side of the Balat Srar
    fn touch(app: &mut App) {
        let body = *app
            .world_mut()
            .query_filtered::<&Body, With<Enemy>>()
            .single(app.world())
            .unwrap();
        let player = player_body(app);
        let x = body.position.x - f32::midpoint(body.size.x, player.size.x) + 2.0;
        set_player(app, Vec2::new(x, player.position.y), Vec2::ZERO);
        for _ in 0..3 {
            app.update();
        }
    }

    /// How fast the player walks, away from the Balat Srar
    fn speed(app: &mut App) -> f32 {
        hold(app, KeyCode::ArrowLeft);
        app.update();
        let speed = player_body(app).velocity.x.abs();
        release(app, KeyCode::ArrowLeft);
        app.update();
        speed
    }

    fn shown(app: &App) -> bool {
        app.world().resource::<FlashbangShown>().0
    }

    fn wait(app: &mut App, seconds: f32) {
        for _ in 0..(seconds / 0.02) as usize {
            app.update();
        }
    }

    /// Tests R12.14.2: the first time the player touches a Balat Srar, the player gets energy:
    /// the player walks 50% faster for 30 seconds. A Balat Srar gives its energy once
    #[test]
    fn a_balat_srar_gives_energy_once() {
        let mut app = play_with_a_balat_srar(GameMode::Beginner);
        let normal = speed(&mut app);
        assert!(normal > 0.0);
        touch(&mut app);
        assert!(!died(&app));
        let fast = speed(&mut app);
        assert!((fast - 1.5 * normal).abs() < 0.01, "{fast} {normal}");
        // Just before 30 seconds, the player still has energy, after that it has worn off
        wait(&mut app, 29.0);
        assert_eq!(count::<Energized>(&mut app), 1);
        wait(&mut app, 1.5);
        assert_eq!(count::<Energized>(&mut app), 0);
        assert!((speed(&mut app) - normal).abs() < 0.01);
        // Touching it again does nothing
        touch(&mut app);
        assert_eq!(count::<Energized>(&mut app), 0);
        assert!(!shown(&app));
        assert_eq!(count::<Player>(&mut app), 1);
    }

    /// Tests R12.14.3: when a Balat Srar gives its energy, it also triggers a flashbang:
    /// the 2D view is shown for 30 seconds, of which it fades out in the last 5 seconds.
    /// This does not use up a flashbang of the player. In Expert mode, there is no flashbang
    #[test]
    fn a_balat_srar_triggers_a_flashbang_of_30_seconds() {
        let mut app = play_with_a_balat_srar(GameMode::Beginner);
        assert!(!shown(&app));
        touch(&mut app);
        assert!(shown(&app));
        assert_eq!(count::<FlashbangFlash>(&mut app), 1);
        assert_eq!(
            app.world().resource::<Players>().flashbangs[0],
            START_FLASHBANGS
        );
        wait(&mut app, 29.0);
        assert!(shown(&app));
        wait(&mut app, 1.5);
        assert!(!shown(&app));
        // In Expert mode, there is only energy
        let mut app = play_with_a_balat_srar(GameMode::Expert);
        touch(&mut app);
        assert_eq!(count::<Energized>(&mut app), 1);
        assert!(!shown(&app));
        assert_eq!(count::<FlashbangFlash>(&mut app), 0);
    }
}
