//! Playing a level.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/screenshots/2026-12-21_screens/game.png" alt="Game screen" width="384">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/screenshots/2026-12-21_screens/dying.png" alt="Dying" width="384">
//!
//! The sprites:
//!
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/magic_mushroom.svg" alt="magic_mushroom" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fire_flower.svg" alt="fire_flower" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/fire_ball.svg" alt="fire_ball" width="24">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/star.svg" alt="star" width="48">
//! <img src="https://richelbilderbeek.github.io/super_ardean_brothers/sprites/extra_life.svg" alt="extra_life" width="48">

use crate::MainCamera;
use crate::app_state::{AppState, escape_to_menu, screen};
use crate::assets::{GameAssets, TileCell, refresh_tiles, spawn_tiles, sprite_of, track_frame};
use crate::controls::{Action, KeyBindings};
use crate::debug::DebugMode;
use crate::enemies::{EnemyKind, enemies_in, spawn_enemy};
use crate::level::{LEVEL_COUNT, Level, TILE_SIZE, Tile, level_path, menu_level_path};
use crate::level_start::go_to_level_of;
use crate::music::Music;
use crate::physics::{
    BOUNCE_SPEED, Body, Contact, Controls, MAGIC_MUSHROOM_SPEED, STAR_JUMP_SPEED, STAR_SPEED,
    apply_controls, contact, stands_on, step, tile_center, walk_step, walk_step_at,
};
use crate::plant_enemy::{PLANT_HEIGHT, PLANT_SHY_DISTANCE, PLANT_WIDTH, PlantEnemy, plants_in};
use crate::players::Players;
use crate::svg::outlined_text;
use bevy::prelude::*;
use std::path::PathBuf;

/// The width of the visible part of a level, in pixels, as in a famous platform game
pub const VIEW_WIDTH: f32 = 256.0;
/// The height of the visible part of a level, in pixels, as in a famous platform game
pub const VIEW_HEIGHT: f32 = 240.0;
/// Enemies start moving when they are this close to the player, in pixels
pub const ACTIVATION_DISTANCE: f32 = VIEW_WIDTH;
/// A player or enemy below this height has fallen into a pit, in pixels
pub const DEATH_HEIGHT: f32 = -2.0 * TILE_SIZE;
/// The longest time step used, in seconds, to prevent moving through walls
pub const MAX_DELTA_SECONDS: f32 = 1.0 / 30.0;
/// The zoom at the start: the player fills half of the height of the screen
pub const DEFAULT_ZOOM: f32 = 2.0 * TILE_SIZE / VIEW_HEIGHT;
/// The zoom in debug mode, as in a famous platform game:
/// in a 768 x 720 window, the screen is about 20 blocks wide
pub const REGULAR_ZOOM: f32 = 20.0 * TILE_SIZE * 720.0 / 768.0 / VIEW_HEIGHT;
/// How much one zoom step changes the size of what is shown
pub const ZOOM_STEP: f32 = 1.25;
/// The smallest zoom: things are shown at most this many times bigger
pub const MIN_ZOOM: f32 = DEFAULT_ZOOM / 4.0;
/// The biggest zoom: things are shown at most this many times smaller
pub const MAX_ZOOM: f32 = 4.0;

/// Everything that is not shown in the Ardean View: the tiles and the enemies.
/// It is only shown in debug mode
#[derive(Component)]
pub struct RegularView;

/// The player
#[derive(Component, Debug, Default)]
pub struct Player {
    pub on_ground: bool,
}

/// The track of the player or an item, which turns when it moves
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Track {
    /// How far the track moved clockwise, in pixels
    pub distance: f32,
}

/// How long the regular view is shown after the player died, in seconds
pub const DEATH_SECONDS: f32 = 5.0;
/// How long the player is invincible after being hit while big, in seconds
pub const INVINCIBLE_SECONDS: f32 = 5.0;
/// How long the player is invincible after touching a star, in seconds
pub const STAR_POWER_SECONDS: f32 = 10.0;
/// The color of a player that is invincible by a star, when it flickers bright
pub const STAR_POWER_COLOR: Color = Color::srgb(1.0, 1.0, 0.4);
/// How long the player is shown or hidden while flickering, in seconds
pub const FLICKER_SECONDS: f32 = 0.1;
/// The text shown when the player died
pub const DEATH_TEXT: &str = "You died";

/// The player died: the time until the level restarts
#[derive(Resource, Debug)]
pub struct Death(pub Timer);

impl Death {
    #[must_use]
    pub fn new() -> Self {
        Death(Timer::from_seconds(DEATH_SECONDS, TimerMode::Once))
    }
}

impl Default for Death {
    fn default() -> Self {
        Death::new()
    }
}

/// How long the song plays after a level is cleared, in seconds
pub const LEVEL_CLEARED_SECONDS: f32 = 5.0;

/// The level is cleared: the time until the next screen
#[derive(Resource, Debug)]
pub struct LevelCleared(pub Timer);

impl LevelCleared {
    #[must_use]
    pub fn new() -> Self {
        LevelCleared(Timer::from_seconds(LEVEL_CLEARED_SECONDS, TimerMode::Once))
    }
}

impl Default for LevelCleared {
    fn default() -> Self {
        LevelCleared::new()
    }
}

/// Marks the song played when a level is cleared
#[derive(Component)]
pub struct LevelClearedMusic;

/// Marks the text shown when the player died
#[derive(Component)]
pub struct DeathText;

/// Marks the song played when the player died
#[derive(Component)]
pub struct DeathMusic;

/// Marks the sound played when the player bumps a brick away
#[derive(Component)]
pub struct BrickSound;

/// The player touched something that hurts, see `hurt_players`
#[derive(Component)]
pub struct Hurt;

/// Marks the sound played when the player jumps on an enemy
#[derive(Component)]
pub struct StompSound;

/// Marks the sound played when the player takes a Magic Mushroom and grows
#[derive(Component)]
pub struct GrowSound;

/// Marks the sound played when the player is hit, yet invincible
#[derive(Component)]
pub struct HitSound;

/// The player cannot be hurt: the time until it can be hurt again
#[derive(Component, Debug)]
pub struct Invincible(pub Timer);

/// The player touched a star: the time the player is invincible
#[derive(Component, Debug)]
pub struct StarPower(pub Timer);

/// Marks the music played while the player is invincible by a star
#[derive(Component)]
pub struct StarPowerMusic;

/// Marks the sound played when an invincible player kills an enemy
#[derive(Component)]
pub struct StarKillSound;

/// A Magic Mushroom: an item that comes out of a question block.
/// When the player touches it, the player gets twice as big
#[derive(Component, Debug)]
pub struct MagicMushroom {
    /// -1.0 for moving left, 1.0 for moving right
    pub direction: f32,
}

/// A star: an item that comes out of a star block, and moves jumping
#[derive(Component, Debug)]
pub struct Star {
    /// 1.0 when moving to the right, -1.0 when moving to the left
    pub direction: f32,
}

/// The level, at the top right of the game screen
#[derive(Component)]
pub struct LevelText;

/// The lives left, at the bottom left of the game screen
#[derive(Component)]
pub struct LivesDisplay;

/// The number of lives left, followed by an 'x'
#[derive(Component)]
pub struct LivesText;

/// The smaller image of the player, after the number of lives
#[derive(Component)]
pub struct LivesImage;

/// In debug mode, F5 gives the player an extra life
fn debug_extra_life(
    keys: Res<ButtonInput<KeyCode>>,
    debug_mode: Res<crate::debug::DebugMode>,
    mut players: ResMut<Players>,
) {
    if debug_mode.0 && keys.just_pressed(KeyCode::F5) {
        let current = players.current;
        players.lives[current] += 1;
    }
}

/// The text of the lives left: their number and an 'x'
fn lives_text(players: &Players) -> String {
    format!("{}x", players.lives())
}

/// Show the level at the top right of the game screen,
/// and the lives left at the bottom left
fn spawn_hud(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    players: Res<Players>,
    level_number: Res<LevelNumber>,
) {
    let level = format!("Level {}", crate::players::level_name(level_number.0));
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        LevelText,
        outlined_text(&mut images, &level, 32.0),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            right: px(12),
            ..default()
        },
    ));
    let lives = outlined_text(&mut images, &lives_text(&players), 32.0);
    let sprite = asset_server.load(format!("sprites/player_{}.svg", players.number()));
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            LivesDisplay,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(12),
                left: px(12),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn((LivesText, lives));
            row.spawn((
                LivesImage,
                ImageNode::new(sprite),
                Node {
                    width: px(32),
                    height: px(32),
                    ..default()
                },
            ));
        });
}

/// The number of lives left changes, for example after taking an extra life
fn update_lives_text(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    players: Res<Players>,
    texts: Query<(Entity, &crate::svg::OutlinedText), With<LivesText>>,
) {
    let text = lives_text(&players);
    for (entity, shown) in &texts {
        if shown.0 != text {
            commands
                .entity(entity)
                .try_insert(outlined_text(&mut images, &text, 32.0));
        }
    }
}

/// A walking enemy
#[derive(Component, Debug)]
pub struct WalkEnemy {
    /// -1.0 for walking left, 1.0 for walking right
    pub direction: f32,
}

/// The level being played
#[derive(Resource, Debug, Clone)]
pub struct CurrentLevel(pub Level);

/// The path of the level to play. For now, only level 1 can be reached.
#[derive(Resource, Debug, Clone)]
pub struct LevelPath(pub PathBuf);

impl Default for LevelPath {
    fn default() -> Self {
        LevelPath(PathBuf::from(level_path(1)))
    }
}

/// The number of the level that is played, from 1 to `LEVEL_COUNT`
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelNumber(pub usize);

impl Default for LevelNumber {
    fn default() -> Self {
        LevelNumber(1)
    }
}

pub struct GamePlayPlugin;

impl Plugin for GamePlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelPath>()
            .init_resource::<LevelNumber>()
            .add_systems(OnEnter(AppState::Menu), start_again_at_level_1)
            .add_systems(OnEnter(AppState::Playing), (setup_level, spawn_hud))
            .add_systems(
                Update,
                (
                    debug_extra_life.run_if(in_state(AppState::Playing)),
                    update_lives_text
                        .run_if(in_state(AppState::Playing))
                        .run_if(resource_changed::<Players>),
                )
                    .chain(),
            )
            .add_systems(OnExit(AppState::Playing), remove_level)
            // A menu screen shows its level as soon as the images of the game are loaded
            .add_systems(
                Update,
                setup_menu_level
                    .run_if(in_a_menu)
                    .run_if(not(resource_exists::<CurrentLevel>))
                    .run_if(resource_exists::<GameAssets>),
            )
            .add_systems(OnExit(AppState::Menu), remove_level)
            .add_systems(OnExit(AppState::About), remove_level)
            .add_systems(OnExit(AppState::Controls), remove_level)
            .add_systems(
                Update,
                (
                    (
                        player_controls,
                        trigger_question_blocks_up,
                        move_player,
                        move_magic_mushrooms,
                        move_stars,
                        move_extra_lives,
                        extra_life_contacts,
                        enemy_contacts,
                        hurt_players,
                        magic_mushroom_contacts,
                        fire_flower_contacts,
                        shoot_fire_balls,
                        move_fire_balls,
                        fire_ball_contacts,
                        star_contacts,
                        check_fall,
                        check_finish,
                    )
                        .chain()
                        .run_if(not(resource_exists::<Death>))
                        .run_if(not(resource_exists::<LevelCleared>)),
                    (
                        start_dying.run_if(resource_added::<Death>),
                        wait_after_death.run_if(resource_exists::<Death>),
                        flicker_while_invincible,
                        wear_off_star_power,
                        start_level_cleared.run_if(resource_added::<LevelCleared>),
                        wait_after_level_cleared.run_if(resource_exists::<LevelCleared>),
                    ),
                    (drive_track, zoom, escape_to_menu),
                )
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<CurrentLevel>),
            )
            // What happens in every screen that shows a level
            .add_systems(
                Update,
                (
                    (move_walk_enemies, move_plants)
                        .run_if(not(resource_exists::<Death>))
                        .run_if(not(resource_exists::<LevelCleared>)),
                    update_tile_sprites.run_if(resource_exists_and_changed::<CurrentLevel>),
                    sync_transforms,
                    follow_player,
                    zoom_for_debug_mode,
                    show_regular_view,
                    put_items_in_regular_view,
                )
                    .chain()
                    .run_if(in_a_scene)
                    .run_if(resource_exists::<CurrentLevel>),
            );
    }
}

/// Load the level, spawn the player, the enemies and the tiles
/// The screens that show a level: the game, and the menu screens.
/// In the menu screens, the character is invisible and flies
pub const SCENES: [AppState; 4] = [
    AppState::Playing,
    AppState::Menu,
    AppState::About,
    AppState::Controls,
];

/// Is a level shown in the current screen?
#[must_use]
pub fn in_a_scene(state: Option<Res<State<AppState>>>) -> bool {
    state.is_some_and(|state| SCENES.contains(state.get()))
}

fn setup_level(
    mut commands: Commands,
    level_path: Res<LevelPath>,
    assets: Res<GameAssets>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    match Level::load(&level_path.0) {
        Ok(level) => spawn_level(&mut commands, &assets, level, AppState::Playing, false),
        Err(error) => {
            error!("Cannot load level {}: {error}", level_path.0.display());
            next_state.set(AppState::Menu);
        }
    }
}

