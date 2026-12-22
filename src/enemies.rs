//! The enemies that are not walker enemies or plants:
//!
//! - `floating_enemy`: sinks slowly, then darts up towards the player. It cannot be jumped on
//! - `balat_srar`: floats in the water of a lower area, bobbing up and down.
//!   It cannot be jumped on
//! - `lava_ball_enemy`: jumps up out of the lava and falls back.
//!   It cannot be jumped on or killed
//!
//! An enemy starts moving when the player comes near.
//!
//! The sprites:
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/plant_enemy.svg" alt="plant_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/floating_enemy.svg" alt="floating_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg" alt="lava_ball_enemy" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/balat_srar.svg" alt="balat_srar" width="48">
//!
//! Table 1: which enemies are introduced at which level
//!
//! | Level | Enemy name | Enemy sprite |
//! |-------|------------|--------------|
//! | 1 | [Harmless walker](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/harmless_walker.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/harmless_walker.svg" alt="harmless_walker" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/harmless_walker.svg) |
//! | 2 | [Plant enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/plant_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/plant_enemy.svg" alt="plant_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/plant_enemy.svg) |
//! | 3 | [Forward walker](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/forward_walker.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/forward_walker.svg" alt="forward_walker" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/forward_walker.svg) |
//! | 4 | [Lava ball enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg" alt="lava_ball_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/lava_ball_enemy.svg) |
//! | 5 | [Balat srar](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/balat_srar.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/balat_srar.svg" alt="balat_srar" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/balat_srar.svg) |
//! | 6 | [Horizontal walker](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/horizontal_walker.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/horizontal_walker.svg" alt="horizontal_walker" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/horizontal_walker.svg) |
//! | 7 | [Floating enemy](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/floating_enemy.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/floating_enemy.svg" alt="floating_enemy" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/floating_enemy.svg) |
//! | 8 | [Upwards walker](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/upwards_walker.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/upwards_walker.svg" alt="upwards_walker" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/upwards_walker.svg) |
//! | 9 | [Aggressive walker](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/aggressive_walker.svg) | [<img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/aggressive_walker.svg" alt="aggressive_walker" width="48">](https://richelbilderbeek.github.io/super_ardean_brothers/sprites/aggressive_walker.svg) |

use crate::app_state::AppState;
use crate::assets::GameAssets;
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
    Floating,
    LavaBall,
    BalatSrar,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 3] = [
        EnemyKind::Floating,
        EnemyKind::LavaBall,
        EnemyKind::BalatSrar,
    ];

    /// The tile that marks where an enemy of this kind starts
    #[must_use]
    pub fn tile(self) -> Tile {
        match self {
            EnemyKind::Floating => Tile::FloatingEnemy,
            EnemyKind::LavaBall => Tile::LavaBallEnemy,
            EnemyKind::BalatSrar => Tile::BalatSrar,
        }
    }

    /// The name of the enemy, as in the name of its image
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Floating => "floating_enemy",
            EnemyKind::LavaBall => "lava_ball_enemy",
            EnemyKind::BalatSrar => "balat_srar",
        }
    }

    /// Can this kind of enemy be jumped on?
    #[must_use]
    pub fn can_be_jumped_on(self) -> bool {
        !matches!(self, EnemyKind::LavaBall | EnemyKind::BalatSrar)
    }
}

/// What a walking enemy does
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyState {
    Walking,
}

/// The walking speed of these enemies, in pixels per second
pub const ENEMY_SPEED: f32 = 30.0;
/// How long a floating enemy sinks, then darts, in seconds
pub const FLOATING_SINK_SECONDS: f32 = 1.0;
pub const FLOATING_DART_SECONDS: f32 = 0.5;
/// The speed of a sinking floating enemy, and of a darting floating enemy, in pixels per second
pub const FLOATING_SINK: Vec2 = Vec2::new(0.0, -30.0);
pub const FLOATING_DART: Vec2 = Vec2::new(60.0, 90.0);
/// The speed at the start of a jump of a lava ball, in pixels per second
pub const LAVA_BALL_JUMP: f32 = 500.0;
/// The time between two jumps of a lava ball, in seconds
pub const LAVA_BALL_SECONDS: f32 = 3.0;
/// How far a `balat_srar` bobs up and down, in pixels, and how fast, in radians per second
pub const BALAT_SRAR_BOB: f32 = 4.0;
pub const BALAT_SRAR_BOB_SPEED: f32 = 2.0;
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
) -> Option<Handle<Image>> {
    assets
        .moving_outline_frames
        .get(sprite as usize)?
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
) {
    for (body, walker, mut sprite, mut outline) in &mut walk_enemies {
        outline.move_to(body.position.x);
        let moving = MovingSprite::walker(walker.kind);
        if let Some(frame) = moving_outline_frame(&assets, moving, outline.distance) {
            sprite.image = frame;
        }
        // A walker enemy faces where it walks to, so that its front is in front
        sprite.flip_x = walker.direction > 0.0;
    }
}

