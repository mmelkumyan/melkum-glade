use bevy::prelude::*;

use crate::wall::Wall;

const SPLINE_SAMPLES_PER_POINT: usize = 4;
const POINT_COLOR: Color = Color::srgba(1., 1., 1., 0.2);

pub struct SplinePlugin;

impl Plugin for SplinePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_spline);
    }
}

pub fn build_curve(points: &[Vec3]) -> Option<CubicCurve<Vec3>> {
    CubicCardinalSpline::new_catmull_rom(points.iter().copied())
        .to_curve()
        .ok()
}

// Resamples curve
pub fn resample(points: &[Vec3], step: f32) -> Vec<Vec3> {
    let Some(&first) = points.first() else {
        return Vec::new();
    };
    
    let mut out = vec![first];

    // Arc length left until the next  point
    let mut remaining = step;

    // Step every 2 points in OG list
    for pair in points.windows(2) {
        let (mut from, to) = (pair[0], pair[1]);

        // Get dist between points and subtract from remaining 
        let mut dist = from.distance(to);
        while dist >= remaining {
            from = from.lerp(to, remaining / dist);
            out.push(from);
            dist -= remaining;
            remaining = step;
        }
        remaining -= dist;
    }
    let last = *points.last().unwrap();
    
    // Drop last point if too close to prev
    if out.last().is_some_and(|p| p.distance(last) < step * 0.5) && out.len() > 1 {
        out.pop();
    }
    if out.last() != Some(&last) {
        out.push(last);
    }

    out
}


pub fn circle_points(center: Vec3, radius: f32, step: f32) -> Vec<Vec3> {
    // Get number of points
    let n = ((std::f32::consts::TAU * radius / step).ceil() as usize).max(8);

    // Sample points around the circle
    (0..=n)
        .map(|i| {
            let a = (i % n) as f32 / n as f32 * std::f32::consts::TAU;
            center + Vec3::new(a.cos(), 0., a.sin()) * radius
        })
        .collect()
}

fn wall_color(id: u32) -> Color {
    let hue = (id as f32 * 0.618304).fract() * 360.; 
    Color::hsl(hue, 0.5, 0.5)
}

fn draw_spline(walls: Query<&Wall>, mut gizmos: Gizmos) {
    for wall in &walls {
        // Draw points
        for p in &wall.control_points {
            gizmos.sphere(
                Isometry3d::new(*p, Quat::default()),
                0.05,
                POINT_COLOR,
            );
        }

        // Draw curve
        if let Some(curve) = build_curve(&wall.control_points) {
            let sample_cnt = wall.control_points.len() * SPLINE_SAMPLES_PER_POINT;
            gizmos.linestrip(curve.iter_positions(sample_cnt), wall_color(wall.id));
        }
    }
}
