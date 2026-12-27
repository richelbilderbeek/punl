//! The enemies that are not walker enemies or plants:
//!
//! - the floating enemies: sink slowly, then dart up towards the player
//! - the bouncing enemies: stay where they are, and jump up 3 blocks high, again and again
//! - `balat_srar`: a harmless animal in a shell, that gives energy and lies on the bottom of the water of a lower area.
//!   It cannot be jumped on
//!
//! An enemy starts moving when the player comes near.
//!
//! The sprites:
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/plant_enemy.svg" alt="plant_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/harmless_floater.svg" alt="harmless_floater" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/balat_srar.svg" alt="balat_srar" width="48">
//!
//! Table 1: which enemies are introduced at which level
//!
//! | Level | Enemy name | Enemy sprite |
//! |-------|------------|--------------|
//! | 1 | [Harmless walker](https://richelbilderbeek.github.io/punl/sprites/harmless_walker.svg), [Plant enemy](https://richelbilderbeek.github.io/punl/sprites/plant_enemy.svg) | [<img src="https://richelbilderbeek.github.io/punl/sprites/harmless_walker.svg" alt="harmless_walker" width="48">](https://richelbilderbeek.github.io/punl/sprites/harmless_walker.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/plant_enemy.svg" alt="plant_enemy" width="48">](https://richelbilderbeek.github.io/punl/sprites/plant_enemy.svg) |
//! | 2 | [Harmless floater](https://richelbilderbeek.github.io/punl/sprites/harmless_floater.svg), [Forward walker](https://richelbilderbeek.github.io/punl/sprites/forward_walker.svg) | [<img src="https://richelbilderbeek.github.io/punl/sprites/harmless_floater.svg" alt="harmless_floater" width="48">](https://richelbilderbeek.github.io/punl/sprites/harmless_floater.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/forward_walker.svg" alt="forward_walker" width="48">](https://richelbilderbeek.github.io/punl/sprites/forward_walker.svg) |
//! | 3 | [Harmless bouncer](https://richelbilderbeek.github.io/punl/sprites/harmless_bouncer.svg), [Forward floater](https://richelbilderbeek.github.io/punl/sprites/forward_floater.svg), [Tahti Neml](https://richelbilderbeek.github.io/punl/sprites/tahti_neml.svg) | [<img src="https://richelbilderbeek.github.io/punl/sprites/harmless_bouncer.svg" alt="harmless_bouncer" width="48">](https://richelbilderbeek.github.io/punl/sprites/harmless_bouncer.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/forward_floater.svg" alt="forward_floater" width="48">](https://richelbilderbeek.github.io/punl/sprites/forward_floater.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/tahti_neml.svg" alt="tahti_neml" width="48">](https://richelbilderbeek.github.io/punl/sprites/tahti_neml.svg) |
//! | 4 | [Bes Sallur](https://richelbilderbeek.github.io/punl/sprites/bes_sallur.svg), [Forward bouncer](https://richelbilderbeek.github.io/punl/sprites/forward_bouncer.svg) | [<img src="https://richelbilderbeek.github.io/punl/sprites/bes_sallur.svg" alt="bes_sallur" width="48">](https://richelbilderbeek.github.io/punl/sprites/bes_sallur.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/forward_bouncer.svg" alt="forward_bouncer" width="48">](https://richelbilderbeek.github.io/punl/sprites/forward_bouncer.svg) |
//! | 5 | [Balat Srar](https://richelbilderbeek.github.io/punl/sprites/balat_srar.svg), [Horizontal walker](https://richelbilderbeek.github.io/punl/sprites/horizontal_walker.svg) | [<img src="https://richelbilderbeek.github.io/punl/sprites/balat_srar.svg" alt="balat_srar" width="48">](https://richelbilderbeek.github.io/punl/sprites/balat_srar.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/horizontal_walker.svg" alt="horizontal_walker" width="48">](https://richelbilderbeek.github.io/punl/sprites/horizontal_walker.svg) |
//! | 6 | [Downward floater](https://richelbilderbeek.github.io/punl/sprites/downward_floater.svg), [Downward bouncer](https://richelbilderbeek.github.io/punl/sprites/downward_bouncer.svg), [Mil Dwili](https://richelbilderbeek.github.io/punl/sprites/mil_dwili.svg) | [<img src="https://richelbilderbeek.github.io/punl/sprites/downward_floater.svg" alt="downward_floater" width="48">](https://richelbilderbeek.github.io/punl/sprites/downward_floater.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/downward_bouncer.svg" alt="downward_bouncer" width="48">](https://richelbilderbeek.github.io/punl/sprites/downward_bouncer.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/mil_dwili.svg" alt="mil_dwili" width="48">](https://richelbilderbeek.github.io/punl/sprites/mil_dwili.svg) |
//! | 7 | [Upwards walker](https://richelbilderbeek.github.io/punl/sprites/upwards_walker.svg), [Upwards floater](https://richelbilderbeek.github.io/punl/sprites/upwards_floater.svg) | [<img src="https://richelbilderbeek.github.io/punl/sprites/upwards_walker.svg" alt="upwards_walker" width="48">](https://richelbilderbeek.github.io/punl/sprites/upwards_walker.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/upwards_floater.svg" alt="upwards_floater" width="48">](https://richelbilderbeek.github.io/punl/sprites/upwards_floater.svg) |
//! | 8 | [Upwards bouncer](https://richelbilderbeek.github.io/punl/sprites/upwards_bouncer.svg), [Aggressive walker](https://richelbilderbeek.github.io/punl/sprites/aggressive_walker.svg) | [<img src="https://richelbilderbeek.github.io/punl/sprites/upwards_bouncer.svg" alt="upwards_bouncer" width="48">](https://richelbilderbeek.github.io/punl/sprites/upwards_bouncer.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/aggressive_walker.svg" alt="aggressive_walker" width="48">](https://richelbilderbeek.github.io/punl/sprites/aggressive_walker.svg) |
//! | 9 | [Aggressive floater](https://richelbilderbeek.github.io/punl/sprites/aggressive_floater.svg), [Aggressive bouncer](https://richelbilderbeek.github.io/punl/sprites/aggressive_bouncer.svg) | [<img src="https://richelbilderbeek.github.io/punl/sprites/aggressive_floater.svg" alt="aggressive_floater" width="48">](https://richelbilderbeek.github.io/punl/sprites/aggressive_floater.svg) [<img src="https://richelbilderbeek.github.io/punl/sprites/aggressive_bouncer.svg" alt="aggressive_bouncer" width="48">](https://richelbilderbeek.github.io/punl/sprites/aggressive_bouncer.svg) |

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::bouncing::BouncerKind;
use crate::floating::FloaterKind;
use crate::game::{
    ACTIVATION_DISTANCE, CurrentLevel, Hurt, MAX_DELTA_SECONDS, Player, StompSound, play_sound,
};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{BOUNCE_SPEED, Body, Contact, contact, step, tile_center};
use crate::walkers::WalkerKind;
use bevy::prelude::*;

