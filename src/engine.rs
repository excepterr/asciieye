use crate::config::Config;
use crate::seal::Seal;

#[inline(always)]
fn fsin(x: f32) -> f32 {
    let k = (x * 0.159154943 + 0.5).floor();
    let t = x - k * 6.28318531;
    let t2 = t * t;
    t * (1.0 + t2 * (-0.166666667 + t2 * (0.008333333 - t2 * 0.000198413)))
}

#[inline(always)]
fn fcos(x: f32) -> f32 { fsin(x + 1.57079633) }

#[inline(always)]
fn fexp(x: f32) -> f32 {
    let mut t = (1.0 + x.max(-30.0) * 0.0009765625).max(0.0);
    t *= t; t *= t; t *= t; t *= t; t *= t;
    t *= t; t *= t; t *= t; t *= t; t *= t;
    t
}

pub const PATTERN_NAMES: &[&str] = &[
    "rays", "rings", "squiggles", "craters", "spiral",
    "cells", "cracks", "waves", "stipple", "vortex",
];

#[inline(always)]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0 + 1e-8)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline(always)]
fn hash_noise(x: f32, y: f32, seed: f32) -> f32 {
    let n = fsin(x * 2.3 + y * 3.1 + seed) * 0.45
        + fcos(x * 5.7 - y * 4.9 + seed * 1.6) * 0.30
        + fsin(x * 13.1 + y * 11.7 - seed * 2.1) * 0.15
        + fcos(x * 27.3 - y * 23.9 + seed * 0.7) * 0.10;
    0.5 + 0.5 * n
}

#[inline(always)]
fn sign(x: f32) -> f32 { if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 } }

struct Rng(u64);
impl Rng {
    #[inline]
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    #[inline]
    fn uniform(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * ((self.next() >> 40) as f32 / (1u64 << 24) as f32)
    }
    #[inline]
    fn int(&mut self, lo: i64, hi: i64) -> i64 { lo + (self.next() % (hi - lo) as u64) as i64 }
}

struct Texture { size: usize, rgb: Vec<[f32; 3]> }

impl Texture {
    fn procedural(size: usize) -> Self {
        let mut rgb = vec![[0.0f32; 3]; size * size];
        let inv = (size - 1).max(1) as f32;
        for j in 0..size {
            let v = j as f32 / inv;
            for i in 0..size {
                let u = i as f32 / inv;
                let (du, dv) = (u - 0.5, v - 0.5);
                let rad = (du * du + dv * dv).sqrt();
                let ang = dv.atan2(du);
                let n1 = hash_noise(u * 6.5, v * 6.5, 1.3);
                let n2 = hash_noise(u * 14.0, v * 14.0, 3.7);
                let n3 = hash_noise(u * 29.0, v * 29.0, 7.1);
                let fbm = 0.52 * n1 + 0.32 * n2 + 0.16 * n3;
                let rays = 0.48 * (ang * 8.0 + n1 * 1.4).sin().abs().powi(3)
                    + 0.36 * (ang * 15.0 - rad * 18.0).cos().abs().powi(4)
                    + 0.28 * (ang * 27.0 + (rad * 22.0).sin() * 1.8).sin().abs().powi(2);
                let ip = (0.28 + 0.52 * fbm + 0.42 * rays
                    - 0.38 * (-((rad - 0.17).powi(2)) / 0.008).exp()).clamp(0.0, 1.0);
                let ir = (0.42 + 0.58 * ip).clamp(0.0, 1.0);
                let ig = ((ip - 0.24) * 1.05).clamp(0.0, 1.0);
                let ib = ((ip - 0.22) * 1.08).clamp(0.0, 1.0);
                let cheek = (-(((u - 0.26).powi(2)) / 0.08 + ((v - 0.78).powi(2)) / 0.06)).exp() * 0.42;
                let brow = (-(((u - 0.72).powi(2)) / 0.10 + ((v - 0.22).powi(2)) / 0.05)).exp() * 0.24;
                let sv = (fbm * 0.88 + cheek + brow - 0.16).clamp(0.0, 1.0);
                let sr = (sv * 1.12).clamp(0.0, 1.0);
                let sg = ((sv - 0.28) * 1.25).clamp(0.0, 1.0);
                let sb = ((sv - 0.26) * 1.25).clamp(0.0, 1.0);
                let m = smoothstep(0.38, 0.30, rad);
                rgb[j * size + i] = [ir * m + sr * (1.0 - m), ig * m + sg * (1.0 - m), ib * m + sb * (1.0 - m)];
            }
        }
        Texture { size, rgb }
    }

