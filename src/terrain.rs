use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use bevy_inspector_egui::bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

use crate::biome::Mountain;
use crate::wall::{ActiveWall, Wall, clear_walls};

use std::f32::consts::PI;

#[derive(Component)]
pub struct Ground;

#[derive(Resource)]
pub struct Terrain {
    noise: Mountain,
    scale: f32,
    subdivisions: u32
}

impl Default for Terrain {
    fn default() -> Self {
        Terrain {
            noise: Mountain::default(),
            scale: 100.0,
            subdivisions: 1024,
        }
    }
}

impl Terrain {
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        self.noise.height(x, z)
    }

    pub fn height_range(&self) -> Vec2 {
        self.noise.height_range()
    }
}

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Terrain>()
            .add_systems(Startup, generate_terrain)
            .add_systems(EguiPrimaryContextPass, terrain_seed_ui.after(crate::camera::lighting_ui))
            //.add_systems(Update, draw_grid)
            .add_plugins(MaterialPlugin::<TerrainMaterial>::default());
    }
}

fn build_ground_mesh(terrain: &Terrain) -> Mesh {
    let mut ground = Plane3d::default()
        .mesh()
        .size(terrain.scale, terrain.scale)
        .subdivisions(terrain.subdivisions)
        .build();
    if let Some(VertexAttributeValues::Float32x3(positions)) =
        ground.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for pos in positions.iter_mut() {
            pos[1] = terrain.height_at(pos[0], pos[2]);
        }

        // DEBUG
        let ys: Vec<f32> = positions.iter().map(|p| p[1]).collect();
        println!("TERRAIN min {:?} max {:?}",
         ys.iter().cloned().fold(f32::INFINITY, f32::min),
         ys.iter().cloned().fold(f32::NEG_INFINITY, f32::max));
    }
    ground.compute_normals();
    ground
}

fn generate_terrain(
    mut cmds: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<TerrainMaterial>>,
    terrain: Res<Terrain>,
) {
    let ground = build_ground_mesh(&terrain);

    // Spawn ground
    cmds.spawn((
        Name::new("Ground"),
        Ground, // Tag
        Mesh3d(meshes.add(ground)),
        MeshMaterial3d(materials.add(TerrainMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(1.0, 0.0, 1.0, 1.0),
                perceptual_roughness: 0.5,
                metallic: 0.0,
                reflectance: 0.0,
                ..default()
            }, 
            extension: TerrainExtMaterial {
                params: TerrainParams {
                    line_freq: 4.0,
                    line_width_px: 2.5,
                    height_range: terrain.height_range(),
                },
            }
        })),
    ));
}

fn terrain_seed_ui(
    mut contexts: EguiContexts,
    mut terrain: ResMut<Terrain>,
    mut pending: Local<Option<i32>>,
    ground: Query<&Mesh3d, With<Ground>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cmds: Commands,
    walls: Query<Entity, With<Wall>>,
    mut active: ResMut<ActiveWall>,
) -> Result {
    let current = terrain.noise.seed;
    let edit = pending.get_or_insert(current);
    let mut apply = None;

    egui::Window::new("Terrain").show(contexts.ctx_mut()?, |ui| {
        ui.horizontal(|ui| {
            if ui.button("<").clicked() {
                apply = Some(current - 1);
            }
            let r = ui.add(egui::DragValue::new(edit));
            if (r.lost_focus() || r.drag_stopped()) && *edit != current {
                apply = Some(*edit);
            }
            if ui.button(">").clicked() {
                apply = Some(current + 1);
            }
            ui.label("Seed (changing will reset scene!)");
        });
    });

    if let Some(seed) = apply {
        *edit = seed;
        terrain.noise.seed = seed;
        if let Ok(handle) = ground.single() {
            let _ = meshes.insert(&handle.0, build_ground_mesh(&terrain));
        }
        clear_walls(&mut cmds, &walls, &mut active);
    }
    Ok(())
}

fn draw_grid(mut gizmos: Gizmos) {
    gizmos.grid(
        Isometry3d::new(Vec3::new(0., 0.1, 0.), Quat::from_rotation_x(PI / 2.)),
        UVec2::new(32, 32),
        Vec2::splat(1.),
        Color::srgba(1., 0.5, 0., 0.5),
    );
}

const RAY_MARCH_STEP: f32 = 0.5;
const RAY_MARCH_MAX_DIST: f32 = 600.;
const RAY_BISECT_ITERS: usize = 8;

impl Terrain {
    // Ray march against noise function of terrain
    pub fn ray_hit(&self, ray: Ray3d) -> Option<Vec3> {
        let half = self.scale / 2.;
        let above = |t: f32| {
            let p = ray.get_point(t);
            p.x.abs() > half || p.z.abs() > half || p.y >= self.height_at(p.x, p.z)
        };

        let mut lo = 0.;
        while lo < RAY_MARCH_MAX_DIST {
            let hi = lo + RAY_MARCH_STEP;
            if !above(hi) {
                let (mut a, mut b) = (lo, hi);
                for _ in 0..RAY_BISECT_ITERS {
                    let mid = (a + b) / 2.;
                    if above(mid) { a = mid } else { b = mid }
                }
                let p = ray.get_point(b);
                return Some(Vec3::new(p.x, self.height_at(p.x, p.z), p.z));
            }
            lo = hi;
        }
        None
    }
}

// ===============================
// SHADER SETUP
// ===============================
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct TerrainExtMaterial {
    #[uniform(100)]
    pub params: TerrainParams,
}

#[derive(ShaderType, Debug, Clone)]
pub struct TerrainParams {
    pub line_freq: f32,
    pub line_width_px: f32,
    pub height_range: Vec2,
}

impl MaterialExtension for TerrainExtMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/terrain_frag.wesl".into()
    }
}

pub type TerrainMaterial = ExtendedMaterial<StandardMaterial, TerrainExtMaterial>;