/// The image of an enemy in a state
fn image(assets: &GameAssets, enemy: &Enemy) -> Handle<Image> {
    match (enemy.kind, enemy.state) {
        (EnemyKind::Floating, _) => assets.floating_enemy.clone(),
        (EnemyKind::LavaBall, _) => assets.lava_ball_enemy.clone(),
        (EnemyKind::BalatSrar, _) => assets.balat_srar.clone(),
    }
}

/// The size of an enemy: one block, apart from the `balat_srar`, which is two blocks high
#[must_use]
pub fn size(enemy: &Enemy) -> Vec2 {
    if enemy.kind == EnemyKind::BalatSrar {
        Vec2::new(TILE_SIZE, 2.0 * TILE_SIZE)
    } else {
        Vec2::splat(TILE_SIZE)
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
pub const INTRODUCED_ENEMIES: [&str; 9] = [
    "harmless_walker",
    "plant_enemy",
    "forward_walker",
    "lava_ball_enemy",
    "balat_srar",
    "horizontal_walker",
    "floating_enemy",
    "upwards_walker",
    "aggressive_walker",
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
            (move_enemies, enemy_contacts, move_outlines)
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

/// Move a floating enemy, that does not go through the level, or a lava ball, that does
fn move_flying(enemy: &mut Enemy, body: &mut Body, player: &Body, level: &Level, seconds: f32) {
    let towards_player = if player.position.x >= body.position.x {
        1.0
    } else {
        -1.0
    };
    enemy.seconds += seconds;
    if enemy.kind == EnemyKind::Floating {
        if enemy.seconds >= FLOATING_SINK_SECONDS + FLOATING_DART_SECONDS {
            enemy.seconds = 0.0;
        }
        body.velocity = if enemy.seconds < FLOATING_SINK_SECONDS {
            FLOATING_SINK
        } else {
            Vec2::new(towards_player * FLOATING_DART.x, FLOATING_DART.y)
        };
        // A floating enemy does not go through the level
        step(body, level, seconds);
    } else if enemy.kind == EnemyKind::BalatSrar {
        // It floats in the water, bobbing up and down
        body.position.y =
            enemy.start.y + BALAT_SRAR_BOB * (BALAT_SRAR_BOB_SPEED * enemy.seconds).sin();
    } else {
        // A lava ball waits in the lava, where it started
        let wait_height = enemy.start.y;
        if body.position.y <= wait_height && body.velocity.y <= 0.0 {
            // Wait in the lava, then jump again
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
        if body.position.y <= wait_height && body.velocity.y <= 0.0 {
            body.position = enemy.start;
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
            let touch = if enemy.kind == EnemyKind::Floating {
                crate::floating::floating_contact(&player, body)
            } else {
                enemy
                    .parts(body)
                    .iter()
                    .map(|part| contact(&player, part))
                    .find(|&touch| touch != Contact::None)
                    .unwrap_or(Contact::None)
            };
            if touch == Contact::None {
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

    /// Tests R9.3: The outline of an enemy that walks (not one that flies, floats or swims)
    #[test]
    fn walking_enemies_have_a_moving_outline() {
        // Enemies that fly, float or swim do not have a moving outline
        for kind in [EnemyKind::Floating, EnemyKind::LavaBall] {
            let mut app = play_with(kind);
            app.update();
            assert_eq!(count::<MovingOutline>(&mut app), 0, "{kind:?}");
        }
    }

    #[test]
    fn walking_into_an_enemy_hurts_the_player() {
        let mut app = play_with(EnemyKind::Floating);
        walk_into_enemy(&mut app);
        assert!(died(&app));
    }

    /// Tests R9.16: a `floating_enemy` sinks slowly, then darts up towards the player
    #[test]
    fn a_floating_enemy_sinks_and_darts_and_cannot_be_jumped_on() {
        // A floating enemy high in the air
        let mut level = flat_level();
        level.set_tile(6, 8, Tile::FloatingEnemy);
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
        // After darting, it sinks again
        for _ in 0..30 {
            app.update();
        }
        assert!(enemy(&mut app).1.velocity.y < 0.0);
        jump_on_enemy(&mut app);
        assert!(died(&app));
    }

    /// Tests R9.17.1: a `lava_ball_enemy` is always visible: between jumps, it waits in the lava
    #[test]
    fn a_lava_ball_is_always_visible_and_waits_in_the_lava() {
        let mut app = play_with(EnemyKind::LavaBall);
        let start = enemy(&mut app).1.position;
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
            assert!(body.position.y >= start.y);
            waited |= body.position == start && body.velocity == Vec2::ZERO;
        }
        assert!(waited);
    }

    /// Tests R9.15: a `balat_srar` floats in the water of a lower area, bobbing up and down.
    /// It looks like a long leaf, two blocks high and one block wide. It cannot be jumped on
    #[test]
    fn a_balat_srar_bobs_up_and_down_and_cannot_be_jumped_on() {
        let mut app = play_with(EnemyKind::BalatSrar);
        let (_, start) = enemy(&mut app);
        assert_eq!(start.size, Vec2::new(TILE_SIZE, 2.0 * TILE_SIZE));
        let (mut lowest, mut highest) = (start.position.y, start.position.y);
        for _ in 0..100 {
            app.update();
            let y = enemy(&mut app).1.position.y;
            lowest = lowest.min(y);
            highest = highest.max(y);
        }
        assert!(highest - lowest > BALAT_SRAR_BOB);
        // It stays where it is
        assert_eq!(enemy(&mut app).1.position.x, start.position.x);
        // The tile where it starts is water
        let level = app.world().resource::<CurrentLevel>().0.clone();
        assert_eq!(level.tile(6, 12), Tile::Water);
        jump_on_enemy(&mut app);
        assert!(died(&app));
        let svg = std::fs::read_to_string("assets/sprites/balat_srar.svg").unwrap();
        assert!(svg.contains(r#"width="16" height="32""#));
    }

    /// Tests R9.15.1: a `balat_srar` is completely submerged in water: it never sticks out of
    /// the water. A lower area with water is three blocks deep, so that a `balat_srar` fits in it
    #[test]
    fn a_balat_srar_is_completely_submerged_in_water() {
        let mut count = 0;
        for number in 1..=crate::level::LEVEL_COUNT {
            let level = Level::load(crate::level::level_path(number)).unwrap();
            for (column, row) in level.find(Tile::BalatSrar) {
                let (column, row) = (column as i32, row as i32);
                // Its center is in the middle of three blocks of water
                assert_eq!(level.tile(column, row - 1), Tile::Water, "level {number}");
                assert_eq!(level.tile(column, row + 1), Tile::Water, "level {number}");
                assert!(level.tile(column, row + 2).is_solid(), "level {number}");
                count += 1;
            }
        }
        assert!(count > 0);
        // Bobbing, it stays within the three blocks of water around its center
        let mut app = play_with(EnemyKind::BalatSrar);
        let (_, start) = enemy(&mut app);
        for _ in 0..100 {
            app.update();
            let (_, body) = enemy(&mut app);
            assert!((body.position.y - start.position.y).abs() + TILE_SIZE <= 1.5 * TILE_SIZE);
        }
    }

    /// Tests R9.17: a `lava_ball_enemy` jumps out of the lava of a lower area, and falls back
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

    #[test]
    fn enemies_far_away_from_the_player_do_not_move() {
        let mut level = flat_level();
        level.set_tile(38, 8, Tile::FloatingEnemy);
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

    #[test]
    fn jumping_on_a_floating_enemy_where_it_has_no_spike_kills_it() {
        let mut level = flat_level();
        level.set_tile(6, 8, Tile::FloatingEnemy);
        let mut app = test_app();
        let path = temp_level_path("floating_stomp");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        // Falling on its top right compartment, which has no spike
        let (_, body) = enemy(&mut app);
        set_player(
            &mut app,
            body.position + Vec2::new(12.0, 11.0),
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
