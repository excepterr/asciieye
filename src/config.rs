use std::fs;
use std::path::PathBuf;

pub const THEME_NAMES: &[&str] = &["Blood", "Emerald", "Ice", "Ash", "Violet", "Rose"];

#[derive(Clone, PartialEq)]
pub struct Config {
    pub win_w: f32, pub win_h: f32, pub fps: f32, pub backend: String,
    pub font_path: String, pub seal_font: String, pub ui_font_size: f32,
    pub cell_w: f32, pub cell_h: f32, pub ramp: String,
    pub tex_size: f32, pub seal_res: f32, pub threads: f32,
    pub lid_close: f32, pub lid_base: f32, pub auto_blink: bool,
    pub eye_scale: f32, pub eye_off_x: f32, pub eye_off_y: f32,
    pub stiffness: f32, pub damping: f32, pub saccade: f32, pub pupil: f32, pub threat: f32,
    pub bg: [f32; 3], pub env: [f32; 3], pub env_mix: f32,
    pub iris: [f32; 3], pub iris_mix: f32, pub sclera: [f32; 3],
    pub vein_col: [f32; 3], pub vein_amt: f32,
    pub pat_mode: usize, pub pat_scale: f32, pub pat_rot: f32,
    pub pat_gain: f32, pub pat_tex: f32, pub pat_rim: f32, pub pat_col: [f32; 3],
    pub seal_mode: usize, pub seal_kanji: usize, pub seal_text: String, pub seal_code: String,
    pub seal_image: String, pub seal_img_color: bool, pub seal_img_invert: bool, pub seal_img_gain: f32,
    pub seal_size: f32, pub seal_rot: f32, pub seal_op: f32, pub seal_glow: f32, pub seal_col: [f32; 3],
    pub grain: f32, pub gamma: f32, pub vignette: f32, pub invert: bool,
    pub ui_width: f32, pub ui_visible: bool, pub theme: usize, pub autosave: bool,
    pub eco: bool, pub idle_fps: f32, pub idle_after: f32,
    pub auto_perf: bool, pub cpu_target: f32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            win_w: 1280.0, win_h: 860.0, fps: 30.0, backend: "x11".into(),
            font_path: String::new(), seal_font: String::new(), ui_font_size: 16.0,
            cell_w: 6.0, cell_h: 10.0, ramp: " .,:;!/|\\~+-=?*#%@MW&8$".into(),
            tex_size: 384.0, seal_res: 128.0, threads: 2.0,
            lid_close: 6.0, lid_base: 0.764, auto_blink: true,
            eye_scale: 0.8, eye_off_x: 0.0, eye_off_y: 0.0,
            stiffness: 78.0, damping: 14.5, saccade: 1.0, pupil: 1.0, threat: 0.0,
            bg: [0.020, 0.010, 0.040], env: [0.62, 0.30, 1.0], env_mix: 1.0,
            iris: [0.62, 0.28, 1.0], iris_mix: 1.0, sclera: [1.0, 1.0, 1.0],
            vein_col: [0.65, 0.30, 1.0], vein_amt: 1.0,
            pat_mode: 0, pat_scale: 1.0, pat_rot: 0.0,
            pat_gain: 0.72, pat_tex: 0.88, pat_rim: 0.78, pat_col: [0.82, 0.55, 1.0],
            seal_mode: 1, seal_kanji: 1, seal_text: "\u{773C}".into(), seal_code: "773C".into(),
            seal_image: String::new(), seal_img_color: true, seal_img_invert: false, seal_img_gain: 1.0,
            seal_size: 0.104, seal_rot: 0.0, seal_op: 0.95, seal_glow: 0.55, seal_col: [0.93, 0.86, 1.0],
            grain: 1.0, gamma: 1.0, vignette: 0.25, invert: false,
            ui_width: 380.0, ui_visible: true, theme: 4, autosave: true,
            eco: true, idle_fps: 6.0, idle_after: 2.0,
            auto_perf: true, cpu_target: 25.0,
        }
    }
}