/// The kinds of walking enemies
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    /// A walking enemy, of a type
    Walker(WalkerKind),
    /// A floating enemy, of a type
    Floater(FloaterKind),
    /// A bouncing enemy, of a type
    Bouncer(BouncerKind),
    BalatSrar,
    /// A snake that lurks in a pit on Dahl Radam
    BesSallur,
    /// A giant carnivorous plant that floats in a water pit
    MilDwili,
    /// A small creature that burrows through the ground
    TahtiNeml,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 19] = [
        EnemyKind::Walker(WalkerKind::Harmless),
        EnemyKind::Walker(WalkerKind::Forward),
        EnemyKind::Walker(WalkerKind::Horizontal),
        EnemyKind::Walker(WalkerKind::Upwards),
        EnemyKind::Walker(WalkerKind::Aggressive),
        EnemyKind::Floater(FloaterKind::Harmless),
        EnemyKind::Floater(FloaterKind::Forward),
        EnemyKind::Floater(FloaterKind::Downward),
        EnemyKind::Floater(FloaterKind::Upwards),
        EnemyKind::Floater(FloaterKind::Aggressive),
        EnemyKind::Bouncer(BouncerKind::Harmless),
        EnemyKind::Bouncer(BouncerKind::Forward),
        EnemyKind::Bouncer(BouncerKind::Downward),
        EnemyKind::Bouncer(BouncerKind::Upwards),
        EnemyKind::Bouncer(BouncerKind::Aggressive),
        EnemyKind::BalatSrar,
        EnemyKind::BesSallur,
        EnemyKind::MilDwili,
        EnemyKind::TahtiNeml,
    ];

    /// The tile that marks where an enemy of this kind starts
    #[must_use]
    pub fn tile(self) -> Tile {
        match self {
            EnemyKind::Walker(kind) => kind.tile(),
            EnemyKind::Floater(kind) => kind.tile(),
            EnemyKind::Bouncer(kind) => kind.tile(),
            EnemyKind::BalatSrar => Tile::BalatSrar,
            EnemyKind::BesSallur => Tile::BesSallur,
            EnemyKind::MilDwili => Tile::MilDwili,
            EnemyKind::TahtiNeml => Tile::TahtiNeml,
        }
    }

    /// The name of the enemy, as in the name of its image
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Walker(kind) => kind.name(),
            EnemyKind::Floater(kind) => kind.name(),
            EnemyKind::Bouncer(kind) => kind.name(),
            EnemyKind::BalatSrar => "balat_srar",
            EnemyKind::BesSallur => "bes_sallur",
            EnemyKind::MilDwili => "mil_dwili",
            EnemyKind::TahtiNeml => "tahti_neml",
        }
    }

    /// Can this kind of enemy be jumped on?
    #[must_use]
    pub fn can_be_jumped_on(self) -> bool {
        !matches!(self, EnemyKind::BesSallur | EnemyKind::MilDwili)
    }
}

/// What a walking enemy does
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyState {
    Walking,
    /// A `bes_sallur` that bursts up out of the ground, to trap the player
    Striking,
}

/// The walking speed of these enemies, in pixels per second
pub const ENEMY_SPEED: f32 = 30.0;
/// How long a floating enemy sinks, then darts, in seconds
pub const FLOATING_SINK_SECONDS: f32 = 1.0;
pub const FLOATING_DART_SECONDS: f32 = 0.5;
/// The speed of a sinking floating enemy, and of a darting floating enemy, in pixels per second
pub const FLOATING_SINK: Vec2 = Vec2::new(0.0, -30.0);
pub const FLOATING_DART: Vec2 = Vec2::new(60.0, 90.0);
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
    HarmlessWalker,
    ForwardWalker,
    HorizontalWalker,
    UpwardsWalker,
    AggressiveWalker,
}

impl MovingSprite {
    pub const ALL: [MovingSprite; 5] = [
        MovingSprite::HarmlessWalker,
        MovingSprite::ForwardWalker,
        MovingSprite::HorizontalWalker,
        MovingSprite::UpwardsWalker,
        MovingSprite::AggressiveWalker,
    ];

    /// The image with a moving outline of a walker enemy
    #[must_use]
    pub fn walker(kind: WalkerKind) -> MovingSprite {
        match kind {
            WalkerKind::Harmless => MovingSprite::HarmlessWalker,
            WalkerKind::Forward => MovingSprite::ForwardWalker,
            WalkerKind::Horizontal => MovingSprite::HorizontalWalker,
            WalkerKind::Upwards => MovingSprite::UpwardsWalker,
            WalkerKind::Aggressive => MovingSprite::AggressiveWalker,
        }
    }

