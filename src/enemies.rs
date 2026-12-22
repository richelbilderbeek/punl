//! The enemies that walk, as in a famous platform game:
//!
//! - `spike_enemy`: walks. It cannot be jumped on: that hurts the player
//!
//! - `fish_enemy`: leaps out from below in an arc towards the player, again and again.
//!   It can be jumped on
//! - `squid_enemy`: sinks slowly, then darts up towards the player. It cannot be jumped on
//! - `lava_ball_enemy`: jumps up out of its pit and falls back.
//!   It cannot be jumped on or killed
//! - `cloud_enemy`: flies high, follows the player, and throws `spike_enemies`.
//!   It can be jumped on
//! - `boss_enemy`: at the end of a city, walks back and forth, jumps,
//!   and breathes fire at the player. It cannot be jumped on or killed.
//!   When the player gets past it, it falls into the pit below its bridge
//!
//! An enemy starts moving when the player comes near.
//!
//! The sprites:
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/walk_enemy.svg" alt="walk_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/spike_enemy.svg" alt="spike_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/plant_enemy.svg" alt="plant_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fish_enemy.svg" alt="fish_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/squid_enemy.svg" alt="squid_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg" alt="lava_ball_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/cloud_enemy.svg" alt="cloud_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/boss_enemy.svg" alt="boss_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/boss_fire.svg" alt="boss_fire" width="48">
//!
//! Table 1: which enemies are introduced at which level
//!
//! | Level | Enemy name | Enemy sprite |
//! |-------|------------|--------------|
//! | 1 | [Walk enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/walk_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/walk_enemy.svg" alt="walk_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/walk_enemy.svg) |
//! | 2 | [Plant enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/plant_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/plant_enemy.svg" alt="plant_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/plant_enemy.svg) |
//! | 3 | [Spike enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/spike_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/spike_enemy.svg" alt="spike_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/spike_enemy.svg) |
//! | 4 | [Fish enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fish_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fish_enemy.svg" alt="fish_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fish_enemy.svg) |
//! | 5 | [Squid enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/squid_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/squid_enemy.svg" alt="squid_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/squid_enemy.svg) |
//! | 6 | [Lava ball enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg" alt="lava_ball_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg) |
//! | 7 | [Cloud enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/cloud_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/cloud_enemy.svg" alt="cloud_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/cloud_enemy.svg) |
//! | 8 | [Boss enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/boss_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/boss_enemy.svg" alt="boss_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/boss_enemy.svg) |
//! | 9 |  |  |
//! | 10 |  |  |
//! | 11 |  |  |
//! | 12 |  |  |
//! | 13 |  |  |
//! | 14 |  |  |
//! | 15 |  |  |
//! | 16 |  |  |

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::game::{
    ACTIVATION_DISTANCE, CurrentLevel, DEATH_HEIGHT, Hurt, MAX_DELTA_SECONDS, Player, StompSound,
    play_sound,
};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{BOUNCE_SPEED, Body, Contact, contact, step, tile_center, walk_step_at};
use bevy::prelude::*;

/// The kinds of walking enemies
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    Spike,
    Fish,
    Squid,
    LavaBall,
    Cloud,
    Boss,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 6] = [
        EnemyKind::Spike,
        EnemyKind::Fish,
        EnemyKind::Squid,
        EnemyKind::LavaBall,
        EnemyKind::Cloud,
        EnemyKind::Boss,
    ];

    /// The tile that marks where an enemy of this kind starts
    #[must_use]
    pub fn tile(self) -> Tile {
        match self {
            EnemyKind::Spike => Tile::SpikeEnemy,
            EnemyKind::Fish => Tile::FishEnemy,
            EnemyKind::Squid => Tile::SquidEnemy,
            EnemyKind::LavaBall => Tile::LavaBallEnemy,
            EnemyKind::Cloud => Tile::CloudEnemy,
            EnemyKind::Boss => Tile::BossEnemy,
        }
    }

    /// The name of the enemy, as in the name of its image
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Spike => "spike_enemy",
            EnemyKind::Fish => "fish_enemy",
            EnemyKind::Squid => "squid_enemy",
            EnemyKind::LavaBall => "lava_ball_enemy",
            EnemyKind::Cloud => "cloud_enemy",
            EnemyKind::Boss => "boss_enemy",
        }
    }

    /// Can this kind of enemy be jumped on?
    #[must_use]
    pub fn can_be_jumped_on(self) -> bool {
        !matches!(
            self,
            EnemyKind::Spike
                | EnemyKind::Squid
                | EnemyKind::LavaBall
                | EnemyKind::Boss
        )
    }


    /// Does this kind of enemy walk on the ground?
    /// Does the enemy have a moving outline, like the track of the player?
    /// Enemies that walk do, those that fly, float or swim do not
    #[must_use]
    pub fn has_moving_outline(self) -> bool {
        matches!(self, EnemyKind::Spike | EnemyKind::Boss)
    }

    #[must_use]
    pub fn walks(self) -> bool {
        self == EnemyKind::Spike
    }
}

/// What a walking enemy does
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyState {
    Walking,
    /// A boss that the player got past, falling into the pit below its bridge
    Falling,
}

