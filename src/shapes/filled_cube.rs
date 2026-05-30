use super::{Shape, default_light, fit_scale, rotate_xyz};
use crate::renderer::{Canvas, project};

pub struct FilledCube;

struct Face {
    center: [f32; 3],
    u: [f32; 3], // unit tangent along the "u" face axis
    v: [f32; 3], // unit tangent along the "v" face axis
    n: [f32; 3], // outward unit normal (u × v)
}

const FACES: [Face; 6] = [
    Face {
        center: [1.0, 0.0, 0.0],
        u: [0.0, 1.0, 0.0],
        v: [0.0, 0.0, 1.0],
        n: [1.0, 0.0, 0.0],
    },
    Face {
        center: [-1.0, 0.0, 0.0],
        u: [0.0, 1.0, 0.0],
        v: [0.0, 0.0, -1.0],
        n: [-1.0, 0.0, 0.0],
    },
    Face {
        center: [0.0, 1.0, 0.0],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 0.0, -1.0],
        n: [0.0, 1.0, 0.0],
    },
    Face {
        center: [0.0, -1.0, 0.0],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 0.0, 1.0],
        n: [0.0, -1.0, 0.0],
    },
    Face {
        center: [0.0, 0.0, 1.0],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
        n: [0.0, 0.0, 1.0],
    },
    Face {
        center: [0.0, 0.0, -1.0],
        u: [-1.0, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
        n: [0.0, 0.0, -1.0],
    },
];

impl Shape for FilledCube {
    fn render(&mut self, canvas: &mut Canvas, t: f32) {
        let rots = (
            (0.4 + t * 0.5).sin_cos(),
            (0.2 + t * 0.7).sin_cos(),
            (0.0 + t * 0.3).sin_cos(),
        );
        let cam: f32 = 4.5;
        let radius = 3.0_f32.sqrt();
        let scale = fit_scale(canvas, cam, radius, 0.7);
        let [lx, ly, lz] = default_light();

        // Oversample at ~2× hi-res density so dimly lit (mostly ambient)
        // faces still composite to a solid character rather than stippling.
        let samples = ((scale * 4.0) as usize).clamp(80, 220);
        let inv = 1.0 / (samples - 1) as f32;

        for face in &FACES {
            let wn = rotate_xyz(face.n, rots.0, rots.1, rots.2);
            // Back-face cull (camera looks toward +z; visible if normal.z < 0).
            if wn[2] >= 0.0 {
                continue;
            }
            // Lambertian + small ambient term.
            let raw = (wn[0] * lx + wn[1] * ly + wn[2] * lz).max(0.0);
            let lum = (raw * 0.85 + 0.15).clamp(0.0, 1.0);

            for i in 0..samples {
                for j in 0..samples {
                    let u = -1.0 + 2.0 * i as f32 * inv;
                    let v = -1.0 + 2.0 * j as f32 * inv;
                    let body = [
                        face.center[0] + u * face.u[0] + v * face.v[0],
                        face.center[1] + u * face.u[1] + v * face.v[1],
                        face.center[2] + u * face.u[2] + v * face.v[2],
                    ];
                    let world = rotate_xyz(body, rots.0, rots.1, rots.2);
                    let (sx, sy, depth) = project(world, canvas, cam, scale);
                    canvas.plot(sx, sy, depth, lum);
                }
            }
        }
    }
}
