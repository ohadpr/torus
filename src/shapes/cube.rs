use super::{Shape, fit_scale, rotate_xyz};
use crate::renderer::{Canvas, project};

pub struct Cube;

const VERTS: [[f32; 3]; 8] = [
    [-1.0, -1.0, -1.0],
    [1.0, -1.0, -1.0],
    [1.0, 1.0, -1.0],
    [-1.0, 1.0, -1.0],
    [-1.0, -1.0, 1.0],
    [1.0, -1.0, 1.0],
    [1.0, 1.0, 1.0],
    [-1.0, 1.0, 1.0],
];

const EDGES: [(usize, usize); 12] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 4),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

impl Shape for Cube {
    fn render(&mut self, canvas: &mut Canvas, t: f32) {
        let rots = (
            (t * 0.6).sin_cos(),
            (t * 0.8).sin_cos(),
            (t * 0.4).sin_cos(),
        );
        let cam: f32 = 5.0;
        let radius = 3.0_f32.sqrt();
        let scale = fit_scale(canvas, cam, radius, 0.7);

        let p: [[f32; 3]; 8] =
            std::array::from_fn(|i| rotate_xyz(VERTS[i], rots.0, rots.1, rots.2));

        for &(a, b) in &EDGES {
            draw_line(canvas, p[a], p[b], cam, scale, radius);
        }
    }
}

pub(crate) fn draw_line(
    canvas: &mut Canvas,
    a: [f32; 3],
    b: [f32; 3],
    cam: f32,
    scale: f32,
    radius: f32,
) {
    // Step count tuned to canvas resolution so adjacent samples land in
    // adjacent hi-res cells (no gaps, no excess work).
    let steps = (canvas.w.max(canvas.h) as f32 * 1.4) as i32;
    let steps = steps.max(40);
    let inv_steps = 1.0 / steps as f32;
    let span = 2.0 * radius;
    for i in 0..=steps {
        let t = i as f32 * inv_steps;
        let p = [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ];
        let (sx, sy, depth) = project(p, canvas, cam, scale);
        if !depth.is_finite() {
            continue;
        }
        // Depth-shade: closer along the camera axis = brighter.
        // Lines are written at full intensity into one hi-res subpixel each.
        // The 2×2 downsample then naturally anti-aliases the edges to a
        // 4-level gradient. Tiny depth lift keeps near-edges a touch brighter
        // than far ones.
        let zc = 1.0 / depth;
        let depth_lift = ((cam + radius - zc) / span).clamp(0.0, 1.0) * 0.25 + 0.75;
        canvas.plot(sx, sy, depth, depth_lift);
    }
}
