use crate::renderer::Canvas;

pub mod cube;
pub mod filled_cube;
pub mod icosahedron;
pub mod lorenz;
pub mod mobius;
pub mod sierpinski;
pub mod torus;

pub trait Shape {
    fn render(&mut self, canvas: &mut Canvas, t: f32);
}

pub fn rotate_xyz(
    v: [f32; 3],
    (sa, ca): (f32, f32),
    (sb, cb): (f32, f32),
    (sc, cc): (f32, f32),
) -> [f32; 3] {
    let y1 = v[1] * ca - v[2] * sa;
    let z1 = v[1] * sa + v[2] * ca;
    let x2 = v[0] * cb + z1 * sb;
    let z2 = -v[0] * sb + z1 * cb;
    let x3 = x2 * cc - y1 * sc;
    let y3 = x2 * sc + y1 * cc;
    [x3, y3, z2]
}

/// Scale so a shape of world-half-extent `radius` fills `frac` of the
/// smaller screen dimension, accounting for 2:1 char cell aspect.
pub fn fit_scale(canvas: &Canvas, cam: f32, radius: f32, frac: f32) -> f32 {
    let h_half = canvas.h as f32 * 0.5;
    let w_half = canvas.w as f32 * 0.5;
    let by_h = frac * h_half * cam / radius;
    let by_w = frac * w_half * cam / (2.0 * radius);
    by_h.min(by_w)
}

/// Standard light vector pointing roughly into the screen, slight up-left
/// shading. Returned as a unit vector.
pub fn default_light() -> [f32; 3] {
    let inv = 1.0 / (0.09f32 + 0.16f32 + 1.0f32).sqrt();
    [0.3 * inv, 0.4 * inv, -1.0 * inv]
}
