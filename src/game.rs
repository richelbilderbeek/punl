//! Playing a level.

use crate::MainCamera;
use crate::app_state::{AppState, escape_to_menu, return_to_menu, screen};
use crate::assets::{GameAssets, TileCell, refresh_tiles, spawn_tiles, sprite_of};
use crate::level::{Level, TILE_SIZE, Tile, level_path};
use crate::physics::{
    BOUNCE_SPEED, Body, Contact, Controls, apply_controls, contact, step, tile_center,
    touches_tile, walk_step,
};
use crate::svg::{OutlinedText, TEXT_COLOR, outlined_text, outlined_text_image};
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

/// The player
#[derive(Component, Debug, Default)]
pub struct Player {
    pub on_ground: bool,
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

/// The points and coins collected in the level
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Score {
    pub points: u32,
    pub coins: u32,
}

impl Score {
    pub fn text(&self) -> String {
        format!("SCORE {:06}   COINS {:02}", self.points, self.coins)
    }
}

/// Marks the text showing the score
#[derive(Component)]
pub struct ScoreText;

pub struct GamePlayPlugin;

impl Plugin for GamePlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Score>()
            .init_resource::<LevelPath>()
            .add_systems(OnEnter(AppState::Playing), setup_level)
            .add_systems(OnExit(AppState::Playing), remove_level)
            .add_systems(OnEnter(AppState::LevelComplete), spawn_level_complete)
            .add_systems(
                Update,
                (
                    (
                        player_controls,
                        move_player,
                        move_walk_enemies,
                        enemy_contacts,
                        check_fall_and_flag,
                    )
                        .chain(),
                    (
                        update_tile_sprites.run_if(resource_exists_and_changed::<CurrentLevel>),
                        sync_transforms,
                        face_walking_direction,
                        follow_player,
                        update_score_text.run_if(resource_changed::<Score>),
                        escape_to_menu,
                    ),
                )
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<CurrentLevel>),
            )
            .add_systems(
                Update,
                return_to_menu.run_if(in_state(AppState::LevelComplete)),
            );
    }
}

/// Load the level, spawn the player, the enemies and the tiles
fn setup_level(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    level_path: Res<LevelPath>,
    assets: Res<GameAssets>,
    mut score: ResMut<Score>,
    mut next_state: ResMut<NextState<AppState>>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    let mut level = match Level::load(&level_path.0) {
        Ok(level) => level,
        Err(error) => {
            error!("Cannot load level {}: {error}", level_path.0.display());
            next_state.set(AppState::Menu);
            return;
        }
    };
    *score = Score::default();
    for (column, row) in level.find(Tile::PlayerStart) {
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            Player::default(),
            Body::new(tile_center(&level, column, row), Vec2::splat(TILE_SIZE)),
            sprite_of(&assets.player),
            Transform::from_translation(tile_center(&level, column, row).extend(2.0)),
        ));
        level.set_tile(column, row, Tile::Empty);
    }
    for (column, row) in level.find(Tile::WalkEnemy) {
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            WalkEnemy { direction: -1.0 },
            Body::new(tile_center(&level, column, row), Vec2::splat(TILE_SIZE)),
            sprite_of(&assets.walk_enemy),
            Transform::from_translation(tile_center(&level, column, row).extend(1.0)),
        ));
        level.set_tile(column, row, Tile::Empty);
    }
    spawn_tiles(&mut commands, &level, &assets, AppState::Playing);
    for mut camera in &mut cameras {
        camera.translation.x = VIEW_WIDTH / 2.0;
        camera.translation.y = VIEW_HEIGHT / 2.0;
    }
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        ScoreText,
        outlined_text(&mut images, &score.text(), SCORE_FONT_SIZE),
        Node {
            position_type: PositionType::Absolute,
            left: px(16),
            top: px(8),
            ..default()
        },
    ));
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
    time: Res<Time>,
    mut level: ResMut<CurrentLevel>,
    mut score: ResMut<Score>,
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
            score.coins += 1;
            score.points += 200;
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
    mut score: ResMut<Score>,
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
                    score.points += 100;
                }
                Contact::Hurt => next_state.set(AppState::Playing),
                Contact::None => {}
            }
        }
    }
}