pub fn accent(i: usize) -> [f32; 3] {
    match i {
        1 => [0.20, 0.85, 0.45],
        2 => [0.35, 0.65, 1.00],
        3 => [0.70, 0.70, 0.75],
        4 => [0.62, 0.30, 1.00],
        5 => [1.00, 0.35, 0.62],
        _ => [0.85, 0.15, 0.22],
    }
}

pub fn apply_theme(c: &mut Config, i: usize) {
    c.theme = i;
    c.env_mix = 1.0;
    c.iris_mix = 1.0;
    c.vein_amt = 1.0;
    match i {
        1 => {
            c.env = [0.25, 1.0, 0.45]; c.iris = [0.25, 1.0, 0.45]; c.vein_col = [0.20, 0.95, 0.45];
            c.bg = [0.008, 0.028, 0.018]; c.seal_col = [0.85, 1.0, 0.9]; c.pat_col = [0.80, 1.0, 0.88];
        }
        2 => {
            c.env = [0.45, 0.75, 1.0]; c.iris = [0.45, 0.75, 1.0]; c.vein_col = [0.45, 0.75, 1.0];
            c.bg = [0.008, 0.016, 0.035]; c.seal_col = [0.9, 0.97, 1.0]; c.pat_col = [0.85, 0.95, 1.0];
        }
        3 => {
            c.env = [0.85, 0.85, 0.88]; c.iris = [0.85, 0.85, 0.88]; c.vein_col = [0.80, 0.80, 0.85];
            c.bg = [0.02, 0.02, 0.022]; c.seal_col = [1.0; 3]; c.pat_col = [1.0; 3];
        }
        4 => {
            c.env = [0.62, 0.30, 1.0]; c.iris = [0.62, 0.28, 1.0]; c.vein_col = [0.65, 0.30, 1.0];
            c.bg = [0.020, 0.010, 0.040]; c.seal_col = [0.93, 0.86, 1.0]; c.pat_col = [0.82, 0.55, 1.0];
        }
        5 => {
            c.env = [1.0, 0.35, 0.62]; c.iris = [1.0, 0.35, 0.62]; c.vein_col = [1.0, 0.38, 0.62];
            c.bg = [0.040, 0.010, 0.028]; c.seal_col = [1.0, 0.90, 0.95]; c.pat_col = [1.0, 0.60, 0.80];
        }
        _ => {
            c.env = [1.0, 0.15, 0.18]; c.iris = [1.0, 0.12, 0.16]; c.vein_col = [1.0, 0.12, 0.10];
            c.bg = [0.012, 0.012, 0.016]; c.seal_col = [1.0, 0.93, 0.95]; c.pat_col = [1.0, 0.95, 0.96];
        }
    }
}

pub fn path() -> PathBuf {
    if let Ok(p) = std::env::var("ASCIIEYE_CONFIG") { return PathBuf::from(p); }
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(d) = std::env::current_dir() { cands.push(d.join("config.ini")); }
    if let Ok(e) = std::env::current_exe() {
        if let Some(d) = e.parent() {
            cands.push(d.join("config.ini"));
            if let Some(root) = d.parent().and_then(|p| p.parent()) { cands.push(root.join("config.ini")); }
        }
    }
    for p in &cands { if p.is_file() { return p.clone(); } }
    for p in &cands { if p.parent().map(|d| d.is_dir()).unwrap_or(false) { return p.clone(); } }
    PathBuf::from("config.ini")
}

pub fn hex(c: [f32; 3]) -> String {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    format!("#{:02x}{:02x}{:02x}", q(c[0]), q(c[1]), q(c[2]))
}

fn unhex(s: &str) -> [f32; 3] {
    let s = s.trim().trim_start_matches('#');
    if s.len() >= 6 {
        let g = |a: usize| u8::from_str_radix(&s[a..a + 2], 16).unwrap_or(255) as f32 / 255.0;
        return [g(0), g(2), g(4)];
    }
    let mut o = [1.0f32; 3];
    for (i, p) in s.split(',').take(3).enumerate() { o[i] = p.trim().parse().unwrap_or(1.0); }
    o
}

