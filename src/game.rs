//! Playing a level.

use crate::MainCamera;
use crate::app_state::{AppState, escape_to_menu};
use crate::assets::{GameAssets, TileCell, refresh_tiles, spawn_tiles, sprite_of, track_frame};
use crate::debug::DebugMode;
use crate::level::{Level, TILE_SIZE, Tile, level_path};
use crate::physics::{
    BOUNCE_SPEED, Body, CROSS_SPEED, Contact, Controls, apply_controls, contact, step, tile_center,
    walk_step, walk_step_at,
};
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
/// How much one zoom step changes the size of what is shown
pub const ZOOM_STEP: f32 = 1.25;
/// The smallest zoom: things are shown at most this many times bigger
pub const MIN_ZOOM: f32 = DEFAULT_ZOOM / 4.0;
/// The biggest zoom: things are shown at most this many times smaller
pub const MAX_ZOOM: f32 = 4.0;

/// Everything that is not shown in the Nsana View: the tiles and the enemies.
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

/// A cross: an item that comes out of a question block.
/// When the player touches it, the player gets twice as big
#[derive(Component, Debug)]
pub struct Cross {
    /// -1.0 for moving left, 1.0 for moving right
    pub direction: f32,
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

pub struct GamePlayPlugin;

impl Plugin for GamePlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelPath>()
            .add_systems(OnEnter(AppState::Playing), setup_level)
            .add_systems(OnExit(AppState::Playing), remove_level)
            .add_systems(
                Update,
                (
                    (
                        player_controls,
                        move_player,
                        move_walk_enemies,
                        move_crosses,
                        enemy_contacts,
                        cross_contacts,
                        check_fall,
                    )
                        .chain(),
                    (
                        update_tile_sprites.run_if(resource_exists_and_changed::<CurrentLevel>),
                        sync_transforms,
                        drive_track,
                        follow_player,
                        zoom,
                        show_regular_view,
                        escape_to_menu,
                    ),
                )
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<CurrentLevel>),
            );
    }
}

/// Load the level, spawn the player, the enemies and the tiles
fn setup_level(
    mut commands: Commands,
    level_path: Res<LevelPath>,
    assets: Res<GameAssets>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let mut level = match Level::load(&level_path.0) {
        Ok(level) => level,
        Err(error) => {
            error!("Cannot load level {}: {error}", level_path.0.display());
            next_state.set(AppState::Menu);
            return;
        }
    };
    let regular_view = commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            RegularView,
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    for (column, row) in level.find(Tile::PlayerStart) {
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            Player::default(),
            Track::default(),
            Body::new(tile_center(&level, column, row), Vec2::splat(TILE_SIZE)),
            sprite_of(&assets.player_frames[0]),
            Transform::from_translation(tile_center(&level, column, row).extend(2.0)),
        ));
        level.set_tile(column, row, Tile::Empty);
    }
    for (column, row) in level.find(Tile::WalkEnemy) {
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            ChildOf(regular_view),
            WalkEnemy { direction: -1.0 },
            Body::new(tile_center(&level, column, row), Vec2::splat(TILE_SIZE)),
            sprite_of(&assets.walk_enemy),
            Transform::from_translation(tile_center(&level, column, row).extend(1.0)),
        ));
        level.set_tile(column, row, Tile::Empty);
    }
    spawn_tiles(&mut commands, &level, &assets, regular_view);
    commands.insert_resource(CurrentLevel(level));
}

fn remove_level(mut commands: Commands) {
    commands.remove_resource::<CurrentLevel>();
}

/// The controls from the keys pressed
pub fn read_controls(keys: &ButtonInput<KeyCode>) -> Controls {
    Controls {
        left: keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]),
        right: keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD]),
        jump: keys.any_pressed([KeyCode::Space, KeyCode::ArrowUp, KeyCode::KeyW]),
    }
}

fn player_controls(keys: Res<ButtonInput<KeyCode>>, mut players: Query<(&mut Body, &Player)>) {
    let controls = read_controls(&keys);
    for (mut body, player) in &mut players {
        apply_controls(&mut body.velocity, controls, player.on_ground);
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
        if let Some((column, row)) = result.bumped
            && level.0.tile(column, row) == Tile::Question
        {
            level
                .0
                .set_tile(column as usize, row as usize, Tile::HardBlock);
            let above = tile_center(&level.0, column as usize, row as usize) + Vec2::Y * TILE_SIZE;
            spawn_cross(&mut commands, &assets, above);
        }
    }
}