/// The menu screens, and the names of their levels
pub const MENU_SCENES: [(AppState, &str); 3] = [
    (AppState::Menu, "menu"),
    (AppState::About, "about"),
    (AppState::Controls, "controls"),
];

/// Is a menu screen shown?
#[must_use]
pub fn in_a_menu(state: Option<Res<State<AppState>>>) -> bool {
    state.is_some_and(|state| MENU_SCENES.iter().any(|(menu, _)| menu == state.get()))
}

/// Show the level of a menu screen, seen by an invisible, flying character
fn setup_menu_level(mut commands: Commands, assets: Res<GameAssets>, state: Res<State<AppState>>) {
    for (menu, name) in MENU_SCENES {
        if menu == *state.get() {
            let level =
                Level::load(menu_level_path(name)).expect("The menu levels are part of the game");
            spawn_level(&mut commands, &assets, level, menu, true);
        }
    }
}

/// Show a level, in a screen. A flying character is invisible, and does not move
pub fn spawn_level(
    commands: &mut Commands,
    assets: &GameAssets,
    mut level: Level,
    state: AppState,
    flying: bool,
) {
    let regular_view = commands
        .spawn((
            DespawnOnExit(state),
            RegularView,
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    for (column, row) in level.find(Tile::PlayerStart) {
        let player = commands
            .spawn((
                DespawnOnExit(state),
                Player::default(),
                Track::default(),
                Body::new(tile_center(&level, column, row), Vec2::splat(TILE_SIZE)),
                sprite_of(&assets.player_frames[0]),
                Transform::from_translation(tile_center(&level, column, row).extend(2.0)),
            ))
            .id();
        if flying {
            commands
                .entity(player)
                .try_insert((Flying, Visibility::Hidden));
        }
        level.set_tile(column, row, Tile::Empty);
    }
    for (column, row) in level.find(Tile::WalkEnemy) {
        commands.spawn((
            DespawnOnExit(state),
            ChildOf(regular_view),
            WalkEnemy { direction: -1.0 },
            crate::enemies::MovingOutline::default(),
            Body::new(tile_center(&level, column, row), Vec2::splat(TILE_SIZE)),
            sprite_of(&assets.walk_enemy),
            Transform::from_translation(tile_center(&level, column, row).extend(1.0)),
        ));
        level.set_tile(column, row, Tile::Empty);
    }
    for (kind, position) in enemies_in(&level) {
        let enemy = spawn_enemy(commands, assets, kind, position);
        commands
            .entity(enemy)
            .try_insert((ChildOf(regular_view), DespawnOnExit(state)));
    }
    // A cannon block that points to the right
    for (column, row) in level.find(Tile::BulletEnemyRight) {
        let launcher = spawn_enemy(
            commands,
            assets,
            EnemyKind::Bullet,
            tile_center(&level, column, row),
        );
        commands.entity(launcher).try_insert((
            crate::enemies::Launcher {
                seconds: 0.0,
                direction: 1.0,
            },
            ChildOf(regular_view),
            DespawnOnExit(state),
        ));
    }
    // The tiles of enemies are gone, apart from cannon blocks, which are solid blocks,
    // and the blocks that fire bars hang from
    for kind in EnemyKind::ALL {
        if matches!(kind, EnemyKind::Bullet | EnemyKind::FireBar) {
            continue;
        }
        for (column, row) in level.find(kind.tile()) {
            level.set_tile(column, row, Tile::Empty);
        }
    }
    for (x, pipe_top) in plants_in(&level) {
        let plant = PlantEnemy::new(pipe_top);
        let center = plant.center(x);
        commands.spawn((
            DespawnOnExit(state),
            ChildOf(regular_view),
            Body::new(center, Vec2::new(PLANT_WIDTH, PLANT_HEIGHT)),
            Sprite {
                image: assets.plant_enemy.clone(),
                custom_size: Some(Vec2::new(PLANT_WIDTH, PLANT_HEIGHT)),
                ..default()
            },
            Transform::from_translation(center.extend(0.5)),
            plant,
        ));
    }
    spawn_tiles(commands, &level, assets, regular_view);
    commands.insert_resource(CurrentLevel(level));
}

/// The character of a menu screen: invisible, and flying
#[derive(Component)]
pub struct Flying;

fn remove_level(mut commands: Commands) {
    commands.remove_resource::<CurrentLevel>();
    commands.remove_resource::<Death>();
    commands.remove_resource::<LevelCleared>();
}

/// The controls from the keys pressed
#[must_use]
pub fn read_controls(keys: &ButtonInput<KeyCode>, bindings: &KeyBindings) -> Controls {
    Controls {
        left: keys.pressed(bindings.key(Action::Left)),
        right: keys.pressed(bindings.key(Action::Right)),
        jump: keys.pressed(bindings.key(Action::Jump)),
        run: keys.pressed(bindings.key(Action::Run)),
    }
}

fn player_controls(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    mut players: Query<(&mut Body, &Player)>,
) {
    let controls = read_controls(&keys, &bindings);
    for (mut body, player) in &mut players {
        apply_controls(&mut body.velocity, controls, player.on_ground);
    }
}

/// The item of a question block, at a position.
/// A big player gets a fire flower from a power-up block, a small player a Magic Mushroom
fn spawn_item(
    commands: &mut Commands,
    assets: &GameAssets,
    block: Tile,
    position: Vec2,
    big: bool,
) {
    match block {
        Tile::StarBlock | Tile::StarBlockUp => spawn_star(commands, assets, position),
        Tile::ExtraLifeBlock | Tile::ExtraLifeBlockUp => {
            spawn_extra_life(commands, assets, position);
        }
        Tile::PowerUpBlock | Tile::PowerUpBlockUp if big => {
            spawn_fire_flower(commands, assets, position);
        }
        Tile::PowerUpBlock | Tile::PowerUpBlockUp => {
            spawn_magic_mushroom(commands, assets, position);
        }
        _ => {}
    }
}

/// A question block of the second kind is triggered by standing on it and pressing Down:
/// it turns into a regular solid block, and its item appears above it
fn trigger_question_blocks_up(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    assets: Res<GameAssets>,
    mut level: ResMut<CurrentLevel>,
    players: Query<(&Body, &Player)>,
) {
    if !keys.just_pressed(bindings.key(Action::Down)) {
        return;
    }
    for (body, player) in &players {
        if !player.on_ground {
            continue;
        }
        let column = (body.position.x / TILE_SIZE).floor() as i32;
        let world_row = ((body.position.y - body.size.y / 2.0 - 0.5) / TILE_SIZE).floor() as i32;
        let row = level.0.height() as i32 - 1 - world_row;
        let block = level.0.tile(column, row);
        if !matches!(
            block,
            Tile::QuestionUp | Tile::PowerUpBlockUp | Tile::StarBlockUp | Tile::ExtraLifeBlockUp
        ) {
            continue;
        }
        level
            .0
            .set_tile(column as usize, row as usize, Tile::HardBlock);
        let above = tile_center(&level.0, column as usize, row as usize) + Vec2::Y * TILE_SIZE;
        spawn_item(
            &mut commands,
            &assets,
            block,
            above,
            body.size.y > TILE_SIZE,
        );
    }
}

fn move_player(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut level: ResMut<CurrentLevel>,
    mut players: Query<(&mut Body, &mut Player)>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (mut body, mut player) in &mut players {
        let result = step(&mut body, &level.0, delta_seconds);
        player.on_ground = result.on_ground;
        let Some((column, row)) = result.bumped else {
            continue;
        };
        let bumped_tile = level.0.tile(column, row);
        if bumped_tile == Tile::Brick {
            level.0.set_tile(column as usize, row as usize, Tile::Empty);
            commands.spawn((
                DespawnOnExit(AppState::Playing),
                BrickSound,
                AudioPlayer::new(assets.brick_sound.clone()),
                PlaybackSettings::DESPAWN,
            ));
            continue;
        }
        if !matches!(
            bumped_tile,
            Tile::Question | Tile::PowerUpBlock | Tile::StarBlock | Tile::ExtraLifeBlock
        ) {
            continue;
        }
        level
            .0
            .set_tile(column as usize, row as usize, Tile::HardBlock);
        // The item appears under the block, so that the player can reach it
        let under = tile_center(&level.0, column as usize, row as usize) - Vec2::Y * TILE_SIZE;
        spawn_item(
            &mut commands,
            &assets,
            bumped_tile,
            under,
            body.size.y > TILE_SIZE,
        );
    }
}

/// Spawn a Magic Mushroom, that starts moving to the right
pub fn spawn_magic_mushroom(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        MagicMushroom { direction: 1.0 },
        Track::default(),
        Body::new(position, Vec2::splat(TILE_SIZE)),
        sprite_of(&assets.magic_mushroom_frames[0]),
        Transform::from_translation(position.extend(1.5)),
    ));
}

/// An extra life: an item that moves like a Magic Mushroom, and gives one more life
#[derive(Component)]
pub struct ExtraLife {
    /// 1.0 when moving to the right, -1.0 when moving to the left
    pub direction: f32,
}

/// Marks the sound played when the player takes an extra life
#[derive(Component)]
pub struct ExtraLifeSound;

/// Spawn an extra life, that starts moving to the right
pub fn spawn_extra_life(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        ExtraLife { direction: 1.0 },
        Body::new(position, Vec2::splat(TILE_SIZE)),
        sprite_of(&assets.extra_life),
        Transform::from_translation(position.extend(1.5)),
    ));
}

/// Plants rise out of their pipes and go back, but not while the player is near
fn move_plants(
    time: Res<Time>,
    players: Query<&Body, With<Player>>,
    mut plants: Query<(&mut PlantEnemy, &mut Body, &mut Transform), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (mut plant, mut body, mut transform) in &mut plants {
        let x = body.position.x;
        let player_is_near = players
            .iter()
            .any(|player| (player.position.x - x).abs() < PLANT_SHY_DISTANCE);
        plant.update(delta_seconds, player_is_near);
        body.position = plant.center(x);
        transform.translation.y = body.position.y;
    }
}

/// Extra lives move like Magic Mushrooms: to the right, turning around at walls, falling down
fn move_extra_lives(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<CurrentLevel>,
    mut extra_lives: Query<(Entity, &mut Body, &mut ExtraLife), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (entity, mut body, mut extra_life) in &mut extra_lives {
        walk_step_at(
            &mut body,
            &mut extra_life.direction,
            MAGIC_MUSHROOM_SPEED,
            &level.0,
            delta_seconds,
        );
        if body.position.y < DEATH_HEIGHT {
            commands.entity(entity).try_despawn();
        }
    }
}

/// Touching an extra life gives one more life
fn extra_life_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players_lives: ResMut<Players>,
    players: Query<&Body, With<Player>>,
    extra_lives: Query<(Entity, &Body), (With<ExtraLife>, Without<Player>)>,
) {
    for player in &players {
        for (entity, extra_life) in &extra_lives {
            if player.overlaps(extra_life) {
                commands.entity(entity).try_despawn();
                let current = players_lives.current;
                players_lives.lives[current] += 1;
                commands.spawn((
                    DespawnOnExit(AppState::Playing),
                    ExtraLifeSound,
                    AudioPlayer::new(assets.extra_life_sound.clone()),
                    PlaybackSettings::DESPAWN,
                ));
            }
        }
    }
}

/// A fire ball, shot by a solid player
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct FireBall {
    /// 1.0 when moving to the right, -1.0 when moving to the left
    pub direction: f32,
}

/// The horizontal speed of a fire ball, in pixels per second
pub const FIRE_BALL_SPEED: f32 = 12.0 * TILE_SIZE;

/// The upwards speed of a fire ball when it bounces on the ground, in pixels per second
pub const FIRE_BALL_BOUNCE_SPEED: f32 = 10.0 * TILE_SIZE;

/// The most fire balls there are at the same time
pub const MAX_FIRE_BALLS: usize = 2;

/// Spawn a fire ball, that moves in a direction: 1.0 to the right, -1.0 to the left
pub fn spawn_fire_ball(
    commands: &mut Commands,
    assets: &GameAssets,
    position: Vec2,
    direction: f32,
) {
    let mut body = Body::new(position, Vec2::splat(TILE_SIZE / 2.0));
    body.velocity.x = direction * FIRE_BALL_SPEED;
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        FireBall { direction },
        body,
        sprite_of(&assets.fire_ball),
        Transform::from_translation(position.extend(1.5)),
    ));
}

/// A solid player shoots a fire ball when the Run key is pressed,
/// in the direction it last moved
fn shoot_fire_balls(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    assets: Res<GameAssets>,
    mut facing: Local<f32>,
    players: Query<&Body, (With<Player>, With<Solid>)>,
    fire_balls: Query<(), With<FireBall>>,
) {
    for player in &players {
        if player.velocity.x != 0.0 {
            *facing = player.velocity.x.signum();
        }
        let direction = if *facing == 0.0 { 1.0 } else { *facing };
        if keys.just_pressed(bindings.key(Action::Run))
            && fire_balls.iter().count() < MAX_FIRE_BALLS
        {
            let position = player.position + Vec2::new(direction * player.size.x / 2.0, 0.0);
            spawn_fire_ball(&mut commands, &assets, position, direction);
        }
    }
}