    /// The image of the enemy in the 2D view, which also shows its insides
    #[must_use]
    pub fn svg_2d(self) -> &'static str {
        match self {
            MovingSprite::HarmlessWalker => {
                include_str!("../assets/sprites_2d/harmless_walker.svg")
            }
            MovingSprite::ForwardWalker => include_str!("../assets/sprites_2d/forward_walker.svg"),
            MovingSprite::HorizontalWalker => {
                include_str!("../assets/sprites_2d/horizontal_walker.svg")
            }
            MovingSprite::UpwardsWalker => include_str!("../assets/sprites_2d/upwards_walker.svg"),
            MovingSprite::AggressiveWalker => {
                include_str!("../assets/sprites_2d/aggressive_walker.svg")
            }
        }
    }

    /// The SVG image, with the dashes of its moving outline
    #[must_use]
    pub fn svg(self) -> &'static str {
        match self {
            MovingSprite::HarmlessWalker => include_str!("../assets/sprites/harmless_walker.svg"),
            MovingSprite::ForwardWalker => include_str!("../assets/sprites/forward_walker.svg"),
            MovingSprite::HorizontalWalker => {
                include_str!("../assets/sprites/horizontal_walker.svg")
            }
            MovingSprite::UpwardsWalker => include_str!("../assets/sprites/upwards_walker.svg"),
            MovingSprite::AggressiveWalker => {
                include_str!("../assets/sprites/aggressive_walker.svg")
            }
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

/// The frame of a moving outline, after it moved over a distance, if the frames are loaded
fn moving_outline_frame(
    assets: &GameAssets,
    sprite: MovingSprite,
    distance: f32,
    colour_blind: bool,
) -> Option<Handle<Image>> {
    let index = sprite as usize + usize::from(colour_blind) * MovingSprite::ALL.len();
    assets
        .moving_outline_frames
        .get(index)?
        .get(crate::assets::track_frame(distance))
        .cloned()
}

/// The outlines of the enemies that walk move along as they walk
fn move_outlines(
    assets: Res<GameAssets>,
    mut walk_enemies: Query<
        (
            &Body,
            &crate::game::WalkEnemy,
            &mut Sprite,
            &mut MovingOutline,
        ),
        Without<Enemy>,
    >,
    colour_blind: Option<Res<crate::colour_blind::ColourBlind>>,
) {
    let colour_blind = colour_blind.is_some_and(|colour_blind| colour_blind.0);
    for (body, walker, mut sprite, mut outline) in &mut walk_enemies {
        outline.move_to(body.position.x);
        let moving = MovingSprite::walker(walker.kind);
        if let Some(frame) = moving_outline_frame(&assets, moving, outline.distance, colour_blind) {
            sprite.image = frame;
        }
        // A walker enemy faces where it walks to, so that its front is in front
        sprite.flip_x = walker.direction > 0.0;
    }
}

/// The image of an enemy in a state
fn image(assets: &GameAssets, enemy: &Enemy) -> Handle<Image> {
    match (enemy.kind, enemy.state) {
        (EnemyKind::Walker(kind), _) => assets.walkers[kind as usize].clone(),
        (EnemyKind::Floater(kind), _) => assets.floaters[kind as usize].clone(),
        (EnemyKind::Bouncer(kind), _) => assets.bouncers[kind as usize].clone(),
        (EnemyKind::BalatSrar, _) => assets.balat_srar.clone(),
        (EnemyKind::BesSallur, _) => assets.bes_sallur.clone(),
        (EnemyKind::MilDwili, EnemyState::Walking) => assets.mil_dwili.clone(),
        (EnemyKind::MilDwili, EnemyState::Striking) => assets.mil_dwili_striking.clone(),
        (EnemyKind::TahtiNeml, _) => assets.tahti_neml.clone(),
    }
}

/// The size of an enemy: one block, apart from the `bes_sallur`,
/// which has a head of one block and a body of five blocks, and the `balat_srar`, two blocks wide
#[must_use]
pub fn size(enemy: &Enemy) -> Vec2 {
    enemy.kind.size()
}

impl EnemyKind {
    /// The size of an enemy of this kind, see `size`
    #[must_use]
    pub fn size(self) -> Vec2 {
        match self {
            EnemyKind::BesSallur => Vec2::new(BES_SALLUR_LENGTH, TILE_SIZE),
            EnemyKind::BalatSrar => Vec2::new(2.0 * TILE_SIZE, TILE_SIZE),
            EnemyKind::MilDwili => Vec2::new(2.0 * TILE_SIZE, 3.0 * TILE_SIZE),
            EnemyKind::TahtiNeml => Vec2::splat(crate::tahti_neml::TAHTI_NEML_SIZE),
            // Half a circle: as wide as a tile, half as high
            EnemyKind::Walker(_) => Vec2::new(TILE_SIZE, TILE_SIZE / 2.0),
            _ => Vec2::splat(TILE_SIZE),
        }
    }
}

/// The length of a `bes_sallur`, in pixels
pub const BES_SALLUR_LENGTH: f32 = 6.0 * TILE_SIZE;
/// How far a `bes_sallur` bursts up, from under the ground onto the ground, in pixels,
/// and how fast it moves, in pixels per second, when bursting up and when sliding back
pub const BES_SALLUR_STRIKE: f32 = 2.0 * TILE_SIZE;
pub const BES_SALLUR_STRIKE_SPEED: f32 = 240.0;
pub const BES_SALLUR_BACK_SPEED: f32 = 32.0;
/// How long a `bes_sallur` waits before it bursts up, and how long it stays up, in seconds
pub const BES_SALLUR_WAIT_SECONDS: f32 = 0.3;
pub const BES_SALLUR_UP_SECONDS: f32 = 3.0;

/// The enemies of a level, with where they start
#[must_use]
pub fn enemies_in(level: &Level) -> Vec<(EnemyKind, Vec2)> {
    EnemyKind::ALL
        .iter()
        .flat_map(|&kind| {
            level
                .find(kind.tile())
                .into_iter()
                .map(move |(column, row)| {
                    // A bes_sallur stands upright in its pit, with its head at its tile.
                    // A balat_srar lies on its tile and the one at its right
                    let offset = match kind {
                        EnemyKind::BesSallur => {
                            Vec2::new((BES_SALLUR_LENGTH - TILE_SIZE) / 2.0, 0.0)
                        }
                        EnemyKind::BalatSrar => Vec2::new(TILE_SIZE / 2.0, 0.0),
                        // A Mil Dwili floats with its top half a block above the water at its
                        // tile, so that it can be seen from land: two blocks wide and three
                        // blocks high
                        EnemyKind::MilDwili => Vec2::new(TILE_SIZE / 2.0, -TILE_SIZE / 2.0),
                        // A walker is on the bottom of its tile
                        EnemyKind::Walker(_) => Vec2::new(0.0, -TILE_SIZE / 4.0),
                        _ => Vec2::ZERO,
                    };
                    (kind, tile_center(level, column, row) + offset)
                })
        })
        .collect()
}

/// The names of the types of enemies that each level introduces, two or more per level
pub const INTRODUCED_ENEMIES: [&[&str]; 9] = [
    &["harmless_walker", "plant_enemy"],
    &["harmless_floater", "forward_walker"],
    &["harmless_bouncer", "forward_floater", "tahti_neml"],
    &["bes_sallur", "forward_bouncer"],
    &["balat_srar", "horizontal_walker"],
    &["downward_floater", "downward_bouncer", "mil_dwili"],
    &["upwards_walker", "upwards_floater"],
    &["upwards_bouncer", "aggressive_walker"],
    &["aggressive_floater", "aggressive_bouncer"],
];

/// The names of the new types of enemy that a level introduces
#[must_use]
pub fn introduced_enemies(level: usize) -> &'static [&'static str] {
    level
        .checked_sub(1)
        .and_then(|index| INTRODUCED_ENEMIES.get(index))
        .copied()
        .unwrap_or(&[])
}