    #[inline(always)]
    fn sample(&self, u: f32, v: f32) -> [f32; 3] {
        let m = (self.size - 1) as i32;
        let ix = ((u * m as f32) as i32).clamp(0, m) as usize;
        let iy = ((v * m as f32) as i32).clamp(0, m) as usize;
        self.rgb[iy * self.size + ix]
    }
}

#[derive(Clone, Copy, Default)]
pub struct Gaze {
    pub yaw: f32, pub pitch: f32, pub pupil_scale: f32, pub lid_open: f32, pub threat: f32,
}

pub struct Frame { pub chars: Vec<u8>, pub colors: Vec<[u8; 3]> }

struct Shade<'a> {
    ax: &'a [f32], ay: &'a [f32], nx: &'a [f32], ny: &'a [f32], nz: &'a [f32],
    tex: &'a Texture, seal: &'a Seal, cfg: &'a Config,
    cy: f32, sy: f32, cp: f32, sp: f32, yaw: f32, pitch: f32,
    lid_open: f32, threat: f32, pupil_r: f32, pupil_inv: f32,
    rc: f32, rs: f32, seal_k: f32, seal_pulse: f32, aspect: f32,
    scale: f32, off_x: f32, off_y: f32,
}

impl<'a> Shade<'a> {
    fn pixel(&self, p: usize) -> [f32; 3] {
        let c = self.cfg;
        let ax = self.ax[p];
        let ay = self.ay[p];
        let tx = ax * 0.97 + ay * 0.20;
        let ty = -ax * 0.20 + ay * 0.97;
        let shift = self.pitch * 0.32;
        let q0 = (1.0 - (tx / 1.46) * (tx / 1.46)).clamp(0.0, 1.0);
        let sq = q0.sqrt();
        let arch = sq * sq.sqrt();
        let uy = -self.lid_open * 0.92 * arch + shift * 0.62;
        let ly = self.lid_open * 0.80 * arch + shift * 0.34;
        let inside = ty > uy && ty < ly && tx.abs() < 1.46;

        let (mut er, mut eg, mut eb) = (0.0f32, 0.0f32, 0.0f32);
        if inside {
            let nz = self.nz[p];
            let nx = self.nx[p];
            let ny = self.ny[p];
            let x1 = nx * self.cy + nz * self.sy;
            let z1 = -nx * self.sy + nz * self.cy;
            let y2 = ny * self.cp - z1 * self.sp;
            let z2 = ny * self.sp + z1 * self.cp;
            let proj = 0.54 / (z2 + 0.50).max(0.35);
            let u = 0.50 + x1 * proj;
            let v = 0.50 + y2 * proj;
            let du = u - 0.50;
            let dv = v - 0.50;
            let rad = (du * du + dv * dv).sqrt();
            let ang = dv.atan2(du);
            let outer = 0.34f32;
            let warp = smoothstep(outer, 0.06, rad);
            let rw = if rad < outer { rad * (1.0 + warp * (self.pupil_inv - 1.0) * 0.52) } else { rad };
            let (ca, sa) = (fcos(ang), fsin(ang));
            let tex = self.tex.sample(0.50 + ca * rw, 0.50 + sa * rw);
            let rl = 0.30 * tex[0] + 0.59 * tex[1] + 0.11 * tex[2];
            let in_pupil = rad < self.pupil_r;
            let in_limbal = rad >= outer - 0.032 && rad < outer + 0.014;
            let in_sclera = rad >= outer;

            let veins = fsin(ang * 14.0 + fsin(rad * 22.0) * 2.2).abs().powi(9)
                * smoothstep(outer, outer + 0.20, rad);
            let spl = hash_noise(u * 22.0, v * 22.0, 3.1);
            let scratch = fsin(v * 95.0 + fcos(u * 12.0)).abs() > 0.96 && spl > 0.62;
            let shade = (0.95 - (rad - outer) * 1.15 - 0.18 * (1.0 - nz)).clamp(0.22, 1.0);
            let vw = (veins * c.vein_amt).clamp(0.0, 1.0);
            let (sr, sg, sb) = if spl > 0.87 || scratch {
                (0.02, 0.02, 0.02)
            } else {
                ((shade * (1.0 - vw + vw * c.vein_col[0])).clamp(0.0, 1.0) * c.sclera[0],
                 (shade * (1.0 - vw + vw * c.vein_col[1])).clamp(0.0, 1.0) * c.sclera[1],
                 (shade * (1.0 - vw + vw * c.vein_col[2])).clamp(0.0, 1.0) * c.sclera[2])
            };

            let a2 = ang + c.pat_rot * 0.0174532925;
            let rp = rad * c.pat_scale;
            let pn = hash_noise(u * 9.0, v * 9.0, 5.3);
            let base = match c.pat_mode {
                1 => fsin(rp * 46.0).abs().powi(6),
                2 => fsin(a2 * 5.0 + fsin(rp * 26.0) * 3.2 + pn * 5.0).abs().powi(12),
                3 => fexp(-((pn - 0.60) * (pn - 0.60)) / 0.0035)
                    * (0.45 + 0.85 * hash_noise(u * 21.0, v * 21.0, 9.1)),
                4 => fsin(a2 * 3.0 + rp * 55.0).abs().powi(8),
                5 => (fcos(a2 * 11.0).abs() * fcos(rp * 34.0).abs()).powi(3),
                6 => fsin(a2 * 9.0 + pn * 2.4).abs().powi(20)
                    + 0.7 * fcos(a2 * 17.0 - rp * 9.0).abs().powi(24),
                7 => (fsin(rp * 52.0 + fsin(a2 * 7.0) * 4.0).abs()
                    * fcos(rp * 23.0 - a2 * 3.0).abs()).powi(2),
                8 => if hash_noise(u * 38.0, v * 38.0, 2.7) > 0.72 { 1.0 } else { 0.0 },
                9 => fsin(a2 * 5.0 - rp * 38.0 + pn * 3.0).abs().powi(5)
                    * (0.4 + 0.6 * fcos(rp * 9.0).abs()),
                _ => fsin(a2 * 7.0 + 0.35).abs().powi(10) * 0.85
                    + fcos(a2 * 13.0 - 0.8).abs().powi(14) * 0.70
                    + fsin(a2 * 23.0 + rp * 18.0).abs().powi(6) * 0.45,
            };
            let dr = rad - (outer - 0.055);
            let rim = fexp(-(dr * dr) / 0.0022) * (0.45 + 0.85 * hash_noise(ang * 4.5, rad * 20.0, 1.7));
            let iw = (base * c.pat_gain + (if rl > 0.42 { 1.0 } else { 0.0 }) * c.pat_tex
                + rim * c.pat_rim).clamp(0.0, 1.0);
            let fib = 0.42 + 0.58 * fsin(ang * 28.0 + fsin(rad * 25.0) * 1.6).abs();
            let ic = ((0.52 + 0.55 * tex[0] + 0.38 * fib) * (1.0 + 0.45 * self.threat)).clamp(0.0, 1.0);
            let d = c.iris_mix;
            let mut ir = (ic * d * c.iris[0]).max(iw * c.pat_col[0]).clamp(0.0, 1.0);
            let mut ig = (ic * d * c.iris[1]).max(iw * c.pat_col[1]).clamp(0.0, 1.0);
            let mut ib = (ic * d * c.iris[2]).max(iw * c.pat_col[2]).clamp(0.0, 1.0);
            if in_limbal { ir *= 0.20; ig *= 0.20; ib *= 0.20; }

            let p1x = ax + 0.18 - self.yaw * 0.45;
            let p1y = ay + 0.16 - self.pitch * 0.45;
            let p2x = ax - 0.24 - self.yaw * 0.35;
            let p2y = ay - 0.12 - self.pitch * 0.35;
            let glint = (fexp(-(p1x * p1x + p1y * p1y) / 0.0055)
                + 0.85 * fexp(-(p2x * p2x + p2y * p2y) / 0.0025)).clamp(0.0, 1.0);

            let (mut r0, mut g0, mut b0) = if in_sclera { (sr, sg, sb) }
                else if in_pupil { (0.01, 0.01, 0.01) } else { (ir, ig, ib) };
            r0 = (r0 + glint * 0.98).min(1.0);
            g0 = (g0 + glint * 0.98).min(1.0);
            b0 = (b0 + glint * 0.98).min(1.0);

            if self.seal.ink {
                let su = du * self.seal_k;
                let sv = dv * self.seal_k;
                let uu = su * self.rc - sv * self.rs + 0.5;
                let vv = su * self.rs + sv * self.rc + 0.5;
                let (m, gl) = self.seal.sample(uu, vv);
                if m > 0.0 || gl > 0.0 {
                    let a = m * self.seal_pulse;
                    let col = if self.seal.rgb.is_some() {
                        let t = self.seal.sample_rgb(uu, vv);
                        [t[0] * c.seal_col[0], t[1] * c.seal_col[1], t[2] * c.seal_col[2]]
                    } else { c.seal_col };
                    let g = gl * c.seal_glow;
                    r0 = r0 * (1.0 - a) + col[0] * a + g * c.env[0];
                    g0 = g0 * (1.0 - a) + col[1] * a + g * c.env[1];
                    b0 = b0 * (1.0 - a) + col[2] * a + g * c.env[2];
                }
            }
            let shadow = smoothstep(0.0, 0.14, ty - uy) * smoothstep(0.0, 0.06, ly - ty);
            er = r0 * (0.28 + 0.72 * shadow);
            eg = g0 * (0.16 + 0.84 * shadow);
            eb = b0 * (0.16 + 0.84 * shadow);
        }

        let ku = 0.50 + ax * 0.34;
        let kv = 0.50 + ay * 0.45 + (0.72 - self.lid_open) * 0.22 * sign(ty - (uy + ly) * 0.5);
        let sref = self.tex.sample(ku, kv);
        let lum = (0.35 * sref[0] + 0.50 * sref[1] + 0.35 * hash_noise(ax * 7.0, ay * 8.0, 2.4)).clamp(0.0, 1.0);
        let (mut kr, mut kg, mut kb) = if lum > 0.62 { (0.92, 0.88, 0.90) }
            else if lum > 0.22 { ((lum * 1.15 * (1.0 + 0.25 * self.threat)).clamp(0.30, 0.85), lum * 0.16, lum * 0.18) }
            else { (0.03, 0.02, 0.02) };
        let m = c.env_mix;
        if lum > 0.62 {
            let h = m * 0.5;
            kr *= 1.0 - h + h * c.env[0];
            kg *= 1.0 - h + h * c.env[1];
            kb *= 1.0 - h + h * c.env[2];
        } else if lum > 0.22 {
            let bse = (lum * 1.25 * (1.0 + 0.20 * self.threat)).clamp(0.25, 0.98);
            kr = kr * (1.0 - m) + bse * c.env[0] * m;
            kg = kg * (1.0 - m) + bse * c.env[1] * m;
            kb = kb * (1.0 - m) + bse * c.env[2] * m;
        }

        let atx = tx.abs();
        let (mut r, mut g, mut b) = if inside { (er, eg, eb) } else { (kr, kg, kb) };
        if atx < 1.46 {
            let rim_lid = (ty - uy).abs() < 0.048 || (ty - ly).abs() < 0.036;
            let mut black = rim_lid;
            if !black && atx < 1.42 && ty <= uy + 0.05 && ty > uy - 0.40 {
                let lu = fsin(tx * 24.0 + fsin(ty * 15.0) * 2.1) + 0.6 * fcos(tx * 43.0 - ty * 10.0);
                black = lu > (0.28 + (uy - ty) * 1.9);
            }
            if !black && atx < 1.40 && ty >= ly - 0.04 && ty < ly + 0.32 {
                let ll = fsin(tx * 20.0 - fcos(ty * 13.0) * 1.8) + 0.55 * fcos(tx * 39.0 + ty * 9.0);
                black = ll > (0.38 + (ty - ly) * 2.2);
            }
            if black { r = 0.02; g = 0.01; b = 0.01; }
        }
        if c.vignette > 0.0 {
            let gx = ax * self.scale / self.aspect + self.off_x;
            let gy = ay * self.scale + self.off_y;
            let q = (gx * gx + gy * gy) * 0.62;
            let vv = 1.0 - c.vignette * q.clamp(0.0, 1.0);
            r *= vv; g *= vv; b *= vv;
        }
        [r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0)]
    }    
}

