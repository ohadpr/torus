use super::{Shape, fit_scale, rotate_xyz};
use crate::renderer::Canvas;
use crate::shapes::cube::draw_line;

pub struct Icosahedron {
    verts: [[f32; 3]; 12],
    edges: Vec<(usize, usize)>,
}

impl Icosahedron {
    pub fn new() -> Self {
        let phi = (1.0 + 5.0_f32.sqrt()) * 0.5;
        // Normalize so circumradius = 1.
        let r = (1.0 + phi * phi).sqrt();
        let a = 1.0 / r;
        let b = phi / r;
        let verts: [[f32; 3]; 12] = [
            [0.0, a, b],
            [0.0, a, -b],
            [0.0, -a, b],
            [0.0, -a, -b],
            [a, b, 0.0],
            [a, -b, 0.0],
            [-a, b, 0.0],
            [-a, -b, 0.0],
            [b, 0.0, a],
            [b, 0.0, -a],
            [-b, 0.0, a],
            [-b, 0.0, -a],
        ];
        // Adjacent vertices are at distance = edge_length. Find the
        // minimum non-zero pair distance, use that as the threshold.
        let mut min_d2 = f32::INFINITY;
        for i in 0..12 {
            for j in (i + 1)..12 {
                let d2 = sq_dist(verts[i], verts[j]);
                if d2 < min_d2 {
                    min_d2 = d2;
                }
            }
        }
        let mut edges = Vec::with_capacity(30);
        for i in 0..12 {
            for j in (i + 1)..12 {
                if (sq_dist(verts[i], verts[j]) - min_d2).abs() < 1e-4 {
                    edges.push((i, j));
                }
            }
        }
        Self { verts, edges }
    }
}

fn sq_dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

impl Shape for Icosahedron {
    fn render(&mut self, canvas: &mut Canvas, t: f32) {
        let rots = (
            (0.2 + t * 0.55).sin_cos(),
            (0.0 + t * 0.7).sin_cos(),
            (0.1 + t * 0.35).sin_cos(),
        );
        let cam: f32 = 4.0;
        let radius = 1.0;
        let scale = fit_scale(canvas, cam, radius, 0.7);

        let p: [[f32; 3]; 12] =
            std::array::from_fn(|i| rotate_xyz(self.verts[i], rots.0, rots.1, rots.2));

        for &(a, b) in &self.edges {
            draw_line(canvas, p[a], p[b], cam, scale, radius);
        }
    }
}