/// Fire balls move forward, bouncing over the ground.
/// A fire ball disappears when it hits a wall, leaves the level or falls into a pit
fn move_fire_balls(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<CurrentLevel>,
    mut fire_balls: Query<(Entity, &mut Body, &FireBall), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    let width = level.0.width() as f32 * TILE_SIZE;
    for (entity, mut body, fire_ball) in &mut fire_balls {
        body.velocity.x = fire_ball.direction * FIRE_BALL_SPEED;
        let result = step(&mut body, &level.0, delta_seconds);
        if result.on_ground {
            body.velocity.y = FIRE_BALL_BOUNCE_SPEED;
        }
        if result.hit_wall
            || body.position.y < DEATH_HEIGHT
            || body.position.x < 0.0
            || body.position.x > width
        {
            commands.entity(entity).try_despawn();
        }
    }
}

/// A fire ball kills the first enemy it hits, and disappears
fn fire_ball_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    fire_balls: Query<(Entity, &Body), With<FireBall>>,
    walk_enemies: Query<(Entity, &Body), (With<WalkEnemy>, Without<FireBall>)>,
    plants: Query<(Entity, &Body, &crate::plant_enemy::PlantEnemy), Without<FireBall>>,
    enemies: Query<(Entity, &Body, &crate::enemies::Enemy), Without<FireBall>>,
) {
    let mut killed = std::collections::HashSet::new();
    for (ball_entity, ball) in &fire_balls {
        let hit = walk_enemies
            .iter()
            .find(|(_, enemy)| ball.overlaps(enemy))
            .map(|(entity, _)| entity)
            .or_else(|| {
                plants
                    .iter()
                    .find(|(_, body, plant)| {
                        plant
                            .exposed(body.position.x)
                            .is_some_and(|exposed| ball.overlaps(&exposed))
                    })
                    .map(|(entity, _, _)| entity)
            })
            .or_else(|| {
                enemies
                    .iter()
                    .find(|(_, body, enemy)| {
                        enemy.kind.can_be_killed()
                            && enemy.parts(body).iter().any(|part| ball.overlaps(part))
                    })
                    .map(|(entity, _, _)| entity)
            });
        if let Some(enemy) = hit.filter(|enemy| killed.insert(*enemy)) {
            commands.entity(ball_entity).try_despawn();
            commands.entity(enemy).try_despawn();
            play_sound(&mut commands, StompSound, &assets.stomp_sound);
        }
    }
}

/// A fire flower, an item that stays where it is
#[derive(Component)]
pub struct FireFlower;

/// A player that has touched a fire flower is drawn solid, with its moving outline
#[derive(Component)]
pub struct Solid;

/// Spawn a fire flower, that stays where it is
pub fn spawn_fire_flower(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        FireFlower,
        Body::new(position, Vec2::splat(TILE_SIZE)),
        sprite_of(&assets.fire_flower),
        Transform::from_translation(position.extend(1.5)),
    ));
}

/// Spawn a star, that starts moving to the right, jumping
pub fn spawn_star(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Star { direction: 1.0 },
        Body::new(position, Vec2::splat(TILE_SIZE)),
        sprite_of(&assets.star),
        Transform::from_translation(position.extend(1.5)),
    ));
}

/// Magic Mushrooms move, turn around at walls and fall down
fn move_magic_mushrooms(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<CurrentLevel>,
    mut magic_mushrooms: Query<(Entity, &mut Body, &mut MagicMushroom), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (entity, mut body, mut magic_mushroom) in &mut magic_mushrooms {
        walk_step_at(
            &mut body,
            &mut magic_mushroom.direction,
            MAGIC_MUSHROOM_SPEED,
            &level.0,
            delta_seconds,
        );
        if body.position.y < DEATH_HEIGHT {
            commands.entity(entity).try_despawn();
        }
    }
}

/// Stars move as in a famous platform game: to the right, jumping,
/// turning around at walls
fn move_stars(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<CurrentLevel>,
    mut stars: Query<(Entity, &mut Body, &mut Star), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (entity, mut body, mut star) in &mut stars {
        body.velocity.x = star.direction * STAR_SPEED;
        let result = step(&mut body, &level.0, delta_seconds);
        if result.hit_wall {
            star.direction = -star.direction;
        }
        if result.on_ground {
            body.velocity.y = STAR_JUMP_SPEED;
        }
        if body.position.y < DEATH_HEIGHT {
            commands.entity(entity).try_despawn();
        }
    }
}

/// When a small player touches a Magic Mushroom or a fire flower, the player gets twice as big,
/// and the camera zooms out, so that the player fills as much of the screen as before
fn magic_mushroom_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players: Query<(&mut Body, &mut Sprite), With<Player>>,
    magic_mushrooms: Query<
        (Entity, &Body),
        (Or<(With<MagicMushroom>, With<FireFlower>)>, Without<Player>),
    >,
    mut projections: Query<&mut Projection, With<MainCamera>>,
) {
    for (mut player, mut sprite) in &mut players {
        for (entity, magic_mushroom) in &magic_mushrooms {
            // A player can only grow once
            if player.overlaps(magic_mushroom) && player.size.y <= TILE_SIZE {
                commands.entity(entity).try_despawn();
                commands.spawn((
                    DespawnOnExit(AppState::Playing),
                    GrowSound,
                    AudioPlayer::new(assets.grow_sound.clone()),
                    PlaybackSettings::DESPAWN,
                ));
                // The player gets twice as tall, and stays as wide
                player.position.y += player.size.y / 2.0;
                player.size.y *= 2.0;
                sprite.custom_size = Some(player.size);
                for mut projection in &mut projections {
                    if let Projection::Orthographic(orthographic) = &mut *projection {
                        orthographic.scale *= 2.0;
                    }
                }
            }
        }
    }
}

/// When a big player touches a fire flower, it is drawn solid:
/// filled in, with its moving outline. A small player that takes a fire flower becomes big only,
/// as if it took a Magic Mushroom.
/// A solid player only removes the fire flower.
fn fire_flower_contacts(
    mut commands: Commands,
    players: Query<(Entity, &Body, Has<Solid>), With<Player>>,
    fire_flowers: Query<(Entity, &Body), (With<FireFlower>, Without<Player>)>,
) {
    for (player_entity, player, solid) in &players {
        for (entity, fire_flower) in &fire_flowers {
            if !player.overlaps(fire_flower) || player.size.y <= TILE_SIZE {
                continue;
            }
            commands.entity(entity).try_despawn();
            if !solid {
                commands.entity(player_entity).try_insert(Solid);
            }
        }
    }
}

fn move_walk_enemies(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<CurrentLevel>,
    players: Query<&Body, With<Player>>,
    mut walk_enemies: Query<(Entity, &mut Body, &mut WalkEnemy), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for player in &players {
        for (entity, mut body, mut walk_enemy) in &mut walk_enemies {
            if (body.position.x - player.position.x).abs() < ACTIVATION_DISTANCE {
                walk_step(
                    &mut body,
                    &mut walk_enemy.direction,
                    &level.0,
                    delta_seconds,
                );
            }
            if body.position.y < DEATH_HEIGHT {
                commands.entity(entity).try_despawn();
            }
        }
    }
}

fn enemy_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players: Query<(Entity, &mut Body, Has<StarPower>), With<Player>>,
    walk_enemies: Query<(Entity, &Body), (With<WalkEnemy>, Without<Player>)>,
    plants: Query<(Entity, &Body, &PlantEnemy), Without<Player>>,
) {
    // Walk enemies can be jumped on, plants cannot: only the part out of the pipe counts
    let enemies: Vec<(Entity, Body, bool)> = walk_enemies
        .iter()
        .map(|(entity, body)| (entity, *body, true))
        .chain(plants.iter().filter_map(|(entity, body, plant)| {
            plant
                .exposed(body.position.x)
                .map(|exposed| (entity, exposed, false))
        }))
        .collect();
    for (player_entity, mut player, star_power) in &mut players {
        for (entity, enemy, can_be_jumped_on) in &enemies {
            let entity = *entity;
            let touch = match contact(&player, enemy) {
                Contact::Stomp if !can_be_jumped_on => Contact::Hurt,
                touch => touch,
            };
            match touch {
                // A player that is invincible by a star kills every enemy it touches
                Contact::Stomp | Contact::Hurt if star_power => {
                    star_kill(&mut commands, &assets, entity);
                }
                Contact::Stomp => {
                    commands.entity(entity).try_despawn();
                    player.velocity.y = BOUNCE_SPEED;
                    play_sound(&mut commands, StompSound, &assets.stomp_sound);
                }
                Contact::Hurt => {
                    commands.entity(player_entity).try_insert(Hurt);
                }
                Contact::None => {}
            }
        }
    }
}

/// Play a sound once, while playing
pub fn play_sound(commands: &mut Commands, marker: impl Component, sound: &Handle<AudioSource>) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        marker,
        AudioPlayer::new(sound.clone()),
        PlaybackSettings::DESPAWN,
    ));
}

/// A player that is invincible by a star kills an enemy.
/// Enemies are removed with `try_despawn` everywhere, as an enemy can be removed
/// twice in the same frame, such as when it falls down a pit while being killed
pub fn star_kill(commands: &mut Commands, assets: &GameAssets, enemy: Entity) {
    commands.entity(enemy).try_despawn();
    play_sound(commands, StarKillSound, &assets.star_kill_sound);
}

/// The player touched something that hurts: an invincible player is not hurt,
/// a solid player stops being solid, a big player becomes small again,
/// and a small player dies. A player that was hurt is invincible for a while
fn hurt_players(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players: Query<
        (
            Entity,
            &mut Body,
            &mut Sprite,
            Has<Invincible>,
            Has<Solid>,
            Has<StarPower>,
        ),
        (With<Player>, With<Hurt>),
    >,
    mut projections: Query<&mut Projection, With<MainCamera>>,
) {
    for (player_entity, mut player, mut sprite, invincible, solid, star_power) in &mut players {
        commands.entity(player_entity).try_remove::<Hurt>();
        if invincible || star_power {
            continue;
        }
        if player.size.y <= TILE_SIZE {
            commands.insert_resource(Death::new());
            continue;
        }
        if solid {
            commands.entity(player_entity).try_remove::<Solid>();
        } else {
            player.size.y /= 2.0;
            player.position.y -= player.size.y / 2.0;
            sprite.custom_size = Some(player.size);
            for mut projection in &mut projections {
                if let Projection::Orthographic(orthographic) = &mut *projection {
                    orthographic.scale /= 2.0;
                }
            }
        }
        commands
            .entity(player_entity)
            .try_insert(Invincible(Timer::from_seconds(
                INVINCIBLE_SECONDS,
                TimerMode::Once,
            )));
        play_sound(&mut commands, HitSound, &assets.hit_sound);
    }
}

/// The player dies when falling down, into a pit or off the level
fn check_fall(mut commands: Commands, players: Query<&Body, With<Player>>) {
    for body in &players {
        if body.position.y < DEATH_HEIGHT {
            commands.insert_resource(Death::new());
        }
    }
}

/// The level is cleared when the player stands on a finish block.
/// F4 skips to the next level directly
fn check_finish(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    level: Res<CurrentLevel>,
    level_number: Res<LevelNumber>,
    mut all_players: ResMut<Players>,
    mut next_state: ResMut<NextState<AppState>>,
    players: Query<(&Body, &Player)>,
) {
    if keys.just_pressed(KeyCode::F4) {
        go_to_next_level(
            &mut commands,
            level_number.0,
            &mut all_players,
            &mut next_state,
            AppState::Playing,
        );
        return;
    }
    for (body, player) in &players {
        if player.on_ground && stands_on(&level.0, body, Tile::Finish) {
            commands.insert_resource(LevelCleared::new());
        }
    }
}

/// The level is cleared: play the happy song and pause the music
fn start_level_cleared(
    mut commands: Commands,
    assets: Res<GameAssets>,
    music: Query<&AudioSink, With<Music>>,
    star_music: Query<Entity, With<StarPowerMusic>>,
) {
    star_music
        .iter()
        .for_each(|entity| commands.entity(entity).try_despawn());
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        LevelClearedMusic,
        AudioPlayer::new(assets.level_cleared_music.clone()),
        PlaybackSettings::DESPAWN,
    ));
    music.iter().for_each(bevy::audio::AudioSinkPlayback::pause);
}

/// After the happy song, show the 'Start level' screen for the next level,
/// or win the game after the last level
fn wait_after_level_cleared(
    mut commands: Commands,
    time: Res<Time>,
    mut cleared: ResMut<LevelCleared>,
    level_number: Res<LevelNumber>,
    mut players: ResMut<Players>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if cleared.0.tick(time.delta()).just_finished() {
        commands.remove_resource::<LevelCleared>();
        go_to_next_level(
            &mut commands,
            level_number.0,
            &mut players,
            &mut next_state,
            AppState::LevelStart,
        );
    }
}

/// This player goes to the next level, and with two players, the other player plays next.
/// It starts in a state: the 'Start level' screen, or playing at once.
/// After the last level, the game is won
fn go_to_next_level(
    commands: &mut Commands,
    level_number: usize,
    players: &mut Players,
    next_state: &mut NextState<AppState>,
    start: AppState,
) {
    if level_number < LEVEL_COUNT {
        let current = players.current;
        players.levels[current] = level_number + 1;
        players.next();
        go_to_level_of(players, commands);
        next_state.set(start);
    } else {
        next_state.set(AppState::GameWon);
    }
}

/// In the menu, a new game starts at level 1
fn start_again_at_level_1(mut commands: Commands) {
    commands.insert_resource(LevelNumber::default());
    commands.insert_resource(LevelPath::default());
}