/// Restart when the player falls into a pit, win when touching the flag
fn check_fall_and_flag(
    level: Res<CurrentLevel>,
    players: Query<&Body, With<Player>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for body in &players {
        if body.position.y < DEATH_HEIGHT {
            next_state.set(AppState::Playing);
        } else if touches_tile(&level.0, body, &[Tile::FlagPole, Tile::FlagTop]) {
            next_state.set(AppState::LevelComplete);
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

fn face_walking_direction(mut players: Query<(&Body, &mut Sprite), With<Player>>) {
    for (body, mut sprite) in &mut players {
        if body.velocity.x != 0.0 {
            sprite.flip_x = body.velocity.x < 0.0;
        }
    }
}

/// The horizontal camera position: it follows the player,
/// but never goes back and stays within the level
pub fn camera_x(current_x: f32, player_x: f32, level_width: usize) -> f32 {
    let min_x = VIEW_WIDTH / 2.0;
    let max_x = (level_width as f32 * TILE_SIZE - VIEW_WIDTH / 2.0).max(min_x);
    player_x.max(current_x).clamp(min_x, max_x)
}

/// Move the camera with the player. The player cannot walk out of view to the left.
fn follow_player(
    level: Res<CurrentLevel>,
    mut players: Query<&mut Body, With<Player>>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    for mut camera in &mut cameras {
        for mut body in &mut players {
            camera.translation.x = camera_x(camera.translation.x, body.position.x, level.0.width());
            let left_edge = camera.translation.x - VIEW_WIDTH / 2.0 + body.size.x / 2.0;
            if body.position.x < left_edge {
                body.position.x = left_edge;
            }
        }
    }
}

/// The size of the score text, in pixels
const SCORE_FONT_SIZE: f32 = 24.0;

fn update_score_text(
    score: Res<Score>,
    mut images: ResMut<Assets<Image>>,
    mut texts: Query<(&mut ImageNode, &mut OutlinedText), With<ScoreText>>,
) {
    for (mut node, mut text) in &mut texts {
        text.0 = score.text();
        node.image = images.add(outlined_text_image(&text.0, SCORE_FONT_SIZE, TEXT_COLOR));
    }
}

/// Marks the text on the 'level complete' screen
#[derive(Component)]
pub struct LevelCompleteText;

fn spawn_level_complete(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    score: Res<Score>,
) {
    let text = format!(
        "Level complete!\n\n{}\n\nPress Enter to go back to the menu",
        score.text()
    );
    let text = outlined_text(&mut images, &text, 32.0);
    commands
        .spawn(screen(AppState::LevelComplete, Color::BLACK))
        .with_children(|parent| {
            parent.spawn((LevelCompleteText, text));
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    /// A level with a floor, a player start, a walk_enemy, a question block, a pit and a flag.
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
        level.set_tile(2, 9, Tile::Question);
        level.set_tile(20, 12, Tile::WalkEnemy);
        level.set_tile(38, 12, Tile::FlagPole);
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

    #[test]
    fn start_plays_level_1() {
        assert_eq!(LevelPath::default().0, PathBuf::from(level_path(1)));
    }

    #[test]
    fn score_text_shows_points_and_coins() {
        let score = Score {
            points: 300,
            coins: 2,
        };
        assert_eq!(score.text(), "SCORE 000300   COINS 02");
    }

    #[test]
    fn playing_level_1_spawns_player_enemies_and_tiles() {
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        assert_eq!(count::<Player>(&mut app), 1);
        assert!(count::<WalkEnemy>(&mut app) > 10);
        assert_eq!(count::<TileCell>(&mut app), 212 * 15);
        assert_eq!(count::<ScoreText>(&mut app), 1);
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
    fn player_faces_left_when_walking_left() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position.x = 100.0;
        set_player_body(&mut app, body);
        hold(&mut app, KeyCode::ArrowLeft);
        for _ in 0..5 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowLeft);
        let mut query = app.world_mut().query_filtered::<&Sprite, With<Player>>();
        assert!(query.single(app.world()).unwrap().flip_x);
    }

    #[test]
    fn jumping_into_a_question_block_gives_a_coin() {
        let mut app = play(&small_level());
        for _ in 0..10 {
            app.update();
        }
        hold(&mut app, KeyCode::Space);
        for _ in 0..30 {
            app.update();
        }
        release(&mut app, KeyCode::Space);
        let score = *app.world().resource::<Score>();
        assert_eq!(
            score,
            Score {
                points: 200,
                coins: 1
            }
        );
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 9),
            Tile::HardBlock
        );
    }

    fn score_text(app: &mut App) -> String {
        let mut query = app
            .world_mut()
            .query_filtered::<&OutlinedText, With<ScoreText>>();
        query.single(app.world()).unwrap().0.clone()
    }

    #[test]
    fn score_is_shown_as_outlined_text() {
        let mut app = play(&small_level());
        assert_eq!(score_text(&mut app), "SCORE 000000   COINS 00");
        app.world_mut().resource_mut::<Score>().points = 100;
        app.update();
        assert_eq!(score_text(&mut app), "SCORE 000100   COINS 00");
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
        assert_eq!(app.world().resource::<Score>().points, 100);
    }

    #[test]
    fn walking_into_a_walk_enemy_restarts_the_level() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position.x = 20.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(state(&app), AppState::Playing);
        assert!(player_body(&mut app).position.x < 10.0 * TILE_SIZE);
    }

    #[test]
    fn falling_into_a_pit_restarts_the_level() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position = Vec2::new(30.5 * TILE_SIZE, DEATH_HEIGHT - 1.0);
        set_player_body(&mut app, body);
        app.update();
        app.update();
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
    fn touching_the_flag_completes_the_level() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position.x = 38.5 * TILE_SIZE;
        set_player_body(&mut app, body);
        app.update();
        app.update();
        assert_eq!(state(&app), AppState::LevelComplete);
        assert_eq!(count::<LevelCompleteText>(&mut app), 1);
        press(&mut app, KeyCode::Enter);
        // Level 2 cannot be reached yet: back to the menu
        assert_eq!(state(&app), AppState::Menu);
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
    fn camera_follows_the_player_forwards_only() {
        assert_eq!(camera_x(128.0, 50.0, 212), 128.0);
        assert_eq!(camera_x(128.0, 300.0, 212), 300.0);
        assert_eq!(camera_x(300.0, 200.0, 212), 300.0);
        assert_eq!(camera_x(128.0, 10000.0, 212), 212.0 * 16.0 - 128.0);
        assert_eq!(camera_x(128.0, 300.0, 2), 128.0);
    }

    #[test]
    fn player_cannot_walk_out_of_view_to_the_left() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position.x = 25.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        app.update();
        let mut body = player_body(&mut app);
        body.position.x = 2.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        app.update();
        assert!(player_body(&mut app).position.x > 10.0 * TILE_SIZE);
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