/// Spawn a cross, that starts moving to the right
pub fn spawn_cross(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Cross { direction: 1.0 },
        Track::default(),
        Body::new(position, Vec2::splat(TILE_SIZE)),
        sprite_of(&assets.cross_frames[0]),
        Transform::from_translation(position.extend(1.5)),
    ));
}

/// Crosses move, turn around at walls and fall down
fn move_crosses(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<CurrentLevel>,
    mut crosses: Query<(Entity, &mut Body, &mut Cross), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (entity, mut body, mut cross) in &mut crosses {
        walk_step_at(
            &mut body,
            &mut cross.direction,
            CROSS_SPEED,
            &level.0,
            delta_seconds,
        );
        if body.position.y < DEATH_HEIGHT {
            commands.entity(entity).despawn();
        }
    }
}

/// When the player touches a cross, the player gets twice as big,
/// and the camera zooms out, so that the player fills as much of the screen as before
fn cross_contacts(
    mut commands: Commands,
    mut players: Query<(&mut Body, &mut Sprite), With<Player>>,
    crosses: Query<(Entity, &Body), (With<Cross>, Without<Player>)>,
    mut projections: Query<&mut Projection, With<MainCamera>>,
) {
    for (mut player, mut sprite) in &mut players {
        for (entity, cross) in &crosses {
            if player.overlaps(cross) {
                commands.entity(entity).despawn();
                player.position.y += player.size.y / 2.0;
                player.size *= 2.0;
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
                commands.entity(entity).despawn();
            }
        }
    }
}

fn enemy_contacts(
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
    mut players: Query<&mut Body, With<Player>>,
    walk_enemies: Query<(Entity, &Body), (With<WalkEnemy>, Without<Player>)>,
) {
    for mut player in &mut players {
        for (entity, walk_enemy) in &walk_enemies {
            match contact(&player, walk_enemy) {
                Contact::Stomp => {
                    commands.entity(entity).despawn();
                    player.velocity.y = BOUNCE_SPEED;
                }
                Contact::Hurt => next_state.set(AppState::Playing),
                Contact::None => {}
            }
        }
    }
}

