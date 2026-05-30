use std::io::Write;

/// 2×-supersampled framebuffer. Shapes plot at the output-cell scale
/// (in floats); each plot writes a single hi-res subpixel, and `write_to`
/// downsamples 2×2 → average luminance → ASCII ramp. This gives free
/// anti-aliasing for edges and partial coverage.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    sw: usize, // = 2 * w
    sh: usize, // = 2 * h
    luma: Vec<u8>,
    zbuf: Vec<f32>,
}

const LUMA_RAMP: &[u8] = b" .,-~:;=!*#$@";

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        let sw = w * 2;
        let sh = h * 2;
        Self {
            w,
            h,
            sw,
            sh,
            luma: vec![0u8; sw * sh],
            zbuf: vec![f32::NEG_INFINITY; sw * sh],
        }
    }

    pub fn clear(&mut self) {
        self.luma.fill(0);
        self.zbuf.fill(f32::NEG_INFINITY);
    }

    /// Plot a point at output-cell coords (fractional, hi-res-snapped),
    /// with `depth` larger = closer. `luma` in 0..=1.
    pub fn plot(&mut self, x: f32, y: f32, depth: f32, luma: f32) {
        if !x.is_finite() || !y.is_finite() || !depth.is_finite() {
            return;
        }
        let sx = (x * 2.0).floor() as i32;
        let sy = (y * 2.0).floor() as i32;
        if sx < 0 || sy < 0 {
            return;
        }
        let (u, v) = (sx as usize, sy as usize);
        if u >= self.sw || v >= self.sh {
            return;
        }
        let i = v * self.sw + u;
        if depth > self.zbuf[i] {
            self.zbuf[i] = depth;
            let l = luma.clamp(0.0, 1.0);
            self.luma[i] = (l * 255.0) as u8;
        }
    }

    pub fn write_to<W: Write>(&self, w: &mut W) -> std::io::Result<()> {
        let mut buf = Vec::with_capacity(self.w * self.h + self.h * 2);
        let last = LUMA_RAMP.len() - 1;
        for row in 0..self.h {
            let s0 = row * 2 * self.sw;
            let s1 = s0 + self.sw;
            for col in 0..self.w {
                let c0 = col * 2;
                let c1 = c0 + 1;
                let sum = self.luma[s0 + c0] as u32
                    + self.luma[s0 + c1] as u32
                    + self.luma[s1 + c0] as u32
                    + self.luma[s1 + c1] as u32;
                let avg = sum / 4;
                let idx = (avg as usize * last + 127) / 255;
                buf.push(LUMA_RAMP[idx.min(last)]);
            }
            if row + 1 < self.h {
                buf.extend_from_slice(b"\r\n");
            }
        }
        w.write_all(&buf)
    }

    #[cfg(test)]
    pub fn to_string_lossy(&self) -> String {
        let mut v = Vec::new();
        self.write_to(&mut v).unwrap();
        String::from_utf8(v.into_iter().filter(|&b| b != b'\r').collect()).unwrap()
    }

    #[cfg(test)]
    pub fn non_blank_count(&self) -> usize {
        self.to_string_lossy()
            .chars()
            .filter(|c| !c.is_whitespace())
            .count()
    }
}

/// Perspective project a world-space point onto output-cell coords (floats).
/// `cam` is camera distance along +z. Returns `depth = 1/zc` (closer = larger).
/// Character cells are ~2:1 tall:wide, so x is stretched 2×.
pub fn project(p: [f32; 3], canvas: &Canvas, cam: f32, scale: f32) -> (f32, f32, f32) {
    let zc = p[2] + cam;
    if zc < 0.1 {
        return (f32::NAN, f32::NAN, f32::NEG_INFINITY);
    }
    let inv = 1.0 / zc;
    let cx = canvas.w as f32 * 0.5;
    let cy = canvas.h as f32 * 0.5;
    let sx = cx + 2.0 * scale * p[0] * inv;
    let sy = cy - scale * p[1] * inv;
    (sx, sy, inv)
}
