//! The enemies that walk, as in a famous platform game:
//!
//! - `shell_enemy`: walks. Jumped on, it hides in its shell.
//!   Touching or jumping on a shell kicks it: it slides away fast,
//!   killing the enemies it touches and hurting the player.
//!   Jumping on a sliding shell stops it
//! - `beetle_enemy`: behaves as a `shell_enemy`
//! - `flying_shell_enemy`: walks while hopping. Jumped on, it becomes a `shell_enemy`
//! - `spike_enemy`: walks. It cannot be jumped on: that hurts the player
//!
//! - `fish_enemy`: leaps out from below in an arc towards the player, again and again.
//!   It can be jumped on
//! - `squid_enemy`: sinks slowly, then darts up towards the player. It cannot be jumped on
//! - `bullet_enemy`: its tile is a launcher, that shoots bullets towards the player.
//!   A bullet flies straight, and can be jumped on
//! - `lava_ball_enemy`: jumps up out of its pit and falls back.
//!   It cannot be jumped on or killed
//! - `fire_bar_enemy`: a bar of fire balls that turns around its block.
//!   It cannot be jumped on or killed
//! - `hammer_enemy`: moves back and forth, jumps now and then, and throws hammers in arcs
//!   at the player. It can be jumped on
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
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/shell_enemy.svg" alt="shell_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/shell_enemy_shell.svg" alt="shell_enemy_shell" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/beetle_enemy.svg" alt="beetle_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/beetle_enemy_shell.svg" alt="beetle_enemy_shell" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/flying_shell_enemy.svg" alt="flying_shell_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/spike_enemy.svg" alt="spike_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/plant_enemy.svg" alt="plant_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fish_enemy.svg" alt="fish_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/squid_enemy.svg" alt="squid_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/bullet_enemy.svg" alt="bullet_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg" alt="lava_ball_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fire_bar_enemy.svg" alt="fire_bar_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/hammer_enemy.svg" alt="hammer_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/hammer.svg" alt="hammer" width="48">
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
//! | 3 | [Shell enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/shell_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/shell_enemy.svg" alt="shell_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/shell_enemy.svg) |
//! | 4 | [Beetle enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/beetle_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/beetle_enemy.svg" alt="beetle_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/beetle_enemy.svg) |
//! | 5 | [Flying shell enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/flying_shell_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/flying_shell_enemy.svg" alt="flying_shell_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/flying_shell_enemy.svg) |
//! | 6 | [Spike enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/spike_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/spike_enemy.svg" alt="spike_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/spike_enemy.svg) |
//! | 7 | [Fish enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fish_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fish_enemy.svg" alt="fish_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fish_enemy.svg) |
//! | 8 | [Squid enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/squid_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/squid_enemy.svg" alt="squid_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/squid_enemy.svg) |
//! | 9 | [Bullet enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/bullet_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/bullet_enemy.svg" alt="bullet_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/bullet_enemy.svg) |
//! | 10 | [Lava ball enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg" alt="lava_ball_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg) |
//! | 11 | [Fire bar enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fire_bar_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fire_bar_enemy.svg" alt="fire_bar_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fire_bar_enemy.svg) |
//! | 12 | [Hammer enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/hammer_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/hammer_enemy.svg" alt="hammer_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/hammer_enemy.svg) |
//! | 13 | [Cloud enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/cloud_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/cloud_enemy.svg" alt="cloud_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/cloud_enemy.svg) |
//! | 14 | [Boss enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/boss_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/boss_enemy.svg" alt="boss_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/boss_enemy.svg) |
//! | 15 |  |  |
//! | 16 |  |  |

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::game::{
    ACTIVATION_DISTANCE, CurrentLevel, DEATH_HEIGHT, Hurt, MAX_DELTA_SECONDS, Player, StompSound,
    WalkEnemy, play_sound,
};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{BOUNCE_SPEED, Body, Contact, contact, step, tile_center, walk_step_at};
use crate::plant_enemy::PlantEnemy;
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