/// Restart when the player falls into a pit
fn check_fall(players: Query<&Body, With<Player>>, mut next_state: ResMut<NextState<AppState>>) {
    for body in &players {
        if body.position.y < DEATH_HEIGHT {
            next_state.set(AppState::Playing);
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

/// The track of the player or a cross turns with its speed:
/// clockwise when moving to the right, counter-clockwise when moving to the left
fn drive_track(
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut tracks: Query<(&Body, &mut Track, &mut Sprite, Has<Cross>)>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (body, mut track, mut sprite, is_cross) in &mut tracks {
        track.distance += body.velocity.x * delta_seconds;
        let frames = if is_cross {
            &assets.cross_frames
        } else {
            &assets.player_frames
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
pub fn zoomed(zoom: f32, zoom_in: bool) -> f32 {
    let new_zoom = if zoom_in {
        zoom / ZOOM_STEP
    } else {
        zoom * ZOOM_STEP
    };
    new_zoom.clamp(MIN_ZOOM, MAX_ZOOM)
}

/// The regular view is only shown in debug mode
fn show_regular_view(
    debug_mode: Res<DebugMode>,
    mut views: Query<&mut Visibility, With<RegularView>>,
) {
    for mut visibility in &mut views {
        *visibility = if debug_mode.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

/// 'Q' zooms in, 'E' zooms out
fn zoom(
    keys: Res<ButtonInput<KeyCode>>,
    mut projections: Query<&mut Projection, With<MainCamera>>,
) {
    for mut projection in &mut projections {
        if let Projection::Orthographic(orthographic) = &mut *projection {
            if keys.just_pressed(KeyCode::KeyQ) {
                orthographic.scale = zoomed(orthographic.scale, true);
            }
            if keys.just_pressed(KeyCode::KeyE) {
                orthographic.scale = zoomed(orthographic.scale, false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    /// A level with a floor, a player start, a walk_enemy and a pit.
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
        let parents: Vec<Entity> = query
            .iter(app.world())
            .map(|child_of| child_of.parent())
            .collect();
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

    #[test]
    fn playing_level_1_spawns_player_enemies_and_tiles() {
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        assert_eq!(count::<Player>(&mut app), 1);
        assert!(count::<WalkEnemy>(&mut app) > 10);
        assert_eq!(count::<TileCell>(&mut app), 212 * 15);
    }

    #[test]
    fn there_is_no_score_or_other_text_while_playing() {
        let mut app = play(&small_level());
        let mut query = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, Without<crate::debug::DebugText>>();
        assert_eq!(query.iter(app.world()).count(), 0);
    }

    #[test]
    fn markers_are_removed_from_the_played_level() {
        let app = play(&small_level());
        let level = &app.world().resource::<CurrentLevel>().0;
        assert!(level.find(Tile::PlayerStart).is_empty());
        assert!(level.find(Tile::WalkEnemy).is_empty());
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

    fn add_cross(app: &mut App, position: Vec2) {
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_cross(&mut app.world_mut().commands(), &assets, position);
        app.world_mut().flush();
    }

    fn cross_body(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Cross>>()
            .single(app.world())
            .unwrap()
    }

    #[test]
    fn bumping_a_question_block_makes_a_cross() {
        let mut level = small_level();
        level.set_tile(2, 9, Tile::Question);
        let mut app = play(&level);
        hold(&mut app, KeyCode::Space);
        for _ in 0..15 {
            app.update();
        }
        release(&mut app, KeyCode::Space);
        assert_eq!(count::<Cross>(&mut app), 1);
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 9),
            Tile::HardBlock
        );
    }

    #[test]
    fn cross_moves_right_and_turns_around_at_a_wall() {
        let mut level = small_level();
        level.set_tile(20, 12, Tile::Empty);
        level.set_tile(14, 12, Tile::PipeLeft);
        let mut app = play(&level);
        add_cross(&mut app, Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        app.update();
        assert!(cross_body(&mut app).velocity.x > 0.0);
        for _ in 0..60 {
            app.update();
        }
        assert!(cross_body(&mut app).velocity.x < 0.0);
    }

    #[test]
    fn cross_track_turns_when_it_moves() {
        let mut app = play(&small_level());
        add_cross(&mut app, Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        for _ in 0..5 {
            app.update();
        }
        let mut query = app
            .world_mut()
            .query_filtered::<(&Track, &Sprite), With<Cross>>();
        let (track, sprite) = query.single(app.world()).unwrap();
        assert!(track.distance > 0.0);
        let expected =
            app.world().resource::<GameAssets>().cross_frames[track_frame(track.distance)].clone();
        assert_eq!(sprite.image, expected);
    }

    #[test]
    fn crosses_fall_into_pits() {
        let mut app = play(&small_level());
        add_cross(&mut app, Vec2::new(30.5 * TILE_SIZE, DEATH_HEIGHT - 1.0));
        app.update();
        assert_eq!(count::<Cross>(&mut app), 0);
    }

    #[test]
    fn touching_a_cross_makes_the_player_twice_as_big() {
        let mut app = play(&small_level());
        let zoom = camera_zoom(&mut app);
        let player = player_body(&mut app);
        add_cross(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        assert_eq!(count::<Cross>(&mut app), 0);
        assert_eq!(count::<GrowSound>(&mut app), 1);
        assert_eq!(player_body(&mut app).size, 2.0 * player.size);
        let mut query = app.world_mut().query_filtered::<&Sprite, With<Player>>();
        assert_eq!(
            query.single(app.world()).unwrap().custom_size,
            Some(2.0 * player.size)
        );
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
    fn q_zooms_in_and_e_zooms_out() {
        let mut app = play(&small_level());
        let start = camera_zoom(&mut app);
        press(&mut app, KeyCode::KeyQ);
        assert!(camera_zoom(&mut app) < start);
        press(&mut app, KeyCode::KeyE);
        press(&mut app, KeyCode::KeyE);
        assert!(camera_zoom(&mut app) > start);
    }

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
    }

    /// Wait until the level restarted after the player died
    fn wait_for_restart(app: &mut App) {
        for _ in 0..((DEATH_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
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
        wait_for_restart(&mut app);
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

    /// Make the player big, then let it walk into a walk_enemy
    fn hit_big_player() -> App {
        let mut app = play(&small_level());
        let player = player_body(&mut app);
        add_cross(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        let mut body = player_body(&mut app);
        body.position.x = 20.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..3 {
            app.update();
        }
        app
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

    #[test]
    fn escape_goes_back_to_the_menu() {
        let mut app = play(&small_level());
        press(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), AppState::Menu);
        assert_eq!(count::<Player>(&mut app), 0);
        assert!(app.world().get_resource::<CurrentLevel>().is_none());
    }

    #[test]
    fn controls_follow_the_keys() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyD);
        keys.press(KeyCode::KeyW);
        let controls = read_controls(&keys);
        assert_eq!(
            controls,
            Controls {
                left: false,
                right: true,
                jump: true
            }
        );
    }
}