/// Spawn an enemy
pub fn spawn_enemy(
    commands: &mut Commands,
    assets: &GameAssets,
    kind: EnemyKind,
    position: Vec2,
) -> Entity {
    let mut enemy = Enemy::new(kind);
    // A walker has its own behavior: it walks, lies down and stabs with its spikes
    if let EnemyKind::Walker(walker) = kind {
        return commands
            .spawn((
                DespawnOnExit(AppState::Playing),
                crate::game::WalkEnemy {
                    direction: -1.0,
                    kind: walker,
                },
                MovingOutline::default(),
                Body::new(position, size(&enemy)),
                Sprite {
                    custom_size: Some(size(&enemy)),
                    image: image(assets, &enemy),
                    ..default()
                },
                Transform::from_translation(position.extend(1.0)),
            ))
            .id();
    }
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
                open_gravel,
                enemy_contacts,
                move_outlines,
                face_floaters,
                mil_dwilis_strike,
            )
                .chain()
                .after(crate::game::move_player)
                .run_if(crate::game::in_a_scene)
                .run_if(resource_exists::<CurrentLevel>)
                .run_if(not(resource_exists::<crate::houses::InHouse>))
                .run_if(not(resource_exists::<crate::game::Death>))
                .run_if(not(resource_exists::<crate::game::LevelCleared>)),
        );
    }
}

/// A floating or bouncing enemy faces where its front is, at the side of the player.
/// Its image faces to the left
fn face_floaters(mut floaters: Query<(&Enemy, &mut Sprite)>) {
    for (enemy, mut sprite) in &mut floaters {
        if matches!(enemy.kind, EnemyKind::Floater(_) | EnemyKind::Bouncer(_)) {
            sprite.flip_x = enemy.direction > 0.0;
        }
    }
}

/// Enemies near the player move
fn move_enemies(
    time: Res<Time>,
    level: Res<CurrentLevel>,
    players: Query<&Body, With<Player>>,
    mut enemies: Query<(&mut Body, &mut Enemy), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for player in &players {
        for (mut body, mut enemy) in &mut enemies {
            if (body.position.x - player.position.x).abs() >= ACTIVATION_DISTANCE {
                continue;
            }
            move_flying(&mut enemy, &mut body, player, &level.0, delta_seconds);
        }
    }
}

/// The loose gravel above the pit of a `bes_sallur`, while it is open: the blocks that were there
#[derive(Component, Debug, Clone, PartialEq)]
pub struct OpenGravel(pub Vec<(usize, usize, Tile)>);

/// The blocks of loose gravel above the pit of a `bes_sallur`: its columns and row in the level
fn gravel_above(level: &Level, enemy: &Enemy) -> Vec<(usize, usize)> {
    let first = ((enemy.start.x - BES_SALLUR_LENGTH / 2.0) / TILE_SIZE).round() as usize;
    let pit_row = level.height() - 1 - (enemy.start.y / TILE_SIZE).floor() as usize;
    let count = (BES_SALLUR_LENGTH / TILE_SIZE).round() as usize;
    (first..first + count)
        .map(|column| (column, pit_row - 1))
        .collect()
}

/// A `bes_sallur` does not pass through ground blocks: the loose gravel above its pit opens
/// before it rises, and closes when it is back under the ground, unless the player is in the way
fn open_gravel(
    mut commands: Commands,
    mut level: ResMut<CurrentLevel>,
    players: Query<&Body, With<Player>>,
    snakes: Query<(Entity, &Enemy, Option<&OpenGravel>)>,
    mut tiles: Query<(&crate::assets::TileCell, &mut Sprite, &mut Visibility)>,
) {
    let mut changed = false;
    for (entity, enemy, open) in &snakes {
        if enemy.kind != EnemyKind::BesSallur {
            continue;
        }
        let up =
            enemy.state == EnemyState::Striking && enemy.jump_seconds >= BES_SALLUR_WAIT_SECONDS;
        match open {
            None if up => {
                let gravel: Vec<(usize, usize, Tile)> = gravel_above(&level.0, enemy)
                    .into_iter()
                    .map(|(column, row)| (column, row, level.0.tile(column as i32, row as i32)))
                    .collect();
                for &(column, row, _) in &gravel {
                    level.0.set_tile(column, row, Tile::Empty);
                }
                commands.entity(entity).try_insert(OpenGravel(gravel));
                changed = true;
            }
            Some(gravel) if enemy.state == EnemyState::Walking => {
                let in_the_way = players.iter().any(|player| {
                    gravel.0.iter().any(|&(column, row, _)| {
                        let center = crate::physics::tile_center(&level.0, column, row);
                        player.overlaps(&Body::new(center, Vec2::splat(TILE_SIZE)))
                    })
                });
                if !in_the_way {
                    for &(column, row, tile) in &gravel.0 {
                        level.0.set_tile(column, row, tile);
                    }
                    commands.entity(entity).remove::<OpenGravel>();
                    changed = true;
                }
            }
            _ => {}
        }
    }
    if changed {
        crate::assets::refresh_tiles(&level.0, &mut tiles);
    }
}

/// Move a floating enemy, that does not go through the level, a bouncing enemy, that jumps,
/// or a `balat_srar`, that bobs in the water
fn move_flying(enemy: &mut Enemy, body: &mut Body, player: &Body, level: &Level, seconds: f32) {
    let towards_player = if player.position.x >= body.position.x {
        1.0
    } else {
        -1.0
    };
    enemy.seconds += seconds;
    if let EnemyKind::Floater(_) = enemy.kind {
        // Its front is at the side of the player
        enemy.direction = towards_player;
        if enemy.seconds >= FLOATING_SINK_SECONDS + FLOATING_DART_SECONDS {
            enemy.seconds = 0.0;
        }
        body.velocity = if enemy.seconds < FLOATING_SINK_SECONDS {
            FLOATING_SINK
        } else {
            Vec2::new(towards_player * FLOATING_DART.x, FLOATING_DART.y)
        };
        // A floating enemy does not go through the level, nor through the invisible wall at its left
        let before = body.position.y;
        step(body, level, seconds);
        body.position.x = body.position.x.max(body.size.x / 2.0);
        // It always has at least 1 empty block under it
        let mut below = *body;
        below.position.y -= TILE_SIZE;
        if body.position.y < before && crate::physics::touches_solid(level, &below) {
            body.position.y = before;
            body.velocity.y = 0.0;
        }
    } else if let EnemyKind::Bouncer(_) = enemy.kind {
        // Its front is at the side of the player
        enemy.direction = towards_player;
        // It waits on the ground, then jumps up 3 blocks high
        body.velocity.x = 0.0;
        let result = step(body, level, seconds);
        if result.on_ground {
            if enemy.seconds >= crate::bouncing::BOUNCER_WAIT_SECONDS {
                enemy.seconds = 0.0;
                body.velocity.y = crate::bouncing::bouncer_jump_speed();
            }
        } else {
            enemy.seconds = 0.0;
        }
    } else if enemy.kind == EnemyKind::BesSallur {
        move_bes_sallur(enemy, body, player, seconds);
    } else if enemy.kind == EnemyKind::TahtiNeml {
        crate::tahti_neml::move_tahti_neml(enemy, body, player, seconds);
    }
    // A balat_srar lies still on the bottom of the water
}