/// The kinds of walking enemies
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    Shell,
    Beetle,
    FlyingShell,
    Spike,
    Fish,
    Squid,
    Bullet,
    LavaBall,
    FireBar,
    Hammer,
    Cloud,
    Boss,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 12] = [
        EnemyKind::Shell,
        EnemyKind::Beetle,
        EnemyKind::FlyingShell,
        EnemyKind::Spike,
        EnemyKind::Fish,
        EnemyKind::Squid,
        EnemyKind::Bullet,
        EnemyKind::LavaBall,
        EnemyKind::FireBar,
        EnemyKind::Hammer,
        EnemyKind::Cloud,
        EnemyKind::Boss,
    ];

    /// The tile that marks where an enemy of this kind starts
    #[must_use]
    pub fn tile(self) -> Tile {
        match self {
            EnemyKind::Shell => Tile::ShellEnemy,
            EnemyKind::Beetle => Tile::BeetleEnemy,
            EnemyKind::FlyingShell => Tile::FlyingShellEnemy,
            EnemyKind::Spike => Tile::SpikeEnemy,
            EnemyKind::Fish => Tile::FishEnemy,
            EnemyKind::Squid => Tile::SquidEnemy,
            EnemyKind::Bullet => Tile::BulletEnemy,
            EnemyKind::LavaBall => Tile::LavaBallEnemy,
            EnemyKind::FireBar => Tile::FireBarEnemy,
            EnemyKind::Hammer => Tile::HammerEnemy,
            EnemyKind::Cloud => Tile::CloudEnemy,
            EnemyKind::Boss => Tile::BossEnemy,
        }
    }

    /// The name of the enemy, as in the name of its image
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Shell => "shell_enemy",
            EnemyKind::Beetle => "beetle_enemy",
            EnemyKind::FlyingShell => "flying_shell_enemy",
            EnemyKind::Spike => "spike_enemy",
            EnemyKind::Fish => "fish_enemy",
            EnemyKind::Squid => "squid_enemy",
            EnemyKind::Bullet => "bullet_enemy",
            EnemyKind::LavaBall => "lava_ball_enemy",
            EnemyKind::FireBar => "fire_bar_enemy",
            EnemyKind::Hammer => "hammer_enemy",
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
                | EnemyKind::FireBar
                | EnemyKind::Boss
        )
    }

    /// Can this kind of enemy be killed?
    #[must_use]
    pub fn can_be_killed(self) -> bool {
        !matches!(
            self,
            EnemyKind::LavaBall | EnemyKind::FireBar | EnemyKind::Boss
        )
    }

    /// Does this kind of enemy walk on the ground?
    /// Does the enemy have a moving outline, like the track of the player?
    /// Enemies that walk do, those that fly, float or swim do not
    #[must_use]
    pub fn has_moving_outline(self) -> bool {
        matches!(
            self,
            EnemyKind::Shell
                | EnemyKind::Beetle
                | EnemyKind::Spike
                | EnemyKind::Hammer
                | EnemyKind::Boss
        )
    }

    #[must_use]
    pub fn walks(self) -> bool {
        matches!(
            self,
            EnemyKind::Shell | EnemyKind::Beetle | EnemyKind::FlyingShell | EnemyKind::Spike
        )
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
    /// A boss that the player got past, falling into the pit below its bridge
    Falling,
}

/// The speed of a sliding shell, in pixels per second
pub const SHELL_SPEED: f32 = 200.0;
/// The upwards speed of a hop of a `flying_shell_enemy`, in pixels per second
pub const HOP_SPEED: f32 = 250.0;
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
/// The speed of a bullet, in pixels per second
pub const BULLET_SPEED: f32 = 80.0;
/// The time between two bullets of a launcher, in seconds
pub const BULLET_SECONDS: f32 = 3.0;
/// The speed at the start of a jump of a lava ball, in pixels per second
pub const LAVA_BALL_JUMP: f32 = 500.0;
/// The time between two jumps of a lava ball, in seconds
pub const LAVA_BALL_SECONDS: f32 = 3.0;
/// Where a `lava_ball_enemy` waits between jumps, in world units:
/// three blocks under the main ground, which is the bottom two rows of the level
pub const LAVA_BALL_WAIT_HEIGHT: f32 = 2.0 * TILE_SIZE - 3.0 * TILE_SIZE;
/// How fast a fire bar swings, as the angular frequency of the pendulum, in radians per second
pub const FIRE_BAR_SWING: f32 = 1.5;
/// The number of fire balls of a fire bar, their distance and size, in pixels
pub const FIRE_BALLS: usize = 6;
pub const FIRE_BALL_DISTANCE: f32 = 5.25;
pub const FIRE_BALL_SIZE: f32 = 3.5;
/// The size of the image of a fire bar, in pixels
pub const FIRE_BAR_SIZE: Vec2 = Vec2::new(31.75, 5.5);
/// The speed of a `hammer_enemy` and a `boss_enemy`, in pixels per second
pub const PACING_SPEED: f32 = 20.0;
/// How far a `hammer_enemy` walks away from its start, in pixels
pub const HAMMER_PACING: f32 = TILE_SIZE;
/// How far a `boss_enemy` walks away from its start, in pixels
pub const BOSS_PACING: f32 = 2.0 * TILE_SIZE;
/// The time between two jumps, and the upwards speed of a jump, of a `hammer_enemy`
pub const HAMMER_JUMP_SECONDS: f32 = 3.0;
pub const HAMMER_JUMP_SPEED: f32 = 300.0;
/// The time between two hammers, and the speed of a thrown hammer
pub const HAMMER_THROW_SECONDS: f32 = 1.0;
pub const HAMMER_THROW: Vec2 = Vec2::new(70.0, 250.0);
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

/// What an enemy throws: a hammer, or the fire of a boss. It hurts the player
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Thrown {
    Hammer,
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
    /// The angle of a fire bar, in radians
    pub angle: f32,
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
            angle: 0.0,
            jump_seconds: 0.0,
        }
    }

    /// The centers of the fire balls of a fire bar, that hangs from the bottom of the block
    /// with this center
    #[must_use]
    pub fn fire_balls(&self, center: Vec2) -> Vec<Vec2> {
        let pivot = center - Vec2::new(0.0, TILE_SIZE / 2.0);
        (0..FIRE_BALLS)
            .map(|ball| {
                pivot + Vec2::from_angle(self.angle) * (ball as f32 + 0.5) * FIRE_BALL_DISTANCE
            })
            .collect()
    }

    /// The parts of the enemy that touch the player: one body, or the fire balls of a fire bar
    #[must_use]
    pub fn parts(&self, body: &Body) -> Vec<Body> {
        if self.kind == EnemyKind::FireBar {
            self.fire_balls(self.start)
                .into_iter()
                .map(|ball| Body::new(ball, Vec2::splat(FIRE_BALL_SIZE)))
                .collect()
        } else {
            vec![*body]
        }
    }
}