pub fn save(c: &Config, p: &PathBuf) -> std::io::Result<()> {
    let mut o = String::new();
    macro_rules! w { ($k:expr, $v:expr) => { o.push_str(&format!("{} = {}\n", $k, $v)); } }
    w!("window.width", c.win_w); w!("window.height", c.win_h);
    w!("window.fps", c.fps); w!("window.backend", c.backend);
    w!("font.path", c.font_path); w!("font.seal_path", c.seal_font); w!("font.ui_size", c.ui_font_size);
    w!("render.cell_w", c.cell_w); w!("render.cell_h", c.cell_h);
    w!("render.ramp", c.ramp); w!("render.texture_size", c.tex_size);
    w!("render.seal_res", c.seal_res); w!("render.threads", c.threads);
    w!("eye.scale", c.eye_scale); w!("eye.offset_x", c.eye_off_x); w!("eye.offset_y", c.eye_off_y);
    w!("eye.lid_close", c.lid_close); w!("eye.lid_base", c.lid_base); w!("eye.auto_blink", c.auto_blink);
    w!("eye.stiffness", c.stiffness); w!("eye.damping", c.damping); w!("eye.saccade", c.saccade);
    w!("eye.pupil", c.pupil); w!("eye.threat", c.threat);
    w!("color.bg", hex(c.bg)); w!("color.env", hex(c.env)); w!("color.env_mix", c.env_mix);
    w!("color.iris", hex(c.iris)); w!("color.iris_depth", c.iris_mix);
    w!("color.sclera", hex(c.sclera)); w!("color.seal", hex(c.seal_col));
    w!("color.veins", hex(c.vein_col)); w!("color.vein_amount", c.vein_amt);
    w!("pattern.mode", c.pat_mode); w!("pattern.scale", c.pat_scale); w!("pattern.rot", c.pat_rot);
    w!("pattern.gain", c.pat_gain); w!("pattern.texture", c.pat_tex);
    w!("pattern.rim", c.pat_rim); w!("color.pattern", hex(c.pat_col));
    w!("seal.mode", c.seal_mode); w!("seal.kanji", c.seal_kanji);
    w!("seal.text", c.seal_text); w!("seal.codepoint", c.seal_code);
    w!("seal.image", c.seal_image); w!("seal.image_color", c.seal_img_color);
    w!("seal.image_invert", c.seal_img_invert); w!("seal.image_gain", c.seal_img_gain);
    w!("seal.size", c.seal_size); w!("seal.rot", c.seal_rot);
    w!("seal.opacity", c.seal_op); w!("seal.glow", c.seal_glow);
    w!("post.grain", c.grain); w!("post.gamma", c.gamma);
    w!("post.vignette", c.vignette); w!("post.invert", c.invert);
    w!("ui.width", c.ui_width); w!("ui.visible", c.ui_visible);
    w!("ui.theme", c.theme); w!("ui.autosave", c.autosave);
    w!("perf.eco", c.eco); w!("perf.idle_fps", c.idle_fps); w!("perf.idle_after", c.idle_after);
    w!("perf.auto", c.auto_perf); w!("perf.cpu_target", c.cpu_target);
    if let Some(d) = p.parent() { fs::create_dir_all(d)?; }
    fs::write(p, o)
}

