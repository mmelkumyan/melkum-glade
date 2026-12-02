use bevy::prelude::*;
use bevy_inspector_egui::bevy_egui::input::EguiWantsInput;

use crate::spline::{circle_points, resample};
use crate::terrain::Terrain;
use crate::wall::{ActiveWall, DrawMode, NextWallId, Wall, WallSettings};

const MIN_WALL_STEP: f32 = 1.;
const RESAMPLE_STEP: f32 = 1.;
const MIN_CIRCLE_RADIUS: f32 = 1.0;
const MAX_CIRCLE_RADIUS: f32 = 30.;
const CIRCLE_RADIUS_SNAP: f32 = 1.5;

#[derive(Resource, Default)]
struct ActiveCircle {
    center: Vec3,
    radius: f32,
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveCircle>()
            .add_systems(Update, (start_wall, extend_wall));
    }
}

fn terrain_circle(center: Vec3, radius: f32, terrain: &Terrain) -> Vec<Vec3> {
    // Sample terrain at each point on circle
    let mut points = circle_points(center, radius, RESAMPLE_STEP);
    for p in points.iter_mut() {
        p.y = terrain.height_at(p.x, p.z);
    }

    // Snap last point to first
    if let Some(&first) = points.first() {
        *points.last_mut().unwrap() = first;
    }
    points
}

fn cursor_to_ground_raycast(
    window: &Window,
    cam: &Camera,
    cam_transform: &GlobalTransform,
    terrain: &Terrain,
) -> Option<Vec3> {
    let click_pos = window.cursor_position()?;
    let ray = cam.viewport_to_world(cam_transform, click_pos).ok()?;
    terrain.ray_hit(ray)
}

fn start_wall(
    mut cmds: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    camera_query: Single<(&Camera, &GlobalTransform)>,
    terrain: Res<Terrain>,
    mut next_wall_id: ResMut<NextWallId>,
    mut active_wall: ResMut<ActiveWall>,
    egui: Res<EguiWantsInput>,
    settings: Res<WallSettings>,
    mut circle: ResMut<ActiveCircle>,
) {
    // Early out if using GUI
    if egui.wants_any_pointer_input() {return;};

    // Get click position
    if mouse.just_pressed(MouseButton::Left) {
        let (cam, cam_transform) = *camera_query;
        let Some(hit_point) = cursor_to_ground_raycast(&window, cam, cam_transform, &terrain)
        else {
            return;
        };

        // Create new wall!
        let active_wall_id = cmds
            .spawn((
                Name::new("Wall"),
                Wall {
                    id: next_wall_id.id,
                    seed: next_wall_id.id,
                    control_points: vec![hit_point],
                    settings: settings.clone(),
                },
            ))
            .id();
        next_wall_id.id += 1;
        active_wall.id = Some(active_wall_id);
        circle.center = hit_point;
        circle.radius = 0.;
    }
}

fn extend_wall(
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    camera_query: Single<(&Camera, &GlobalTransform)>,
    mut active_wall: ResMut<ActiveWall>,
    mut walls: Query<&mut Wall>,
    mode: Res<DrawMode>,
    mut circle: ResMut<ActiveCircle>,
    terrain: Res<Terrain>,
) {
    if mouse.just_released(MouseButton::Left) {
        // Resample on release (only needed for lines)
        if *mode == DrawMode::Line
            && let Some(entity) = active_wall.id
            && let Ok(mut wall) = walls.get_mut(entity)
        {
            wall.control_points = resample(&wall.control_points, RESAMPLE_STEP);

            // Snap to terrain again
            for p in wall.control_points.iter_mut() {
                p.y = terrain.height_at(p.x, p.z);
            }
        }
        active_wall.id = None;
        return;
    }

    let (cam, cam_transform) = *camera_query;

    if *mode == DrawMode::Circle
        && mouse.pressed(MouseButton::Left)
        && let Some(entity) = active_wall.id
        && let Some(hit_point) = cursor_to_ground_raycast(&window, cam, cam_transform, &terrain)
        && let Ok(mut wall) = walls.get_mut(entity)
    {
        let flat = Vec3::new(hit_point.x - circle.center.x, 0., hit_point.z - circle.center.z);
        let radius = ((flat.length() / CIRCLE_RADIUS_SNAP).round() * CIRCLE_RADIUS_SNAP)
            .min(MAX_CIRCLE_RADIUS);

        // Only rebuild when radius changes
        if radius >= MIN_CIRCLE_RADIUS && radius != circle.radius {
            circle.radius = radius;
            wall.control_points = terrain_circle(circle.center, radius, &terrain);
        }
        return;
    }

    if *mode == DrawMode::Line
        && mouse.pressed(MouseButton::Left)
        && let Some(entity) = active_wall.id
        && let Some(hit_point) = cursor_to_ground_raycast(&window, cam, cam_transform, &terrain)
        && let Ok(mut wall) = walls.get_mut(entity)
        && wall
            .control_points
            .last()
            .is_none_or(|last| hit_point.distance(*last) >= MIN_WALL_STEP)
    {
        wall.control_points.push(hit_point);
    }
}
