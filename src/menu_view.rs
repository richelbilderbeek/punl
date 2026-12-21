//! The Ardean View in the menu screens: the main menu, 'About' and 'Controls'.
//!
//! Each screen has a small scene, a room seen from its middle,
//! with an enemy that walks back and forth, so that the Ardean View changes.
//! The 'Controls' screen also has a pipe with a plant_enemy in the bottom right corner.
//! The view is as big as fits on the screen, so it is bigger than the items of the menu.

use crate::MainCamera;
use crate::app_state::AppState;
use crate::ardean_view::{SIGHT_DISTANCE, Thing, ring_mesh, view_colors, view_radii};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::tile_center;
use crate::plant_enemy::PlantEnemy;
use bevy::prelude::*;

/// The width and height of the room seen in a menu screen, in tiles
pub const ROOM_WIDTH: usize = 21;
pub const ROOM_HEIGHT: usize = 15;
/// The speed of the enemy in the room, in pixels per second
pub const ROOM_ENEMY_SPEED: f32 = 40.0;

/// The Ardean View in a menu screen
#[derive(Component)]
pub struct MenuArdeanView;

/// What is in the room of a menu screen
#[derive(Resource, Debug, Clone)]
pub struct MenuScene {
    pub level: Level,
    /// The enemy that walks back and forth
    pub enemy: Vec2,
    pub direction: f32,
    /// The plant in its pipe, in the 'Controls' screen
    pub plant: Option<(f32, PlantEnemy)>,
}

impl MenuScene {
    /// A room with a floor, walls and a ceiling, with an enemy walking on its floor.
    /// With a plant, there is a pipe with a plant_enemy in the bottom right corner
    pub fn new(with_plant: bool) -> Self {
        let mut level = Level::new(ROOM_WIDTH, ROOM_HEIGHT);
        for column in 0..ROOM_WIDTH {
            level.set_tile(column, 0, Tile::Brick);
            level.set_tile(column, ROOM_HEIGHT - 2, Tile::Ground);
            level.set_tile(column, ROOM_HEIGHT - 1, Tile::Ground);
        }
        for row in 0..ROOM_HEIGHT {
            level.set_tile(0, row, Tile::HardBlock);
            level.set_tile(ROOM_WIDTH - 1, row, Tile::HardBlock);
        }
        let plant = with_plant.then(|| {
            let column = ROOM_WIDTH - 3;
            level.set_tile(column, ROOM_HEIGHT - 4, Tile::EnemyPipeTopLeft);
            level.set_tile(column + 1, ROOM_HEIGHT - 4, Tile::EnemyPipeTopRight);
            level.set_tile(column, ROOM_HEIGHT - 3, Tile::EnemyPipeLeft);
            level.set_tile(column + 1, ROOM_HEIGHT - 3, Tile::EnemyPipeRight);
            let top = tile_center(&level, column, ROOM_HEIGHT - 4);
            (
                top.x + TILE_SIZE / 2.0,
                PlantEnemy::new(top.y + TILE_SIZE / 2.0),
            )
        });
        let enemy = tile_center(&level, 3, ROOM_HEIGHT - 3);
        MenuScene {
            level,
            enemy,
            direction: 1.0,
            plant,
        }
    }

    /// Where the room is seen from: its middle
    pub fn origin(&self) -> Vec2 {
        tile_center(&self.level, ROOM_WIDTH / 2, ROOM_HEIGHT / 2)
    }

    /// Let time pass: the enemy walks back and forth, the plant comes out of its pipe
    pub fn update(&mut self, seconds: f32) {
        self.enemy.x += self.direction * ROOM_ENEMY_SPEED * seconds;
        let left = 1.5 * TILE_SIZE;
        let right = (ROOM_WIDTH as f32 - 4.5) * TILE_SIZE;
        if self.enemy.x > right || self.enemy.x < left {
            self.enemy.x = self.enemy.x.clamp(left, right);
            self.direction = -self.direction;
        }
        if let Some((_, plant)) = &mut self.plant {
            plant.update(seconds, false);
        }
    }

    /// The things in the room that the Ardean View sees
    pub fn things(&self) -> Vec<(Vec2, Thing)> {
        let mut things = vec![(self.enemy, Thing::WalkEnemy)];
        if let Some((x, plant)) = &self.plant
            && let Some(exposed) = plant.exposed(*x)
        {
            things.push((exposed.position, Thing::PlantEnemy));
        }
        things
    }

