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