/// The walking speed of these enemies, in pixels per second
pub const ENEMY_SPEED: f32 = 30.0;
/// The speed at the start of a leap of a fish, in pixels per second
pub const FISH_LEAP: Vec2 = Vec2::new(50.0, 400.0);
/// How long a fish waits below the level before leaping again, in seconds
pub const FISH_WAIT_SECONDS: f32 = 1.5;
/// How long a squid sinks, then darts, in seconds
pub const SQUID_SINK_SECONDS: f32 = 1.0;
pub const SQUID_DART_SECONDS: f32 = 0.5;
/// The speed of a sinking squid, and of a darting squid, in pixels per second
pub const SQUID_SINK: Vec2 = Vec2::new(0.0, -30.0);
pub const SQUID_DART: Vec2 = Vec2::new(60.0, 90.0);
/// The speed at the start of a jump of a lava ball, in pixels per second
pub const LAVA_BALL_JUMP: f32 = 500.0;
/// The time between two jumps of a lava ball, in seconds
pub const LAVA_BALL_SECONDS: f32 = 3.0;
/// Where a `lava_ball_enemy` waits between jumps, in world units:
/// three blocks under the main ground, which is the bottom two rows of the level
pub const LAVA_BALL_WAIT_HEIGHT: f32 = 2.0 * TILE_SIZE - 3.0 * TILE_SIZE;
/// The speed of a `boss_enemy`, in pixels per second
pub const PACING_SPEED: f32 = 20.0;
/// How far a `boss_enemy` walks away from its start, in pixels
pub const BOSS_PACING: f32 = 2.0 * TILE_SIZE;
/// The speed of a `cloud_enemy` following the player, in pixels per second
pub const CLOUD_SPEED: f32 = 60.0;
/// The time between two `spike_enemies` thrown by a `cloud_enemy`, in seconds
pub const CLOUD_THROW_SECONDS: f32 = 4.0;
/// The most `spike_enemies` there can be at the same time
pub const MAX_SPIKES: usize = 3;
/// The upwards speed of a thrown `spike_enemy`, in pixels per second
pub const SPIKE_THROW_SPEED: f32 = 150.0;
/// The time between two jumps, and the upwards speed of a jump, of a `boss_enemy`
pub const BOSS_JUMP_SECONDS: f32 = 4.0;
pub const BOSS_JUMP_SPEED: f32 = 250.0;
/// The time between two breaths of fire of a `boss_enemy`, and the speed of its fire
pub const BOSS_FIRE_SECONDS: f32 = 3.0;
pub const BOSS_FIRE_SPEED: f32 = 70.0;
/// When the player is this far past the start of a `boss_enemy`, the boss falls, in pixels
pub const BOSS_PASSED_DISTANCE: f32 = 8.0 * TILE_SIZE;
/// The size of a `boss_enemy`, in pixels
pub const BOSS_SIZE: Vec2 = Vec2::new(30.0, 30.0);

/// What an enemy throws: the fire of a boss. It hurts the player
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Thrown {
    BossFire,
}

/// A walking enemy
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub state: EnemyState,
    /// 1.0 when moving to the right, -1.0 when moving to the left
    pub direction: f32,
    /// Where the enemy started, for enemies that come back there
    pub start: Vec2,
    /// The time in the current part of what the enemy does, in seconds
    pub seconds: f32,
    /// The time since the last jump, in seconds
    pub jump_seconds: f32,
}

impl Enemy {
    #[must_use]
    pub fn new(kind: EnemyKind) -> Self {
        Enemy {
            kind,
            state: EnemyState::Walking,
            direction: -1.0,
            start: Vec2::ZERO,
            seconds: 0.0,
            jump_seconds: 0.0,
        }
    }

    /// The parts of the enemy that touch the player: its body
    #[must_use]
    pub fn parts(&self, body: &Body) -> Vec<Body> {
        vec![*body]
    }
}

/// The images with a moving outline, of enemies that walk
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovingSprite {
    WalkEnemy,
    SpikeEnemy,
    BossEnemy,
}

impl MovingSprite {
    pub const ALL: [MovingSprite; 3] = [
        MovingSprite::WalkEnemy,
        MovingSprite::SpikeEnemy,
        MovingSprite::BossEnemy,
    ];

    /// The SVG image, with the dashes of its moving outline
    #[must_use]
    pub fn svg(self) -> &'static str {
        match self {
            MovingSprite::WalkEnemy => include_str!("../assets/sprites/walk_enemy.svg"),
            MovingSprite::SpikeEnemy => include_str!("../assets/sprites/spike_enemy.svg"),
            MovingSprite::BossEnemy => include_str!("../assets/sprites/boss_enemy.svg"),
        }
    }
}

/// The outline of an enemy that walks moves along, like the track of the player:
/// clockwise when it goes right, counter-clockwise when it goes left
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct MovingOutline {
    /// How far the outline moved clockwise, in pixels
    pub distance: f32,
    /// Where the enemy was, to know how far it moved
    pub last_x: Option<f32>,
}

impl MovingOutline {
    /// The enemy is now at a place: its outline moves as far as the enemy moved
    pub fn move_to(&mut self, x: f32) {
        self.distance += x - self.last_x.unwrap_or(x);
        self.last_x = Some(x);
    }
}

