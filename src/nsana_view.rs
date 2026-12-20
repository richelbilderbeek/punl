//! The Nsana View: how the character perceives the world.
//!
//! The Nsana View is a circle around the character, as big as fits on the screen.
//! At each angle, the circle shows the color of the outline of the first block
//! that the character sees in that direction. The character cannot look behind anything.

use crate::MainCamera;
use crate::app_state::AppState;
use crate::game::{CurrentLevel, Player, VIEW_HEIGHT};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::Body;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// The number of segments of the circle: one per degree
pub const SEGMENTS: usize = 360;
/// The thickness of the circle, in pixels on the screen
pub const THICKNESS_PIXELS: f32 = 10.0;
/// The height of the window, in pixels, as set in `main.rs`
pub const WINDOW_HEIGHT_PIXELS: f32 = 720.0;
/// The color of a segment in a direction in which the character sees nothing
pub const NOTHING_COLOR: Color = Color::srgb(0.15, 0.15, 0.15);
/// The Nsana View is drawn over everything else
pub const NSANA_VIEW_Z: f32 = 10.0;

/// The tileset, from which the colors of the tiles are read
const TILESET_SVG: &str = include_str!("../assets/levels/tileset.svg");

/// Marks the Nsana View
#[derive(Component)]
pub struct NsanaView;

pub struct NsanaViewPlugin;

impl Plugin for NsanaViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_nsana_view)
            .add_systems(
                PostUpdate,
                update_nsana_view
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<CurrentLevel>),
            );
    }
}

/// The color of the outline of a tile, as in the tileset
pub fn tile_color(tile: Tile) -> Option<Color> {
        todo!()
    }

/// The first tile that is not empty, seen from an origin in a direction,
/// within a distance. All positions are in world coordinates.
/// This walks from tile to tile along the line of sight,
/// so nothing behind the first tile can be seen
pub fn first_tile_seen(level: &Level, origin: Vec2, direction: Vec2, max_distance: f32) -> Option<Tile> {
        todo!()
    }

/// The colors of the segments of the Nsana View, counter-clockwise, starting at the right
pub fn view_colors(level: &Level, origin: Vec2, max_distance: f32) -> Vec<Color> {
        todo!()
    }

/// The inner and outer radius of the Nsana View, in world units, at a camera zoom.
/// The circle is as big as fits on the screen, and is 10 pixels thick
pub fn view_radii(zoom: f32) -> (f32, f32) {
        todo!()
    }

/// A ring of colored segments, centered at the origin
pub fn ring_mesh(colors: &[Color], inner_radius: f32, outer_radius: f32) -> Mesh {
        todo!()
    }

fn spawn_nsana_view(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        NsanaView,
        Mesh2d(meshes.add(ring_mesh(&[], 0.0, 0.0))),
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        Transform::from_xyz(0.0, 0.0, NSANA_VIEW_Z),
    ));
}

/// The camera zoom: the size of what is shown, where 1.0 is the normal size
fn camera_zoom(projection: &Projection) -> f32 {
    match projection {
        Projection::Orthographic(orthographic) => orthographic.scale,
        _ => 1.0,
    }
}