pub struct CrimsonEyeEngine {
    cols: usize, rows: usize, aspect: f32, cell_aspect: f32,
    scale: f32, off_x: f32, off_y: f32,
    ax: Vec<f32>, ay: Vec<f32>, nx: Vec<f32>, ny: Vec<f32>, nz: Vec<f32>, grain: Vec<f32>,
    tex: Texture, seal: Seal, ramp: Vec<u8>,
    yaw: f32, pitch: f32, vyaw: f32, vpitch: f32, pupil_scale: f32,
    br: Vec<f32>, bg_: Vec<f32>, bb: Vec<f32>, frame: Frame,
}

impl CrimsonEyeEngine {
    pub fn new(cols: usize, rows: usize, cell_aspect: f32, cfg: &Config) -> Self {
        let n = cols * rows;
        let mut e = CrimsonEyeEngine {
            cols, rows, aspect: 1.0, cell_aspect,
            scale: cfg.eye_scale.clamp(0.15, 3.0), off_x: cfg.eye_off_x, off_y: cfg.eye_off_y,
            ax: vec![0.0; n], ay: vec![0.0; n], nx: vec![0.0; n], ny: vec![0.0; n],
            nz: vec![0.0; n], grain: vec![0.0; n],
            tex: Texture::procedural(cfg.tex_size as usize),
            seal: Seal::empty(cfg.seal_res as usize),
            ramp: cfg.ramp.bytes().collect(),
            yaw: 0.0, pitch: 0.0, vyaw: 0.0, vpitch: 0.0, pupil_scale: 1.0,
            br: vec![0.0; n], bg_: vec![0.0; n], bb: vec![0.0; n],
            frame: Frame { chars: vec![b' '; n], colors: vec![[0, 0, 0]; n] },
        };
        e.build_grid();
        e
    }

