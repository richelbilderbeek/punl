//! The enemies that walk, as in a famous platform game:
//!
//! - shell_enemy: walks. Jumped on, it hides in its shell.
//!   Touching or jumping on a shell kicks it: it slides away fast,
//!   killing the enemies it touches and hurting the player.
//!   Jumping on a sliding shell stops it
//! - beetle_enemy: behaves as a shell_enemy
//! - flying_shell_enemy: walks while hopping. Jumped on, it becomes a shell_enemy
//! - spike_enemy: walks. It cannot be jumped on: that hurts the player
//!
//! An enemy starts moving when the player comes near.

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::game::{
    ACTIVATION_DISTANCE, CurrentLevel, DEATH_HEIGHT, Hurt, MAX_DELTA_SECONDS, Player, StarPower,
    StompSound, WalkEnemy, play_sound, star_kill,
};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{BOUNCE_SPEED, Body, Contact, contact, step, tile_center, walk_step_at};
use crate::plant_enemy::PlantEnemy;
use bevy::prelude::*;

/// The kinds of walking enemies
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    Shell,
    Beetle,
    FlyingShell,
    Spike,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 4] = [
        EnemyKind::Shell,
        EnemyKind::Beetle,
        EnemyKind::FlyingShell,
        EnemyKind::Spike,
    ];

    /// The tile that marks where an enemy of this kind starts
    pub fn tile(self) -> Tile {
        match self {
            EnemyKind::Shell => Tile::ShellEnemy,
            EnemyKind::Beetle => Tile::BeetleEnemy,
            EnemyKind::FlyingShell => Tile::FlyingShellEnemy,
            EnemyKind::Spike => Tile::SpikeEnemy,
        }
    }

    /// The name of the enemy, as in the name of its image
    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Shell => "shell_enemy",
            EnemyKind::Beetle => "beetle_enemy",
            EnemyKind::FlyingShell => "flying_shell_enemy",
            EnemyKind::Spike => "spike_enemy",
        }
    }

    /// Can this kind of enemy hide in its shell?
    pub fn has_a_shell(self) -> bool {
        matches!(self, EnemyKind::Shell | EnemyKind::Beetle)
    }
}

/// What a walking enemy does
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyState {
    Walking,
    /// Hiding in its shell, not moving
    InShell,
    /// Hiding in its shell, sliding fast
    Sliding,
}

/// The speed of a sliding shell, in pixels per second
pub const SHELL_SPEED: f32 = 200.0;
/// The upwards speed of a hop of a flying_shell_enemy, in pixels per second
pub const HOP_SPEED: f32 = 250.0;
/// The walking speed of these enemies, in pixels per second
pub const ENEMY_SPEED: f32 = 30.0;

/// A walking enemy
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub state: EnemyState,
    /// 1.0 when moving to the right, -1.0 when moving to the left
    pub direction: f32,
}

impl Enemy {
    pub fn new(kind: EnemyKind) -> Self {
        Enemy {
            kind,
            state: EnemyState::Walking,
            direction: -1.0,
        }
    }
}

/// The image of an enemy in a state
fn image(assets: &GameAssets, enemy: &Enemy) -> Handle<Image> {
    match (enemy.kind, enemy.state) {
        (EnemyKind::Shell | EnemyKind::FlyingShell, EnemyState::InShell | EnemyState::Sliding) => {
            assets.shell_enemy_shell.clone()
        }
        (EnemyKind::Beetle, EnemyState::InShell | EnemyState::Sliding) => {
            assets.beetle_enemy_shell.clone()
        }
        (EnemyKind::Shell, _) => assets.shell_enemy.clone(),
        (EnemyKind::Beetle, _) => assets.beetle_enemy.clone(),
        (EnemyKind::FlyingShell, _) => assets.flying_shell_enemy.clone(),
        (EnemyKind::Spike, _) => assets.spike_enemy.clone(),
    }
}

/// The size of an enemy: a shell is lower
pub fn size(enemy: &Enemy) -> Vec2 {
    match enemy.state {
        EnemyState::Walking => Vec2::splat(TILE_SIZE),
        _ => Vec2::new(TILE_SIZE, TILE_SIZE * 0.75),
    }
}

/// The enemies of a level, with where they start
pub fn enemies_in(level: &Level) -> Vec<(EnemyKind, Vec2)> {
    EnemyKind::ALL
        .iter()
        .flat_map(|&kind| {
            level
                .find(kind.tile())
                .into_iter()
                .map(move |(column, row)| (kind, tile_center(level, column, row)))
        })
        .collect()
}