/// A launcher of bullets, at a cannon block: the tile of a `bullet_enemy`
/// (pointing to the left) or a `bullet_enemy_right` (pointing to the right)
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Launcher {
    /// The time since the last bullet, in seconds
    pub seconds: f32,
    /// Where the cannon points to: -1.0 to the left, 1.0 to the right
    pub direction: f32,
}

/// The images with a moving outline, of enemies that walk
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovingSprite {
    WalkEnemy,
    ShellEnemy,
    BeetleEnemy,
    SpikeEnemy,
    HammerEnemy,
    BossEnemy,
    ShellEnemyShell,
    BeetleShell,
}

impl MovingSprite {
    pub const ALL: [MovingSprite; 8] = [
        MovingSprite::WalkEnemy,
        MovingSprite::ShellEnemy,
        MovingSprite::BeetleEnemy,
        MovingSprite::SpikeEnemy,
        MovingSprite::HammerEnemy,
        MovingSprite::BossEnemy,
        MovingSprite::ShellEnemyShell,
        MovingSprite::BeetleShell,
    ];

    /// The SVG image, with the dashes of its moving outline
    #[must_use]
    pub fn svg(self) -> &'static str {
        match self {
            MovingSprite::WalkEnemy => include_str!("../assets/sprites/walk_enemy.svg"),
            MovingSprite::ShellEnemy => include_str!("../assets/sprites/shell_enemy.svg"),
            MovingSprite::BeetleEnemy => include_str!("../assets/sprites/beetle_enemy.svg"),
            MovingSprite::SpikeEnemy => include_str!("../assets/sprites/spike_enemy.svg"),
            MovingSprite::HammerEnemy => include_str!("../assets/sprites/hammer_enemy.svg"),
            MovingSprite::BossEnemy => include_str!("../assets/sprites/boss_enemy.svg"),
            MovingSprite::ShellEnemyShell => {
                include_str!("../assets/sprites/shell_enemy_shell.svg")
            }
            MovingSprite::BeetleShell => include_str!("../assets/sprites/beetle_enemy_shell.svg"),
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
        (EnemyKind::Shell | EnemyKind::FlyingShell, EnemyState::InShell | EnemyState::Sliding) => {
            Some(MovingSprite::ShellEnemyShell)
        }
        (EnemyKind::Beetle, EnemyState::InShell | EnemyState::Sliding) => {
            Some(MovingSprite::BeetleShell)
        }
        (EnemyKind::Shell, _) => Some(MovingSprite::ShellEnemy),
        (EnemyKind::Beetle, _) => Some(MovingSprite::BeetleEnemy),
        (EnemyKind::Spike, _) => Some(MovingSprite::SpikeEnemy),
        (EnemyKind::Hammer, _) => Some(MovingSprite::HammerEnemy),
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
        (EnemyKind::Fish, _) => assets.fish_enemy.clone(),
        (EnemyKind::Squid, _) => assets.squid_enemy.clone(),
        (EnemyKind::Bullet, _) => assets.bullet_enemy.clone(),
        (EnemyKind::LavaBall, _) => assets.lava_ball_enemy.clone(),
        (EnemyKind::FireBar, _) => assets.fire_bar_enemy.clone(),
        (EnemyKind::Hammer, _) => assets.hammer_enemy.clone(),
        (EnemyKind::Cloud, _) => assets.cloud_enemy.clone(),
        (EnemyKind::Boss, _) => assets.boss_enemy.clone(),
    }
}