    fn build_grid(&mut self) {
        let (cols, rows) = (self.cols, self.rows);
        let n = cols * rows;
        self.aspect = cols as f32 * self.cell_aspect / rows as f32;
        let rs = 1.18f32;
        for v in [&mut self.ax, &mut self.ay, &mut self.nx, &mut self.ny, &mut self.nz,
                  &mut self.br, &mut self.bg_, &mut self.bb, &mut self.grain] {
            v.resize(n, 0.0);
        }
        self.frame.chars.resize(n, b' ');
        self.frame.colors.resize(n, [0, 0, 0]);
        let mut rng = Rng(666);
        for r in 0..rows {
            let gy = -1.0 + 2.0 * r as f32 / (rows - 1).max(1) as f32;
            for cc in 0..cols {
                let gx = -1.0 + 2.0 * cc as f32 / (cols - 1).max(1) as f32;
                let p = r * cols + cc;
                let s = self.scale.max(0.05);
                let x = (gx - self.off_x) * self.aspect / s;
                let y = (gy - self.off_y) / s;
                self.ax[p] = x;
                self.ay[p] = y;
                let r2 = x * x + y * y;
                self.nz[p] = (rs * rs - r2).max(0.0).sqrt() / rs;
                self.nx[p] = x / rs;
                self.ny[p] = y / rs;
                self.grain[p] = rng.uniform(-0.06, 0.06);
            }    
        }
    }

