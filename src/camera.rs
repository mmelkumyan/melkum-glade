use bevy::light::atmosphere::ScatteringMedium;
use bevy::light::{
    Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder,
    DirectionalLightShadowMap, SunDisk,
};
use bevy::pbr::{AtmosphereSettings, ScreenSpaceAmbientOcclusion};
use bevy::post_process::dof::{DepthOfField, DepthOfFieldMode};
use bevy::prelude::*;
use bevy_inspector_egui::bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use bevy_panorbit_camera::*;
use bevy::pbr::{DistanceFog, FogFalloff};
use std::f32::consts::PI;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PanOrbitCameraPlugin)
            .insert_resource(GlobalAmbientLight {
                brightness: 000.0,
                ..default()
            })
            .insert_resource(DirectionalLightShadowMap { size: 4096 })
            .insert_resource(LightingSettings { time_of_day: 0.1 })
            .add_systems(Startup, setup_camera)
            .add_systems(Update, (focus_on_hover, update_sun))
            .add_systems(EguiPrimaryContextPass, lighting_ui.after(crate::wall::wall_settings_ui));
    }
}

#[derive(Resource)]
pub struct LightingSettings {
    time_of_day: f32,
}

const LATITUDE: f32 = 40.0;

fn update_sun(settings: Res<LightingSettings>, mut sun: Single<&mut Transform, With<DirectionalLight>>) {
    let angle = settings.time_of_day * PI;
    let tilt = LATITUDE.to_radians();
    let toward_sun = Vec3::new(angle.cos(), angle.sin() * tilt.cos(), angle.sin() * tilt.sin());
    **sun = Transform::from_translation(toward_sun).looking_at(Vec3::ZERO, Vec3::Y);
}

pub fn lighting_ui(mut contexts: EguiContexts, mut settings: ResMut<LightingSettings>) -> Result {
    egui::Window::new("Lighting").show(contexts.ctx_mut()?, |ui| {
        ui.add(egui::Slider::new(&mut settings.time_of_day, 0.0..=1.0).text("Time"));
    });
    Ok(())
}

fn focus_on_hover(
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform, &mut DepthOfField)>,
    mut ray_cast: MeshRayCast,
) {
    let (cam, cam_transform, mut dof) = camera.into_inner();
    let Some(cursor) = window.cursor_position() else { return };
    let Ok(ray) = cam.viewport_to_world(cam_transform, cursor) else { return };
    if let Some((_, hit)) = ray_cast.cast_ray(ray, &MeshRayCastSettings::default()).first() {
        dof.focal_distance = (hit.point - cam_transform.translation()).dot(*cam_transform.forward());
    }
}

fn setup_camera(mut cmds: Commands, mut mediums: ResMut<Assets<ScatteringMedium>>) {
    cmds.spawn((
        Name::new("Atmosphere"),
        Atmosphere::earth(mediums.add(ScatteringMedium::default())),
    ));

    cmds.spawn((
        Name::new("Main Camera"),
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            fov: 30f32.to_radians(),
            ..default()
        }),
        PanOrbitCamera {
            button_orbit: MouseButton::Right,
            button_pan: MouseButton::Middle,
            zoom_lower_limit: 30.0,
            zoom_upper_limit: Some(220.0),
            pitch_lower_limit: Some(0.3),
            ..default()
        },
        Transform::from_xyz(0., 30., 10.).looking_at(Vec3::ZERO, Vec3::Y),
        AtmosphereSettings::default(),
        AtmosphereEnvironmentMapLight {
            intensity: 1.75,
            ..default()
        },
        ScreenSpaceAmbientOcclusion {
            radius: 2.0,
            constant_object_thickness: 1.0,
            ..default()
        },
        Msaa::Off,
        DepthOfField {
            focal_distance: 11.0,
            aperture_f_stops: 0.04,
            mode: DepthOfFieldMode::Bokeh,
            ..default()
        },
        /*
        DistanceFog {
            color: Color::srgb(0.6, 0.7, 0.8),
            directional_light_color: Color::srgba(1.0, 0.95, 0.8, 0.5),
            directional_light_exponent: 30.0,
            falloff: FogFalloff::Linear { start: 100.0, end: 400.0 },
        },
        */
    ));

    cmds.spawn((
        Name::new("Light"),
        DirectionalLight {
            illuminance: 6000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        SunDisk {
            angular_size: 0.1,
            intensity: 1.0,
        },
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 40.0,
            maximum_distance: 300.0,
            ..default()
        }
        .build(),
    ));
}