/// A `bes_sallur` hides under the ground. When the player walks over it, it bursts up,
/// onto the ground, to trap the player between its head and its tail.
/// After a while, it slides back under the ground
fn move_bes_sallur(enemy: &mut Enemy, body: &mut Body, player: &Body, seconds: f32) {
    let surface = enemy.start.y + 1.5 * TILE_SIZE;
    let on_it = (player.position.x - enemy.start.x).abs() <= BES_SALLUR_LENGTH / 2.0
        && player.position.y - player.size.y / 2.0 <= surface + 4.0;
    if enemy.state == EnemyState::Walking {
        if on_it {
            enemy.state = EnemyState::Striking;
            enemy.jump_seconds = 0.0;
        }
        return;
    }
    enemy.jump_seconds += seconds;
    let (target, speed) = if enemy.jump_seconds < BES_SALLUR_WAIT_SECONDS {
        (enemy.start.y, 0.0)
    } else if enemy.jump_seconds < BES_SALLUR_WAIT_SECONDS + BES_SALLUR_UP_SECONDS {
        (enemy.start.y + BES_SALLUR_STRIKE, BES_SALLUR_STRIKE_SPEED)
    } else {
        (enemy.start.y, BES_SALLUR_BACK_SPEED)
    };
    let step = speed * seconds;
    body.position.y += (target - body.position.y).clamp(-step, step);
    // Back under the ground, it hides again
    if speed == BES_SALLUR_BACK_SPEED && (body.position.y - enemy.start.y).abs() < f32::EPSILON {
        body.position.y = enemy.start.y;
        enemy.state = EnemyState::Walking;
    }
}

/// How far the arms of a Mil Dwili reach under it, in pixels: to the bottom of its pit
pub const MIL_DWILI_REACH: f32 = 2.0 * TILE_SIZE;

/// When a player is under a Mil Dwili, it extends its arms and kills the player at once,
/// even when the player has thick skin
fn mil_dwilis_strike(
    mut commands: Commands,
    assets: Res<GameAssets>,
    developer_invincible: Option<Res<crate::developer::DeveloperInvincible>>,
    players: Query<&Body, With<Player>>,
    mut enemies: Query<(Entity, &mut Enemy, &Body, &mut Sprite), Without<Player>>,
) {
    for (entity, mut enemy, body, mut sprite) in &mut enemies {
        if enemy.kind != EnemyKind::MilDwili {
            continue;
        }
        let bottom = body.position.y - body.size.y / 2.0;
        let under = players.iter().any(|player| {
            (player.position.x - body.position.x).abs() < f32::midpoint(body.size.x, player.size.x)
                && player.position.y + player.size.y / 2.0 <= bottom + 1.0
                && player.position.y - player.size.y / 2.0 >= bottom - MIL_DWILI_REACH - 1.0
        });
        if under {
            enemy.state = EnemyState::Striking;
            // In developer mode, F8 makes the player invincible
            if !developer_invincible
                .as_ref()
                .is_some_and(|invincible| invincible.0)
            {
                commands.insert_resource(crate::game::Death::new());
            }
            // With its arms extended, it is two blocks longer, at its bottom
            sprite.image = image(&assets, &enemy);
            let height = body.size.y + MIL_DWILI_REACH;
            sprite.custom_size = Some(Vec2::new(body.size.x, height));
            commands
                .entity(entity)
                .try_insert(bevy::sprite::Anchor(Vec2::new(
                    0.0,
                    0.5 - body.size.y / 2.0 / height,
                )));
        }
    }
}