    pub fn resize(&mut self, cols: usize, rows: usize, cell_aspect: f32) {
        if cols == self.cols && rows == self.rows && (cell_aspect - self.cell_aspect).abs() < 1e-6 { return; }
        self.cols = cols;
        self.rows = rows;
        self.cell_aspect = cell_aspect;
        self.build_grid();
    }

    pub fn set_seal(&mut self, s: Seal) { self.seal = s; }
    pub fn set_transform(&mut self, scale: f32, ox: f32, oy: f32) {
        let s = scale.clamp(0.15, 3.0);
        if (s - self.scale).abs() < 1e-4 && (ox - self.off_x).abs() < 1e-4 && (oy - self.off_y).abs() < 1e-4 { return }
        self.scale = s;
        self.off_x = ox;
        self.off_y = oy;
        self.build_grid();
    }
    pub fn set_ramp(&mut self, r: &str) { if !r.is_empty() { self.ramp = r.bytes().collect(); } }
    pub fn set_texture(&mut self, size: usize) { self.tex = Texture::procedural(size.clamp(64, 1024)); }

    pub fn step_physics(&mut self, dt: f32, mx: f32, my: f32, t: f32, click: f32, blink: f32, c: &Config) -> Gaze {
        let sx = (0.014 * (t * 7.3).sin() + 0.008 * (t * 17.1).cos()) * c.saccade;
        let sy = (0.010 * (t * 6.1).cos() + 0.006 * (t * 14.9).sin()) * c.saccade;
        let dy = (mx * 0.56 + sx).clamp(-0.62, 0.62);
        let dp = (my * 0.44 + sy).clamp(-0.46, 0.46);
        self.vyaw += ((dy - self.yaw) * c.stiffness - self.vyaw * c.damping) * dt;
        self.vpitch += ((dp - self.pitch) * c.stiffness - self.vpitch * c.damping) * dt;
        self.yaw += self.vyaw * dt;
        self.pitch += self.vpitch * dt;
        let dist = (mx * mx + my * my).sqrt();
        let prox = (1.0 - dist / 0.85).clamp(0.0, 1.0);
        let threat = (prox * 0.85 + click * 0.9 + c.threat).clamp(0.0, 1.6);
        let target = ((1.12 - 0.46 * prox - 0.25 * click) * c.pupil).clamp(0.35, 2.2);
        self.pupil_scale += (target - self.pupil_scale) * (dt * 11.0).min(1.0);
        let base = c.lid_base - 0.14 * click - 0.06 * prox;
        Gaze {
            yaw: self.yaw, pitch: self.pitch, pupil_scale: self.pupil_scale,
            lid_open: (base * (1.0 - blink)).clamp(0.02, 0.95), threat,
        }
    }

