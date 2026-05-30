use super::{Shape, default_light, fit_scale};
use crate::renderer::{Canvas, project};

pub struct Torus;

impl Shape for Torus {
    fn render(&mut self, canvas: &mut Canvas, t: f32) {
        let (sa, ca) = (0.6 + t * 0.7).sin_cos();
        let (sb, cb) = (0.4 + t * 0.5).sin_cos();

        let r1: f32 = 1.0;
        let r2: f32 = 2.0;
        let cam: f32 = 7.0;
        let scale = fit_scale(canvas, cam, r1 + r2, 0.7);

        // Densify sampling to track canvas size — keep ~6+ samples per
        // visible hi-res cell so the surface stays filled.
        let area_factor = ((canvas.w * canvas.h) as f32 / (80.0 * 24.0)).max(1.0);
        let theta_steps = ((90.0 * area_factor.sqrt()) as usize).clamp(90, 220);
        let phi_steps = ((250.0 * area_factor.sqrt()) as usize).clamp(250, 550);

        let [lx, ly, lz] = default_light();

        let dtheta = std::f32::consts::TAU / theta_steps as f32;
        let dphi = std::f32::consts::TAU / phi_steps as f32;

        for ti in 0..theta_steps {
            let theta = ti as f32 * dtheta;
            let (st, ct) = theta.sin_cos();
            let cx = r2 + r1 * ct;
            let cy = r1 * st;

            for pi in 0..phi_steps {
                let phi = pi as f32 * dphi;
                let (sp, cp) = phi.sin_cos();

                let x1 = cx * cp;
                let y1 = cy;
                let z1 = -cx * sp;

                let x2 = x1;
                let y2 = y1 * ca - z1 * sa;
                let z2 = y1 * sa + z1 * ca;
                let x = x2 * cb - y2 * sb;
                let y = x2 * sb + y2 * cb;
                let z = z2;

                let nx0 = ct * cp;
                let ny0 = st;
                let nz0 = -ct * sp;
                let nx1 = nx0;
                let ny1 = ny0 * ca - nz0 * sa;
                let nz1 = ny0 * sa + nz0 * ca;
                let nx = nx1 * cb - ny1 * sb;
                let ny = nx1 * sb + ny1 * cb;
                let nz = nz1;

                let lum = nx * lx + ny * ly + nz * lz;
                if lum > 0.0 {
                    let (sx, sy, depth) = project([x, y, z], canvas, cam, scale);
                    canvas.plot(sx, sy, depth, lum);
                }
            }
        }
    }
}