pub fn load(p: &PathBuf) -> Config {
    let mut c = Config::default();
    let Ok(txt) = fs::read_to_string(p) else { return c };
    for line in txt.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') { continue }
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        macro_rules! nf { ($f:ident) => { if let Ok(x) = v.parse::<f32>() { c.$f = x; } } }
        macro_rules! sf { ($f:ident) => {{ c.$f = v.to_string(); }} }
        macro_rules! bf { ($f:ident) => {{ c.$f = v == "true" || v == "1"; }} }
        macro_rules! us { ($f:ident) => { if let Ok(x) = v.parse::<usize>() { c.$f = x; } } }
        match k {
            "window.width" => nf!(win_w), "window.height" => nf!(win_h),
            "window.fps" => nf!(fps), "window.backend" => sf!(backend),
            "font.path" => sf!(font_path), "font.seal_path" => sf!(seal_font), "font.ui_size" => nf!(ui_font_size),
            "render.cell_w" => nf!(cell_w), "render.cell_h" => nf!(cell_h),
            "render.ramp" => { if !v.is_empty() { c.ramp = v.to_string(); } },
            "render.texture_size" => nf!(tex_size), "render.seal_res" => nf!(seal_res), "render.threads" => nf!(threads),
            "eye.scale" => nf!(eye_scale), "eye.offset_x" => nf!(eye_off_x), "eye.offset_y" => nf!(eye_off_y),
            "eye.lid_close" => nf!(lid_close), "eye.lid_base" => nf!(lid_base), "eye.auto_blink" => bf!(auto_blink),
            "eye.stiffness" => nf!(stiffness), "eye.damping" => nf!(damping), "eye.saccade" => nf!(saccade),
            "eye.pupil" => nf!(pupil), "eye.threat" => nf!(threat),
            "color.bg" => c.bg = unhex(v), "color.env" => c.env = unhex(v), "color.env_mix" => nf!(env_mix),
            "color.iris" => c.iris = unhex(v),
            "color.iris_depth" => nf!(iris_mix), "color.iris_mix" => nf!(iris_mix),
            "color.sclera" => c.sclera = unhex(v), "color.seal" => c.seal_col = unhex(v),
            "color.veins" => c.vein_col = unhex(v), "color.vein_amount" => nf!(vein_amt),
            "pattern.mode" => us!(pat_mode), "pattern.scale" => nf!(pat_scale), "pattern.rot" => nf!(pat_rot),
            "pattern.gain" => nf!(pat_gain), "pattern.texture" => nf!(pat_tex),
            "pattern.rim" => nf!(pat_rim), "color.pattern" => c.pat_col = unhex(v),
            "seal.mode" => us!(seal_mode), "seal.kanji" => us!(seal_kanji),
            "seal.text" => sf!(seal_text), "seal.codepoint" => sf!(seal_code),
            "seal.image" => sf!(seal_image), "seal.image_color" => bf!(seal_img_color),
            "seal.image_invert" => bf!(seal_img_invert), "seal.image_gain" => nf!(seal_img_gain),
            "seal.size" => nf!(seal_size), "seal.rot" => nf!(seal_rot),
            "seal.opacity" => nf!(seal_op), "seal.glow" => nf!(seal_glow),
            "post.grain" => nf!(grain), "post.gamma" => nf!(gamma),
            "post.vignette" => nf!(vignette), "post.invert" => bf!(invert),
            "ui.width" => nf!(ui_width), "ui.visible" => bf!(ui_visible),
            "ui.theme" => us!(theme), "ui.autosave" => bf!(autosave),
            "perf.eco" => bf!(eco), "perf.idle_fps" => nf!(idle_fps), "perf.idle_after" => nf!(idle_after),
            "perf.auto" => bf!(auto_perf), "perf.cpu_target" => nf!(cpu_target),
            _ => {}
        }
    }
    c.cell_w = c.cell_w.clamp(3.0, 20.0);
    c.cell_h = c.cell_h.clamp(5.0, 28.0);
    c.tex_size = c.tex_size.clamp(64.0, 1024.0);
    c.seal_res = c.seal_res.clamp(64.0, 512.0);
    c.threads = c.threads.clamp(0.0, 16.0);
    c.fps = c.fps.clamp(5.0, 240.0);
    c.seal_mode = c.seal_mode.min(2);
    c.pat_mode = c.pat_mode.min(9);
    c.theme = c.theme.min(THEME_NAMES.len() - 1);
    c
}