/// The image with a moving outline of an enemy in a state, if it has one
#[must_use]
pub fn moving_outline(enemy: &Enemy) -> Option<MovingSprite> {
    match (enemy.kind, enemy.state) {
        (EnemyKind::Spike, _) => Some(MovingSprite::SpikeEnemy),
        (EnemyKind::Boss, _) => Some(MovingSprite::BossEnemy),
        _ => None,
    }
}

/// The frame of a moving outline, after it moved over a distance, if the frames are loaded
fn moving_outline_frame(
    assets: &GameAssets,
    sprite: MovingSprite,
    distance: f32,
) -> Option<Handle<Image>> {
    assets
        .moving_outline_frames
        .get(sprite as usize)?
        .get(crate::assets::track_frame(distance))
        .cloned()
}

/// The outlines of the enemies that walk move along as they walk
fn move_outlines(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut enemies: Query<(
        Entity,
        &Enemy,
        &Body,
        &mut Sprite,
        Option<&mut MovingOutline>,
    )>,
    mut walk_enemies: Query<
        (&Body, &mut Sprite, &mut MovingOutline),
        (With<crate::game::WalkEnemy>, Without<Enemy>),
    >,
) {
    for (entity, enemy, body, mut sprite, outline) in &mut enemies {
        match (moving_outline(enemy), outline) {
            (Some(moving), Some(mut outline)) => {
                outline.move_to(body.position.x);
                if let Some(frame) = moving_outline_frame(&assets, moving, outline.distance) {
                    sprite.image = frame;
                }
            }
            (Some(_), None) => {
                commands.entity(entity).try_insert(MovingOutline {
                    distance: 0.0,
                    last_x: Some(body.position.x),
                });
            }
            // An enemy never stops walking: once it has a moving outline, it keeps it
            (None, _) => {}
        }
    }
    for (body, mut sprite, mut outline) in &mut walk_enemies {
        outline.move_to(body.position.x);
        if let Some(frame) =
            moving_outline_frame(&assets, MovingSprite::WalkEnemy, outline.distance)
        {
            sprite.image = frame;
        }
    }
}

/// The image of an enemy in a state
fn image(assets: &GameAssets, enemy: &Enemy) -> Handle<Image> {
    match (enemy.kind, enemy.state) {
        (EnemyKind::Spike, _) => assets.spike_enemy.clone(),
        (EnemyKind::Fish, _) => assets.fish_enemy.clone(),
        (EnemyKind::Squid, _) => assets.squid_enemy.clone(),
        (EnemyKind::LavaBall, _) => assets.lava_ball_enemy.clone(),
        (EnemyKind::Cloud, _) => assets.cloud_enemy.clone(),
        (EnemyKind::Boss, _) => assets.boss_enemy.clone(),
    }
}

/// The size of an enemy
#[must_use]
pub fn size(enemy: &Enemy) -> Vec2 {
    match enemy.kind {
        EnemyKind::Fish => Vec2::new(TILE_SIZE, TILE_SIZE * 0.625),
        EnemyKind::Boss => BOSS_SIZE,
        _ => Vec2::splat(TILE_SIZE),
    }
}

/// The enemies of a level, with where they start
#[must_use]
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

/// The names of the types of enemies, in the order that the levels introduce these:
/// level 1 introduces the first, level 2 the second, and so on
pub const INTRODUCED_ENEMIES: [&str; 8] = [
    "walk_enemy",
    "plant_enemy",
    "spike_enemy",
    "fish_enemy",
    "squid_enemy",
    "lava_ball_enemy",
    "cloud_enemy",
    "boss_enemy",
];

/// The name of the new type of enemy that a level introduces, if any
#[must_use]
pub fn introduced_enemy(level: usize) -> Option<&'static str> {
    INTRODUCED_ENEMIES.get(level.checked_sub(1)?).copied()
}

/// Spawn an enemy
pub fn spawn_enemy(
    commands: &mut Commands,
    assets: &GameAssets,
    kind: EnemyKind,
    position: Vec2,
) -> Entity {
    let mut enemy = Enemy::new(kind);
    enemy.start = position;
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
            (
                move_enemies,
                move_thrown,
                enemy_contacts,
                move_outlines,
            )
                .chain()
                .run_if(crate::game::in_a_scene)
                .run_if(resource_exists::<CurrentLevel>)
                .run_if(not(resource_exists::<crate::game::Death>))
                .run_if(not(resource_exists::<crate::game::LevelCleared>)),
        );
    }
}

