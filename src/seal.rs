use fontdue::Font;

pub const KANJI_NAMES: &[&str] = &[
    "none", "me / eye", "chi / blood", "ou / king", "naka / center", "ta / field",
    "hi / sun", "ju / cross", "kawa / river", "hito / human", "dai / great",
];

pub struct Seal {
    pub size: usize,
    pub ink: bool,
    pub core: Vec<f32>,
    pub glow: Vec<f32>,
    pub rgb: Option<Vec<[f32; 3]>>,
}

impl Seal {
    pub fn empty(size: usize) -> Self {
        Seal { size, ink: false, core: vec![0.0; size * size], glow: vec![0.0; size * size], rgb: None }
    }

    fn finish(size: usize, core: Vec<f32>, rgb: Option<Vec<[f32; 3]>>) -> Self {
        let ink = core.iter().any(|&v| v > 0.01);
        let glow = blur(&core, size, (size / 22).max(2));
        Seal { size, ink, core, glow, rgb }
    }

    #[inline(always)]
    pub fn sample(&self, u: f32, v: f32) -> (f32, f32) {
        if !(u >= 0.0 && u < 1.0 && v >= 0.0 && v < 1.0) { return (0.0, 0.0); }
        let n = self.size;
        let p = ((v * n as f32) as usize).min(n - 1) * n + ((u * n as f32) as usize).min(n - 1);
        if p >= self.core.len() || p >= self.glow.len() { return (0.0, 0.0); }
        (self.core[p], self.glow[p])
    }

    #[inline(always)]
    pub fn sample_rgb(&self, u: f32, v: f32) -> [f32; 3] {
        let t = match &self.rgb { Some(t) => t, None => return [1.0; 3] };
        if !(u >= 0.0 && u < 1.0 && v >= 0.0 && v < 1.0) { return [0.0; 3]; }
        let n = self.size;
        let p = ((v * n as f32) as usize).min(n - 1) * n + ((u * n as f32) as usize).min(n - 1);
        if p >= t.len() { return [0.0; 3]; }
        t[p]
    }    
}

fn blur(src: &[f32], n: usize, r: usize) -> Vec<f32> {
    let mut tmp = vec![0.0f32; n * n];
    let mut out = vec![0.0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let (a, b) = (x.saturating_sub(r), (x + r).min(n - 1));
            let mut s = 0.0;
            for k in a..=b { s += src[y * n + k]; }
            tmp[y * n + x] = s / (b - a + 1) as f32;
        }
    }
    for y in 0..n {
        let (a, b) = (y.saturating_sub(r), (y + r).min(n - 1));
        for x in 0..n {
            let mut s = 0.0;
            for k in a..=b { s += tmp[k * n + x]; }
            out[y * n + x] = s / (b - a + 1) as f32;
        }
    }
    out
}

struct Stroke { a: [f32; 2], b: [f32; 2], w: f32 }
const fn s(ax: f32, ay: f32, bx: f32, by: f32, w: f32) -> Stroke { Stroke { a: [ax, ay], b: [bx, by], w } }
const W: f32 = 0.030;

const ME: &[Stroke] = &[
    s(0.30, 0.12, 0.30, 0.88, W), s(0.70, 0.12, 0.70, 0.88, W), s(0.30, 0.12, 0.70, 0.12, W),
    s(0.30, 0.373, 0.70, 0.373, W), s(0.30, 0.627, 0.70, 0.627, W), s(0.30, 0.88, 0.70, 0.88, W),
];
const CHI: &[Stroke] = &[
    s(0.46, 0.06, 0.34, 0.17, W * 0.9), s(0.24, 0.22, 0.76, 0.22, W), s(0.24, 0.22, 0.24, 0.78, W),
    s(0.41, 0.22, 0.41, 0.78, W * 0.85), s(0.59, 0.22, 0.59, 0.78, W * 0.85),
    s(0.76, 0.22, 0.76, 0.78, W), s(0.14, 0.86, 0.86, 0.86, W * 1.1),
];
const OU: &[Stroke] = &[
    s(0.24, 0.18, 0.76, 0.18, W), s(0.30, 0.50, 0.70, 0.50, W),
    s(0.18, 0.84, 0.82, 0.84, W * 1.1), s(0.50, 0.18, 0.50, 0.84, W),
];
const NAKA: &[Stroke] = &[
    s(0.30, 0.24, 0.70, 0.24, W), s(0.30, 0.72, 0.70, 0.72, W), s(0.30, 0.24, 0.30, 0.72, W),
    s(0.70, 0.24, 0.70, 0.72, W), s(0.50, 0.08, 0.50, 0.92, W),
];
const TA: &[Stroke] = &[
    s(0.22, 0.18, 0.78, 0.18, W), s(0.22, 0.82, 0.78, 0.82, W), s(0.22, 0.18, 0.22, 0.82, W),
    s(0.78, 0.18, 0.78, 0.82, W), s(0.50, 0.18, 0.50, 0.82, W), s(0.22, 0.50, 0.78, 0.50, W),
];
const HI: &[Stroke] = &[
    s(0.34, 0.12, 0.66, 0.12, W), s(0.34, 0.88, 0.66, 0.88, W), s(0.34, 0.12, 0.34, 0.88, W),
    s(0.66, 0.12, 0.66, 0.88, W), s(0.34, 0.50, 0.66, 0.50, W),
];
const JU: &[Stroke] = &[s(0.14, 0.50, 0.86, 0.50, W), s(0.50, 0.10, 0.50, 0.90, W)];
const KAWA: &[Stroke] = &[
    s(0.28, 0.14, 0.24, 0.86, W * 0.9), s(0.50, 0.20, 0.50, 0.78, W * 0.85), s(0.74, 0.12, 0.74, 0.88, W),
];
const HITO: &[Stroke] = &[s(0.52, 0.12, 0.22, 0.88, W), s(0.50, 0.34, 0.80, 0.88, W)];
const DAI: &[Stroke] = &[
    s(0.16, 0.32, 0.84, 0.32, W), s(0.50, 0.10, 0.24, 0.90, W), s(0.52, 0.40, 0.80, 0.90, W),
];