/// The player died: show 'You died', play the death song and pause the music
fn start_dying(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    assets: Res<GameAssets>,
    music: Query<&AudioSink, With<Music>>,
    star_music: Query<Entity, With<StarPowerMusic>>,
) {
    star_music
        .iter()
        .for_each(|entity| commands.entity(entity).try_despawn());
    let text = outlined_text(&mut images, DEATH_TEXT, 48.0);
    commands
        .spawn(screen(AppState::Playing, Color::NONE))
        .with_children(|parent| {
            parent.spawn((DeathText, text));
        });
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        DeathMusic,
        AudioPlayer::new(assets.death_music.clone()),
        PlaybackSettings::DESPAWN,
    ));
    music.iter().for_each(bevy::audio::AudioSinkPlayback::pause);
}

/// After the player died, wait, then restart the level and the music
/// A player without lives left gets the 'Game Over' screen.
/// Else, the player loses a life, and with two players, the other player plays next
fn wait_after_death(
    mut commands: Commands,
    time: Res<Time>,
    mut death: ResMut<Death>,
    mut players: ResMut<Players>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if !death.0.tick(time.delta()).just_finished() {
        return;
    }
    commands.remove_resource::<Death>();
    if players.die() {
        next_state.set(AppState::GameOver);
        return;
    }
    let player = players.current;
    players.next();
    if players.current != player {
        go_to_level_of(&players, &mut commands);
    }
    next_state.set(AppState::LevelStart);
}

/// An invincible player flickers, until it can be hurt again
/// Touching a star makes the player invincible for a while, with its own music.
/// Touching a star while invincible starts the invincibility again
fn star_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players: Query<(Entity, &Body, Option<&mut StarPower>), With<Player>>,
    stars: Query<(Entity, &Body), (With<Star>, Without<Player>)>,
    music: Query<&AudioSink, With<Music>>,
) {
    for (player_entity, player, mut star_power) in &mut players {
        for (entity, star) in &stars {
            if !player.overlaps(star) {
                continue;
            }
            commands.entity(entity).try_despawn();
            if let Some(star_power) = star_power.as_mut() {
                star_power.0.reset();
                continue;
            }
            commands
                .entity(player_entity)
                .try_insert(StarPower(Timer::from_seconds(
                    STAR_POWER_SECONDS,
                    TimerMode::Once,
                )));
            commands.spawn((
                DespawnOnExit(AppState::Playing),
                StarPowerMusic,
                AudioPlayer::new(assets.star_power_music.clone()),
                PlaybackSettings::LOOP,
            ));
            music.iter().for_each(bevy::audio::AudioSinkPlayback::pause);
        }
    }
}

/// While invincible by a star, the player flickers bright.
/// When the invincibility is over, the music of the level plays again
fn wear_off_star_power(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<(Entity, &mut StarPower, &mut Sprite), With<Player>>,
    star_music: Query<Entity, With<StarPowerMusic>>,
    music: Query<&AudioSink, With<Music>>,
) {
    for (entity, mut star_power, mut sprite) in &mut players {
        star_power.0.tick(time.delta());
        if star_power.0.is_finished() {
            commands.entity(entity).try_remove::<StarPower>();
            sprite.color = Color::WHITE;
            star_music
                .iter()
                .for_each(|music| commands.entity(music).try_despawn());
            music.iter().for_each(bevy::audio::AudioSinkPlayback::play);
            continue;
        }
        let flicker = (star_power.0.elapsed_secs() / FLICKER_SECONDS) as u32;
        sprite.color = if flicker.is_multiple_of(2) {
            STAR_POWER_COLOR
        } else {
            Color::WHITE
        };
    }
}