/// Enemies near the player move
fn move_enemies(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    level: Res<CurrentLevel>,
    players: Query<&Body, With<Player>>,
    mut enemies: Query<(Entity, &mut Body, &mut Enemy), Without<Player>>,
) {
    let spikes = enemies
        .iter()
        .filter(|(_, _, enemy)| enemy.kind == EnemyKind::Spike)
        .count();
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for player in &players {
        for (entity, mut body, mut enemy) in &mut enemies {
            if (body.position.x - player.position.x).abs() >= ACTIVATION_DISTANCE {
                continue;
            }
            if matches!(enemy.kind, EnemyKind::Cloud | EnemyKind::Boss) {
                for (thrown, position, velocity) in move_thrower(
                    &mut enemy,
                    &mut body,
                    player,
                    &level.0,
                    delta_seconds,
                    spikes,
                ) {
                    spawn_thrown(&mut commands, &assets, thrown, position, velocity);
                }
                if body.position.y < DEATH_HEIGHT {
                    commands.entity(entity).try_despawn();
                }
                continue;
            }
            if !enemy.kind.walks() {
                move_flying(&mut enemy, &mut body, player, &level.0, delta_seconds);
                continue;
            }
            walk_step_at(
                &mut body,
                &mut enemy.direction,
                ENEMY_SPEED,
                &level.0,
                delta_seconds,
            );
            if body.position.y < DEATH_HEIGHT {
                commands.entity(entity).try_despawn();
            }
        }
    }
}

/// Move an enemy that does not walk: apart from a squid, it moves through the level,
/// not touching its tiles
fn move_flying(enemy: &mut Enemy, body: &mut Body, player: &Body, level: &Level, seconds: f32) {
    let towards_player = if player.position.x >= body.position.x {
        1.0
    } else {
        -1.0
    };
    enemy.seconds += seconds;
    match enemy.kind {
        EnemyKind::Fish => {
            if body.position.y < DEATH_HEIGHT {
                // Wait below the level, then leap again from the start
                body.velocity = Vec2::ZERO;
                if enemy.seconds >= FISH_WAIT_SECONDS {
                    enemy.seconds = 0.0;
                    body.position = enemy.start;
                    body.velocity = Vec2::new(towards_player * FISH_LEAP.x, FISH_LEAP.y);
                }
                return;
            }
            if body.velocity == Vec2::ZERO {
                // The first leap
                body.velocity = Vec2::new(towards_player * FISH_LEAP.x, FISH_LEAP.y);
            }
            enemy.seconds = 0.0;
            // A fish does not go through blocks: it bounces back.
            // From a wall it goes back the other way,
            // and from the ground it leaps back the way it came
            let before = body.velocity;
            let result = step(body, level, seconds);
            if result.hit_wall {
                body.velocity.x = -before.x;
            }
            if result.on_ground {
                body.velocity = Vec2::new(-before.x, -before.y);
            }
            enemy.direction = body.velocity.x.signum();
            return;
        }
        EnemyKind::Squid => {
            if enemy.seconds >= SQUID_SINK_SECONDS + SQUID_DART_SECONDS {
                enemy.seconds = 0.0;
            }
            body.velocity = if enemy.seconds < SQUID_SINK_SECONDS {
                SQUID_SINK
            } else {
                Vec2::new(towards_player * SQUID_DART.x, SQUID_DART.y)
            };
            // A squid does not go through the level
            step(body, level, seconds);
            return;
        }
        _ => {
            if body.position.y <= LAVA_BALL_WAIT_HEIGHT && body.velocity.y <= 0.0 {
                // Wait under the ground, then jump again
                body.velocity = Vec2::ZERO;
                if enemy.seconds >= LAVA_BALL_SECONDS {
                    enemy.seconds = 0.0;
                    body.velocity.y = LAVA_BALL_JUMP;
                } else {
                    return;
                }
            }
            body.velocity.y += crate::physics::GRAVITY * seconds;
            body.position += body.velocity * seconds;
            // It never falls further than where it waits
            if body.position.y <= LAVA_BALL_WAIT_HEIGHT && body.velocity.y <= 0.0 {
                body.position = Vec2::new(enemy.start.x, LAVA_BALL_WAIT_HEIGHT);
            }
        }
    }
}

/// What an enemy throws: a `spike_enemy`, or something that hurts
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Throw {
    Spike,
    Thing(Thrown),
}

/// Move an enemy that throws things, and return what it throws:
/// what, from where, and at what speed
fn move_thrower(
    enemy: &mut Enemy,
    body: &mut Body,
    player: &Body,
    level: &Level,
    seconds: f32,
    spikes: usize,
) -> Vec<(Throw, Vec2, Vec2)> {
    let towards_player = if player.position.x >= body.position.x {
        1.0
    } else {
        -1.0
    };
    enemy.seconds += seconds;
    enemy.jump_seconds += seconds;
    let mut throws = Vec::new();
    match enemy.kind {
        EnemyKind::Cloud => {
            // Follow the player, high in the air
            let distance = player.position.x - body.position.x;
            if distance.abs() > TILE_SIZE / 2.0 {
                body.position.x += distance.signum() * CLOUD_SPEED * seconds;
            }
            body.position.y = enemy.start.y;
            if enemy.seconds >= CLOUD_THROW_SECONDS {
                enemy.seconds = 0.0;
                if spikes < MAX_SPIKES {
                    throws.push((
                        Throw::Spike,
                        body.position,
                        Vec2::new(towards_player, SPIKE_THROW_SPEED),
                    ));
                }
            }
        }
        _ if enemy.state == EnemyState::Falling => {
            // A boss that the player got past falls, through its bridge
            body.velocity.y += crate::physics::GRAVITY * seconds;
            body.position += body.velocity * seconds;
        }
        _ => {
            let (pacing, jump_seconds, jump_speed, throw_seconds) = (
                BOSS_PACING,
                BOSS_JUMP_SECONDS,
                BOSS_JUMP_SPEED,
                BOSS_FIRE_SECONDS,
            );
            // Walk back and forth around the start
            if (body.position.x - enemy.start.x).abs() > pacing {
                enemy.direction = (enemy.start.x - body.position.x).signum();
            }
            body.velocity.x = enemy.direction * PACING_SPEED;
            let result = step(body, level, seconds);
            if result.hit_wall {
                enemy.direction = -enemy.direction;
            }
            if result.on_ground && enemy.jump_seconds >= jump_seconds {
                enemy.jump_seconds = 0.0;
                body.velocity.y = jump_speed;
            }
            if enemy.seconds >= throw_seconds {
                enemy.seconds = 0.0;
                throws.push((
                    Throw::Thing(Thrown::BossFire),
                    body.position + Vec2::new(towards_player * body.size.x / 2.0, 4.0),
                    Vec2::new(towards_player * BOSS_FIRE_SPEED, 0.0),
                ));
            }
            // The player got past the boss: the boss falls
            if player.position.x > enemy.start.x + BOSS_PASSED_DISTANCE {
                enemy.state = EnemyState::Falling;
                body.velocity = Vec2::ZERO;
            }
        }
    }
    throws
}

