use super::{Shape, default_light, fit_scale, rotate_xyz};
use crate::renderer::{Canvas, project};

pub struct Mobius;

impl Shape for Mobius {
    fn render(&mut self, canvas: &mut Canvas, t: f32) {
        let r: f32 = 2.0;
        let w: f32 = 0.7;
        let cam: f32 = 6.0;
        let scale = fit_scale(canvas, cam, r + w, 0.7);

        let rots = (
            (0.3 + t * 0.4).sin_cos(),
            (0.0 + t * 0.6).sin_cos(),
            (0.2 + t * 0.25).sin_cos(),
        );
        let [lx, ly, lz] = default_light();

        let area_factor = ((canvas.w * canvas.h) as f32 / (80.0 * 24.0)).max(1.0);
        let u_steps = ((240.0 * area_factor.sqrt()) as usize).clamp(240, 600);
        let v_steps = ((32.0 * area_factor.sqrt()) as usize).clamp(32, 80);

        let du = std::f32::consts::TAU / u_steps as f32;
        let dv = (2.0 * w) / v_steps as f32;

        for ui in 0..u_steps {
            let u = ui as f32 * du;
            let (su, cu) = u.sin_cos();
            let (sh, ch) = (u * 0.5).sin_cos();

            for vi in 0..=v_steps {
                let v = -w + vi as f32 * dv;
                let rad = r + v * ch;
                let p = [rad * cu, rad * su, v * sh];

                // Analytic tangents.
                let dp_du = [
                    -v * sh * 0.5 * cu - rad * su,
                    -v * sh * 0.5 * su + rad * cu,
                    v * ch * 0.5,
                ];
                let dp_dv = [ch * cu, ch * su, sh];
                let n = normalize(cross(dp_du, dp_dv));

                let rp = rotate_xyz(p, rots.0, rots.1, rots.2);
                let rn = rotate_xyz(n, rots.0, rots.1, rots.2);

                // One-sided surface — light hits both faces, so take |·|.
                let raw = (rn[0] * lx + rn[1] * ly + rn[2] * lz).abs();
                let lum = (raw * 0.85 + 0.15).clamp(0.0, 1.0);

                let (sx, sy, depth) = project(rp, canvas, cam, scale);
                canvas.plot(sx, sy, depth, lum);
            }
        }
    }
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let m = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
    [v[0] / m, v[1] / m, v[2] / m]
}