fn flicker_while_invincible(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<(Entity, &mut Invincible, &mut Visibility), With<Player>>,
) {
    for (entity, mut invincible, mut visibility) in &mut players {
        invincible.0.tick(time.delta());
        let flicker = (invincible.0.elapsed_secs() / FLICKER_SECONDS) as u32 % 2 == 1;
        *visibility = if flicker {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if invincible.0.is_finished() {
            *visibility = Visibility::Inherited;
            commands.entity(entity).try_remove::<Invincible>();
        }
    }
}

fn update_tile_sprites(
    level: Res<CurrentLevel>,
    mut tiles: Query<(&TileCell, &mut Sprite, &mut Visibility)>,
) {
    refresh_tiles(&level.0, &mut tiles);
}

fn sync_transforms(mut bodies: Query<(&Body, &mut Transform), Changed<Body>>) {
    for (body, mut transform) in &mut bodies {
        transform.translation.x = body.position.x;
        transform.translation.y = body.position.y;
    }
}

/// The track of the player or a Magic Mushroom turns with its speed:
/// clockwise when moving to the right, counter-clockwise when moving to the left
fn drive_track(
    time: Res<Time>,
    assets: Res<GameAssets>,
    players: Res<Players>,
    mut tracks: Query<(
        &Body,
        &mut Track,
        &mut Sprite,
        Has<MagicMushroom>,
        Has<Solid>,
    )>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    // Player 1 is Yendred, player 2 is Drabk
    let drabk = players.number() == 2;
    for (body, mut track, mut sprite, is_magic_mushroom, is_solid) in &mut tracks {
        track.distance += body.velocity.x * delta_seconds;
        let frames = match (is_magic_mushroom, is_solid, drabk) {
            (true, _, _) => &assets.magic_mushroom_frames,
            (false, true, false) => &assets.player_solid_frames,
            (false, true, true) => &assets.player_2_solid_frames,
            (false, false, false) => &assets.player_frames,
            (false, false, true) => &assets.player_2_frames,
        };
        sprite.image = frames[track_frame(track.distance)].clone();
    }
}

/// Keep the player in the center of the screen
fn follow_player(
    players: Query<&Body, With<Player>>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    for mut camera in &mut cameras {
        for body in &players {
            camera.translation.x = body.position.x;
            camera.translation.y = body.position.y;
        }
    }
}

/// The new zoom: zooming in shows things bigger, zooming out shows things smaller.
/// The zoom is the size of what is shown, where 1.0 is the normal size.
#[must_use]
pub fn zoomed(zoom: f32, zoom_in: bool) -> f32 {
    let new_zoom = if zoom_in {
        zoom / ZOOM_STEP
    } else {
        zoom * ZOOM_STEP
    };
    new_zoom.clamp(MIN_ZOOM, MAX_ZOOM)
}

/// The regular view is only shown in debug mode
/// Items are only shown in the regular view:
/// outside of debug mode, the Ardean View shows where they are
fn put_items_in_regular_view(
    mut commands: Commands,
    views: Query<Entity, With<RegularView>>,
    items: Query<
        Entity,
        (
            Or<(
                With<MagicMushroom>,
                With<Star>,
                With<FireFlower>,
                With<ExtraLife>,
                With<crate::enemies::Enemy>,
                With<crate::enemies::Thrown>,
            )>,
            Without<ChildOf>,
        ),
    >,
) {
    for view in &views {
        for item in &items {
            commands.entity(item).try_insert(ChildOf(view));
        }
    }
}

/// The regular view is shown in debug mode, and after the player died
fn show_regular_view(
    debug_mode: Res<DebugMode>,
    death: Option<Res<Death>>,
    mut views: Query<&mut Visibility, With<RegularView>>,
) {
    for mut visibility in &mut views {
        *visibility = if debug_mode.0 || death.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

/// In debug mode, use the regular zoom of a famous platform game.
/// Else, zoom so that the player fills half of the screen's height
/// This is done when debug mode is turned on or off, also outside of the game,
/// and when a level starts
fn zoom_for_debug_mode(
    debug_mode: Res<DebugMode>,
    players: Query<(&Body, Ref<Player>)>,
    mut projections: Query<&mut Projection, With<MainCamera>>,
) {
    for (player, added) in &players {
        if !debug_mode.is_changed() && !added.is_added() {
            continue;
        }
        for mut projection in &mut projections {
            if let Projection::Orthographic(orthographic) = &mut *projection {
                orthographic.scale = if debug_mode.0 {
                    REGULAR_ZOOM
                } else {
                    DEFAULT_ZOOM * player.size.y / TILE_SIZE
                };
            }
        }
    }
}

/// F2 zooms in, F3 zooms out
fn zoom(
    keys: Res<ButtonInput<KeyCode>>,
    mut projections: Query<&mut Projection, With<MainCamera>>,
) {
    for mut projection in &mut projections {
        if let Projection::Orthographic(orthographic) = &mut *projection {
            if keys.just_pressed(KeyCode::F2) {
                orthographic.scale = zoomed(orthographic.scale, true);
            }
            if keys.just_pressed(KeyCode::F3) {
                orthographic.scale = zoomed(orthographic.scale, false);
            }
        }
    }
}

/// Helpers for the tests of other modules
#[cfg(test)]
pub mod tests_support {
    use super::*;

    /// A flat level of 40 columns, with ground at rows 13 and 14,
    /// and the player starting at column 2, row 12
    #[must_use]
    pub fn flat_level() -> Level {
        let mut level = Level::new(40, 15);
        for column in 0..40 {
            level.set_tile(column, 13, Tile::Ground);
            level.set_tile(column, 14, Tile::Ground);
        }
        level.set_tile(2, 12, Tile::PlayerStart);
        level
    }

    /// Put the player somewhere, moving at a velocity
    ///
    /// # Panics
    ///
    /// When there is not exactly one player
    pub fn set_player(app: &mut App, position: Vec2, velocity: Vec2) {
        let mut query = app.world_mut().query_filtered::<&mut Body, With<Player>>();
        let mut body = query.single_mut(app.world_mut()).unwrap();
        body.position = position;
        body.velocity = velocity;
    }

    /// Has the player died?
    pub fn died(app: &App) -> bool {
        app.world().get_resource::<Death>().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    /// A level with a floor, a player start, a `walk_enemy` and a pit.
    /// The pit is at columns 30 and 31.
    fn small_level() -> Level {
        let mut level = Level::new(40, 15);
        for column in 0..40 {
            if column != 30 && column != 31 {
                level.set_tile(column, 13, Tile::Ground);
                level.set_tile(column, 14, Tile::Ground);
            }
        }
        level.set_tile(2, 12, Tile::PlayerStart);
        level.set_tile(20, 12, Tile::WalkEnemy);
        level
    }

    fn play(level: &Level) -> App {
        let mut app = test_app();
        let path = temp_level_path("play");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    fn player_body(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    fn set_player_body(app: &mut App, body: Body) {
        let mut query = app.world_mut().query_filtered::<&mut Body, With<Player>>();
        *query.single_mut(app.world_mut()).unwrap() = body;
    }

    fn camera_position(app: &mut App) -> Vec2 {
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, With<MainCamera>>();
        query.single(app.world()).unwrap().translation.truncate()
    }

    #[test]
    fn a_walk_enemy_has_a_moving_outline() {
        let mut app = play(&small_level());
        // Near the player, so that it walks
        let player = player_body(&mut app);
        let mut query = app
            .world_mut()
            .query_filtered::<&mut Body, With<WalkEnemy>>();
        query.single_mut(app.world_mut()).unwrap().position.x = player.position.x + 4.0 * TILE_SIZE;
        for _ in 0..30 {
            app.update();
        }
        let (outline, image) = {
            let (outline, sprite) = app
                .world_mut()
                .query_filtered::<(&crate::enemies::MovingOutline, &Sprite), With<WalkEnemy>>()
                .single(app.world())
                .unwrap();
            (*outline, sprite.image.clone())
        };
        // It walks to the left, so its outline moves counter-clockwise
        assert!(outline.distance < 0.0);
        let frames = &app.world().resource::<GameAssets>().moving_outline_frames
            [crate::enemies::MovingSprite::WalkEnemy as usize];
        assert_eq!(image, frames[track_frame(outline.distance)]);
    }

    /// Tests R3.4: In debug mode, the 2D view is shown, at the zoom of
    #[test]
    fn debug_mode_uses_the_regular_zoom_and_back() {
        let mut app = play(&small_level());
        press(&mut app, KeyCode::F1);
        app.update();
        assert!((camera_zoom(&mut app) - REGULAR_ZOOM).abs() < 0.0001);
        press(&mut app, KeyCode::F1);
        app.update();
        assert!((camera_zoom(&mut app) - DEFAULT_ZOOM).abs() < 0.0001);
        // A big player fills half of the screen too, after debug mode
        let player = player_body(&mut app);
        add_magic_mushroom(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        press(&mut app, KeyCode::F1);
        app.update();
        press(&mut app, KeyCode::F1);
        app.update();
        assert!((camera_zoom(&mut app) - 2.0 * DEFAULT_ZOOM).abs() < 0.0001);
    }

    #[test]
    fn debug_mode_turned_on_before_playing_zooms_out_the_game() {
        let mut app = test_app();
        let path = temp_level_path("debug_before_playing");
        small_level().save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        press(&mut app, KeyCode::F1);
        go_to(&mut app, AppState::Playing);
        app.update();
        assert!((camera_zoom(&mut app) - REGULAR_ZOOM).abs() < 0.0001);
    }

    #[test]
    fn debug_mode_stays_zoomed_out_after_the_level_restarts() {
        let mut app = play(&small_level());
        press(&mut app, KeyCode::F1);
        app.update();
        go_to(&mut app, AppState::Menu);
        go_to(&mut app, AppState::Playing);
        app.update();
        assert!((camera_zoom(&mut app) - REGULAR_ZOOM).abs() < 0.0001);
        // Without debug mode, a new level has the default zoom
        press(&mut app, KeyCode::F1);
        app.update();
        let player = player_body(&mut app);
        add_magic_mushroom(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        go_to(&mut app, AppState::Menu);
        go_to(&mut app, AppState::Playing);
        app.update();
        assert!((camera_zoom(&mut app) - DEFAULT_ZOOM).abs() < 0.0001);
    }

    #[test]
    fn the_regular_zoom_shows_about_20_blocks_wide() {
        let width = REGULAR_ZOOM * VIEW_HEIGHT * 768.0 / 720.0;
        assert!((width / TILE_SIZE - 20.0).abs() < 0.5);
    }

    fn camera_zoom(app: &mut App) -> f32 {
        let mut query = app
            .world_mut()
            .query_filtered::<&Projection, With<MainCamera>>();
        match query.single(app.world()).unwrap() {
            Projection::Orthographic(orthographic) => orthographic.scale,
            _ => panic!("The camera must have an orthographic projection"),
        }
    }

    fn regular_view_visibility(app: &mut App) -> Visibility {
        let mut query = app
            .world_mut()
            .query_filtered::<&Visibility, With<RegularView>>();
        *query.single(app.world()).unwrap()
    }

    /// Tests R4.2: Outside of debug mode, the Ardean View is the only view
    #[test]
    fn regular_view_is_hidden_in_normal_mode() {
        let mut app = play(&small_level());
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Hidden);
    }

    #[test]
    fn debug_mode_shows_the_regular_view() {
        let mut app = play(&small_level());
        press(&mut app, KeyCode::F1);
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
        press(&mut app, KeyCode::F1);
        assert_eq!(regular_view_visibility(&mut app), Visibility::Hidden);
    }

    #[test]
    fn tiles_and_enemies_are_part_of_the_regular_view() {
        let mut app = play(&small_level());
        let root = app
            .world_mut()
            .query_filtered::<Entity, With<RegularView>>()
            .single(app.world())
            .unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<&ChildOf, Or<(With<TileCell>, With<WalkEnemy>)>>();
        let parents: Vec<Entity> = query.iter(app.world()).map(ChildOf::parent).collect();
        assert_eq!(parents.len(), 40 * 15 + 1);
        assert!(parents.iter().all(|&parent| parent == root));
        // The player is not part of the regular view: it is always shown
        let mut query = app
            .world_mut()
            .query_filtered::<Option<&ChildOf>, With<Player>>();
        assert!(query.single(app.world()).unwrap().is_none());
    }

    #[test]
    fn start_plays_level_1() {
        assert_eq!(LevelPath::default().0, PathBuf::from(level_path(1)));
    }

    /// Tests R2.5: It is a game inspired by the Nintendo game 'Super Mario Brothers' and the book 'The Planiverse'
    #[test]
    fn playing_level_1_spawns_player_enemies_and_tiles() {
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        assert_eq!(count::<Player>(&mut app), 1);
        assert!(count::<WalkEnemy>(&mut app) > 10);
        assert_eq!(count::<TileCell>(&mut app), 180 * 15);
    }

    /// Tests R2.9: There is no score: it is not relevant to this game
    #[test]
    fn there_is_no_score_or_other_text_while_playing() {
        let mut app = play(&small_level());
        app.update();
        let mut texts: Vec<String> = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, Without<crate::debug::DebugText>>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .collect();
        texts.sort();
        // Only the lives and the level
        assert_eq!(texts, vec!["3x", "Level 1-1"]);
    }

    /// Tests R10.12: At the top right of the game screen is the level, e.g. 'Level 1-1'
    #[test]
    fn the_level_is_shown_at_the_top_right() {
        let mut app = play(&small_level());
        app.update();
        let (text, node) = {
            let (text, node) = app
                .world_mut()
                .query_filtered::<(&crate::svg::OutlinedText, &Node), With<LevelText>>()
                .single(app.world())
                .unwrap();
            (text.0.clone(), node.clone())
        };
        assert_eq!(text, "Level 1-1");
        assert_eq!(node.position_type, PositionType::Absolute);
        assert_ne!(node.top, Val::Auto);
        assert_ne!(node.right, Val::Auto);
    }

    /// Tests R10.13: At the bottom left of the game screen are the lives left:
    /// their number, an 'x' and a smaller image of the player
    #[test]
    fn the_lives_are_shown_at_the_bottom_left() {
        let mut app = play(&small_level());
        app.update();
        let lives_text = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&crate::svg::OutlinedText, With<LivesText>>()
                .single(app.world())
                .unwrap()
                .0
                .clone()
        };
        assert_eq!(lives_text(&mut app), "3x");
        let node = app
            .world_mut()
            .query_filtered::<&Node, With<LivesDisplay>>()
            .single(app.world())
            .unwrap()
            .clone();
        assert_eq!(node.position_type, PositionType::Absolute);
        assert_ne!(node.bottom, Val::Auto);
        assert_ne!(node.left, Val::Auto);
        let image = app
            .world_mut()
            .query_filtered::<&ImageNode, With<LivesImage>>()
            .single(app.world())
            .unwrap()
            .image
            .clone();
        assert_eq!(image.path().unwrap().to_string(), "sprites/player_1.svg");
        // Taking an extra life shows one more
        let player = player_body(&mut app);
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_extra_life(&mut app.world_mut().commands(), &assets, player.position);
        app.world_mut().flush();
        app.update();
        app.update();
        assert_eq!(lives_text(&mut app), "4x");
    }

    #[test]
    fn markers_are_removed_from_the_played_level() {
        let app = play(&small_level());
        let level = &app.world().resource::<CurrentLevel>().0;
        assert_eq!(level.find(Tile::PlayerStart), [] as [(usize, usize); 0]);
        assert_eq!(level.find(Tile::WalkEnemy), [] as [(usize, usize); 0]);
    }

    #[test]
    fn missing_level_goes_back_to_the_menu() {
        let mut app = test_app();
        app.insert_resource(LevelPath(PathBuf::from("missing.tmx")));
        go_to(&mut app, AppState::Playing);
        app.update();
        assert_eq!(state(&app), AppState::Menu);
    }

    #[test]
    fn player_walks_right() {
        let mut app = play(&small_level());
        let start = player_body(&mut app).position.x;
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..10 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowRight);
        assert!(player_body(&mut app).position.x > start);
    }

    #[test]
    fn player_walks_left() {
        let mut app = play(&small_level());
        let start = player_body(&mut app).position.x;
        hold(&mut app, KeyCode::ArrowLeft);
        for _ in 0..5 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowLeft);
        assert!(player_body(&mut app).position.x < start);
    }

    fn track(app: &mut App) -> Track {
        *app.world_mut()
            .query_filtered::<&Track, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    fn add_magic_mushroom(app: &mut App, position: Vec2) {
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_magic_mushroom(&mut app.world_mut().commands(), &assets, position);
        app.world_mut().flush();
    }

    fn magic_mushroom_body(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<MagicMushroom>>()
            .single(app.world())
            .unwrap()
    }

    #[test]
    fn bumping_a_power_up_block_makes_a_magic_mushroom() {
        let mut level = small_level();
        level.set_tile(2, 9, Tile::PowerUpBlock);
        let mut app = play(&level);
        hold(&mut app, KeyCode::Space);
        for _ in 0..15 {
            app.update();
        }
        release(&mut app, KeyCode::Space);
        app.update();
        // The Magic Mushroom appears under the block, where the player takes it at once
        assert!(player_body(&mut app).size.y > TILE_SIZE);
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 9),
            Tile::HardBlock
        );
    }

    /// Tests R8.2: Like the player, the Magic Mushroom is colored in alternating reds, and moves
    #[test]
    fn magic_mushroom_moves_right_and_turns_around_at_a_wall() {
        let mut level = small_level();
        level.set_tile(20, 12, Tile::Empty);
        level.set_tile(14, 12, Tile::PipeLeft);
        let mut app = play(&level);
        add_magic_mushroom(&mut app, Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        app.update();
        assert!(magic_mushroom_body(&mut app).velocity.x > 0.0);
        for _ in 0..60 {
            app.update();
        }
        assert!(magic_mushroom_body(&mut app).velocity.x < 0.0);
    }

    #[test]
    fn magic_mushroom_track_turns_when_it_moves() {
        let mut app = play(&small_level());
        add_magic_mushroom(&mut app, Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        for _ in 0..5 {
            app.update();
        }
        let mut query = app
            .world_mut()
            .query_filtered::<(&Track, &Sprite), With<MagicMushroom>>();
        let (track, sprite) = query.single(app.world()).unwrap();
        assert!(track.distance > 0.0);
        let expected = app.world().resource::<GameAssets>().magic_mushroom_frames
            [track_frame(track.distance)]
        .clone();
        assert_eq!(sprite.image, expected);
    }

    #[test]
    fn a_player_grows_only_once() {
        let mut app = play(&small_level());
        let player = player_body(&mut app);
        add_magic_mushroom(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        let big = player_body(&mut app);
        add_magic_mushroom(&mut app, big.position + Vec2::new(4.0, 0.0));
        app.update();
        // Nothing happens: the player stays as big, the Magic Mushroom stays
        assert_eq!(player_body(&mut app).size, big.size);
        assert_eq!(count::<MagicMushroom>(&mut app), 1);
        assert_eq!(count::<GrowSound>(&mut app), 1);
    }

    /// Let the player jump into the block at column 2, row 8 or 9, as a big player if `big`
    fn bump(tile: Tile, row: usize, big: bool) -> App {
        let mut level = small_level();
        level.set_tile(2, row, tile);
        let mut app = play(&level);
        if big {
            let player = player_body(&mut app);
            add_magic_mushroom(&mut app, player.position + Vec2::new(4.0, 0.0));
            app.update();
        }
        hold(&mut app, KeyCode::Space);
        for _ in 0..15 {
            app.update();
        }
        release(&mut app, KeyCode::Space);
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, row as i32),
            Tile::HardBlock
        );
        app
    }

    /// A small level with a pipe with an enemy at columns 10 and 11
    fn level_with_a_plant() -> Level {
        let mut level = small_level();
        level.set_tile(10, 11, Tile::EnemyPipeTopLeft);
        level.set_tile(11, 11, Tile::EnemyPipeTopRight);
        level.set_tile(10, 12, Tile::EnemyPipeLeft);
        level.set_tile(11, 12, Tile::EnemyPipeRight);
        level
    }

    fn plant(app: &mut App) -> PlantEnemy {
        app.world_mut()
            .query::<&PlantEnemy>()
            .single(app.world())
            .unwrap()
            .clone()
    }

    /// Let the plant be fully out of its pipe
    fn raise_plant(app: &mut App) {
        let mut query = app.world_mut().query::<&mut PlantEnemy>();
        let mut plant = query.single_mut(app.world_mut()).unwrap();
        plant.out = PLANT_HEIGHT;
        plant.phase = crate::plant_enemy::PlantPhase::Up;
        plant.timer = Timer::from_seconds(100.0, TimerMode::Once);
    }

    /// Tests R9.17: a `plant_enemy` is always visible, also when it hides in its pipe
    #[test]
    fn a_pipe_with_an_enemy_has_a_plant_that_comes_out() {
        let mut app = play(&level_with_a_plant());
        assert_eq!(count::<PlantEnemy>(&mut app), 1);
        assert_eq!(plant(&mut app).out, 0.0);
        let hidden = *app
            .world_mut()
            .query_filtered::<&Visibility, With<PlantEnemy>>()
            .single(app.world())
            .unwrap();
        // A plant that hides in its pipe can still be seen, in the space for it in the pipe
        assert_eq!(hidden, Visibility::Inherited);
        // The plant is drawn as big as its image
        let size = app
            .world_mut()
            .query_filtered::<&Sprite, With<PlantEnemy>>()
            .single(app.world())
            .unwrap()
            .custom_size;
        assert_eq!(size, Some(Vec2::new(PLANT_WIDTH, PLANT_HEIGHT)));
        for _ in 0..((crate::plant_enemy::PLANT_HIDDEN_SECONDS / 0.02) as usize + 60) {
            app.update();
        }
        assert!(plant(&mut app).out > 0.0);
    }

    #[test]
    fn a_plant_does_not_come_out_when_the_player_is_on_its_pipe() {
        let mut app = play(&level_with_a_plant());
        let mut body = player_body(&mut app);
        body.position = Vec2::new(11.0 * TILE_SIZE, 4.5 * TILE_SIZE);
        set_player_body(&mut app, body);
        for _ in 0..((crate::plant_enemy::PLANT_HIDDEN_SECONDS / 0.02) as usize + 60) {
            app.update();
        }
        assert_eq!(plant(&mut app).out, 0.0);
    }

    #[test]
    fn jumping_on_a_plant_hurts_the_player() {
        let mut app = play(&level_with_a_plant());
        raise_plant(&mut app);
        app.update();
        let mut body = player_body(&mut app);
        body.position = Vec2::new(11.0 * TILE_SIZE, 4.0 * TILE_SIZE + PLANT_HEIGHT + 6.0);
        body.velocity = Vec2::new(0.0, -100.0);
        set_player_body(&mut app, body);
        for _ in 0..5 {
            app.update();
        }
        assert!(died(&app));
        assert_eq!(count::<PlantEnemy>(&mut app), 1);
    }

    #[test]
    fn a_player_invincible_by_a_star_kills_a_plant() {
        let mut app = play(&level_with_a_plant());
        let player = player_body(&mut app);
        add_star(&mut app, player.position);
        app.update();
        raise_plant(&mut app);
        app.update();
        let mut body = player_body(&mut app);
        body.position = Vec2::new(10.6 * TILE_SIZE, 4.5 * TILE_SIZE);
        set_player_body(&mut app, body);
        for _ in 0..5 {
            app.update();
        }
        assert!(!died(&app));
        assert_eq!(count::<PlantEnemy>(&mut app), 0);
        assert_eq!(count::<StarKillSound>(&mut app), 1);
    }

    /// Tests R7.2: When a brick is bumped from below, it disappears, with a sound effect
    #[test]
    fn bumping_a_brick_makes_it_disappear_with_a_sound() {
        let mut level = small_level();
        level.set_tile(2, 9, Tile::Brick);
        let mut app = play(&level);
        hold(&mut app, KeyCode::Space);
        for _ in 0..15 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 9),
            Tile::Empty
        );
        assert_eq!(count::<BrickSound>(&mut app), 1);
    }

    #[test]
    fn bumping_a_hard_block_does_nothing() {
        let mut level = small_level();
        level.set_tile(2, 9, Tile::HardBlock);
        let mut app = play(&level);
        hold(&mut app, KeyCode::Space);
        for _ in 0..15 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 9),
            Tile::HardBlock
        );
        assert_eq!(count::<BrickSound>(&mut app), 0);
    }

    /// Tests R7.3.1: turn into a regular solid block
    #[test]
    fn bumping_a_question_block_only_makes_it_a_hard_block() {
        let mut app = bump(Tile::Question, 9, false);
        assert_eq!(count::<MagicMushroom>(&mut app), 0);
        assert_eq!(count::<Star>(&mut app), 0);
        assert_eq!(count::<FireFlower>(&mut app), 0);
    }

    /// Tests R7.3.5: the item that a question block creates appears under the block,
    /// so that the player can reach it
    #[test]
    fn the_item_of_a_question_block_appears_under_it() {
        // The block is right above where the player stands: the player gets the extra life
        let mut app = bump(Tile::ExtraLifeBlock, 9, false);
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(app.world().resource::<Players>().lives(), 4);
        // Before, the extra life appeared on top of the block, out of reach
        assert_eq!(count::<ExtraLife>(&mut app), 0);
    }

    /// A small level where the player stands on a tile, at the top of the ground
    fn stand_on(tile: Tile) -> App {
        let mut level = small_level();
        level.set_tile(2, 13, tile);
        play(&level)
    }

    /// Tests R7.3.6: there is a second kind of each question block: the player triggers it
    /// by standing on it and pressing Down, and its item appears above it
    #[test]
    fn a_question_block_up_is_triggered_by_pressing_down_on_it() {
        // Jumping does not trigger it
        let mut app = stand_on(Tile::QuestionUp);
        hold(&mut app, KeyCode::Space);
        for _ in 0..40 {
            app.update();
        }
        release(&mut app, KeyCode::Space);
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 13),
            Tile::QuestionUp
        );
        // Pressing Down on it does: it turns into a regular solid block
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 13),
            Tile::HardBlock
        );
        // The items appear above it, where the player takes them at once
        let mut app = stand_on(Tile::PowerUpBlockUp);
        press(&mut app, KeyCode::ArrowDown);
        app.update();
        assert!(player_body(&mut app).size.y > TILE_SIZE);
        let mut app = stand_on(Tile::StarBlockUp);
        press(&mut app, KeyCode::ArrowDown);
        app.update();
        assert_eq!(count::<StarPower>(&mut app), 1);
        let mut app = stand_on(Tile::ExtraLifeBlockUp);
        press(&mut app, KeyCode::ArrowDown);
        app.update();
        assert_eq!(app.world().resource::<Players>().lives(), 4);
        // Pressing Down elsewhere does nothing
        let mut app = play(&small_level());
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(count::<StarPower>(&mut app), 0);
    }

    /// Tests R7.3.2: if the player is small: create a Magic Mushroom. If the player is big: create a fire flower
    #[test]
    fn a_small_player_bumping_a_power_up_block_makes_a_magic_mushroom() {
        // The item appears under the block, where the player takes it at once
        let mut app = bump(Tile::PowerUpBlock, 9, false);
        app.update();
        assert!(player_body(&mut app).size.y > TILE_SIZE);
        assert_eq!(count::<Solid>(&mut app), 0);
        let mut app = bump(Tile::PowerUpBlock, 8, true);
        app.update();
        assert_eq!(count::<Solid>(&mut app), 1);
    }

    /// Tests R8.4: The fire flower, `fire_flower.svg`, is a flower
    #[test]
    fn a_big_player_bumping_a_power_up_block_makes_a_fire_flower_that_stays_put() {
        let mut app = play(&small_level());
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_fire_flower(
            &mut app.world_mut().commands(),
            &assets,
            Vec2::new(10.5 * TILE_SIZE, 4.5 * TILE_SIZE),
        );
        app.world_mut().flush();
        assert_eq!(count::<FireFlower>(&mut app), 1);
        let mut query = app.world_mut().query_filtered::<&Body, With<FireFlower>>();
        let start = *query.single(app.world()).unwrap();
        for _ in 0..30 {
            app.update();
        }
        let mut query = app.world_mut().query_filtered::<&Body, With<FireFlower>>();
        assert_eq!(query.single(app.world()).unwrap().position, start.position);
    }

    /// Tests R7.3.4: create an extra life
    #[test]
    fn bumping_an_extra_life_block_makes_an_extra_life() {
        for big in [false, true] {
            let mut app = bump(Tile::ExtraLifeBlock, if big { 8 } else { 9 }, big);
            app.update();
            // It appears under the block, where the player takes it at once
            assert_eq!(app.world().resource::<Players>().lives(), 4);
        }
    }

    fn add_extra_life(app: &mut App, position: Vec2) {
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_extra_life(&mut app.world_mut().commands(), &assets, position);
        app.world_mut().flush();
    }

    /// Tests R8.6: The extra life, `extra_life.svg`, is a heart in greens, that moves like a Magic Mushroom
    #[test]
    fn an_extra_life_moves_like_a_magic_mushroom() {
        let mut level = small_level();
        level.set_tile(20, 12, Tile::Empty);
        level.set_tile(14, 12, Tile::PipeLeft);
        let mut app = play(&level);
        add_extra_life(&mut app, Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        let body = |app: &mut App| {
            *app.world_mut()
                .query_filtered::<&Body, With<ExtraLife>>()
                .single(app.world())
                .unwrap()
        };
        app.update();
        assert!(body(&mut app).velocity.x > 0.0);
        for _ in 0..60 {
            app.update();
        }
        assert!(body(&mut app).velocity.x < 0.0);
    }

    #[test]
    fn an_extra_life_that_falls_down_a_pit_disappears() {
        let mut app = play(&small_level());
        add_extra_life(&mut app, Vec2::new(30.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        for _ in 0..100 {
            app.update();
        }
        assert_eq!(count::<ExtraLife>(&mut app), 0);
    }

    /// Tests R6.12: When the player touches an extra life, the player gets one more life, with a sound
    #[test]
    fn touching_an_extra_life_gives_one_more_life() {
        let mut app = play(&small_level());
        assert_eq!(app.world().resource::<Players>().lives(), 3);
        let player = player_body(&mut app);
        add_extra_life(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        assert_eq!(count::<ExtraLife>(&mut app), 0);
        assert_eq!(app.world().resource::<Players>().lives(), 4);
        assert_eq!(count::<ExtraLifeSound>(&mut app), 1);
        // The player does not change
        assert_eq!(player_body(&mut app).size, player.size);
    }

    /// Tests R7.3.3: create a star
    #[test]
    fn bumping_a_star_block_makes_a_star() {
        for big in [false, true] {
            let mut app = bump(Tile::StarBlock, if big { 8 } else { 9 }, big);
            app.update();
            // It appears under the block, where the player takes it at once
            assert_eq!(count::<StarPower>(&mut app), 1);
        }
    }

    fn add_star(app: &mut App, position: Vec2) {
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_star(&mut app.world_mut().commands(), &assets, position);
        app.world_mut().flush();
    }

    fn star_body(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Star>>()
            .single(app.world())
            .unwrap()
    }

    /// Tests R8.5: The star is a 4-point X shaped star: its flattest lines are white, its steepest lines light red
    #[test]
    fn star_moves_to_the_right_jumping() {
        let mut app = play(&small_level());
        let start = Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        add_star(&mut app, start);
        let mut jumps = 0;
        let mut highest = start.y;
        let mut was_rising = false;
        for _ in 0..150 {
            app.update();
            let star = star_body(&mut app);
            highest = highest.max(star.position.y);
            let rising = star.velocity.y > 0.0;
            if rising && !was_rising {
                jumps += 1;
            }
            was_rising = rising;
        }
        assert!(star_body(&mut app).position.x > start.x + TILE_SIZE);
        assert!(highest > start.y + 2.0 * TILE_SIZE);
        assert!(jumps >= 2, "{jumps}");
    }

    #[test]
    fn star_turns_around_at_a_wall() {
        let mut level = small_level();
        level.set_tile(20, 12, Tile::Empty);
        for row in 6..13 {
            level.set_tile(13, row, Tile::HardBlock);
        }
        let mut app = play(&level);
        add_star(&mut app, Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        for _ in 0..60 {
            app.update();
        }
        assert!(star_body(&mut app).velocity.x < 0.0);
    }

    #[test]
    fn star_that_falls_down_a_pit_disappears() {
        let mut app = play(&small_level());
        add_star(&mut app, Vec2::new(30.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        for _ in 0..100 {
            app.update();
        }
        assert_eq!(count::<Star>(&mut app), 0);
    }

    #[test]
    fn items_are_part_of_the_regular_view() {
        let mut app = play(&small_level());
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_star(
            &mut app.world_mut().commands(),
            &assets,
            Vec2::new(100.0, 100.0),
        );
        spawn_fire_flower(
            &mut app.world_mut().commands(),
            &assets,
            Vec2::new(150.0, 100.0),
        );
        app.world_mut().flush();
        add_magic_mushroom(&mut app, Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        add_extra_life(&mut app, Vec2::new(12.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        app.update();
        let root = app
            .world_mut()
            .query_filtered::<Entity, With<RegularView>>()
            .single(app.world())
            .unwrap();
        let mut query = app.world_mut().query_filtered::<&ChildOf, Or<(
            With<MagicMushroom>,
            With<Star>,
            With<FireFlower>,
            With<ExtraLife>,
        )>>();
        let parents: Vec<Entity> = query.iter(app.world()).map(ChildOf::parent).collect();
        assert_eq!(parents, vec![root, root, root, root]);
    }

    #[test]
    fn magic_mushrooms_fall_into_pits() {
        let mut app = play(&small_level());
        add_magic_mushroom(&mut app, Vec2::new(30.5 * TILE_SIZE, DEATH_HEIGHT - 1.0));
        app.update();
        assert_eq!(count::<MagicMushroom>(&mut app), 0);
    }

    /// Tests R6.6: When the player touches a Magic Mushroom, the player grows: twice as tall, and equally wide,
    #[test]
    fn touching_a_magic_mushroom_makes_the_player_twice_as_tall_and_equally_wide() {
        let mut app = play(&small_level());
        let zoom = camera_zoom(&mut app);
        let player = player_body(&mut app);
        add_magic_mushroom(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        assert_eq!(count::<MagicMushroom>(&mut app), 0);
        assert_eq!(count::<GrowSound>(&mut app), 1);
        let tall = Vec2::new(player.size.x, 2.0 * player.size.y);
        assert_eq!(player_body(&mut app).size, tall);
        let mut query = app.world_mut().query_filtered::<&Sprite, With<Player>>();
        assert_eq!(query.single(app.world()).unwrap().custom_size, Some(tall));
        // The player still fills half of the screen's height
        assert!((camera_zoom(&mut app) - 2.0 * zoom).abs() < 0.0001);
    }

    fn walk(app: &mut App, key: KeyCode, updates: usize) {
        hold(app, key);
        for _ in 0..updates {
            app.update();
        }
        release(app, key);
    }

    #[test]
    fn track_turns_clockwise_when_moving_right() {
        let mut app = play(&small_level());
        walk(&mut app, KeyCode::ArrowRight, 3);
        assert!(track(&mut app).distance > 0.0);
    }

    /// Tests R6.4: The outline of the player looks like the continuous track of a tank,
    #[test]
    fn track_moves_as_far_as_the_player() {
        let mut app = play(&small_level());
        let start = player_body(&mut app).position.x;
        walk(&mut app, KeyCode::ArrowRight, 10);
        let moved = player_body(&mut app).position.x - start;
        assert!((track(&mut app).distance - moved).abs() < 0.001);
    }

    #[test]
    fn track_turns_counter_clockwise_when_moving_left() {
        let mut app = play(&small_level());
        walk(&mut app, KeyCode::ArrowLeft, 3);
        assert!(track(&mut app).distance < 0.0);
    }

    #[test]
    fn track_animation_shows_the_frame_of_the_distance() {
        let mut app = play(&small_level());
        walk(&mut app, KeyCode::ArrowRight, 3);
        let frame = track_frame(track(&mut app).distance);
        let expected = app.world().resource::<GameAssets>().player_frames[frame].clone();
        let mut query = app.world_mut().query_filtered::<&Sprite, With<Player>>();
        assert_eq!(query.single(app.world()).unwrap().image, expected);
    }

    /// Tests R6.3: Left of the level there is nothing, so the player falls down when moving there
    #[test]
    fn player_falls_down_left_of_the_level() {
        let mut app = play(&small_level());
        hold(&mut app, KeyCode::ArrowLeft);
        for _ in 0..60 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowLeft);
        // The player fell off the left side, so the player died and the level restarts
        assert!(died(&app));
        wait_for_restart(&mut app);
        assert!(player_body(&mut app).position.x > 0.0);
    }

    /// Tests R6.2: The player is always in the center of the screen, and can move left and right
    #[test]
    fn player_is_always_in_the_center_of_the_screen() {
        let mut app = play(&small_level());
        app.update();
        assert_eq!(camera_position(&mut app), player_body(&mut app).position);
        let mut body = player_body(&mut app);
        body.position = Vec2::new(100.0, 150.0);
        set_player_body(&mut app, body);
        app.update();
        assert_eq!(camera_position(&mut app), player_body(&mut app).position);
    }

    #[test]
    fn player_2_is_drawn_as_drabk() {
        let mut app = play(&small_level());
        let mut players = Players::new(2);
        players.next();
        app.world_mut().insert_resource(players);
        app.update();
        let frames = app.world().resource::<GameAssets>().player_2_frames.clone();
        assert_eq!(frames.len(), crate::assets::TRACK_FRAMES);
        assert!(frames.contains(&player_image(&mut app)));
        // A solid player 2 is drawn as a solid Drabk
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(player).insert(Solid);
        app.update();
        let frames = app
            .world()
            .resource::<GameAssets>()
            .player_2_solid_frames
            .clone();
        assert!(frames.contains(&player_image(&mut app)));
    }

    #[test]
    fn holding_the_run_key_moves_the_player_faster() {
        let walked = {
            let mut app = play(&small_level());
            let start = player_body(&mut app).position.x;
            walk(&mut app, KeyCode::ArrowRight, 30);
            player_body(&mut app).position.x - start
        };
        let ran = {
            let mut app = play(&small_level());
            let start = player_body(&mut app).position.x;
            hold(&mut app, KeyCode::ShiftLeft);
            walk(&mut app, KeyCode::ArrowRight, 30);
            player_body(&mut app).position.x - start
        };
        assert!(ran > 1.4 * walked, "{ran} {walked}");
    }

    /// Tests R3.5: F2 zooms in and F3 zooms out
    #[test]
    fn f2_zooms_in_and_f3_zooms_out() {
        let mut app = play(&small_level());
        let start = camera_zoom(&mut app);
        press(&mut app, KeyCode::F2);
        assert!(camera_zoom(&mut app) < start);
        press(&mut app, KeyCode::F3);
        press(&mut app, KeyCode::F3);
        assert!(camera_zoom(&mut app) > start);
    }

    /// Tests R6.1: The game is zoomed in so that the player fills half of the screen's height
    #[test]
    fn player_fills_half_of_the_screen_height() {
        let mut app = play(&small_level());
        let visible_height = VIEW_HEIGHT * camera_zoom(&mut app);
        assert!((player_body(&mut app).size.y / visible_height - 0.5).abs() < 0.001);
    }

    #[test]
    fn zoom_has_limits() {
        assert_eq!(zoomed(1.0, true), 1.0 / ZOOM_STEP);
        assert_eq!(zoomed(1.0, false), ZOOM_STEP);
        assert_eq!(zoomed(MIN_ZOOM, true), MIN_ZOOM);
        assert_eq!(zoomed(MAX_ZOOM, false), MAX_ZOOM);
    }

    /// Tests R9.2: A sound effect is played when the player jumps on an enemy
    #[test]
    fn stomping_a_walk_enemy_removes_it() {
        let mut app = play(&small_level());
        let walk_enemy = *app
            .world_mut()
            .query_filtered::<&Body, With<WalkEnemy>>()
            .single(app.world())
            .unwrap();
        let mut body = player_body(&mut app);
        body.position = walk_enemy.position + Vec2::new(0.0, 12.0);
        body.velocity = Vec2::new(0.0, -100.0);
        set_player_body(&mut app, body);
        app.update();
        app.update();
        assert_eq!(count::<WalkEnemy>(&mut app), 0);
        assert_eq!(count::<StompSound>(&mut app), 1);
    }

    /// Wait until the level restarted after the player died,
    /// after the 'Start level' screen
    fn wait_for_restart(app: &mut App) {
        for _ in 0..((DEATH_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(app), AppState::LevelStart);
        for _ in 0..((crate::level_start::LEVEL_START_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(app), AppState::Playing);
    }

    #[test]
    fn dying_costs_a_life_and_without_lives_left_the_game_is_over() {
        let mut app = play(&small_level());
        app.world_mut().insert_resource(Death::new());
        wait_for_restart(&mut app);
        assert_eq!(app.world().resource::<Players>().lives(), 2);
        app.world_mut().resource_mut::<Players>().lives[0] = 0;
        app.world_mut().insert_resource(Death::new());
        for _ in 0..((DEATH_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::GameOver);
    }

    #[test]
    fn with_two_players_the_other_player_plays_after_a_death() {
        let mut app = play(&small_level());
        let mut players = Players::new(2);
        players.levels[1] = 7;
        app.world_mut().insert_resource(players);
        app.world_mut().insert_resource(Death::new());
        for _ in 0..((DEATH_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::LevelStart);
        assert_eq!(app.world().resource::<Players>().number(), 2);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(7));
    }

    fn died(app: &App) -> bool {
        app.world().get_resource::<Death>().is_some()
    }

    #[test]
    fn walking_into_a_walk_enemy_kills_the_player() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position.x = 20.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..5 {
            app.update();
        }
        assert!(died(&app));
        wait_for_restart(&mut app);
        assert!(!died(&app));
        assert!(player_body(&mut app).position.x < 10.0 * TILE_SIZE);
    }

    /// Tests R10.15: When the player dies, the 2D view is shown for 5 seconds,
    #[test]
    fn dying_shows_the_regular_view_and_you_died_and_plays_the_death_song() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position = Vec2::new(30.5 * TILE_SIZE, DEATH_HEIGHT - 1.0);
        set_player_body(&mut app, body);
        app.update();
        app.update();
        assert!(died(&app));
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
        let mut query = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, With<DeathText>>();
        assert_eq!(query.single(app.world()).unwrap().0, DEATH_TEXT);
        assert_eq!(count::<DeathMusic>(&mut app), 1);
    }

    #[test]
    fn player_cannot_move_while_dead() {
        let mut app = play(&small_level());
        app.world_mut().insert_resource(Death::new());
        app.update();
        let start = player_body(&mut app).position;
        walk(&mut app, KeyCode::ArrowRight, 10);
        assert_eq!(player_body(&mut app).position, start);
    }

    #[test]
    fn level_restarts_5_seconds_after_dying() {
        let mut app = play(&small_level());
        app.world_mut().insert_resource(Death::new());
        for _ in 0..((DEATH_SECONDS / 0.02) as usize - 10) {
            app.update();
        }
        assert!(died(&app));
        for _ in 0..15 {
            app.update();
        }
        assert_eq!(state(&app), AppState::LevelStart);
        for _ in 0..((crate::level_start::LEVEL_START_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert!(!died(&app));
        assert_eq!(count::<DeathText>(&mut app), 0);
        assert_eq!(regular_view_visibility(&mut app), Visibility::Hidden);
    }

    #[test]
    fn escape_while_dead_goes_back_to_the_menu() {
        let mut app = play(&small_level());
        app.world_mut().insert_resource(Death::new());
        app.update();
        press(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), AppState::Menu);
        assert!(!died(&app));
    }

    /// Make the player big, then let it walk into a `walk_enemy`
    fn hit_big_player() -> App {
        let mut app = play(&small_level());
        let player = player_body(&mut app);
        add_magic_mushroom(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        let mut body = player_body(&mut app);
        body.position.x = 20.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..3 {
            app.update();
        }
        app
    }

    fn add_fire_flower(app: &mut App, position: Vec2) {
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_fire_flower(&mut app.world_mut().commands(), &assets, position);
        app.world_mut().flush();
    }

    /// A big player that has touched a fire flower
    fn fire_player() -> App {
        let mut app = play(&small_level());
        let player = player_body(&mut app);
        add_magic_mushroom(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        let big = player_body(&mut app);
        add_fire_flower(&mut app, big.position + Vec2::new(4.0, 0.0));
        app.update();
        assert_eq!(player_body(&mut app).size, big.size);
        app
    }

    /// The image of the player
    fn player_image(app: &mut App) -> Handle<Image> {
        app.world_mut()
            .query_filtered::<&Sprite, With<Player>>()
            .single(app.world())
            .unwrap()
            .image
            .clone()
    }

    fn is_solid(app: &mut App) -> bool {
        app.world_mut()
            .query_filtered::<(), (With<Player>, With<Solid>)>()
            .iter(app.world())
            .count()
            == 1
    }

    /// Tests R6.7.1: the player can shoot fire balls, by pressing the Run key.
    /// A fire ball moves forward, bouncing over the ground, and kills the first enemy it hits.
    /// There are at most 2 fire balls at the same time
    #[test]
    fn a_solid_player_shoots_fire_balls_that_kill_enemies() {
        // A big player that is not solid shoots no fire balls
        let mut app = play(&small_level());
        let player = player_body(&mut app);
        add_magic_mushroom(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        press(&mut app, KeyCode::ShiftLeft);
        assert_eq!(count::<FireBall>(&mut app), 0);

        let mut app = fire_player();
        assert_eq!(count::<WalkEnemy>(&mut app), 1);
        press(&mut app, KeyCode::ShiftLeft);
        assert_eq!(count::<FireBall>(&mut app), 1);
        let ball = *app
            .world_mut()
            .query_filtered::<&Body, With<FireBall>>()
            .single(app.world())
            .unwrap();
        // It moves forward, to the right, where the player looks at
        assert!(ball.velocity.x > 0.0);
        press(&mut app, KeyCode::ShiftLeft);
        press(&mut app, KeyCode::ShiftLeft);
        assert_eq!(count::<FireBall>(&mut app), 2);
        // It bounces over the ground
        let mut highest = f32::MIN;
        let mut lowest = f32::MAX;
        for _ in 0..30 {
            app.update();
            if let Some(ball) = app
                .world_mut()
                .query_filtered::<&Body, With<FireBall>>()
                .iter(app.world())
                .next()
            {
                highest = highest.max(ball.velocity.y);
                lowest = lowest.min(ball.velocity.y);
            }
        }
        assert!(highest > 0.0 && lowest < 0.0);
        // It kills the walk_enemy, and disappears
        for _ in 0..200 {
            app.update();
        }
        assert_eq!(count::<WalkEnemy>(&mut app), 0);
        assert!(count::<FireBall>(&mut app) < 2);
    }

    /// Fire balls kill a `plant_enemy` that is out of its pipe, and other enemies
    #[test]
    fn fire_balls_kill_plants_and_other_enemies() {
        let mut app = play(&level_with_a_plant());
        raise_plant(&mut app);
        let assets = app.world().resource::<GameAssets>().clone();
        let plant_body = *app
            .world_mut()
            .query_filtered::<&Body, With<PlantEnemy>>()
            .single(app.world())
            .unwrap();
        let exposed = plant(&mut app).exposed(plant_body.position.x).unwrap();
        spawn_fire_ball(
            &mut app.world_mut().commands(),
            &assets,
            exposed.position,
            1.0,
        );
        let shell_position = Vec2::new(25.5 * TILE_SIZE, 12.5 * TILE_SIZE);
        let shell = crate::enemies::spawn_enemy(
            &mut app.world_mut().commands(),
            &assets,
            crate::enemies::EnemyKind::Shell,
            shell_position,
        );
        spawn_fire_ball(
            &mut app.world_mut().commands(),
            &assets,
            shell_position,
            1.0,
        );
        app.world_mut().flush();
        app.update();
        assert_eq!(count::<PlantEnemy>(&mut app), 0);
        assert!(app.world().get_entity(shell).is_err());
        assert_eq!(count::<FireBall>(&mut app), 0);
    }

    /// A fire ball disappears when it hits a wall, or leaves the level
    #[test]
    fn a_fire_ball_disappears_at_a_wall() {
        let mut app = fire_player();
        let player = player_body(&mut app);
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_fire_ball(
            &mut app.world_mut().commands(),
            &assets,
            player.position,
            -1.0,
        );
        app.world_mut().flush();
        // The player is at column 2: the ball goes left, out of the level
        for _ in 0..100 {
            app.update();
        }
        assert_eq!(count::<FireBall>(&mut app), 0);
    }

    /// Tests R6.7.3: when the player touches another fire flower, the fire flower disappears,
    #[test]
    fn a_big_player_touching_a_fire_flower_stays_big_and_is_drawn_solid() {
        let mut app = fire_player();
        assert_eq!(count::<FireFlower>(&mut app), 0);
        assert!(is_solid(&mut app));
        app.update();
        let frames = app
            .world()
            .resource::<GameAssets>()
            .player_solid_frames
            .clone();
        assert!(frames.contains(&player_image(&mut app)));
        // Touching another fire flower removes it, and does nothing else
        let body = player_body(&mut app);
        add_fire_flower(&mut app, body.position);
        app.update();
        assert_eq!(count::<FireFlower>(&mut app), 0);
        assert!(is_solid(&mut app));
        assert_eq!(player_body(&mut app).size, body.size);
    }

    /// Tests R6.7: When a big player touches a fire flower, the player is drawn solid (filled in),
    #[test]
    fn a_solid_player_keeps_its_moving_outline() {
        let mut app = fire_player();
        app.update();
        let frames = app
            .world()
            .resource::<GameAssets>()
            .player_solid_frames
            .clone();
        let before = player_image(&mut app);
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..20 {
            app.update();
        }
        let after = player_image(&mut app);
        assert_ne!(after, before);
        assert!(frames.contains(&after));
    }

    /// Tests R6.8: When a small player takes a fire flower, the player becomes big only
    #[test]
    fn a_small_player_taking_a_fire_flower_becomes_big_only() {
        let mut app = play(&small_level());
        let player = player_body(&mut app);
        add_fire_flower(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        assert_eq!(count::<FireFlower>(&mut app), 0);
        assert_eq!(player_body(&mut app).size.y, 2.0 * player.size.y);
        assert!(!is_solid(&mut app));
    }

    /// Tests R6.7.2: when the player gets hit, the player becomes big
    #[test]
    fn a_hurt_solid_player_only_stops_being_solid() {
        let mut app = fire_player();
        let mut body = player_body(&mut app);
        let big_size = body.size;
        body.position.x = 20.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..3 {
            app.update();
        }
        assert!(!died(&app));
        assert_eq!(player_body(&mut app).size, big_size);
        assert!(!is_solid(&mut app));
        assert!(invincible(&mut app));
        assert_eq!(count::<HitSound>(&mut app), 1);
    }

    /// The time left of the invincibility a star gave, in seconds
    fn star_power_left(app: &mut App) -> Option<f32> {
        app.world_mut()
            .query_filtered::<&StarPower, With<Player>>()
            .iter(app.world())
            .next()
            .map(|star_power| star_power.0.remaining_secs())
    }

    /// A player that has touched a star
    fn star_player() -> App {
        let mut app = play(&small_level());
        let player = player_body(&mut app);
        add_star(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        app
    }

    /// Tests R6.10: When the player touches a star, the star disappears
    #[test]
    fn touching_a_star_removes_it_and_makes_the_player_invincible_for_10_seconds() {
        let mut app = star_player();
        assert_eq!(count::<Star>(&mut app), 0);
        let left = star_power_left(&mut app).unwrap();
        assert!(left > STAR_POWER_SECONDS - 0.1 && left <= STAR_POWER_SECONDS);
        assert_eq!(STAR_POWER_SECONDS, 10.0);
        for _ in 0..((STAR_POWER_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(star_power_left(&mut app), None);
    }

    /// Tests R6.11: When the player touches a star while invincible, the star disappears,
    #[test]
    fn touching_a_star_while_invincible_restarts_the_invincibility() {
        let mut app = star_player();
        for _ in 0..100 {
            app.update();
        }
        assert!(star_power_left(&mut app).unwrap() < STAR_POWER_SECONDS - 1.0);
        let player = player_body(&mut app);
        add_star(&mut app, player.position);
        app.update();
        assert_eq!(count::<Star>(&mut app), 0);
        assert!(star_power_left(&mut app).unwrap() > STAR_POWER_SECONDS - 0.1);
    }

    /// Tests R6.10.2: the player sprite flickers bright to indicate the invincibility
    #[test]
    fn while_invincible_by_a_star_music_plays_and_the_player_flickers_bright() {
        let mut app = star_player();
        assert_eq!(count::<StarPowerMusic>(&mut app), 1);
        let mut colors = std::collections::HashSet::new();
        for _ in 0..20 {
            app.update();
            let color = app
                .world_mut()
                .query_filtered::<&Sprite, With<Player>>()
                .single(app.world())
                .unwrap()
                .color;
            colors.insert(format!("{color:?}"));
        }
        assert_eq!(colors.len(), 2);
        for _ in 0..((STAR_POWER_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(count::<StarPowerMusic>(&mut app), 0);
        let color = app
            .world_mut()
            .query_filtered::<&Sprite, With<Player>>()
            .single(app.world())
            .unwrap()
            .color;
        assert_eq!(color, Color::WHITE);
    }

    /// Tests R6.10.1: music plays to indicate the invincibility
    #[test]
    fn star_music_stops_when_the_player_dies_or_clears_the_level() {
        let mut app = star_player();
        app.world_mut().insert_resource(Death::new());
        app.update();
        assert_eq!(count::<StarPowerMusic>(&mut app), 0);
        let mut app = star_player();
        app.world_mut().insert_resource(LevelCleared::new());
        app.update();
        assert_eq!(count::<StarPowerMusic>(&mut app), 0);
    }

    /// Tests R6.10.3: whenever the player touches an enemy, the enemy dies,
    #[test]
    fn while_invincible_by_a_star_touching_an_enemy_kills_it_with_a_sound() {
        let mut app = star_player();
        let mut body = player_body(&mut app);
        body.position.x = 20.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..3 {
            app.update();
        }
        assert!(!died(&app));
        assert_eq!(count::<WalkEnemy>(&mut app), 0);
        assert_eq!(count::<StarKillSound>(&mut app), 1);
        assert_eq!(player_body(&mut app).size, body.size);
    }

    fn invincible(app: &mut App) -> bool {
        app.world_mut()
            .query_filtered::<(), (With<Player>, With<Invincible>)>()
            .iter(app.world())
            .count()
            == 1
    }

    fn player_visibility(app: &mut App) -> Visibility {
        *app.world_mut()
            .query_filtered::<&Visibility, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    /// Tests R6.9: When a big player is hit, the player becomes small again
    #[test]
    fn hit_big_player_becomes_small_and_invincible() {
        let mut app = hit_big_player();
        assert!(!died(&app));
        assert_eq!(player_body(&mut app).size, Vec2::splat(TILE_SIZE));
        assert!(invincible(&mut app));
        assert_eq!(count::<HitSound>(&mut app), 1);
        // Touching the enemy again while invincible does nothing
        for _ in 0..10 {
            app.update();
        }
        assert!(!died(&app));
    }

    #[test]
    fn invincible_player_flickers_for_5_seconds() {
        let mut app = hit_big_player();
        let mut visibilities = std::collections::HashSet::new();
        for _ in 0..20 {
            app.update();
            visibilities.insert(format!("{:?}", player_visibility(&mut app)));
        }
        assert_eq!(visibilities.len(), 2);
        // Move away from the enemy, then wait until the invincibility is over
        let mut body = player_body(&mut app);
        body.position.x = 5.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..((INVINCIBLE_SECONDS / 0.02) as usize) {
            app.update();
        }
        assert!(!invincible(&mut app));
        assert_eq!(player_visibility(&mut app), Visibility::Inherited);
    }

    /// A small level that ends with finish blocks
    fn level_with_finish() -> Level {
        let mut level = small_level();
        level.set_tile(5, 13, Tile::Finish);
        level
    }

    fn cleared(app: &App) -> bool {
        app.world().get_resource::<LevelCleared>().is_some()
    }

    /// Tests R10.18: When the player stands on a finish block, a 5 second happy song plays
    #[test]
    fn standing_on_a_finish_block_clears_the_level() {
        let mut app = play(&level_with_finish());
        assert!(!cleared(&app));
        walk(&mut app, KeyCode::ArrowRight, 30);
        assert!(cleared(&app));
        assert_eq!(count::<LevelClearedMusic>(&mut app), 1);
        // The player cannot move while the happy song plays
        let start = player_body(&mut app).position;
        walk(&mut app, KeyCode::ArrowRight, 10);
        assert_eq!(player_body(&mut app).position, start);
    }

    /// Tests R3.9: In debug mode, F5 gives the player an extra life
    #[test]
    fn in_debug_mode_f5_gives_an_extra_life() {
        let mut app = play(&small_level());
        app.update();
        let lives = |app: &App| app.world().resource::<Players>().lives();
        assert_eq!(lives(&app), 3);
        // Not outside of debug mode
        press(&mut app, KeyCode::F5);
        assert_eq!(lives(&app), 3);
        app.world_mut().resource_mut::<crate::debug::DebugMode>().0 = true;
        press(&mut app, KeyCode::F5);
        assert_eq!(lives(&app), 4);
        // The lives shown are updated too
        app.update();
        let shown = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, With<LivesText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert_eq!(shown, "4x");
    }

    /// Tests R3.6: F4 skips to the next level directly, without delay: without the 'Start level' screen
    #[test]
    fn pressing_f4_skips_to_the_next_level_directly() {
        let mut app = play(&small_level());
        app.update();
        press(&mut app, KeyCode::F4);
        app.update();
        app.update();
        assert!(!cleared(&app));
        assert_eq!(count::<LevelClearedMusic>(&mut app), 0);
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(2));
        // Level 2 is played: it is wider than the small level
        assert!(app.world().resource::<CurrentLevel>().0.width() > small_level().width());
        assert_eq!(count::<Player>(&mut app), 1);
    }

    #[test]
    fn clearing_a_level_starts_the_next_level() {
        let mut app = play(&level_with_finish());
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(1));
        app.world_mut().insert_resource(LevelCleared::new());
        for _ in 0..((LEVEL_CLEARED_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::LevelStart);
        assert!(!cleared(&app));
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(2));
        assert_eq!(
            app.world().resource::<LevelPath>().0,
            PathBuf::from(level_path(2))
        );
    }

    #[test]
    fn with_two_players_the_other_player_plays_after_clearing_a_level() {
        let mut app = play(&level_with_finish());
        app.world_mut().insert_resource(Players::new(2));
        app.world_mut().insert_resource(LevelCleared::new());
        for _ in 0..((LEVEL_CLEARED_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::LevelStart);
        let players = app.world().resource::<Players>();
        assert_eq!(players.number(), 2);
        assert_eq!(players.levels, [2, 1]);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(1));
    }

    #[test]
    fn going_to_the_menu_starts_again_at_level_1() {
        let mut app = play(&level_with_finish());
        app.world_mut().insert_resource(LevelNumber(5));
        go_to(&mut app, AppState::Menu);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(1));
        assert_eq!(
            app.world().resource::<LevelPath>().0,
            LevelPath::default().0
        );
    }

    /// Tests R10.19: Clearing the last level shows the 'Game Won' screen: it shows that the player
    #[test]
    fn clearing_the_last_level_wins_the_game() {
        let mut app = play(&level_with_finish());
        app.world_mut().insert_resource(LevelNumber(LEVEL_COUNT));
        app.world_mut().insert_resource(LevelCleared::new());
        for _ in 0..((LEVEL_CLEARED_SECONDS / 0.02) as usize - 10) {
            app.update();
        }
        assert_eq!(state(&app), AppState::Playing);
        for _ in 0..15 {
            app.update();
        }
        assert_eq!(state(&app), AppState::GameWon);
        assert!(!cleared(&app));
    }

    #[test]
    fn level_cleared_has_a_default() {
        assert_eq!(
            LevelCleared::default().0.duration().as_secs_f32(),
            LEVEL_CLEARED_SECONDS
        );
    }

    #[test]
    fn death_has_a_default() {
        assert_eq!(Death::default().0.duration().as_secs_f32(), DEATH_SECONDS);
    }

    #[test]
    fn falling_into_a_pit_kills_the_player() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position = Vec2::new(30.5 * TILE_SIZE, DEATH_HEIGHT - 1.0);
        set_player_body(&mut app, body);
        app.update();
        app.update();
        assert!(died(&app));
        wait_for_restart(&mut app);
        assert!(player_body(&mut app).position.x < 10.0 * TILE_SIZE);
    }

    #[test]
    fn walk_enemies_fall_into_pits() {
        let mut level = small_level();
        level.set_tile(20, 12, Tile::Empty);
        level.set_tile(33, 12, Tile::WalkEnemy);
        let mut app = play(&level);
        let mut body = player_body(&mut app);
        body.position.x = 25.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..100 {
            app.update();
        }
        assert_eq!(count::<WalkEnemy>(&mut app), 0);
    }

    #[test]
    fn walk_enemies_far_away_do_not_move() {
        let mut level = small_level();
        level.set_tile(20, 12, Tile::Empty);
        level.set_tile(39, 12, Tile::WalkEnemy);
        let mut app = play(&level);
        app.update();
        let walk_enemy = *app
            .world_mut()
            .query_filtered::<&Body, With<WalkEnemy>>()
            .single(app.world())
            .unwrap();
        assert_eq!(walk_enemy.position.x, 39.5 * TILE_SIZE);
    }

    /// Tests R3.7: Escape goes back to the main menu
    #[test]
    fn escape_goes_back_to_the_menu() {
        let mut app = play(&small_level());
        press(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), AppState::Menu);
        app.update();
        // The level of the game is gone: the menu shows its own level
        let players = app
            .world_mut()
            .query_filtered::<(), (With<Player>, Without<Flying>)>()
            .iter(app.world())
            .count();
        assert_eq!(players, 0);
        assert_eq!(app.world().resource::<CurrentLevel>().0.height(), 18);
    }

    #[test]
    fn controls_follow_the_keys() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::ArrowRight);
        keys.press(KeyCode::Space);
        keys.press(KeyCode::ShiftLeft);
        let bindings = KeyBindings::default();
        assert_eq!(
            read_controls(&keys, &bindings),
            Controls {
                left: false,
                right: true,
                jump: true,
                run: true
            }
        );
        // The keys can be changed
        let mut bindings = KeyBindings::default();
        bindings.set(Action::Left, KeyCode::KeyJ);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyJ);
        assert!(read_controls(&keys, &bindings).left);
    }
}