/// Spawn what an enemy throws
fn spawn_thrown(
    commands: &mut Commands,
    assets: &GameAssets,
    throw: Throw,
    position: Vec2,
    velocity: Vec2,
) {
    match throw {
        Throw::Spike => {
            // A thrown spike_enemy walks towards the player
            let mut enemy = Enemy::new(EnemyKind::Spike);
            enemy.start = position;
            enemy.direction = velocity.x.signum();
            let entity = spawn_enemy(commands, assets, EnemyKind::Spike, position);
            commands.entity(entity).try_insert((
                Body {
                    position,
                    velocity: Vec2::new(0.0, velocity.y),
                    size: Vec2::splat(TILE_SIZE),
                },
                enemy,
            ));
        }
        Throw::Thing(thrown) => {
            let (image, size) = match thrown {
                Thrown::BossFire => (assets.boss_fire.clone(), Vec2::new(16.0, 7.0)),
            };
            commands.spawn((
                DespawnOnExit(AppState::Playing),
                thrown,
                Body {
                    position,
                    velocity,
                    size,
                },
                Sprite {
                    image,
                    custom_size: Some(size),
                    flip_x: velocity.x > 0.0,
                    ..default()
                },
                Transform::from_translation(position.extend(1.5)),
            ));
        }
    }
}

/// What enemies throw flies through the level: fire flies straight.
/// It hurts the player, and is gone when it is below the level or far away
fn move_thrown(
    mut commands: Commands,
    time: Res<Time>,
    players: Query<(Entity, &Body), With<Player>>,
    mut thrown: Query<(Entity, &mut Body, &mut Transform), (With<Thrown>, Without<Player>)>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (player_entity, player) in &players {
        for (entity, mut body, mut transform) in &mut thrown {
            let velocity = body.velocity;
            body.position += velocity * delta_seconds;
            transform.translation.x = body.position.x;
            transform.translation.y = body.position.y;
            if body.overlaps(player) {
                commands.entity(player_entity).try_insert(Hurt);
            }
            if body.position.y < DEATH_HEIGHT
                || (body.position.x - player.position.x).abs() > ACTIVATION_DISTANCE
            {
                commands.entity(entity).try_despawn();
            }
        }
    }
}

/// After jumping on an enemy, the player bounces up from the top of the enemy
fn bounce(player: &mut Body, enemy: &Body) {
    player.velocity.y = BOUNCE_SPEED;
    player.position.y = enemy.position.y + f32::midpoint(enemy.size.y, player.size.y) + 1.0;
}

