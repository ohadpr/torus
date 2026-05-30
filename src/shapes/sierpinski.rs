use super::{Shape, fit_scale, rotate_xyz};
use crate::renderer::{Canvas, project};

pub struct Sierpinski {
    points: Vec<[f32; 3]>,
}

impl Sierpinski {
    pub fn new(depth: u32) -> Self {
        let v = [
            [1.0, 1.0, 1.0],
            [1.0, -1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
        ];
        let mut points = Vec::new();
        recurse(&v, depth, &mut points);
        points.sort_by(|a, b| {
            a[0].partial_cmp(&b[0])
                .unwrap()
                .then(a[1].partial_cmp(&b[1]).unwrap())
                .then(a[2].partial_cmp(&b[2]).unwrap())
        });
        points.dedup_by(|a, b| {
            (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5 && (a[2] - b[2]).abs() < 1e-5
        });
        Self { points }
    }
}

fn recurse(verts: &[[f32; 3]; 4], depth: u32, out: &mut Vec<[f32; 3]>) {
    if depth == 0 {
        for v in verts {
            out.push(*v);
        }
        return;
    }
    for i in 0..4 {
        let mut sub = [[0f32; 3]; 4];
        for j in 0..4 {
            sub[j] = [
                (verts[i][0] + verts[j][0]) * 0.5,
                (verts[i][1] + verts[j][1]) * 0.5,
                (verts[i][2] + verts[j][2]) * 0.5,
            ];
        }
        recurse(&sub, depth - 1, out);
    }
}

impl Shape for Sierpinski {
    fn render(&mut self, canvas: &mut Canvas, t: f32) {
        let rots = (
            (t * 0.45).sin_cos(),
            (t * 0.7).sin_cos(),
            (t * 0.25).sin_cos(),
        );
        let cam: f32 = 5.0;
        let radius = 3.0_f32.sqrt();
        let scale = fit_scale(canvas, cam, radius, 0.7);

        for &v in &self.points {
            let p = rotate_xyz(v, rots.0, rots.1, rots.2);
            let (sx, sy, depth) = project(p, canvas, cam, scale);
            if !depth.is_finite() {
                continue;
            }
            // Points plot at near-full intensity; AA spreads each into a
            // soft dot rather than a single 1/4-brightness pixel.
            let zc = 1.0 / depth;
            let bright = ((cam + radius - zc) / (2.0 * radius)).clamp(0.0, 1.0) * 0.4 + 0.6;
            canvas.plot(sx, sy, depth, bright);
        }
    }
}