/// The size of an enemy: a shell is lower
#[must_use]
pub fn size(enemy: &Enemy) -> Vec2 {
    match (enemy.kind, enemy.state) {
        (EnemyKind::Fish, _) => Vec2::new(TILE_SIZE, TILE_SIZE * 0.625),
        (EnemyKind::FireBar, _) => FIRE_BAR_SIZE,
        (EnemyKind::Boss, _) => BOSS_SIZE,
        (_, EnemyState::Walking) => Vec2::splat(TILE_SIZE),
        _ => Vec2::new(TILE_SIZE, TILE_SIZE * 0.75),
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
pub const INTRODUCED_ENEMIES: [&str; 14] = [
    "walk_enemy",
    "plant_enemy",
    "shell_enemy",
    "beetle_enemy",
    "flying_shell_enemy",
    "spike_enemy",
    "fish_enemy",
    "squid_enemy",
    "bullet_enemy",
    "lava_ball_enemy",
    "fire_bar_enemy",
    "hammer_enemy",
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
    // A bullet_enemy tile is a launcher of bullets
    if kind == EnemyKind::Bullet {
        return commands
            .spawn((
                DespawnOnExit(AppState::Playing),
                Launcher {
                    seconds: 0.0,
                    direction: -1.0,
                },
                Transform::from_translation(position.extend(1.0)),
                Visibility::Hidden,
            ))
            .id();
    }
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
                launch_bullets,
                move_enemies,
                move_thrown,
                break_hammers,
                break_bullets,
                enemy_contacts,
                sliding_shells_kill_enemies,
                show_enemies,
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

/// Enemies near the player move: walking, hopping or sliding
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
            // A kicked shell keeps sliding, however far away it is
            if (body.position.x - player.position.x).abs() >= ACTIVATION_DISTANCE
                && enemy.state != EnemyState::Sliding
            {
                // A bullet that flew far away from the player is gone
                if enemy.kind == EnemyKind::Bullet {
                    commands.entity(entity).try_despawn();
                }
                continue;
            }
            if matches!(
                enemy.kind,
                EnemyKind::Hammer | EnemyKind::Cloud | EnemyKind::Boss
            ) {
                for (thrown, position, velocity) in move_thrower(
                    &mut enemy,
                    &mut body,
                    player,
                    &level.0,
                    delta_seconds,
                    spikes,
                ) {
                    spawn_thrown(&mut commands, &assets, thrown, position, velocity, entity);
                }
                if body.position.y < DEATH_HEIGHT {
                    commands.entity(entity).try_despawn();
                }
                continue;
            }
            if !enemy.kind.walks() {
                move_flying(&mut enemy, &mut body, player, &level.0, delta_seconds);
                // A bullet cannot pass blocks: it is destroyed when it hits one
                if enemy.kind == EnemyKind::Bullet && crate::physics::touches_solid(&level.0, &body)
                {
                    commands.entity(entity).try_despawn();
                }
                continue;
            }
            let speed = match enemy.state {
                EnemyState::Walking => ENEMY_SPEED,
                EnemyState::InShell | EnemyState::Falling => 0.0,
                EnemyState::Sliding => SHELL_SPEED,
            };
            let result = walk_step_at(
                &mut body,
                &mut enemy.direction,
                speed,
                &level.0,
                delta_seconds,
            );
            // A flying_shell_enemy hops
            if enemy.kind == EnemyKind::FlyingShell
                && enemy.state == EnemyState::Walking
                && result.on_ground
            {
                body.velocity.y = HOP_SPEED;
            }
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
        EnemyKind::Bullet => {
            body.velocity = Vec2::new(enemy.direction * BULLET_SPEED, 0.0);
        }
        EnemyKind::LavaBall => {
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
            return;
        }
        _ => {
            // A fire bar swings like a pendulum: from horizontal at the right,
            // to vertically down, to horizontal at the left, and back
            enemy.angle = -FRAC_PI_2 + FRAC_PI_2 * (FIRE_BAR_SWING * enemy.seconds).sin();
            let middle = enemy.fire_balls(enemy.start);
            body.position = (middle[0] + middle[FIRE_BALLS - 1]) / 2.0;
            return;
        }
    }
    body.position += body.velocity * seconds;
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
            let (pacing, jump_seconds, jump_speed, throw_seconds) = if enemy.kind == EnemyKind::Boss
            {
                (
                    BOSS_PACING,
                    BOSS_JUMP_SECONDS,
                    BOSS_JUMP_SPEED,
                    BOSS_FIRE_SECONDS,
                )
            } else {
                (
                    HAMMER_PACING,
                    HAMMER_JUMP_SECONDS,
                    HAMMER_JUMP_SPEED,
                    HAMMER_THROW_SECONDS,
                )
            };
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
                throws.push(if enemy.kind == EnemyKind::Boss {
                    (
                        Throw::Thing(Thrown::BossFire),
                        body.position + Vec2::new(towards_player * body.size.x / 2.0, 4.0),
                        Vec2::new(towards_player * BOSS_FIRE_SPEED, 0.0),
                    )
                } else {
                    (
                        Throw::Thing(Thrown::Hammer),
                        body.position + Vec2::new(0.0, body.size.y / 2.0),
                        Vec2::new(towards_player * HAMMER_THROW.x, HAMMER_THROW.y),
                    )
                });
            }
            // The player got past the boss: the boss falls
            if enemy.kind == EnemyKind::Boss
                && player.position.x > enemy.start.x + BOSS_PASSED_DISTANCE
            {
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
    thrower: Entity,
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
                Thrown::Hammer => (assets.hammer.clone(), Vec2::new(10.0, 9.0)),
                Thrown::BossFire => (assets.boss_fire.clone(), Vec2::new(16.0, 7.0)),
            };
            commands.spawn((
                DespawnOnExit(AppState::Playing),
                thrown,
                ThrownBy(thrower),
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

/// The enemy that threw something
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ThrownBy(pub Entity);

/// The hammers a `hammer_enemy` throws never overlap with other sprites:
/// when a hammer hits a sprite, the hammer breaks
/// A bullet is destroyed when it hits another sprite
fn break_bullets(
    mut commands: Commands,
    enemies: Query<(Entity, &Enemy, &Body)>,
    sprites: Query<
        (Entity, &Body),
        Or<(
            With<Enemy>,
            With<crate::game::WalkEnemy>,
            With<crate::game::MagicMushroom>,
            With<crate::game::ExtraLife>,
            With<crate::plant_enemy::PlantEnemy>,
        )>,
    >,
) {
    for (bullet, enemy, body) in &enemies {
        if enemy.kind == EnemyKind::Bullet
            && sprites
                .iter()
                .any(|(sprite, other)| sprite != bullet && body.overlaps(other))
        {
            commands.entity(bullet).try_despawn();
        }
    }
}

fn break_hammers(
    mut commands: Commands,
    hammers: Query<(Entity, &Thrown, &ThrownBy, &Body)>,
    sprites: Query<
        (Entity, &Body),
        (
            Without<Thrown>,
            Or<(
                With<Enemy>,
                With<Player>,
                With<crate::game::WalkEnemy>,
                With<crate::game::MagicMushroom>,
                With<crate::game::ExtraLife>,
            )>,
        ),
    >,
) {
    for (hammer, thrown, thrower, body) in &hammers {
        if *thrown != Thrown::Hammer {
            continue;
        }
        if sprites
            .iter()
            .any(|(sprite, other)| sprite != thrower.0 && body.overlaps(other))
        {
            commands.entity(hammer).try_despawn();
        }
    }
}

/// What enemies throw flies through the level: a hammer falls, fire flies straight.
/// It hurts the player, and is gone when it is below the level or far away
fn move_thrown(
    mut commands: Commands,
    time: Res<Time>,
    players: Query<(Entity, &Body), With<Player>>,
    mut thrown: Query<(Entity, &Thrown, &mut Body, &mut Transform), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (player_entity, player) in &players {
        for (entity, thrown, mut body, mut transform) in &mut thrown {
            if *thrown == Thrown::Hammer {
                body.velocity.y += crate::physics::GRAVITY * delta_seconds;
            }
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

/// Launchers shoot a bullet at the player every few seconds,
/// but not when the player is close or far away
fn launch_bullets(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    players: Query<&Body, With<Player>>,
    mut launchers: Query<(&mut Launcher, &Transform)>,
) {
    for player in &players {
        for (mut launcher, transform) in &mut launchers {
            let position = transform.translation.truncate();
            let distance = (player.position.x - position.x).abs();
            if !(2.0 * TILE_SIZE..ACTIVATION_DISTANCE).contains(&distance) {
                continue;
            }
            launcher.seconds += time.delta_secs().min(MAX_DELTA_SECONDS);
            if launcher.seconds < BULLET_SECONDS {
                continue;
            }
            launcher.seconds = 0.0;
            // At the side of the cannon block that it points to, flying in that direction
            let position = position + Vec2::new(launcher.direction * TILE_SIZE, 0.0);
            let mut enemy = Enemy::new(EnemyKind::Bullet);
            enemy.start = position;
            enemy.direction = launcher.direction;
            commands.spawn((
                DespawnOnExit(AppState::Playing),
                Body::new(position, size(&enemy)),
                Sprite {
                    image: image(&assets, &enemy),
                    custom_size: Some(size(&enemy)),
                    flip_x: enemy.direction > 0.0,
                    ..default()
                },
                Transform::from_translation(position.extend(1.0)),
                enemy,
            ));
        }
    }
}

/// A fire bar is drawn turned
fn show_enemies(mut enemies: Query<(&Enemy, &Body, &mut Transform)>) {
    for (enemy, body, mut transform) in &mut enemies {
        if enemy.kind == EnemyKind::FireBar {
            transform.translation.x = body.position.x;
            transform.translation.y = body.position.y;
            transform.rotation = Quat::from_rotation_z(enemy.angle);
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
    player.position.y = enemy.position.y + f32::midpoint(enemy.size.y, player.size.y) + 1.0;
}

/// The player touches an enemy
fn enemy_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players: Query<(Entity, &mut Body), With<Player>>,
    mut enemies: Query<(Entity, &mut Body, &mut Enemy, &mut Sprite), Without<Player>>,
) {
    for (player_entity, mut player) in &mut players {
        for (entity, mut body, mut enemy, mut sprite) in &mut enemies {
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
            // Kick a shell away from the player
            let away = if body.position.x >= player.position.x {
                1.0
            } else {
                -1.0
            };
            match (touch, enemy.kind, enemy.state) {
                (Contact::Stomp, EnemyKind::Spike, _) => {
                    commands.entity(player_entity).try_insert(Hurt);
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
                    commands.entity(player_entity).try_insert(Hurt);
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
        .filter(|(_, _, enemy)| enemy.kind.can_be_killed())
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
                commands.entity(*other).try_despawn();
                play_sound(&mut commands, StompSound, &assets.stomp_sound);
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
            EnemyKind::Shell,
            EnemyKind::Beetle,
            EnemyKind::Spike,
            EnemyKind::Hammer,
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
        let mut app = play_with(EnemyKind::Shell);
        for _ in 0..10 {
            app.update();
        }
        let mut query = app.world_mut().query::<&MovingOutline>();
        assert!(query.single(app.world()).unwrap().distance < 0.0);
        // Enemies that fly, float or swim do not have a moving outline
        for kind in [
            EnemyKind::FlyingShell,
            EnemyKind::Fish,
            EnemyKind::Squid,
            EnemyKind::Cloud,
            EnemyKind::LavaBall,
            EnemyKind::FireBar,
        ] {
            assert!(!kind.has_moving_outline());
            let mut app = play_with(kind);
            app.update();
            assert_eq!(count::<MovingOutline>(&mut app), 0, "{kind:?}");
        }
    }

    /// Tests R9.14: a `beetle_enemy` behaves as a `shell_enemy`
    #[test]
    fn a_shell_has_the_moving_outline_of_a_shell() {
        let mut app = play_with(EnemyKind::Beetle);
        jump_on_enemy(&mut app);
        let (enemy, _) = enemy(&mut app);
        assert_eq!(moving_outline(&enemy), Some(MovingSprite::BeetleShell));
        let mut shell = Enemy::new(EnemyKind::FlyingShell);
        shell.state = EnemyState::Sliding;
        assert_eq!(moving_outline(&shell), Some(MovingSprite::ShellEnemyShell));
        assert_eq!(moving_outline(&Enemy::new(EnemyKind::FlyingShell)), None);
    }

    /// Tests R9.12: a `shell_enemy` walks. Jumped on, it hides in its shell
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

    /// Tests R9.13: A kicked shell keeps sliding, also when it is far away from the player
    #[test]
    fn a_kicked_shell_keeps_sliding_far_away_from_the_player() {
        let mut app = play_with(EnemyKind::Shell);
        jump_on_enemy(&mut app);
        walk_into_enemy(&mut app);
        // The player stays far behind
        set_player(
            &mut app,
            Vec2::new(-100.0 * TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        let start = enemy(&mut app).1.position.x;
        for _ in 0..10 {
            set_player(
                &mut app,
                Vec2::new(-100.0 * TILE_SIZE, 2.5 * TILE_SIZE),
                Vec2::ZERO,
            );
            app.update();
        }
        let (shell, body) = enemy(&mut app);
        assert_eq!(shell.state, EnemyState::Sliding);
        assert!(body.position.x > start);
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

    /// Tests R9.15: a `flying_shell_enemy` hops. Jumped on, it becomes a `shell_enemy`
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

    /// Tests R9.16: a `spike_enemy` walks, and cannot be jumped on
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

    fn enemy_of(app: &mut App, kind: EnemyKind) -> (Enemy, Body) {
        let (enemy, body) = app
            .world_mut()
            .query::<(&Enemy, &Body)>()
            .iter(app.world())
            .find(|(enemy, _)| enemy.kind == kind)
            .unwrap();
        (enemy.clone(), *body)
    }

    /// Tests R9.19: a `fish_enemy` leaps out from below in an arc, again and again,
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

    /// Tests R9.21.1: a `bullet_enemy` has bright colors, so that it can be seen on the black background
    #[test]
    fn a_bullet_has_bright_colors() {
        let svg = std::fs::read_to_string("assets/sprites/bullet_enemy.svg").unwrap();
        let colors: Vec<&str> = svg
            .split("stroke=\"#")
            .skip(1)
            .map(|rest| &rest[..6])
            .collect();
        assert_ne!(colors, [] as [&str; 0]);
        for color in colors {
            let brightness: u32 = (0..3)
                .map(|i| u32::from_str_radix(&color[2 * i..2 * i + 2], 16).unwrap())
                .max()
                .unwrap();
            assert!(brightness >= 0xa0, "#{color}");
        }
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
        let mut app = fish_in_a_pit("fish_and_shell", &[(8, 9, Tile::ShellEnemy)]);
        let mut went_right = false;
        for _ in 0..120 {
            app.update();
            let fish = enemy_of(&mut app, EnemyKind::Fish).1;
            let shell = enemy_of(&mut app, EnemyKind::Shell).1;
            assert!(!fish.overlaps(&shell));
            went_right |= fish.velocity.x > 0.0;
        }
        assert!(went_right);
        // A fish that flies into the shell from its right side goes back to the right
        let shell = enemy_of(&mut app, EnemyKind::Shell).1;
        let mut query = app.world_mut().query::<(&Enemy, &mut Body)>();
        for (enemy, mut body) in query.iter_mut(app.world_mut()) {
            if enemy.kind == EnemyKind::Fish {
                body.position = shell.position + Vec2::new(TILE_SIZE * 0.75, 0.0);
                body.velocity = Vec2::new(-100.0, 0.0);
            }
        }
        app.update();
        let fish = enemy_of(&mut app, EnemyKind::Fish).1;
        assert!(!fish.overlaps(&enemy_of(&mut app, EnemyKind::Shell).1));
        assert!(fish.velocity.x > 0.0);
    }

    /// Tests R9.20: a `squid_enemy` sinks slowly, then darts up towards the player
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

    /// Tests R9.21.3: a `bullet_enemy` appears at the side of the cannon block that it points to,
    /// and flies in that direction
    #[test]
    fn a_bullet_appears_at_the_side_the_cannon_points_to() {
        for (tile, direction) in [(Tile::BulletEnemy, -1.0), (Tile::BulletEnemyRight, 1.0)] {
            let mut level = flat_level();
            level.set_tile(10, 12, tile);
            let mut app = test_app();
            let path = temp_level_path(&format!("cannon_{}", tile.name()));
            level.save(&path).unwrap();
            app.insert_resource(LevelPath(path));
            go_to(&mut app, AppState::Playing);
            // The cannon block stays in the level, as a solid block
            assert_eq!(app.world().resource::<CurrentLevel>().0.tile(10, 12), tile);
            for _ in 0..((BULLET_SECONDS / 0.02) as usize + 2) {
                app.update();
            }
            let (bullet, body) = enemy(&mut app);
            assert_eq!(bullet.kind, EnemyKind::Bullet);
            assert_eq!(body.velocity.x.signum(), direction);
            let cannon = 10.5 * TILE_SIZE;
            assert!((body.position.x - cannon) * direction >= TILE_SIZE - 0.01);
        }
    }

    /// Tests R9.21.4: a `bullet_enemy` cannot pass ground blocks or other blocks.
    /// It is destroyed when it hits a block, or another sprite
    #[test]
    fn a_bullet_is_destroyed_when_it_hits_a_block_or_a_sprite() {
        // A wall of ground at column 6, and a cannon at column 10 that points to the left
        let mut level = flat_level();
        level.set_tile(6, 12, Tile::Ground);
        level.set_tile(6, 11, Tile::Ground);
        level.set_tile(10, 12, Tile::BulletEnemy);
        let mut app = test_app();
        let path = temp_level_path("bullet_and_wall");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        make_invincible(&mut app, true);
        let mut shot = false;
        for _ in 0..((BULLET_SECONDS / 0.02) as usize + 60) {
            app.update();
            let level = app.world().resource::<CurrentLevel>().0.clone();
            for (_, body) in enemies_of_kind(&mut app, EnemyKind::Bullet) {
                shot = true;
                assert!(!crate::physics::touches_solid(&level, &body));
                assert!(body.position.x > 6.5 * TILE_SIZE);
            }
        }
        assert!(shot);
        // A bullet that hits another sprite is destroyed, and the sprite stays
        let mut level = flat_level();
        level.set_tile(10, 12, Tile::BulletEnemy);
        level.set_tile(5, 12, Tile::ShellEnemy);
        let mut app = test_app();
        let path = temp_level_path("bullet_and_shell");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        make_invincible(&mut app, true);
        // The shell stays where it is
        let mut query = app.world_mut().query::<&mut Enemy>();
        for mut enemy in query.iter_mut(app.world_mut()) {
            enemy.state = EnemyState::InShell;
        }
        let mut shot = false;
        for _ in 0..((BULLET_SECONDS / 0.02) as usize + 30) {
            app.update();
            let shells = enemies_of_kind(&mut app, EnemyKind::Shell);
            for (_, bullet) in enemies_of_kind(&mut app, EnemyKind::Bullet) {
                shot = true;
                assert!(!shells.iter().any(|(_, shell)| bullet.overlaps(shell)));
            }
        }
        assert!(shot);
        assert_eq!(enemies_of_kind(&mut app, EnemyKind::Shell).len(), 1);
        assert_eq!(enemies_of_kind(&mut app, EnemyKind::Bullet).len(), 0);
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

    /// Tests R9.25.1: `cloud_enemies` cannot pass through each other: they bounce into each other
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

    /// Tests R9.21: the tile of a `bullet_enemy` is a launcher, a cannon block, that shoots bullets
    #[test]
    fn a_launcher_shoots_bullets_at_the_player_that_can_be_jumped_on() {
        let mut app = play_with(EnemyKind::Bullet);
        assert_eq!(count::<Launcher>(&mut app), 1);
        assert_eq!(count::<Enemy>(&mut app), 0);
        for _ in 0..((BULLET_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(count::<Enemy>(&mut app), 1);
        let (bullet, body) = enemy(&mut app);
        assert_eq!(bullet.kind, EnemyKind::Bullet);
        assert_eq!(body.velocity, Vec2::new(-BULLET_SPEED, 0.0));
        jump_on_enemy(&mut app);
        assert!(!died(&app));
        assert_eq!(count::<Enemy>(&mut app), 0);
        // A launcher does not shoot when the player is close
        set_player(
            &mut app,
            Vec2::new(6.5 * TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        for _ in 0..((BULLET_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(count::<Enemy>(&mut app), 0);
    }

    #[test]
    fn a_bullet_far_away_from_the_player_disappears() {
        let mut app = play_with(EnemyKind::Bullet);
        for _ in 0..((BULLET_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        set_player(
            &mut app,
            Vec2::new(39.0 * TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        app.update();
        app.update();
        assert_eq!(count::<Enemy>(&mut app), 0);
    }

    /// Tests R9.22.1: a `lava_ball_enemy` is always visible: between jumps, it waits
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

    /// Tests R9.22: a `lava_ball_enemy` jumps out of a pit in a city, and falls back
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

    /// A flat level with a fire bar, hanging from a block on a balloon at column 6
    fn play_with_fire_bar() -> App {
        let mut level = flat_level();
        level.set_tile(6, 8, Tile::FireBarEnemy);
        level.set_tile(6, 7, Tile::BalloonBottom);
        level.set_tile(6, 6, Tile::BalloonTop);
        let mut app = test_app();
        let path = temp_level_path("fire_bar");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    /// Tests R9.23: a `fire_bar_enemy` is a bar of fire balls connected to a flying block
    #[test]
    fn a_fire_bar_is_connected_to_a_flying_block() {
        let mut app = play_with_fire_bar();
        // The block stays in the level
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(6, 8),
            Tile::FireBarEnemy
        );
        let (bar, _) = enemy(&mut app);
        let balls = bar.fire_balls(bar.start);
        assert_eq!(balls.len(), FIRE_BALLS);
        // The first fire ball is at the bottom of the block
        let block = Vec2::new(6.5 * TILE_SIZE, 6.5 * TILE_SIZE);
        assert!(balls[0].distance(block - Vec2::new(0.0, TILE_SIZE / 2.0)) <= FIRE_BALL_DISTANCE);
    }

    /// Tests R9.23.2: the `fire_bar_enemy` swings like a pendulum: from horizontal,
    /// then vertically down, to horizontal at the other side, and back
    #[test]
    fn a_fire_bar_swings_like_a_pendulum() {
        let mut app = play_with_fire_bar();
        let mut lowest_angle = 0.0_f32;
        let mut highest_angle = -std::f32::consts::PI;
        let mut hung_down = false;
        for _ in 0..500 {
            app.update();
            let (bar, _) = enemy(&mut app);
            lowest_angle = lowest_angle.min(bar.angle);
            highest_angle = highest_angle.max(bar.angle);
            let balls = bar.fire_balls(bar.start);
            let pivot = bar.start.y - TILE_SIZE / 2.0;
            // Never above the block
            assert!(balls.iter().all(|ball| ball.y <= pivot + 0.01));
            hung_down |= (balls[FIRE_BALLS - 1].x - balls[0].x).abs() < 1.0;
        }
        assert!(lowest_angle < -std::f32::consts::PI + 0.1);
        assert!(highest_angle > -0.1);
        assert!(hung_down);
    }

    /// Tests R9.23.4: the `fire_bar_enemy` cannot be jumped on or killed
    #[test]
    fn a_fire_bar_hurts_and_cannot_be_killed() {
        let mut app = play_with_fire_bar();
        // Touching the fire bar does not kill it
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
        let (bar, _) = enemy(&mut app);
        let ball = bar.fire_balls(bar.start)[FIRE_BALLS - 1];
        set_player(&mut app, ball, Vec2::ZERO);
        app.update();
        assert_eq!(count::<Enemy>(&mut app), 1);
        app.world_mut()
            .entity_mut(player)
            .remove::<crate::game::Invincible>();
        // Touching it hurts
        let (bar, _) = enemy(&mut app);
        let ball = bar.fire_balls(bar.start)[FIRE_BALLS - 1];
        set_player(&mut app, ball, Vec2::new(0.0, -100.0));
        app.update();
        app.update();
        assert!(died(&app));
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

    /// Tests R9.24.1: the hammers a `hammer_enemy` throws never overlap with other sprites:
    /// when a hammer hits a sprite, the hammer breaks
    #[test]
    fn a_hammer_breaks_when_it_hits_a_sprite() {
        let mut app = play_with(EnemyKind::Hammer);
        make_invincible(&mut app, true);
        let thrower = app
            .world_mut()
            .query_filtered::<Entity, With<Enemy>>()
            .single(app.world())
            .unwrap();
        let assets = app.world().resource::<GameAssets>().clone();
        let thrower_position = enemy(&mut app).1.position;
        // A hammer does not break on the hammer_enemy that throws it
        spawn_thrown(
            &mut app.world_mut().commands(),
            &assets,
            Throw::Thing(Thrown::Hammer),
            thrower_position,
            Vec2::new(-50.0, 200.0),
            thrower,
        );
        app.world_mut().flush();
        app.update();
        assert_eq!(thrown(&mut app).len(), 1);
        // A hammer that hits another enemy breaks, and the enemy stays
        let shell_position = Vec2::new(9.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        let shell = spawn_enemy(
            &mut app.world_mut().commands(),
            &assets,
            EnemyKind::Shell,
            shell_position,
        );
        let mut query = app.world_mut().query_filtered::<&mut Body, With<Thrown>>();
        for mut body in query.iter_mut(app.world_mut()) {
            body.position = shell_position;
            body.velocity = Vec2::ZERO;
        }
        app.world_mut().flush();
        app.update();
        assert_eq!(thrown(&mut app).len(), 0);
        assert!(app.world().get_entity(shell).is_ok());
    }

    /// Tests R9.24: a `hammer_enemy` moves back and forth, jumps now and then,
    #[test]
    fn a_hammer_enemy_paces_jumps_and_throws_hammers_that_hurt() {
        let mut app = play_with(EnemyKind::Hammer);
        make_invincible(&mut app, true);
        let start = enemy(&mut app).1.position;
        let mut highest = start.y;
        let mut hammers = 0;
        for _ in 0..((HAMMER_JUMP_SECONDS / 0.02) as usize + 30) {
            app.update();
            let (_, body) = enemy(&mut app);
            highest = highest.max(body.position.y);
            assert!((body.position.x - start.x).abs() <= HAMMER_PACING + 2.0);
            hammers = hammers.max(thrown(&mut app).len());
        }
        assert!(highest > start.y + TILE_SIZE);
        assert!(hammers > 0);
        // A hammer flies towards the player, at the left
        make_invincible(&mut app, false);
        let (_, hammer) = thrown(&mut app)[0];
        assert!(hammer.velocity.x < 0.0);
        set_player(
            &mut app,
            Vec2::new(hammer.position.x, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        let mut query = app.world_mut().query_filtered::<&mut Body, With<Thrown>>();
        for mut body in query.iter_mut(app.world_mut()) {
            body.position = Vec2::new(hammer.position.x, 2.5 * TILE_SIZE);
            body.velocity = Vec2::ZERO;
        }
        app.update();
        app.update();
        assert!(died(&app));
    }

    #[test]
    fn jumping_on_a_hammer_enemy_kills_it() {
        let mut app = play_with(EnemyKind::Hammer);
        jump_on_enemy(&mut app);
        assert_eq!(count::<Enemy>(&mut app), 0);
        assert!(!died(&app));
    }

    /// Tests R9.25: a `cloud_enemy` follows the player high in the air,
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

    /// Tests R9.26: a `boss_enemy` is on the bridge at the end of every city. It walks back and forth,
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