/// Look around from where the character is, and show what it sees
fn update_nsana_view(
    level: Res<CurrentLevel>,
    players: Query<&Body, With<Player>>,
    cameras: Query<&Projection, With<MainCamera>>,
    mut views: Query<(&Mesh2d, &mut Transform), With<NsanaView>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
        todo!()
    }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::LevelPath;
    use crate::test_utils::*;

    /// An empty level of 10x10 tiles
    fn empty_level() -> Level {
        Level::new(10, 10)
    }

    fn center_of(column: usize, row: usize) -> Vec2 {
        crate::physics::tile_center(&empty_level(), column, row)
    }

    #[test]
    fn tiles_have_the_colors_of_the_tileset() {
        assert_eq!(tile_color(Tile::Ground), Some(Color::from(Srgba::hex("#c06020").unwrap())));
        assert_eq!(tile_color(Tile::Question), Some(Color::from(Srgba::hex("#ffd000").unwrap())));
        assert_eq!(tile_color(Tile::Empty), None);
    }

    #[test]
    fn sees_the_first_tile_in_each_direction() {
        let mut level = empty_level();
        level.set_tile(8, 5, Tile::Brick);
        level.set_tile(1, 5, Tile::Ground);
        level.set_tile(4, 1, Tile::Question);
        level.set_tile(4, 8, Tile::HardBlock);
        let origin = center_of(4, 5);
        assert_eq!(first_tile_seen(&level, origin, Vec2::X, 1000.0), Some(Tile::Brick));
        assert_eq!(first_tile_seen(&level, origin, Vec2::NEG_X, 1000.0), Some(Tile::Ground));
        assert_eq!(first_tile_seen(&level, origin, Vec2::Y, 1000.0), Some(Tile::Question));
        assert_eq!(first_tile_seen(&level, origin, Vec2::NEG_Y, 1000.0), Some(Tile::HardBlock));
    }

    #[test]
    fn cannot_look_behind_anything() {
        let mut level = empty_level();
        level.set_tile(6, 5, Tile::Brick);
        level.set_tile(8, 5, Tile::Question);
        assert_eq!(first_tile_seen(&level, center_of(4, 5), Vec2::X, 1000.0), Some(Tile::Brick));
    }

    #[test]
    fn sees_along_a_diagonal() {
        let mut level = empty_level();
        level.set_tile(6, 3, Tile::PipeLeft);
        let direction = Vec2::new(1.0, 1.0);
        assert_eq!(first_tile_seen(&level, center_of(4, 5), direction, 1000.0), Some(Tile::PipeLeft));
    }

    #[test]
    fn sees_nothing_far_away_or_in_empty_space() {
        let mut level = empty_level();
        level.set_tile(9, 5, Tile::Brick);
        assert_eq!(first_tile_seen(&level, center_of(4, 5), Vec2::X, 50.0), None);
        assert_eq!(first_tile_seen(&level, center_of(4, 5), Vec2::Y, 1000.0), None);
    }

    #[test]
    fn view_has_a_color_per_degree() {
        let mut level = empty_level();
        for column in 0..10 {
            level.set_tile(column, 9, Tile::Ground);
        }
        let colors = view_colors(&level, center_of(4, 5), 1000.0);
        assert_eq!(colors.len(), 360);
        // Looking down, the character sees the ground; looking up, nothing
        assert_eq!(colors[270], tile_color(Tile::Ground).unwrap());
        assert_eq!(colors[90], NOTHING_COLOR);
    }

    #[test]
    fn view_fits_on_the_screen_and_is_10_pixels_thick() {
        let (inner, outer) = view_radii(1.0);
        assert_eq!(outer, VIEW_HEIGHT / 2.0);
        assert_eq!((outer - inner) * WINDOW_HEIGHT_PIXELS / VIEW_HEIGHT, 10.0);
        let (zoomed_inner, zoomed_outer) = view_radii(2.0);
        assert_eq!(zoomed_outer, 2.0 * outer);
        assert_eq!(zoomed_outer - zoomed_inner, 2.0 * (outer - inner));
    }

    #[test]
    fn ring_has_a_colored_quad_per_segment() {
        let colors = [Color::WHITE, Color::BLACK, Color::WHITE];
        let mesh = ring_mesh(&colors, 1.0, 2.0);
        assert_eq!(mesh.count_vertices(), 12);
        assert_eq!(mesh.indices().unwrap().len(), 18);
    }

    #[test]
    fn camera_zoom_is_read_from_the_projection() {
        assert_eq!(camera_zoom(&Projection::Orthographic(OrthographicProjection::default_2d())), 1.0);
        assert_eq!(camera_zoom(&Projection::Perspective(PerspectiveProjection::default())), 1.0);
    }

    fn play_level_1() -> App {
        let mut app = test_app();
        app.insert_resource(LevelPath::default());
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    #[test]
    fn nsana_view_is_around_the_player_and_over_everything() {
        let mut app = play_level_1();
        assert_eq!(count::<NsanaView>(&mut app), 1);
        let player = *app.world_mut().query_filtered::<&Body, With<Player>>().single(app.world()).unwrap();
        let mut query = app.world_mut().query_filtered::<&Transform, With<NsanaView>>();
        let transform = query.single(app.world()).unwrap();
        assert_eq!(transform.translation.truncate(), player.position);
        assert_eq!(transform.translation.z, NSANA_VIEW_Z);
    }

    #[test]
    fn nsana_view_updates_when_the_player_moves() {
        let mut app = play_level_1();
        let handle = app.world_mut().query_filtered::<&Mesh2d, With<NsanaView>>().single(app.world()).unwrap().0.clone();
        let colors_before = app.world().resource::<Assets<Mesh>>().get(&handle).unwrap().attribute(Mesh::ATTRIBUTE_COLOR).unwrap().len();
        assert_eq!(colors_before, 4 * SEGMENTS);
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..20 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowRight);
        let player = *app.world_mut().query_filtered::<&Body, With<Player>>().single(app.world()).unwrap();
        let mut query = app.world_mut().query_filtered::<&Transform, With<NsanaView>>();
        assert_eq!(query.single(app.world()).unwrap().translation.x, player.position.x);
    }
}