    /// The colors the Ardean View sees
    pub fn colors(&self) -> Vec<Color> {
        view_colors(&self.level, &self.things(), self.origin(), SIGHT_DISTANCE)
    }
}

pub struct MenuViewPlugin;

impl Plugin for MenuViewPlugin {
    fn build(&self, app: &mut App) {
        for (state, with_plant) in [
            (AppState::Menu, false),
            (AppState::About, false),
            (AppState::Controls, true),
        ] {
            app.add_systems(OnEnter(state), spawn_menu_view(state, with_plant))
                .add_systems(Update, update_menu_view.run_if(in_state(state)));
        }
    }
}

/// Spawn the Ardean View of a menu screen
fn spawn_menu_view(
    state: AppState,
    with_plant: bool,
) -> impl FnMut(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<ColorMaterial>>) {
    move |mut commands, mut meshes, mut materials| {
        commands.insert_resource(MenuScene::new(with_plant));
        commands.spawn((
            DespawnOnExit(state),
            MenuArdeanView,
            Mesh2d(meshes.add(ring_mesh(&[], 0.0, 0.0))),
            MeshMaterial2d(materials.add(ColorMaterial::default())),
            Transform::from_xyz(0.0, 0.0, -1.0),
        ));
    }
}

/// Let the scene move, and show what the Ardean View sees, around the middle of the screen
fn update_menu_view(
    time: Res<Time>,
    mut scene: ResMut<MenuScene>,
    cameras: Query<(&Transform, &Projection), (With<MainCamera>, Without<MenuArdeanView>)>,
    mut views: Query<(&Mesh2d, &mut Transform), With<MenuArdeanView>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    scene.update(time.delta_secs());
    let colors = scene.colors();
    for (camera, projection) in &cameras {
        let zoom = match projection {
            Projection::Orthographic(orthographic) => orthographic.scale,
            _ => 1.0,
        };
        let (inner, outer) = view_radii(zoom);
        for (mesh, mut transform) in &mut views {
            transform.translation.x = camera.translation.x;
            transform.translation.y = camera.translation.y;
            meshes
                .insert(&mesh.0, ring_mesh(&colors, inner, outer))
                .unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ardean_view::WINDOW_HEIGHT_PIXELS;
    use crate::test_utils::*;

    #[test]
    fn every_menu_screen_has_an_ardean_view() {
        let mut app = test_app();
        assert_eq!(count::<MenuArdeanView>(&mut app), 1);
        for state in [AppState::About, AppState::Controls] {
            go_to(&mut app, state);
            app.update();
            assert_eq!(count::<MenuArdeanView>(&mut app), 1);
        }
        assert!(app.world().resource::<MenuScene>().plant.is_some());
        go_to(&mut app, AppState::Menu);
        assert!(app.world().resource::<MenuScene>().plant.is_none());
    }

    #[test]
    fn the_ardean_view_changes_as_the_enemy_walks() {
        let mut scene = MenuScene::new(false);
        let before = scene.colors();
        let start = scene.enemy;
        scene.update(1.0);
        assert!(scene.enemy.x > start.x);
        assert_ne!(scene.colors(), before);
        // The enemy turns around at the side of the room
        for _ in 0..30 {
            scene.update(1.0);
        }
        assert!(scene.enemy.x >= 1.5 * TILE_SIZE);
        assert!(scene.enemy.x <= (ROOM_WIDTH as f32 - 4.5) * TILE_SIZE);
    }

    #[test]
    fn the_controls_screen_has_a_pipe_with_a_plant_in_the_bottom_right_corner() {
        let mut scene = MenuScene::new(true);
        let pipes = scene.level.find(Tile::EnemyPipeTopLeft);
        assert_eq!(pipes, vec![(ROOM_WIDTH - 3, ROOM_HEIGHT - 4)]);
        assert_eq!(scene.things().len(), 1);
        for _ in 0..200 {
            scene.update(0.02);
        }
        assert_eq!(scene.things().len(), 2);
    }

    #[test]
    fn the_ardean_view_is_bigger_than_the_items_of_the_menu() {
        let (_, outer) = view_radii(1.0);
        let diameter_in_pixels = 2.0 * outer * WINDOW_HEIGHT_PIXELS / crate::game::VIEW_HEIGHT;
        // A menu button is 480 pixels wide
        assert!(diameter_in_pixels > 480.0);
    }
}