/// Is the player standing on the top of an enemy, or falling onto it?
fn stands_on(player: &Body, enemy: &Body) -> bool {
    let top = enemy.position.y + enemy.size.y / 2.0;
    let bottom = player.position.y - player.size.y / 2.0;
    (player.position.x - enemy.position.x).abs() < f32::midpoint(enemy.size.x, player.size.x)
        && bottom <= top + 1.0
        && bottom >= top - 4.0
        && player.velocity.y <= 0.0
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
    mut spikes: Query<&mut crate::spikes::Spike>,
    mut players: Query<(Entity, &mut Body), With<Player>>,
    enemies: Query<(Entity, &Body, &Enemy), Without<Player>>,
) {
    for (player_entity, mut player) in &mut players {
        for (entity, body, enemy) in &enemies {
            // A Tahti Neml poisons the player, see `crate::tahti_neml`
            if enemy.kind == EnemyKind::TahtiNeml {
                continue;
            }
            // The player bounces on the top of a Mil Dwili, which sticks out of the water
            if enemy.kind == EnemyKind::MilDwili && stands_on(&player, body) {
                bounce(&mut player, body);
                continue;
            }
            let touch = if let EnemyKind::Floater(kind) = enemy.kind {
                crate::floating::floater_contact(kind, &player, body, enemy.direction > 0.0)
            } else if let EnemyKind::Bouncer(kind) = enemy.kind {
                crate::bouncing::bouncer_contact(kind, &player, body, enemy.direction > 0.0)
            } else if enemy.kind == EnemyKind::BesSallur {
                contact(&player, body)
            } else {
                // A balat_srar does not hurt: it gives energy, see `crate::balat_srar`.
                // A Mil Dwili only kills a player under it, see `mil_dwilis_strike`
                Contact::None
            };
            if touch == Contact::None {
                if enemy.kind == EnemyKind::BalatSrar && player.overlaps(body) {
                    commands
                        .entity(player_entity)
                        .try_insert(crate::balat_srar::TouchesBalatSrar(entity));
                }
                // The player bounces off the enemy
                for part in enemy.parts(body) {
                    crate::physics::bounce_off(&mut player, &part);
                }
                continue;
            }
            if touch == Contact::Stomp && enemy.kind.can_be_jumped_on() {
                commands.entity(entity).try_despawn();
                bounce(&mut player, body);
                play_sound(&mut commands, StompSound, &assets.stomp_sound);
            } else {
                commands.entity(player_entity).try_insert(Hurt);
                // A floating or bouncing enemy stabbed the player with a spike
                if matches!(enemy.kind, EnemyKind::Floater(_) | EnemyKind::Bouncer(_)) {
                    crate::spikes::spawn_spike(&mut commands, &mut spikes, entity, body, &player);
                }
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
            Vec2::new(body.position.x - (TILE_SIZE - 2.0), 3.0 * TILE_SIZE),
            Vec2::ZERO,
        );
        // Touching the enemy, being hurt and dying take a few updates
        for _ in 0..3 {
            app.update();
        }
    }

    /// Tests R12.3: The outline of an enemy that walks (not one that flies, floats or swims)
    #[test]
    fn walking_enemies_have_a_moving_outline() {
        // Enemies that fly, float or swim do not have a moving outline
        for kind in EnemyKind::ALL {
            let mut app = play_with(kind);
            app.update();
            let walks = usize::from(matches!(kind, EnemyKind::Walker(_)));
            assert_eq!(count::<MovingOutline>(&mut app), walks, "{kind:?}");
        }
    }

    #[test]
    fn walking_into_an_enemy_hurts_the_player() {
        let mut app = play_with(EnemyKind::Floater(FloaterKind::Aggressive));
        walk_into_enemy(&mut app);
        assert!(died(&app));
    }

    /// Tests R12.15: There are 5 types of floating enemies. A floating enemy floats through the air,
    /// as a squid swims: it sinks slowly, then darts up towards the player.
    /// Its front is at the side of the player
    #[test]
    fn a_floating_enemy_sinks_and_darts_towards_the_player() {
        assert_eq!(FloaterKind::ALL.len(), 5);
        // A floating enemy high in the air, with a spike at its top
        let mut level = flat_level();
        level.set_tile(6, 8, Tile::UpwardsFloater);
        let mut app = test_app();
        let path = temp_level_path("floating_enemy");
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
        // Its front is at the side of the player, at its left
        assert!(enemy(&mut app).0.direction < 0.0);
        let flipped = app
            .world_mut()
            .query_filtered::<&Sprite, With<Enemy>>()
            .single(app.world())
            .unwrap()
            .flip_x;
        assert!(!flipped);
        // After darting, it sinks again
        for _ in 0..30 {
            app.update();
        }
        assert!(enemy(&mut app).1.velocity.y < 0.0);
        jump_on_enemy(&mut app);
        assert!(died(&app));
    }

    /// Tests R12.14: A Balat Srar is an animal in a shell that lives at the bottom of the sea, as
    /// in the book: it lies still on the bottom of the water of a lower area
    /// Tests R12.14.4: As in the book, a Balat Srar looks like a long leaf, lying down: two blocks
    /// wide and one block high
    /// Tests R12.14.5: A Balat Srar is a neutral mob: when the player touches it, nothing happens
    /// Tests R12.14.6: As with nearly everything in a 2D world, the sprites of the player and a
    /// Balat Srar never overlap
    #[test]
    fn a_balat_srar_lies_still_and_does_not_hurt() {
        let mut app = play_with(EnemyKind::BalatSrar);
        let (_, start) = enemy(&mut app);
        assert_eq!(start.size, Vec2::new(2.0 * TILE_SIZE, TILE_SIZE));
        for _ in 0..100 {
            app.update();
        }
        assert_eq!(enemy(&mut app).1.position, start.position);
        let svg = std::fs::read_to_string("assets/sprites/balat_srar.svg").unwrap();
        assert!(svg.contains(r#"width="32" height="16""#));
        // Walking into it from the side, and jumping on it: the player is not hurt, and no overlap
        for (offset, velocity) in [
            (
                Vec2::new(
                    -1.5 * TILE_SIZE + 2.0,
                    crate::game::PLAYER_SIZE.y / 2.0 - TILE_SIZE / 2.0,
                ),
                Vec2::ZERO,
            ),
            (
                Vec2::new(
                    0.0,
                    f32::midpoint(TILE_SIZE, crate::game::PLAYER_SIZE.y) - 2.0,
                ),
                Vec2::new(0.0, -100.0),
            ),
        ] {
            let mut app = play_with(EnemyKind::BalatSrar);
            let (_, body) = enemy(&mut app);
            set_player(&mut app, body.position + offset, velocity);
            app.update();
            app.update();
            assert!(!died(&app));
            assert_eq!(count::<Enemy>(&mut app), 1);
            let player = *app
                .world_mut()
                .query_filtered::<&Body, With<Player>>()
                .single(app.world())
                .unwrap();
            assert!(!player.overlaps(&enemy(&mut app).1), "{offset}");
        }
    }

    /// Tests R12.14.1: a `balat_srar` is completely submerged in water: it lies on the bottom of
    /// a lower area with water, which is three blocks deep
    #[test]
    fn a_balat_srar_is_completely_submerged_in_water() {
        let mut count = 0;
        for number in 1..=crate::level::LEVEL_COUNT {
            let level = Level::load(crate::level::level_path(number)).unwrap();
            for (column, row) in level.find(Tile::BalatSrar) {
                let (column, row) = (column as i32, row as i32);
                // Two blocks wide: two blocks of water above it, and the bottom under it
                for column in [column, column + 1] {
                    assert!(!level.tile(column, row).is_solid(), "level {number}");
                    assert_eq!(level.tile(column, row - 1), Tile::Water, "level {number}");
                    assert_eq!(level.tile(column, row - 2), Tile::Water, "level {number}");
                    assert!(level.tile(column, row + 1).is_solid(), "level {number}");
                }
                count += 1;
            }
        }
        assert!(count > 0);
    }

    /// A flat level, with the top of the ground at row 6, and a water pit of 6 blocks wide
    /// and 5 blocks deep, from column 20, with a Mil Dwili floating at its top, in its middle
    fn play_with_a_mil_dwili() -> App {
        let mut level = Level::new(40, 13);
        for column in 0..40 {
            for row in 6..13 {
                level.set_tile(column, row, Tile::Ground);
            }
        }
        level.set_tile(2, 5, Tile::PlayerStart);
        for column in 20..26 {
            for row in 6..11 {
                level.set_tile(column, row, Tile::Water);
            }
        }
        level.set_tile(22, 6, Tile::MilDwili);
        let mut app = test_app();
        let path = temp_level_path("mil_dwili");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    /// Tests R12.21: A Mil Dwili is an enemy that floats in the many water pits of Arde.
    /// It is 2 blocks wide and 3 blocks high
    #[test]
    fn a_mil_dwili_floats_in_a_water_pit() {
        let mut app = play_with_a_mil_dwili();
        let (enemy, body) = enemy(&mut app);
        assert_eq!(enemy.kind, EnemyKind::MilDwili);
        assert_eq!(body.size, Vec2::new(2.0 * TILE_SIZE, 3.0 * TILE_SIZE));
        // It floats: it stays where it is
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(self::enemy(&mut app).1.position, body.position);
        // Its top is near the surface of the water, which is at the top of the pit:
        // row 6, which is 7 blocks from the bottom of the level of 13 blocks high
        let top = body.position.y + body.size.y / 2.0;
        assert!((top - 7.0 * TILE_SIZE).abs() <= TILE_SIZE, "{top}");
        assert!(EnemyKind::ALL.contains(&EnemyKind::MilDwili));
    }

    /// Tests R12.21.1: The water pits in which a Mil Dwili floats are 6 blocks wide and 5 blocks high.
    /// Level 6 introduces the Mil Dwili
    #[test]
    fn a_mil_dwili_floats_in_a_water_pit_of_6_by_5_blocks() {
        let mut count = 0;
        for number in 1..=crate::level::LEVEL_COUNT {
            let level = Level::load(crate::level::level_path(number)).unwrap();
            for (column, row) in level.find(Tile::MilDwili) {
                assert!(number >= 6, "level {number}");
                let (column, row) = (column as i32, row as i32);
                // The pit: two blocks at the left of the Mil Dwili, two under it, two at its right
                for x in column - 2..column + 4 {
                    for y in row..row + 5 {
                        let tile = level.tile(x, y);
                        assert!(
                            tile == Tile::Water || (x, y) == (column, row),
                            "level {number}: {tile:?} at {x}, {y}"
                        );
                    }
                    // Ground under it
                    assert!(level.tile(x, row + 5).is_solid(), "level {number}");
                }
                // Ground at both sides
                for y in row..row + 5 {
                    assert!(level.tile(column - 3, y).is_solid(), "level {number}");
                    assert!(level.tile(column + 4, y).is_solid(), "level {number}");
                }
                count += 1;
            }
        }
        assert!(count > 0);
        assert!(introduced_enemies(6).contains(&"mil_dwili"));
    }

    /// Tests R12.21.3: The Mil Dwili must be visible by the player from land in the Ardean View.
    /// This means that it must be a bit higher than the water level
    #[test]
    fn the_ardean_view_sees_a_mil_dwili_from_land() {
        let mut app = play_with_a_mil_dwili();
        let (_, body) = enemy(&mut app);
        // Its top sticks out of the water, which is at the top of the pit:
        // row 6, which is 7 blocks from the bottom of the level of 13 blocks high
        let top = body.position.y + body.size.y / 2.0;
        let surface = 7.0 * TILE_SIZE;
        assert!(top > surface && top <= surface + TILE_SIZE, "{top}");
        // A player on land, next to the pit, sees it
        let level = app
            .world()
            .resource::<crate::game::CurrentLevel>()
            .0
            .clone();
        let player = Vec2::new(18.5 * TILE_SIZE, surface + crate::game::PLAYER_SIZE.y / 2.0);
        let thing = [(
            body.position,
            crate::ardean_view::Thing::Enemy(EnemyKind::MilDwili),
        )];
        let distance = crate::ardean_view::SIGHT_DISTANCE;
        assert_ne!(
            crate::ardean_view::view_colors(&level, &thing, player, distance),
            crate::ardean_view::view_colors(&level, &[], player, distance)
        );
    }

    /// Tests R12.21.4: The player can bounce on the upper part of the Mil Dwili
    #[test]
    fn the_player_bounces_on_a_mil_dwili_that_sticks_out_of_the_water() {
        let mut app = play_with_a_mil_dwili();
        let (_, body) = enemy(&mut app);
        let top = body.position.y + body.size.y / 2.0;
        // The player that lands on it bounces up
        set_player(
            &mut app,
            Vec2::new(
                body.position.x,
                top + crate::game::PLAYER_SIZE.y / 2.0 + 2.0,
            ),
            Vec2::new(0.0, -50.0),
        );
        let mut bounced = false;
        for _ in 0..10 {
            app.update();
            bounced |= player_body(&mut app).velocity.y >= BOUNCE_SPEED * 0.9;
        }
        assert!(bounced);
        assert!(!died(&app));
    }

    /// Tests R12.21.2: When the player is under a Mil Dwili, the Mil Dwili extends its arms and
    /// kills the player at once, even when the player has thick skin
    #[test]
    fn a_mil_dwili_kills_a_player_under_it() {
        let mut app = play_with_a_mil_dwili();
        let (_, body) = enemy(&mut app);
        // Next to it, nothing happens
        set_player(
            &mut app,
            body.position + Vec2::new(-3.0 * TILE_SIZE, 0.0),
            Vec2::ZERO,
        );
        app.update();
        assert!(!died(&app));
        // Under it, the player dies at once, also with thick skin
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .entity_mut(player)
            .insert(crate::game::ThickSkin);
        set_player(
            &mut app,
            body.position - Vec2::new(0.0, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        app.update();
        assert!(died(&app));
        // It has extended its arms
        assert_eq!(self::enemy(&mut app).0.state, EnemyState::Striking);
    }

    /// A flat level, with the top of the ground at row 13, and a `bes_sallur` flying 6 blocks
    /// above it, in row 7, from column 20 to 25
    fn play_with_a_bes_sallur() -> App {
        let mut level = Level::new(40, 16);
        for column in 0..40 {
            for row in 13..16 {
                level.set_tile(column, row, Tile::Ground);
            }
        }
        level.set_tile(2, 12, Tile::PlayerStart);
        level.set_tile(20, 7, Tile::BesSallur);
        let mut app = test_app();
        let path = temp_level_path("bes_sallur");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    /// The top of the ground of `play_with_a_bes_sallur`, in pixels
    const SURFACE: f32 = 3.0 * TILE_SIZE;

    /// Where a player stands on the ground, at an x coordinate
    fn on_the_ground(x: f32) -> Vec2 {
        Vec2::new(x, SURFACE + crate::game::PLAYER_SIZE.y / 2.0)
    }

    /// Tests R12.17.2: A Bes Sallur does not pass through ground blocks: it lands on top of the
    /// ground
    #[test]
    fn a_bes_sallur_never_passes_through_ground_blocks() {
        let mut app = play_with_a_bes_sallur();
        let mut landed = false;
        for _ in 0..600 {
            set_player(&mut app, on_the_ground(23.0 * TILE_SIZE), Vec2::ZERO);
            app.update();
            let (_, body) = enemy(&mut app);
            let level = &app.world().resource::<CurrentLevel>().0;
            // No part of it is ever in a solid block
            let inside = Body::new(body.position, body.size - Vec2::splat(1.0));
            for column in 0..level.width() as i32 {
                for row in 0..level.height() as i32 {
                    if level.tile(column, row).is_solid() {
                        let center =
                            crate::physics::tile_center(level, column as usize, row as usize);
                        let block = Body::new(center, Vec2::splat(TILE_SIZE));
                        assert!(!inside.overlaps(&block), "{column}, {row}");
                    }
                }
            }
            landed |= (body.position.y - (SURFACE + TILE_SIZE / 2.0)).abs() < 0.01;
        }
        assert!(landed);
    }

    /// Tests R12.17.1: As in the book, a Bes Sallur flies high above the ground. When a player
    /// is under it, between its head and its tail, it swoops down to trap the player: after 0.3
    /// seconds, it dives until it lies on top of the ground
    /// Tests R12.17.1.1: Touching a Bes Sallur hurts the player
    /// Tests R12.17.1.2: After 3 seconds on the ground, a Bes Sallur flies up again, back to its
    /// height
    #[test]
    fn a_bes_sallur_swoops_down_when_the_player_is_under_it() {
        let mut app = play_with_a_bes_sallur();
        let (_, flying) = enemy(&mut app);
        assert_eq!(flying.size, Vec2::new(6.0 * TILE_SIZE, TILE_SIZE));
        assert_eq!(flying.position.x, 23.0 * TILE_SIZE);
        // The player is under it, and walks away at once: it swoops down, onto the ground
        set_player(&mut app, on_the_ground(23.0 * TILE_SIZE), Vec2::ZERO);
        app.update();
        assert_eq!(enemy(&mut app).0.state, EnemyState::Striking);
        assert_eq!(enemy(&mut app).1.position.y, flying.position.y);
        set_player(&mut app, on_the_ground(8.0 * TILE_SIZE), Vec2::ZERO);
        for _ in 0..60 {
            app.update();
            set_player(&mut app, on_the_ground(8.0 * TILE_SIZE), Vec2::ZERO);
        }
        let (_, landed) = enemy(&mut app);
        assert!((landed.position.y - (SURFACE + TILE_SIZE / 2.0)).abs() < 0.01);
        assert!(!died(&app));
        // After 3 seconds, it flies up again, back to its height
        for _ in 0..400 {
            app.update();
            set_player(&mut app, on_the_ground(8.0 * TILE_SIZE), Vec2::ZERO);
        }
        let (snake, back) = enemy(&mut app);
        assert_eq!(snake.state, EnemyState::Walking);
        assert!((back.position.y - flying.position.y).abs() < 0.01);
        // A player that stays under it is trapped and hurt
        let mut app = play_with_a_bes_sallur();
        for _ in 0..60 {
            set_player(&mut app, on_the_ground(23.0 * TILE_SIZE), Vec2::ZERO);
            app.update();
        }
        assert!(died(&app));
    }

    /// Tests R12.17.4: A Bes Sallur flies 6 blocks above the ground. While flying, it glides
    /// towards the player, as in the book it searches the ground for prey
    #[test]
    fn a_flying_bes_sallur_glides_towards_the_player() {
        let mut app = play_with_a_bes_sallur();
        let (_, start) = enemy(&mut app);
        // 6 blocks above the ground: its bottom is 6 blocks above the surface
        assert_eq!(
            start.position.y - TILE_SIZE / 2.0,
            SURFACE + 6.0 * TILE_SIZE
        );
        for _ in 0..30 {
            set_player(&mut app, on_the_ground(12.0 * TILE_SIZE), Vec2::ZERO);
            app.update();
        }
        let (snake, glided) = enemy(&mut app);
        assert_eq!(snake.state, EnemyState::Walking);
        assert!(glided.position.x < start.position.x);
        assert_eq!(glided.position.y, start.position.y);
    }

    #[test]
    fn enemies_far_away_from_the_player_do_not_move() {
        let mut level = flat_level();
        level.set_tile(38, 8, Tile::HarmlessFloater);
        let mut app = test_app();
        let path = temp_level_path("far_away");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let start = enemy(&mut app).1.position;
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(enemy(&mut app).1.position, start);
    }

    /// Tests R12.15.8: a floating enemy always has at least 1 empty block under it:
    /// it does not sink lower than that
    #[test]
    fn a_floating_enemy_always_has_an_empty_block_under_it() {
        // A floating enemy low above the ground, at the top of row 13
        let mut level = flat_level();
        level.set_tile(6, 10, Tile::HarmlessFloater);
        let mut app = test_app();
        let path = temp_level_path("low_floater");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let ground_top = 2.0 * TILE_SIZE;
        for _ in 0..300 {
            app.update();
            let (_, body) = enemy(&mut app);
            let bottom = body.position.y - body.size.y / 2.0;
            assert!(bottom >= ground_top + TILE_SIZE - 0.01, "{bottom}");
        }
    }

    /// Tests R12.16: There are 5 types of bouncing enemies. A bouncing enemy does not walk:
    /// it stays where it is, and jumps up 3 blocks high, again and again.
    /// Its front is at the side of the player
    #[test]
    fn a_bouncing_enemy_jumps_up_3_blocks_high_again_and_again() {
        assert_eq!(BouncerKind::ALL.len(), 5);
        let mut app = play_with(EnemyKind::Bouncer(BouncerKind::Harmless));
        let (_, start) = enemy(&mut app);
        let (mut highest, mut jumps, mut was_up) = (start.position.y, 0, false);
        for _ in 0..300 {
            app.update();
            let (enemy, body) = enemy(&mut app);
            // It stays where it is, with its front at the side of the player, at its left
            assert_eq!(body.position.x, start.position.x);
            assert!(enemy.direction < 0.0);
            highest = highest.max(body.position.y);
            let up = body.position.y > start.position.y + 1.0;
            if up && !was_up {
                jumps += 1;
            }
            was_up = up;
        }
        assert!(jumps >= 2);
        // 3 blocks high, give or take the steps of the game
        assert!((highest - start.position.y - 3.0 * TILE_SIZE).abs() < 4.0);
    }

    #[test]
    fn jumping_on_a_floating_enemy_where_it_has_no_spike_kills_it() {
        let mut level = flat_level();
        level.set_tile(6, 8, Tile::HarmlessFloater);
        let mut app = test_app();
        let path = temp_level_path("floating_stomp");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        // Falling on its top right compartment, which has no spike
        let (_, body) = enemy(&mut app);
        set_player(
            &mut app,
            body.position + Vec2::new(12.0, 19.0),
            Vec2::new(0.0, -100.0),
        );
        app.update();
        assert!(!died(&app));
        assert_eq!(count::<Enemy>(&mut app), 0);
        assert!(player_velocity(&mut app).y > 0.0);
    }

    fn player_velocity(app: &mut App) -> Vec2 {
        app.world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap()
            .velocity
    }

    #[test]
    fn every_enemy_has_the_name_of_its_tile() {
        for kind in EnemyKind::ALL {
            assert_eq!(kind.name(), kind.tile().name());
        }
    }
}

#[cfg(test)]
mod balat_srar_tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::balat_srar::Energized;
    use crate::flashbang::{FlashbangFlash, FlashbangShown, GameMode, START_FLASHBANGS};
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

    /// Tests R12.14.3: when a Balat Srar gives its energy, it also triggers a flashbang: [the 2D
    /// view](#7-the-2d-view) is shown for 30 seconds, of which it fades out in the last 5 seconds
    /// Tests R12.14.3.1: The flashbang of a Balat Srar does not use up a flashbang of the player
    /// Tests R12.14.3.2: In Expert mode, a Balat Srar gives no flashbang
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