/// Spawn an enemy
pub fn spawn_enemy(
    commands: &mut Commands,
    assets: &GameAssets,
    kind: EnemyKind,
    position: Vec2,
) -> Entity {
    let enemy = Enemy::new(kind);
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Body::new(position, size(&enemy)),
            Sprite {
                image: image(assets, &enemy),
                custom_size: Some(size(&enemy)),
                ..default()
            },
            Transform::from_translation(position.extend(1.0)),
            enemy,
        ))
        .id()
}

pub struct EnemiesPlugin;

impl Plugin for EnemiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (move_enemies, enemy_contacts, sliding_shells_kill_enemies)
                .chain()
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<CurrentLevel>)
                .run_if(not(resource_exists::<crate::game::Death>))
                .run_if(not(resource_exists::<crate::game::LevelCleared>)),
        );
    }
}

/// Enemies near the player move: walking, hopping or sliding
fn move_enemies(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<CurrentLevel>,
    players: Query<&Body, With<Player>>,
    mut enemies: Query<(Entity, &mut Body, &mut Enemy), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for player in &players {
        for (entity, mut body, mut enemy) in &mut enemies {
            if (body.position.x - player.position.x).abs() >= ACTIVATION_DISTANCE {
                continue;
            }
            let speed = match enemy.state {
                EnemyState::Walking => ENEMY_SPEED,
                EnemyState::InShell => 0.0,
                EnemyState::Sliding => SHELL_SPEED,
            };
            if enemy.kind == EnemyKind::FlyingShell && enemy.state == EnemyState::Walking {
                body.velocity.x = enemy.direction * speed;
                let result = step(&mut body, &level.0, delta_seconds);
                if result.hit_wall {
                    enemy.direction = -enemy.direction;
                }
                if result.on_ground {
                    body.velocity.y = HOP_SPEED;
                }
            } else {
                walk_step_at(
                    &mut body,
                    &mut enemy.direction,
                    speed,
                    &level.0,
                    delta_seconds,
                );
            }
            if body.position.y < DEATH_HEIGHT {
                commands.entity(entity).despawn();
            }
        }
    }
}

/// Change what an enemy is doing, and how it looks
fn change(enemy: &mut Enemy, body: &mut Body, sprite: &mut Sprite, assets: &GameAssets) {
    let bottom = body.position.y - body.size.y / 2.0;
    body.size = size(enemy);
    body.position.y = bottom + body.size.y / 2.0;
    sprite.image = image(assets, enemy);
    sprite.custom_size = Some(body.size);
}

/// After jumping on an enemy, the player bounces up from the top of the enemy
fn bounce(player: &mut Body, enemy: &Body) {
    player.velocity.y = BOUNCE_SPEED;
    player.position.y = enemy.position.y + (enemy.size.y + player.size.y) / 2.0 + 1.0;
}

/// The player touches an enemy
fn enemy_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players: Query<(Entity, &mut Body, Has<StarPower>), With<Player>>,
    mut enemies: Query<(Entity, &mut Body, &mut Enemy, &mut Sprite), Without<Player>>,
) {
    for (player_entity, mut player, star_power) in &mut players {
        for (entity, mut body, mut enemy, mut sprite) in &mut enemies {
            let touch = contact(&player, &body);
            if touch == Contact::None {
                continue;
            }
            if star_power {
                star_kill(&mut commands, &assets, entity);
                continue;
            }
            // Kick a shell away from the player
            let away = if body.position.x >= player.position.x {
                1.0
            } else {
                -1.0
            };
            match (touch, enemy.kind, enemy.state) {
                (Contact::Stomp, EnemyKind::Spike, _) => {
                    commands.entity(player_entity).insert(Hurt);
                }
                (Contact::Stomp, EnemyKind::FlyingShell, EnemyState::Walking) => {
                    enemy.kind = EnemyKind::Shell;
                    bounce(&mut player, &body);
                    play_sound(&mut commands, StompSound, &assets.stomp_sound);
                    change(&mut enemy, &mut body, &mut sprite, &assets);
                }
                (Contact::Stomp, _, EnemyState::Walking) => {
                    enemy.state = EnemyState::InShell;
                    change(&mut enemy, &mut body, &mut sprite, &assets);
                    bounce(&mut player, &body);
                    play_sound(&mut commands, StompSound, &assets.stomp_sound);
                }
                (Contact::Stomp, _, EnemyState::Sliding) => {
                    enemy.state = EnemyState::InShell;
                    bounce(&mut player, &body);
                    play_sound(&mut commands, StompSound, &assets.stomp_sound);
                }
                (_, _, EnemyState::InShell) => {
                    enemy.state = EnemyState::Sliding;
                    enemy.direction = away;
                    // Move the shell away, so that it does not touch the player again at once
                    body.position.x =
                        player.position.x + away * (player.size.x + body.size.x) / 2.0 + away;
                    if touch == Contact::Stomp {
                        bounce(&mut player, &body);
                    }
                    play_sound(&mut commands, StompSound, &assets.stomp_sound);
                }
                _ => {
                    commands.entity(player_entity).insert(Hurt);
                }
            }
        }
    }
}