    pub fn render_frame(&mut self, t: f32, g: &Gaze, glitch: f32, cfg: &Config) -> &Frame {
        let n = self.cols * self.rows;
        let rot = cfg.seal_rot.to_radians();
        let sh = Shade {
            ax: &self.ax, ay: &self.ay, nx: &self.nx, ny: &self.ny, nz: &self.nz,
            tex: &self.tex, seal: &self.seal, cfg,
            cy: (-g.yaw).cos(), sy: (-g.yaw).sin(), cp: g.pitch.cos(), sp: g.pitch.sin(),
            yaw: g.yaw, pitch: g.pitch, lid_open: g.lid_open, threat: g.threat,
            pupil_r: 0.135 * g.pupil_scale, pupil_inv: 1.0 / g.pupil_scale.max(0.48),
            rc: rot.cos(), rs: rot.sin(),
            seal_k: 1.0 / (2.0 * cfg.seal_size.max(0.02)),
            seal_pulse: cfg.seal_op * (0.86 + 0.14 * (t * 1.7).sin()),
            aspect: self.aspect.max(0.01),
            scale: self.scale, off_x: self.off_x, off_y: self.off_y,
        };
        let nt = (if cfg.threads <= 0.0 {
            std::thread::available_parallelism().map(|v| v.get()).unwrap_or(4)
        } else { cfg.threads as usize }).clamp(1, 16);
        if nt == 1 || n < 4096 {
            for p in 0..n {
                let c = sh.pixel(p);
                self.br[p] = c[0];
                self.bg_[p] = c[1];
                self.bb[p] = c[2];
            }
        } else {
            let chunk = (n + nt - 1) / nt;
            let (br, bg_, bb) = (&mut self.br, &mut self.bg_, &mut self.bb);
            std::thread::scope(|sc| {
                let mut r = br.as_mut_slice();
                let mut gg = bg_.as_mut_slice();
                let mut b = bb.as_mut_slice();
                let mut start = 0usize;
                while !r.is_empty() {
                    let len = chunk.min(r.len());
                    let (r0, r1) = r.split_at_mut(len);
                    let (g0, g1) = gg.split_at_mut(len);
                    let (b0, b1) = b.split_at_mut(len);
                    let sh = &sh;
                    sc.spawn(move || {
                        for i in 0..len {
                            let c = sh.pixel(start + i);
                            r0[i] = c[0];
                            g0[i] = c[1];
                            b0[i] = c[2];
                        }
                    });
                    r = r1;
                    gg = g1;
                    b = b1;
                    start += len;
                }
            });
        }

        if glitch > 0.05 {
            let cols = self.cols;
            let mut rng = Rng((t * 48.0) as u64);
            let mut tmp = vec![0.0f32; cols];
            for _ in 0..(6.0 + glitch * 16.0) as usize {
                let rr = rng.int(3, self.rows as i64 - 3).max(0) as usize;
                let sh = rng.int(-16, 17);
                let base = rr * cols;
                if base + cols > self.br.len() { continue }
                roll(&mut self.br, base, cols, sh, &mut tmp);
                roll(&mut self.bg_, base, cols, sh, &mut tmp);
                roll(&mut self.bb, base, cols, sh, &mut tmp);
                if rr % 3 == 0 {
                    for k in 0..cols { self.br[base + k] = (self.br[base + k] + 0.5 * glitch).min(1.0); }
                }
            }
            for r in 0..self.rows { roll(&mut self.br, r * cols, cols, 3, &mut tmp); }
        }

        let last = self.ramp.len().saturating_sub(1);
        let ig = 1.0 / cfg.gamma.max(0.05);
        for p in 0..n {
            let (mut r, mut g, mut b) = (self.br[p], self.bg_[p], self.bb[p]);
            if (cfg.gamma - 1.0).abs() > 0.01 {
                r = r.powf(ig);
                g = g.powf(ig);
                b = b.powf(ig);
            }
            let dens = (r.max(g).max(b) + self.grain[p] * cfg.grain * 0.6).clamp(0.0, 1.0);
            if dens > 0.10 && last > 0 {
                let d = if cfg.invert { 1.0 - dens } else { dens };
                let idx = ((d * last as f32) as usize).min(last);
                self.frame.chars[p] = self.ramp[idx];
                self.frame.colors[p] = [
                    (r * 255.0).clamp(0.0, 255.0) as u8,
                    (g * 255.0).clamp(0.0, 255.0) as u8,
                    (b * 255.0).clamp(0.0, 255.0) as u8,
                ];
            } else {
                self.frame.chars[p] = b' ';
                self.frame.colors[p] = [0, 0, 0];
            }
        }
        &self.frame
    }
}

fn roll(buf: &mut [f32], base: usize, cols: usize, sh: i64, tmp: &mut [f32]) {
    for c in 0..cols {
        let src = ((c as i64 - sh).rem_euclid(cols as i64)) as usize;
        tmp[c] = buf[base + src];
    }
    buf[base..base + cols].copy_from_slice(&tmp[..cols]);
}