fn strokes(i: usize) -> &'static [Stroke] {
    match i {
        1 => ME, 2 => CHI, 3 => OU, 4 => NAKA, 5 => TA,
        6 => HI, 7 => JU, 8 => KAWA, 9 => HITO, 10 => DAI,
        _ => &[],
    }
}

pub fn kanji(idx: usize, size: usize) -> Seal {
    let st = strokes(idx);
    if st.is_empty() { return Seal::empty(size); }
    let mut core = vec![0.0f32; size * size];
    let aa = 1.6 / size as f32;
    for j in 0..size {
        let py = (j as f32 + 0.5) / size as f32;
        for i in 0..size {
            let px = (i as f32 + 0.5) / size as f32;
            let mut d = f32::MAX;
            for k in st {
                let (vx, vy) = (k.b[0] - k.a[0], k.b[1] - k.a[1]);
                let (wx, wy) = (px - k.a[0], py - k.a[1]);
                let l2 = vx * vx + vy * vy;
                let t = if l2 > 1e-9 { ((wx * vx + wy * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
                let (dx, dy) = (wx - vx * t, wy - vy * t);
                d = d.min((dx * dx + dy * dy).sqrt() - k.w);
            }
            let t = ((d - aa) / (-2.0 * aa)).clamp(0.0, 1.0);
            core[j * size + i] = t * t * (3.0 - 2.0 * t);
        }
    }
    Seal::finish(size, core, None)
}

pub fn text(txt: &str, font: &Font, size: usize) -> Seal {
    let chars: Vec<char> = txt.chars().filter(|c| !c.is_whitespace()).take(4).collect();
    if chars.is_empty() { return Seal::empty(size); }
    let px = 128.0;
    let (asc, desc) = font.horizontal_line_metrics(px).map(|m| (m.ascent, m.descent)).unwrap_or((px * 0.8, -px * 0.2));
    let h = (asc - desc).ceil().max(1.0) as usize;
    let mut pen = 0.0f32;
    let mut parts = Vec::new();
    for &ch in &chars {
        let (m, cov) = font.rasterize(ch, px);
        parts.push((m, cov, pen));
        pen += m.advance_width.max(px * 0.35);
    }
    let w = pen.ceil().max(1.0) as usize;
    let mut canvas = vec![0.0f32; w * h];
    for (m, cov, penx) in parts {
        let x0 = penx as i32 + m.xmin;
        let y0 = (asc - (m.ymin as f32 + m.height as f32)) as i32;
        for j in 0..m.height {
            for i in 0..m.width {
                let (x, y) = (x0 + i as i32, y0 + j as i32);
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { continue }
                canvas[y as usize * w + x as usize] = cov[j * m.width + i] as f32 / 255.0;
            }
        }
    }
    let sc = (size as f32 * 0.88) / (w.max(h) as f32);
    let dw = ((w as f32 * sc).round() as usize).clamp(1, size);
    let dh = ((h as f32 * sc).round() as usize).clamp(1, size);
    let (ox, oy) = ((size - dw) / 2, (size - dh) / 2);
    let mut core = vec![0.0f32; size * size];
    for j in 0..dh {
        let sy0 = (j as f32 / sc) as usize;
        let sy1 = (((j + 1) as f32 / sc).ceil() as usize).min(h);
        for i in 0..dw {
            let sx0 = (i as f32 / sc) as usize;
            let sx1 = (((i + 1) as f32 / sc).ceil() as usize).min(w);
            let (mut sum, mut cnt) = (0.0f32, 0.0f32);
            for y in sy0..sy1.max(sy0 + 1).min(h) {
                for x in sx0..sx1.max(sx0 + 1).min(w) {
                    sum += canvas[y * w + x];
                    cnt += 1.0;
                }
            }
            core[(oy + j) * size + ox + i] = if cnt > 0.0 { sum / cnt } else { 0.0 };
        }
    }
    Seal::finish(size, core, None)
}

pub fn image(path: &str, size: usize, invert: bool, gain: f32, color: bool) -> Result<Seal, String> {
    if path.trim().is_empty() { return Err("empty path".into()); }
    let src = image::open(path.trim()).map_err(|e| e.to_string())?;
    let fit = src.resize(size as u32, size as u32, image::imageops::FilterType::Triangle).to_rgba8();
    let (fw, fh) = (fit.width() as usize, fit.height() as usize);
    let (ox, oy) = ((size - fw.min(size)) / 2, (size - fh.min(size)) / 2);
    let mut core = vec![0.0f32; size * size];
    let mut rgb = vec![[0.0f32; 3]; size * size];
    for j in 0..fh.min(size) {
        for i in 0..fw.min(size) {
            let p = fit.get_pixel(i as u32, j as u32).0;
            let a = p[3] as f32 / 255.0;
            let l = (0.30 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32) / 255.0;
            let v = if invert { 1.0 - l } else { l };
            core[(oy + j) * size + ox + i] = (v * gain).clamp(0.0, 1.0) * a;
            rgb[(oy + j) * size + ox + i] = [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0];
        }
    }
    Ok(Seal::finish(size, core, if color { Some(rgb) } else { None }))
}