/// A sliding shell kills every other enemy it touches
fn sliding_shells_kill_enemies(
    mut commands: Commands,
    assets: Res<GameAssets>,
    enemies: Query<(Entity, &Body, &Enemy)>,
    walk_enemies: Query<(Entity, &Body), With<WalkEnemy>>,
    plants: Query<(Entity, &Body, &PlantEnemy)>,
) {
    let shells: Vec<(Entity, Body)> = enemies
        .iter()
        .filter(|(_, _, enemy)| enemy.state == EnemyState::Sliding)
        .map(|(entity, body, _)| (entity, *body))
        .collect();
    let others: Vec<(Entity, Body)> = enemies
        .iter()
        .map(|(entity, body, _)| (entity, *body))
        .chain(walk_enemies.iter().map(|(entity, body)| (entity, *body)))
        .chain(plants.iter().filter_map(|(entity, body, plant)| {
            plant
                .exposed(body.position.x)
                .map(|exposed| (entity, exposed))
        }))
        .collect();
    for (shell, shell_body) in &shells {
        for (other, other_body) in &others {
            if other != shell && shell_body.overlaps(other_body) {
                star_kill(&mut commands, &assets, *other);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{LevelPath, tests_support::*};
    use crate::test_utils::*;

    /// A flat level, with the player at column 2, row 12, and an enemy of a kind at column 6
    fn play_with(kind: EnemyKind) -> App {
        let mut level = flat_level();
        level.set_tile(6, 12, kind.tile());
        let mut app = test_app();
        let path = temp_level_path(&format!("enemy_{}", kind.name()));
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    fn enemy(app: &mut App) -> (Enemy, Body) {
        let (enemy, body) = app
            .world_mut()
            .query::<(&Enemy, &Body)>()
            .single(app.world())
            .unwrap();
        (enemy.clone(), *body)
    }

    /// Put the player just above the enemy, falling
    fn jump_on_enemy(app: &mut App) {
        let (_, body) = enemy(app);
        set_player(
            app,
            body.position + Vec2::new(0.0, TILE_SIZE - 2.0),
            Vec2::new(0.0, -100.0),
        );
        app.update();
        app.update();
    }

    /// Put the player next to the enemy, at its left
    fn walk_into_enemy(app: &mut App) {
        let (_, body) = enemy(app);
        set_player(
            app,
            Vec2::new(body.position.x - (TILE_SIZE - 2.0), 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        app.update();
        app.update();
    }

    #[test]
    fn enemies_are_spawned_from_their_tiles_and_walk() {
        for kind in EnemyKind::ALL {
            let mut app = play_with(kind);
            let (walking, start) = enemy(&mut app);
            assert_eq!(walking, Enemy::new(kind));
            assert_eq!(walking.kind.name(), kind.name());
            for _ in 0..30 {
                app.update();
            }
            assert!(enemy(&mut app).1.position.x < start.position.x);
        }
    }

    #[test]
    fn jumping_on_a_shell_enemy_makes_it_hide_in_its_shell_then_kicking_it_makes_it_slide() {
        for kind in [EnemyKind::Shell, EnemyKind::Beetle] {
            let mut app = play_with(kind);
            jump_on_enemy(&mut app);
            assert_eq!(enemy(&mut app).0.state, EnemyState::InShell);
            assert!(enemy(&mut app).1.size.y < TILE_SIZE);
            assert!(!died(&app));
            // A shell does not move
            let start = enemy(&mut app).1.position.x;
            for _ in 0..20 {
                app.update();
            }
            assert_eq!(enemy(&mut app).1.position.x, start);
            // Walking into the shell kicks it away
            walk_into_enemy(&mut app);
            let (kicked, _) = enemy(&mut app);
            assert_eq!(kicked.state, EnemyState::Sliding);
            assert_eq!(kicked.direction, 1.0);
            assert!(!died(&app));
            // Jumping on a sliding shell stops it
            jump_on_enemy(&mut app);
            assert_eq!(enemy(&mut app).0.state, EnemyState::InShell);
            // Jumping on a shell kicks it too
            jump_on_enemy(&mut app);
            assert_eq!(enemy(&mut app).0.state, EnemyState::Sliding);
        }
    }

    #[test]
    fn a_sliding_shell_hurts_the_player() {
        let mut app = play_with(EnemyKind::Shell);
        jump_on_enemy(&mut app);
        walk_into_enemy(&mut app);
        // Let the shell hit the player from the side
        let (_, body) = enemy(&mut app);
        set_player(
            &mut app,
            Vec2::new(body.position.x + TILE_SIZE - 4.0, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        app.update();
        app.update();
        assert!(died(&app));
    }

    #[test]
    fn a_sliding_shell_kills_other_enemies() {
        let mut level = flat_level();
        level.set_tile(6, 12, Tile::ShellEnemy);
        level.set_tile(12, 12, Tile::WalkEnemy);
        level.set_tile(16, 12, Tile::SpikeEnemy);
        let mut app = test_app();
        let path = temp_level_path("sliding_shell");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let mut query = app.world_mut().query::<(Entity, &Enemy)>();
        let shell = query
            .iter(app.world())
            .find(|(_, enemy)| enemy.kind == EnemyKind::Shell)
            .unwrap()
            .0;
        let mut entity = app.world_mut().entity_mut(shell);
        entity.get_mut::<Enemy>().unwrap().state = EnemyState::Sliding;
        entity.get_mut::<Enemy>().unwrap().direction = 1.0;
        for _ in 0..60 {
            app.update();
        }
        assert_eq!(count::<WalkEnemy>(&mut app), 0);
        assert_eq!(count::<Enemy>(&mut app), 1);
    }

    #[test]
    fn jumping_on_a_flying_shell_enemy_makes_it_a_shell_enemy_and_it_hops() {
        let mut app = play_with(EnemyKind::FlyingShell);
        let mut highest = enemy(&mut app).1.position.y;
        for _ in 0..40 {
            app.update();
            highest = highest.max(enemy(&mut app).1.position.y);
        }
        assert!(highest > 2.5 * TILE_SIZE + TILE_SIZE);
        // Jump on it while it falls
        let mut query = app.world_mut().query_filtered::<&mut Body, With<Enemy>>();
        let mut body = query.single_mut(app.world_mut()).unwrap();
        body.position.y = 4.0 * TILE_SIZE;
        body.velocity.y = -10.0;
        jump_on_enemy(&mut app);
        let (stomped, _) = enemy(&mut app);
        assert_eq!(stomped.kind, EnemyKind::Shell);
        assert_eq!(stomped.state, EnemyState::Walking);
    }

    #[test]
    fn jumping_on_a_spike_enemy_hurts_the_player() {
        let mut app = play_with(EnemyKind::Spike);
        jump_on_enemy(&mut app);
        assert!(died(&app));
        assert_eq!(count::<Enemy>(&mut app), 1);
    }

    #[test]
    fn walking_into_an_enemy_hurts_the_player() {
        let mut app = play_with(EnemyKind::Beetle);
        walk_into_enemy(&mut app);
        assert!(died(&app));
    }

    #[test]
    fn a_player_invincible_by_a_star_kills_enemies() {
        let mut app = play_with(EnemyKind::Spike);
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .entity_mut(player)
            .insert(StarPower(Timer::from_seconds(10.0, TimerMode::Once)));
        walk_into_enemy(&mut app);
        assert_eq!(count::<Enemy>(&mut app), 0);
        assert!(!died(&app));
    }

    #[test]
    fn enemies_that_fall_down_a_pit_disappear() {
        let mut app = play_with(EnemyKind::Shell);
        let (_, body) = enemy(&mut app);
        let mut query = app.world_mut().query::<&mut Body>();
        for mut enemy_body in query.iter_mut(app.world_mut()) {
            if enemy_body.position == body.position {
                enemy_body.position.y = DEATH_HEIGHT - 10.0;
            }
        }
        app.update();
        assert_eq!(count::<Enemy>(&mut app), 0);
    }
}