/// The player touches an enemy
fn enemy_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players: Query<(Entity, &mut Body), With<Player>>,
    enemies: Query<(Entity, &Body, &Enemy), Without<Player>>,
) {
    for (player_entity, mut player) in &mut players {
        for (entity, body, enemy) in &enemies {
            let touch = enemy
                .parts(&body)
                .iter()
                .map(|part| contact(&player, part))
                .find(|&touch| touch != Contact::None)
                .unwrap_or(Contact::None);
            if touch == Contact::None {
                continue;
            }
            if !enemy.kind.walks() {
                if touch == Contact::Stomp && enemy.kind.can_be_jumped_on() {
                    commands.entity(entity).try_despawn();
                    bounce(&mut player, &body);
                    play_sound(&mut commands, StompSound, &assets.stomp_sound);
                } else {
                    commands.entity(player_entity).try_insert(Hurt);
                }
                continue;
            }
            // An enemy that walks cannot be jumped on
            commands.entity(player_entity).try_insert(Hurt);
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
        for kind in EnemyKind::ALL.into_iter().filter(|kind| kind.walks()) {
            let mut app = play_with(kind);
            let (walking, start) = enemy(&mut app);
            assert_eq!(walking.kind, kind);
            assert_eq!(walking.state, EnemyState::Walking);
            assert_eq!(walking.kind.name(), kind.name());
            for _ in 0..30 {
                app.update();
            }
            assert!(enemy(&mut app).1.position.x < start.position.x);
        }
    }

    /// Tests R9.3: The outline of an enemy that walks (not one that flies, floats or swims)
    #[test]
    fn walking_enemies_have_a_moving_outline() {
        for kind in [
            EnemyKind::Spike,
            EnemyKind::Boss,
        ] {
            assert!(kind.has_moving_outline());
            let mut app = play_with(kind);
            for _ in 0..30 {
                app.update();
            }
            let (outline, body, sprite) = {
                let (outline, body, sprite) = app
                    .world_mut()
                    .query::<(&MovingOutline, &Body, &Sprite)>()
                    .single(app.world())
                    .unwrap();
                (*outline, *body, sprite.image.clone())
            };
            assert_ne!(outline.distance, 0.0, "{kind:?}");
            let (enemy, _) = enemy(&mut app);
            let frames = &app.world().resource::<GameAssets>().moving_outline_frames
                [moving_outline(&enemy).unwrap() as usize];
            assert_eq!(
                sprite,
                frames[crate::assets::track_frame(outline.distance)],
                "{kind:?}"
            );
            let _ = body;
        }
        // Walking to the left moves the outline counter-clockwise
        let mut app = play_with(EnemyKind::Spike);
        for _ in 0..10 {
            app.update();
        }
        let mut query = app.world_mut().query::<&MovingOutline>();
        assert!(query.single(app.world()).unwrap().distance < 0.0);
        // Enemies that fly, float or swim do not have a moving outline
        for kind in [
            EnemyKind::Fish,
            EnemyKind::Squid,
            EnemyKind::Cloud,
            EnemyKind::LavaBall,
        ] {
            assert!(!kind.has_moving_outline());
            let mut app = play_with(kind);
            app.update();
            assert_eq!(count::<MovingOutline>(&mut app), 0, "{kind:?}");
        }
    }

    /// Tests R9.12: a `spike_enemy` walks, and cannot be jumped on
    #[test]
    fn jumping_on_a_spike_enemy_hurts_the_player() {
        let mut app = play_with(EnemyKind::Spike);
        jump_on_enemy(&mut app);
        assert!(died(&app));
        assert_eq!(count::<Enemy>(&mut app), 1);
    }

    #[test]
    fn walking_into_an_enemy_hurts_the_player() {
        let mut app = play_with(EnemyKind::Spike);
        walk_into_enemy(&mut app);
        assert!(died(&app));
    }

    fn enemy_of(app: &mut App, kind: EnemyKind) -> (Enemy, Body) {
        let (enemy, body) = app
            .world_mut()
            .query::<(&Enemy, &Body)>()
            .iter(app.world())
            .find(|(enemy, _)| enemy.kind == kind)
            .unwrap();
        (enemy.clone(), *body)
    }

    /// Tests R9.15: a `fish_enemy` leaps out from below in an arc, again and again,
    #[test]
    fn a_fish_leaps_in_an_arc_and_comes_back() {
        let mut app = fish_in_a_pit("fish", &[]);
        let start = enemy_of(&mut app, EnemyKind::Fish).1.position;
        app.update();
        // It leaps towards the player, at the left
        assert!(enemy_of(&mut app, EnemyKind::Fish).1.velocity.x < 0.0);
        let mut highest = start.y;
        let mut went_below = false;
        for _ in 0..200 {
            app.update();
            let (_, body) = enemy_of(&mut app, EnemyKind::Fish);
            highest = highest.max(body.position.y);
            went_below |= body.position.y < DEATH_HEIGHT;
        }
        assert!(highest > start.y + 4.0 * TILE_SIZE);
        assert!(went_below);
    }

    /// A level with a fish in a pit at column 10, three blocks wide
    fn fish_in_a_pit(name: &str, extra: &[(usize, usize, Tile)]) -> App {
        let mut level = flat_level();
        for column in 9..=11 {
            level.set_tile(column, 13, Tile::Empty);
            level.set_tile(column, 14, Tile::Empty);
        }
        level.set_tile(10, 14, Tile::FishEnemy);
        for &(column, row, tile) in extra {
            level.set_tile(column, row, tile);
        }
        let mut app = test_app();
        let path = temp_level_path(name);
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    /// Tests R9.5.2: a `fish_enemy` that bumps into a block bounces back:
    /// from a wall it goes back the other way, and from the ground it leaps back the way it came
    #[test]
    fn a_fish_bounces_back_from_blocks() {
        // A wall at the left of the fish, in the air
        let mut app = fish_in_a_pit(
            "fish_and_wall",
            &[(7, 9, Tile::Ground), (7, 10, Tile::Ground)],
        );
        let mut went_right = false;
        let mut went_below = false;
        for _ in 0..300 {
            app.update();
            let (_, body) = enemy_of(&mut app, EnemyKind::Fish);
            let level = app
                .world()
                .resource::<crate::game::CurrentLevel>()
                .0
                .clone();
            // It never overlaps a block
            assert!(!crate::physics::touches_solid(&level, &body));
            went_right |= body.velocity.x > 0.0;
            went_right |= body.velocity.x > 0.0;
            went_below |= body.position.y < DEATH_HEIGHT;
        }
        assert!(went_right);
        // It leaps back into its pit
        assert!(went_below);
    }

    /// Tests R9.5.3: a `fish_enemy` that bumps into another enemy bounces back
    #[test]
    fn a_fish_bounces_back_from_an_enemy() {
        let mut app = fish_in_a_pit("fish_and_shell", &[(8, 9, Tile::SpikeEnemy)]);
        let mut went_right = false;
        for _ in 0..120 {
            app.update();
            let fish = enemy_of(&mut app, EnemyKind::Fish).1;
            let shell = enemy_of(&mut app, EnemyKind::Spike).1;
            assert!(!fish.overlaps(&shell));
            went_right |= fish.velocity.x > 0.0;
        }
        assert!(went_right);
        // A fish that flies into the shell from its right side goes back to the right
        let shell = enemy_of(&mut app, EnemyKind::Spike).1;
        let mut query = app.world_mut().query::<(&Enemy, &mut Body)>();
        for (enemy, mut body) in query.iter_mut(app.world_mut()) {
            if enemy.kind == EnemyKind::Fish {
                body.position = shell.position + Vec2::new(TILE_SIZE * 0.75, 0.0);
                body.velocity = Vec2::new(-100.0, 0.0);
            }
        }
        app.update();
        let fish = enemy_of(&mut app, EnemyKind::Fish).1;
        assert!(!fish.overlaps(&enemy_of(&mut app, EnemyKind::Spike).1));
        assert!(fish.velocity.x > 0.0);
    }

    /// Tests R9.16: a `squid_enemy` sinks slowly, then darts up towards the player
    #[test]
    fn a_squid_sinks_and_darts_and_cannot_be_jumped_on() {
        // A squid high in the air
        let mut level = flat_level();
        level.set_tile(6, 8, Tile::SquidEnemy);
        let mut app = test_app();
        let path = temp_level_path("squid");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let start = enemy(&mut app).1.position;
        for _ in 0..25 {
            app.update();
        }
        assert!(enemy(&mut app).1.position.y < start.y);
        for _ in 0..25 {
            app.update();
        }
        let darting = enemy(&mut app).1;
        assert!(darting.velocity.y > 0.0 && darting.velocity.x < 0.0);
        // After darting, it sinks again
        for _ in 0..30 {
            app.update();
        }
        assert!(enemy(&mut app).1.velocity.y < 0.0);
        jump_on_enemy(&mut app);
        assert!(died(&app));
    }

    /// The enemies of a kind, with their bodies
    fn enemies_of_kind(app: &mut App, kind: EnemyKind) -> Vec<(Enemy, Body)> {
        app.world_mut()
            .query::<(&Enemy, &Body)>()
            .iter(app.world())
            .filter(|(enemy, _)| enemy.kind == kind)
            .map(|(enemy, body)| (enemy.clone(), *body))
            .collect()
    }

    /// Tests R9.18.1: `cloud_enemies` cannot pass through each other: they bounce into each other
    #[test]
    fn clouds_bounce_into_each_other() {
        let mut level = flat_level();
        level.set_tile(8, 3, Tile::CloudEnemy);
        level.set_tile(14, 3, Tile::CloudEnemy);
        let mut app = test_app();
        let path = temp_level_path("two_clouds");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        make_invincible(&mut app, true);
        // Both clouds follow the player, at the left
        for _ in 0..400 {
            app.update();
            let clouds = enemies_of_kind(&mut app, EnemyKind::Cloud);
            assert_eq!(clouds.len(), 2);
            assert!(!clouds[0].1.overlaps(&clouds[1].1));
        }
    }

    /// Tests R9.17.1: a `lava_ball_enemy` is always visible: between jumps, it waits
    /// three blocks under the main ground
    #[test]
    fn a_lava_ball_is_always_visible_and_waits_under_the_ground() {
        let mut app = play_with(EnemyKind::LavaBall);
        let mut waited = false;
        for _ in 0..((2.0 * LAVA_BALL_SECONDS / 0.02) as usize) {
            app.update();
            let visibility = *app
                .world_mut()
                .query_filtered::<&Visibility, With<Enemy>>()
                .single(app.world())
                .unwrap();
            assert_eq!(visibility, Visibility::Inherited);
            let (_, body) = enemy(&mut app);
            // The main ground is the bottom two rows of the level
            let wait_height = 2.0 * TILE_SIZE - 3.0 * TILE_SIZE;
            assert!(body.position.y >= wait_height);
            waited |= body.position.y == wait_height && body.velocity == Vec2::ZERO;
        }
        assert!(waited);
    }

    /// Tests R9.17: a `lava_ball_enemy` jumps out of a pit in a city, and falls back
    #[test]
    fn a_lava_ball_jumps_and_cannot_be_killed() {
        let mut app = play_with(EnemyKind::LavaBall);
        let start = enemy(&mut app).1.position;
        let mut highest = start.y;
        let mut shown = false;
        for _ in 0..((LAVA_BALL_SECONDS / 0.02) as usize + 60) {
            app.update();
            highest = highest.max(enemy(&mut app).1.position.y);
            shown |= *app
                .world_mut()
                .query_filtered::<&Visibility, With<Enemy>>()
                .single(app.world())
                .unwrap()
                == Visibility::Inherited;
        }
        assert!(highest > start.y + 4.0 * TILE_SIZE);
        assert!(shown);
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .entity_mut(player)
            .insert(crate::game::Invincible(Timer::from_seconds(
                10.0,
                TimerMode::Once,
            )));
        let (_, body) = enemy(&mut app);
        set_player(&mut app, body.position, Vec2::ZERO);
        app.update();
        assert_eq!(count::<Enemy>(&mut app), 1);
    }

    /// Let the player not be hurt for a long while
    fn make_invincible(app: &mut App, invincible: bool) {
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        if invincible {
            app.world_mut()
                .entity_mut(player)
                .insert(crate::game::Invincible(Timer::from_seconds(
                    1000.0,
                    TimerMode::Once,
                )));
        } else {
            app.world_mut()
                .entity_mut(player)
                .remove::<crate::game::Invincible>();
        }
    }

    fn thrown(app: &mut App) -> Vec<(Thrown, Body)> {
        app.world_mut()
            .query::<(&Thrown, &Body)>()
            .iter(app.world())
            .map(|(thrown, body)| (*thrown, *body))
            .collect()
    }

    /// Tests R9.18: a `cloud_enemy` follows the player high in the air,
    #[test]
    fn a_cloud_enemy_follows_the_player_and_throws_at_most_3_spike_enemies() {
        let mut level = flat_level();
        level.set_tile(12, 3, Tile::CloudEnemy);
        // Walls, so that the spike_enemies stay in the level
        for row in 10..13 {
            level.set_tile(0, row, Tile::Ground);
            level.set_tile(39, row, Tile::Ground);
        }
        let mut app = test_app();
        let path = temp_level_path("cloud");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        make_invincible(&mut app, true);
        let start = enemy_of(&mut app, EnemyKind::Cloud).1.position;
        for _ in 0..((4.0 * CLOUD_THROW_SECONDS / 0.02) as usize + 10) {
            app.update();
            // Keep the player away from the spike_enemies
            set_player(
                &mut app,
                Vec2::new(2.5 * TILE_SIZE, 6.5 * TILE_SIZE),
                Vec2::ZERO,
            );
        }
        let (_, cloud) = enemy_of(&mut app, EnemyKind::Cloud);
        assert!(cloud.position.x < start.x);
        assert_eq!(cloud.position.y, start.y);
        let spikes = app
            .world_mut()
            .query::<&Enemy>()
            .iter(app.world())
            .filter(|enemy| enemy.kind == EnemyKind::Spike)
            .count();
        assert_eq!(spikes, MAX_SPIKES);
        // Jumping on a cloud_enemy kills it
        let mut level = flat_level();
        level.set_tile(6, 12, Tile::CloudEnemy);
        let mut app = test_app();
        let path = temp_level_path("cloud_on_ground");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        jump_on_enemy(&mut app);
        assert_eq!(count::<Enemy>(&mut app), 0);
    }

    /// Tests R9.19: a `boss_enemy` is on the bridge at the end of every city. It walks back and forth,
    #[test]
    fn a_boss_breathes_fire_cannot_be_jumped_on_and_falls_when_the_player_gets_past() {
        let mut app = play_with(EnemyKind::Boss);
        make_invincible(&mut app, true);
        assert_eq!(enemy(&mut app).1.size, BOSS_SIZE);
        let start = enemy(&mut app).1.position;
        let mut highest = start.y;
        let mut fires = 0;
        for _ in 0..((BOSS_JUMP_SECONDS / 0.02) as usize + 30) {
            app.update();
            highest = highest.max(enemy(&mut app).1.position.y);
            fires = fires.max(thrown(&mut app).len());
            set_player(
                &mut app,
                Vec2::new(2.5 * TILE_SIZE, 8.5 * TILE_SIZE),
                Vec2::ZERO,
            );
        }
        assert!(highest > start.y + TILE_SIZE);
        assert!(fires > 0);
        assert_eq!(thrown(&mut app)[0].0, Thrown::BossFire);
        make_invincible(&mut app, false);
        jump_on_enemy(&mut app);
        assert!(died(&app));
        // An invincible player does not kill the boss
        let mut app = play_with(EnemyKind::Boss);
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .entity_mut(player)
            .insert(crate::game::Invincible(Timer::from_seconds(
                10.0,
                TimerMode::Once,
            )));
        jump_on_enemy(&mut app);
        assert_eq!(count::<Enemy>(&mut app), 1);
        // When the player got past the boss, it falls into the pit
        set_player(
            &mut app,
            Vec2::new(start.x + BOSS_PASSED_DISTANCE + TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        app.update();
        assert_eq!(enemy(&mut app).0.state, EnemyState::Falling);
        for _ in 0..60 {
            app.update();
        }
        assert_eq!(count::<Enemy>(&mut app), 0);
    }

    #[test]
    fn every_enemy_has_the_name_of_its_tile() {
        for kind in EnemyKind::ALL {
            assert_eq!(kind.name(), kind.tile().name());
        }
    }

    #[test]
    fn enemies_that_fall_down_a_pit_disappear() {
        let mut app = play_with(EnemyKind::Spike);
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
