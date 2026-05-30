use std::collections::VecDeque;

use super::{Shape, fit_scale, rotate_xyz};
use crate::renderer::{Canvas, project};

pub struct Lorenz {
    state: [f32; 3],
    trail: VecDeque<[f32; 3]>,
    capacity: usize,
}

impl Lorenz {
    pub fn new() -> Self {
        let mut s = Self {
            state: [0.1, 0.0, 0.0],
            trail: VecDeque::with_capacity(1600),
            capacity: 1500,
        };
        // Pre-warm the trail so the first rendered frame already shows
        // a recognizable butterfly instead of a single moving dot.
        let dt = 0.01;
        for _ in 0..s.capacity {
            let [x, y, z] = s.state;
            let dx = SIGMA * (y - x);
            let dy = x * (RHO - z) - y;
            let dz = x * y - BETA * z;
            s.state = [x + dt * dx, y + dt * dy, z + dt * dz];
            s.trail.push_back(s.state);
        }
        s
    }
}

const SIGMA: f32 = 10.0;
const RHO: f32 = 28.0;
const BETA: f32 = 8.0 / 3.0;

impl Shape for Lorenz {
    fn render(&mut self, canvas: &mut Canvas, t: f32) {
        // Advance the ODE with small Euler steps.
        let dt = 0.01;
        let substeps = 8;
        for _ in 0..substeps {
            let [x, y, z] = self.state;
            let dx = SIGMA * (y - x);
            let dy = x * (RHO - z) - y;
            let dz = x * y - BETA * z;
            self.state = [x + dt * dx, y + dt * dy, z + dt * dz];
            self.trail.push_back(self.state);
        }
        while self.trail.len() > self.capacity {
            self.trail.pop_front();
        }

        // Lorenz attractor lives roughly in x,y ∈ ±20, z ∈ 0..50. Recenter.
        let shift = [0.0_f32, 0.0, -25.0];
        let radius = 26.0_f32;
        let cam = 80.0_f32;
        let scale = fit_scale(canvas, cam, radius, 0.85);

        // Slow global tumble so we see the butterfly from all sides.
        let rots = (
            (0.4 + t * 0.18).sin_cos(),
            (0.0 + t * 0.25).sin_cos(),
            (0.0 + t * 0.08).sin_cos(),
        );

        let n = self.trail.len().max(1) as f32;
        let mut prev: Option<[f32; 3]> = None;
        for (i, p) in self.trail.iter().enumerate() {
            // Newer = brighter; gentle gamma so the head pops.
            let age = i as f32 / n;
            let luma = (0.12 + 0.88 * age).powf(1.6).clamp(0.0, 1.0);

            let q = [p[0] + shift[0], p[1] + shift[1], p[2] + shift[2]];
            let world = rotate_xyz(q, rots.0, rots.1, rots.2);

            // Draw a short segment from the previous trail point so
            // adjacent dots fuse into a continuous curve.
            if let Some(prev_w) = prev {
                let segs = 3;
                for s in 1..=segs {
                    let f = s as f32 / segs as f32;
                    let interp = [
                        prev_w[0] + (world[0] - prev_w[0]) * f,
                        prev_w[1] + (world[1] - prev_w[1]) * f,
                        prev_w[2] + (world[2] - prev_w[2]) * f,
                    ];
                    let (sx, sy, depth) = project(interp, canvas, cam, scale);
                    canvas.plot(sx, sy, depth, luma);
                }
            } else {
                let (sx, sy, depth) = project(world, canvas, cam, scale);
                canvas.plot(sx, sy, depth, luma);
            }
            prev = Some(world);
        }
    }
}
