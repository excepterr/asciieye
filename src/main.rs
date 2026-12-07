#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod config;
mod engine;
mod imgui_sw;
mod seal;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use config::{Config, THEME_NAMES};
use engine::CrimsonEyeEngine;
use fontdue::{Font, FontSettings};
use imgui::{Condition, InputTextFlags, StyleColor};
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};

struct Glyph { w: usize, h: usize, dx: i32, dy: i32, cov: Vec<u8> }

#[derive(Default)]
struct Actions {
    font: bool, seal_font: bool, seal: bool, tex: bool, ramp: bool,
    save: bool, load: bool, paste: bool, eco: bool,
}

struct UiState { tab: usize }

const TABS: &[&str] = &["FORM", "COLOR", "IRIS", "SEAL", "FX", "SETUP"];

const RAMPS: &[(&str, &str)] = &[
    ("CLASSIC", " .,:;!/|\\~+-=?*#%@MW&8$"),
    ("DOTS", " .:-=+*#%@"),
    ("BLOCKS", " .:-=+*#%@█"),
    ("TECH", " .'`^,:;Il!i~+_-?][}{1)(|/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$"),
    ("MINIMAL", " .oO@"),
    ("BINARY", " 01"),
];

struct Bufs { text: String, code: String, image: String, font: String, sfont: String, ramp: String }

impl Bufs {
    fn from(c: &Config) -> Self {
        Bufs {
            text: c.seal_text.clone(), code: c.seal_code.clone(), image: c.seal_image.clone(),
            font: c.font_path.clone(), sfont: c.seal_font.clone(), ramp: c.ramp.clone(),
        }
    }
}

struct Meter { cores: f32, cpu: f32, rss: f32, last_cpu: f64, last_t: Instant }

impl Meter {
    fn new() -> Self {
        Meter {
            cores: std::thread::available_parallelism().map(|v| v.get()).unwrap_or(1) as f32,
            cpu: 0.0, rss: 0.0, last_cpu: 0.0, last_t: Instant::now(),
        }
    }
    fn sample(&mut self) {
        #[cfg(target_os = "linux")]
        {
            if let Ok(s) = std::fs::read_to_string("/proc/self/stat") {
                if let Some(pos) = s.rfind(')') {
                    let f: Vec<&str> = s[pos + 1..].split_whitespace().collect();
                    if f.len() > 12 {
                        let ut: f64 = f[11].parse().unwrap_or(0.0);
                        let st: f64 = f[12].parse().unwrap_or(0.0);
                        let sec = (ut + st) / 100.0;
                        let now = Instant::now();
                        let dt = now.duration_since(self.last_t).as_secs_f64().max(1e-6);
                        if self.last_cpu > 0.0 {
                            self.cpu = (((sec - self.last_cpu) / dt) * 100.0 / self.cores as f64) as f32;
                        }
                        self.last_cpu = sec;
                        self.last_t = now;
                    }
                }
            }
            if let Ok(s) = std::fs::read_to_string("/proc/self/statm") {
                let f: Vec<&str> = s.split_whitespace().collect();
                if f.len() > 1 {
                    let pages: f64 = f[1].parse().unwrap_or(0.0);
                    self.rss = (pages * 4096.0 / 1048576.0) as f32;
                }
            }
        }
    }
}

fn dd_hash(dd: &imgui::DrawData) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for dl in dd.draw_lists() {
        for v in dl.vtx_buffer() {
            let a = (v.pos[0].to_bits() as u64) | ((v.pos[1].to_bits() as u64) << 32);
            let b = (v.uv[0].to_bits() as u64) | ((v.uv[1].to_bits() as u64) << 32);
            let c = ((v.col[0] as u64) << 24) | ((v.col[1] as u64) << 16)
                | ((v.col[2] as u64) << 8) | v.col[3] as u64;
            h = (h ^ a).wrapping_mul(1099511628211);
            h = (h ^ b).wrapping_mul(1099511628211);
            h = (h ^ c).wrapping_mul(1099511628211);
        }
    }
    h
}

fn base_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(d) = std::env::current_dir() { v.push(d); }
    if let Ok(e) = std::env::current_exe() {
        if let Some(d) = e.parent() {
            v.push(d.to_path_buf());
            if let Some(r) = d.parent().and_then(|p| p.parent()) { v.push(r.to_path_buf()); }
        }
    }
    #[cfg(target_os = "linux")]
    {
        v.push(PathBuf::from("/usr/share/asciieye"));
        v.push(PathBuf::from("/opt/asciieye"));
    }
    v
}

fn scan_fonts(dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut found: Vec<String> = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
        if matches!(ext.as_str(), "ttf" | "otf" | "ttc") { found.push(p.to_string_lossy().to_string()); }
    }
    found.sort_by_key(|p| {
        let n = p.to_ascii_lowercase();
        if n.contains("mono") && n.contains("bold") { 0 }
        else if n.contains("mono") { 1 }
        else if n.contains("bold") { 2 }
        else { 3 }
    });
    out.extend(found);
}

fn fc(q: &str) -> Option<String> {
    let o = Command::new("fc-match").args(["-f", "%{file}", q]).output().ok()?;
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn main_font(c: &Config) -> Option<(String, Vec<u8>)> {
    let mut cands: Vec<String> = Vec::new();
    if !c.font_path.trim().is_empty() { cands.push(c.font_path.trim().to_string()); }
    for d in base_dirs() {
        scan_fonts(&d.join("assets"), &mut cands);
        scan_fonts(&d, &mut cands);
    }
    for q in ["monospace:weight=bold", "monospace"] { if let Some(p) = fc(q) { cands.push(p); } }
    for p in [
        "/usr/share/fonts/noto/NotoSansMono-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        r"C:\Windows\Fonts\consola.ttf",
    ] { cands.push(p.to_string()); }
    for p in cands {
        if let Ok(b) = std::fs::read(&p) {
            if Font::from_bytes(b.clone(), FontSettings::default()).is_ok() { return Some((p, b)); }
        }
    }
    None
}

fn seal_font(c: &Config, fallback: &Font) -> (String, Font) {
    let mut cands: Vec<String> = Vec::new();
    if !c.seal_font.trim().is_empty() { cands.push(c.seal_font.trim().to_string()); }
    for d in base_dirs() {
        let mut local = Vec::new();
        scan_fonts(&d.join("assets"), &mut local);
        for p in local {
            let n = p.to_ascii_lowercase();
            if n.contains("cjk") || n.contains("jp") || n.contains("gothic") || n.contains("mincho") { cands.push(p); }
        }
    }
    for q in [":lang=ja", ":lang=zh", ":lang=ko"] { if let Some(p) = fc(q) { cands.push(p); } }
    for p in [
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/ipafont-gothic/ipag.ttf",
        r"C:\Windows\Fonts\msgothic.ttc",
    ] { cands.push(p.to_string()); }
    for p in cands {
        if let Ok(b) = std::fs::read(&p) {
            if let Ok(f) = Font::from_bytes(b, FontSettings::default()) { return (p, f); }
        }
    }
    ("main".into(), fallback.clone())
}

fn clipboard() -> Option<String> {
    for (cmd, args) in [("wl-paste", vec!["-n"]), ("xclip", vec!["-selection", "clipboard", "-o"]), ("xsel", vec!["-b"])] {
        if let Ok(o) = Command::new(cmd).args(&args).output() {
            if o.status.success() {
                let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if !s.is_empty() { return Some(s); }
            }
        }
    }
    None
}

fn build_glyphs(font: &Font, ramp: &str, cw: usize, ch: usize) -> Vec<Option<Glyph>> {
    let mut table: Vec<Option<Glyph>> = (0..256).map(|_| None).collect();
    let adv = font.metrics('M', 32.0).advance_width.max(0.1);
    let px = (32.0 * (cw as f32 / adv)).min(ch as f32 * 1.15).max(4.0);
    let (asc, desc) = font.horizontal_line_metrics(px)
        .map(|m| (m.ascent, m.descent)).unwrap_or((ch as f32 * 0.8, -(ch as f32 * 0.2)));
    let baseline = ((ch as f32 - (asc - desc)) * 0.5 + asc).round() as i32;
    for c in ramp.bytes() {
        if c == b' ' || table[c as usize].is_some() { continue }
        let (m, cov) = font.rasterize(c as char, px);
        if m.width == 0 || m.height == 0 { continue }
        table[c as usize] = Some(Glyph {
            w: m.width, h: m.height, dx: m.xmin,
            dy: baseline - m.ymin - m.height as i32, cov,
        });
    }
    table
}

#[inline]
fn fill_rect(fb: &mut [u32], fw: usize, fh: usize, x: usize, y: usize, w: usize, h: usize, c: u32) {
    let xe = (x + w).min(fw);
    let ye = (y + h).min(fh);
    if x >= xe || y >= ye { return }
    for yy in y..ye {
        let b = yy * fw;
        fb[b + x..b + xe].fill(c);
    }
}

#[inline]
fn blit(fb: &mut [u32], fw: usize, fh: usize, x0: i32, y0: i32, g: &Glyph, r: u32, gr: u32, b: u32) {
    let ox = x0 + g.dx;
    let oy = y0 + g.dy;
    let ys = oy.max(0);
    let ye = (oy + g.h as i32).min(fh as i32);
    let xs = ox.max(0);
    let xe = (ox + g.w as i32).min(fw as i32);
    if ys >= ye || xs >= xe { return }
    let sx = (xs - ox) as usize;
    let ex = (xe - ox) as usize;
    let solid = (r << 16) | (gr << 8) | b;
    for y in ys..ye {
        let row = (y - oy) as usize;
        let src = &g.cov[row * g.w + sx..row * g.w + ex];
        let base = y as usize * fw;
        let dst = &mut fb[base + xs as usize..base + xe as usize];
        for (a, d) in src.iter().zip(dst.iter_mut()) {
            let a = *a as u32;
            if a == 0 { continue }
            if a == 255 { *d = solid; continue }
            let iv = 255 - a;
            let dd = *d;
            *d = ((((r * a + ((dd >> 16) & 255) * iv) * 257) >> 16) << 16)
                | ((((gr * a + ((dd >> 8) & 255) * iv) * 257) >> 16) << 8)
                | (((b * a + (dd & 255) * iv) * 257) >> 16);
        }
    }
}

fn style_theme(ctx: &mut imgui::Context, i: usize) {
    let a = config::accent(i);
    let m = |k: f32| [a[0] * k, a[1] * k, a[2] * k, 1.0];
    let st = ctx.style_mut();
    st.window_rounding = 0.0;
    st.frame_rounding = 4.0;
    st.grab_rounding = 3.0;
    st.window_padding = [12.0, 12.0];
    st.item_spacing = [8.0, 6.0];
    st[StyleColor::WindowBg] = [0.04, 0.035, 0.045, 1.0];
    st[StyleColor::TitleBg] = m(0.20);
    st[StyleColor::TitleBgActive] = m(0.40);
    st[StyleColor::FrameBg] = m(0.16);
    st[StyleColor::FrameBgHovered] = m(0.30);
    st[StyleColor::FrameBgActive] = m(0.42);
    st[StyleColor::Header] = m(0.34);
    st[StyleColor::HeaderHovered] = m(0.55);
    st[StyleColor::HeaderActive] = m(0.70);
    st[StyleColor::Button] = m(0.38);
    st[StyleColor::ButtonHovered] = m(0.68);
    st[StyleColor::ButtonActive] = m(0.90);
    st[StyleColor::SliderGrab] = m(0.80);
    st[StyleColor::SliderGrabActive] = m(1.00);
    st[StyleColor::CheckMark] = m(0.95);
    st[StyleColor::Border] = m(0.35);
    st[StyleColor::Text] = [0.95, 0.93, 0.95, 1.0];
}

fn draw_ui(ui: &imgui::Ui, c: &mut Config, b: &mut Bufs, a: &mut Actions, us: &mut UiState,
           status: &str, perf: &str, sys: &str, missing: usize, eff_fps: f32, panel: [f32; 4],
           glitch: &mut f32, fps: f32, cols: usize, rows: usize, cfg_path: &PathBuf) {
    let nt = THEME_NAMES.len();
    ui.window("ASCIIEYE")
        .position([panel[0], panel[1]], Condition::Always)
        .size([panel[2], panel[3]], Condition::Always)
        .build(|| {
            ui.text(format!("{fps:.0} FPS   {cols}x{rows}   {} glyphs", cols * rows));
            ui.text(sys);
            ui.text(perf);
            ui.separator();

            ui.text("THEME");
            ui.same_line();
            if ui.small_button("<##theme_prev") { config::apply_theme(c, (c.theme + nt - 1) % nt); }
            ui.same_line();
            ui.text(THEME_NAMES[c.theme.min(nt - 1)]);
            ui.same_line();
            if ui.small_button(">##theme_next") { config::apply_theme(c, (c.theme + 1) % nt); }
            for (i, name) in THEME_NAMES.iter().enumerate() {
                if i > 0 { ui.same_line(); }
                let label = if i == c.theme { format!("[{}]", name) } else { name.to_string() };
                if ui.small_button(label.as_str()) { config::apply_theme(c, i); }
            }
            ui.separator();

            for (i, t) in TABS.iter().enumerate() {
                if i > 0 { ui.same_line(); }
                let label = if i == us.tab { format!("[{}]", t) } else { t.to_string() };
                if ui.small_button(label.as_str()) { us.tab = i; }
            }
            ui.separator();

            match us.tab {
                0 => {
                    ui.text("SIZE / POSITION");
                    ui.slider("Eye size", 0.20, 2.0, &mut c.eye_scale);
                    ui.slider("Offset X", -1.0, 1.0, &mut c.eye_off_x);
                    ui.slider("Offset Y", -1.0, 1.0, &mut c.eye_off_y);
                    ui.separator();
                    ui.text("EYELIDS");
                    ui.slider("Close eye %", 0.0, 100.0, &mut c.lid_close);
                    ui.slider("Base open", 0.20, 1.00, &mut c.lid_base);
                    ui.checkbox("Auto blink", &mut c.auto_blink);
                    ui.separator();
                    ui.text("GAZE PHYSICS");
                    ui.slider("Spring", 10.0, 200.0, &mut c.stiffness);
                    ui.slider("Damping", 2.0, 40.0, &mut c.damping);
                    ui.slider("Saccades", 0.0, 3.0, &mut c.saccade);
                    ui.slider("Pupil", 0.5, 1.8, &mut c.pupil);
                    ui.slider("Threat", 0.0, 1.2, &mut c.threat);
                }
                1 => {
                    ui.text("SCENE");
                    ui.color_edit3("Background", &mut c.bg);
                    ui.color_edit3("Environment", &mut c.env);
                    ui.slider("Env mix", 0.0, 1.0, &mut c.env_mix);
                    ui.separator();
                    ui.text("IRIS BASE");
                    ui.color_edit3("Iris base", &mut c.iris);
                    ui.slider("Iris depth", 0.0, 1.5, &mut c.iris_mix);
                    ui.separator();
                    ui.text("SCLERA / VEINS");
                    ui.color_edit3("Sclera", &mut c.sclera);
                    ui.color_edit3("Veins", &mut c.vein_col);
                    ui.slider("Vein amount", 0.0, 1.5, &mut c.vein_amt);
                }
                2 => {
                    let n = engine::PATTERN_NAMES.len();
                    if ui.small_button("<##pat_prev") { c.pat_mode = (c.pat_mode + n - 1) % n; }
                    ui.same_line();
                    ui.text(engine::PATTERN_NAMES[c.pat_mode.min(n - 1)]);
                    ui.same_line();
                    if ui.small_button(">##pat_next") { c.pat_mode = (c.pat_mode + 1) % n; }
                    ui.separator();
                    ui.slider("Scale", 0.3, 3.0, &mut c.pat_scale);
                    ui.slider("Rotation", -180.0, 180.0, &mut c.pat_rot);
                    ui.slider("Intensity", 0.0, 2.0, &mut c.pat_gain);
                    ui.slider("Texture ink", 0.0, 1.5, &mut c.pat_tex);
                    ui.slider("Rim ring", 0.0, 1.5, &mut c.pat_rim);
                    ui.separator();
                    ui.color_edit3("Pattern color", &mut c.pat_col);
                }
                3 => {
                    if ui.radio_button("Kanji", &mut c.seal_mode, 0) { a.seal = true; }
                    ui.same_line();
                    if ui.radio_button("Text", &mut c.seal_mode, 1) { a.seal = true; }
                    ui.same_line();
                    if ui.radio_button("Image", &mut c.seal_mode, 2) { a.seal = true; }
                    ui.separator();

                    if c.seal_mode == 0 {
                        let n = seal::KANJI_NAMES.len();
                        if ui.small_button("<##kan_prev") { c.seal_kanji = (c.seal_kanji + n - 1) % n; a.seal = true; }
                        ui.same_line();
                        ui.text(seal::KANJI_NAMES[c.seal_kanji.min(n - 1)]);
                        ui.same_line();
                        if ui.small_button(">##kan_next") { c.seal_kanji = (c.seal_kanji + 1) % n; a.seal = true; }
                    } else if c.seal_mode == 1 {
                        if ui.input_text("Glyph", &mut b.text).build() {
                            c.seal_text = b.text.clone();
                            if let Some(ch) = c.seal_text.chars().next() {
                                c.seal_code = format!("{:X}", ch as u32);
                                b.code = c.seal_code.clone();
                            }
                            a.seal = true;
                        }
                        if ui.input_text("Hex code", &mut b.code).flags(InputTextFlags::CHARS_HEXADECIMAL).build() {
                            c.seal_code = b.code.clone();
                            if let Some(ch) = u32::from_str_radix(c.seal_code.trim(), 16).ok().and_then(char::from_u32) {
                                c.seal_text = ch.to_string();
                                b.text = c.seal_text.clone();
                                a.seal = true;
                            }
                        }
                        if ui.button("Paste") { a.paste = true; }
                        ui.same_line();
                        if ui.button("Reload seal") { a.seal = true; }
                    } else {
                        if ui.input_text("Image path", &mut b.image).build() { c.seal_image = b.image.clone(); }
                        if ui.button("Load image") { a.seal = true; }
                        ui.same_line();
                        if ui.checkbox("Color", &mut c.seal_img_color) { a.seal = true; }
                        ui.same_line();
                        if ui.checkbox("Invert", &mut c.seal_img_invert) { a.seal = true; }
                        if ui.slider("Image gain", 0.2, 3.0, &mut c.seal_img_gain) { a.seal = true; }
                    }
                    ui.text(status);
                    ui.separator();
                    ui.slider("Seal size", 0.05, 0.34, &mut c.seal_size);
                    ui.slider("Seal rotation", -180.0, 180.0, &mut c.seal_rot);
                    ui.slider("Opacity", 0.0, 1.0, &mut c.seal_op);
                    ui.slider("Glow", 0.0, 1.5, &mut c.seal_glow);
                    ui.color_edit3("Seal color", &mut c.seal_col);
                }
                4 => {
                    ui.text("POST PROCESS");
                    ui.slider("Grain", 0.0, 3.0, &mut c.grain);
                    ui.slider("Gamma", 0.4, 2.2, &mut c.gamma);
                    ui.slider("Vignette", 0.0, 1.0, &mut c.vignette);
                    ui.checkbox("Invert ramp", &mut c.invert);
                    ui.separator();
                    if ui.button("Glitch pulse") { *glitch = 1.0; }
                }
                _ => {
                    ui.text("POWER");
                    ui.checkbox("Auto budget", &mut c.auto_perf);
                    ui.slider("CPU target %", 5.0, 60.0, &mut c.cpu_target);
                    ui.checkbox("Freeze when idle", &mut c.eco);
                    ui.slider("Max FPS", 10.0, 144.0, &mut c.fps);
                    ui.slider("Idle FPS", 1.0, 30.0, &mut c.idle_fps);
                    ui.slider("Idle after, s", 0.3, 15.0, &mut c.idle_after);
                    ui.slider("Threads", 1.0, 16.0, &mut c.threads);
                    ui.text(format!("governor: {eff_fps:.0} fps now"));
                    if ui.button("ECO PRESET") { a.eco = true; }
                    ui.same_line();
                    if ui.button("MAX PRESET") {
                        c.eco = false;
                        c.auto_perf = false;
                        c.fps = 120.0;
                        c.threads = std::thread::available_parallelism().map(|v| v.get()).unwrap_or(4).min(16) as f32;
                    }
                    ui.separator();
                    ui.text("GLYPHS / RAMP");
                    for (i, (name, r)) in RAMPS.iter().enumerate() {
                        if i % 3 != 0 { ui.same_line(); }
                        if ui.small_button(*name) {
                            c.ramp = r.to_string();
                            b.ramp = c.ramp.clone();
                            a.ramp = true;
                        }
                    }
                    if ui.input_text("Ramp", &mut b.ramp).build() {
                        if !b.ramp.is_empty() {
                            c.ramp = b.ramp.clone();
                            a.ramp = true;
                        }
                    }
                    ui.text(format!("{} chars, {} missing in font", c.ramp.len(), missing));
                    ui.separator();
                    ui.text("GRID / QUALITY");
                    ui.slider("Cell width", 3.0, 16.0, &mut c.cell_w);
                    ui.slider("Cell height", 5.0, 24.0, &mut c.cell_h);
                    if ui.slider("Texture size", 128.0, 1024.0, &mut c.tex_size) { a.tex = true; }
                    if ui.slider("Seal resolution", 64.0, 512.0, &mut c.seal_res) { a.seal = true; }
                    ui.separator();
                    ui.text("FONTS");
                    ui.text("drop .ttf into assets/ folder");
                    if ui.input_text("Font path", &mut b.font).build() { c.font_path = b.font.clone(); }
                    if ui.button("Reload font") { a.font = true; }
                    if ui.input_text("Seal font", &mut b.sfont).build() { c.seal_font = b.sfont.clone(); }
                    if ui.button("Reload seal font") { a.seal_font = true; }
                    ui.separator();
                    ui.text("CONFIG");
                    ui.text(cfg_path.display().to_string());
                    if ui.button("Save") { a.save = true; }
                    ui.same_line();
                    if ui.button("Reload") { a.load = true; }
                    ui.checkbox("Autosave", &mut c.autosave);
                    ui.slider("Panel width", 300.0, 620.0, &mut c.ui_width);
                }
            }

            ui.separator();
            if ui.button("GLITCH") { *glitch = 1.0; }
            ui.same_line();
            if ui.button("RESET ALL") {
                *c = Config::default();
                *b = Bufs::from(c);
                a.seal = true;
                a.tex = true;
                a.ramp = true;
            }
            ui.text("F1 panel   G glitch   Space blink   Esc quit");
        });
}

fn feed_keys(io: &mut imgui::Io, w: &Window) {
    let shift = w.is_key_down(Key::LeftShift) || w.is_key_down(Key::RightShift);
    io.key_shift = shift;
    io.key_ctrl = w.is_key_down(Key::LeftCtrl) || w.is_key_down(Key::RightCtrl);
    for k in w.get_keys_pressed(KeyRepeat::Yes) {
        use Key::*;
        let ch = match k {
            A => 'a', B => 'b', C => 'c', D => 'd', E => 'e', F => 'f', G => 'g', H => 'h',
            I => 'i', J => 'j', K => 'k', L => 'l', M => 'm', N => 'n', O => 'o', P => 'p',
            Q => 'q', R => 'r', S => 's', T => 't', U => 'u', V => 'v', W => 'w', X => 'x',
            Y => 'y', Z => 'z',
            Key0 => '0', Key1 => '1', Key2 => '2', Key3 => '3', Key4 => '4',
            Key5 => '5', Key6 => '6', Key7 => '7', Key8 => '8', Key9 => '9',
            Space => ' ', Comma => ',', Period => '.', Minus => '-', Slash => '/',
            Semicolon => ';', Equal => '=',
            _ => continue,
        };
        let ch = if shift {
            match ch {
                'a'..='z' => ch.to_ascii_uppercase(),
                '0' => ')', '1' => '!', '2' => '@', '3' => '#', '4' => '$',
                '5' => '%', '6' => '^', '7' => '&', '8' => '*', '9' => '(',
                ',' => '<', '.' => '>', '-' => '_', '/' => '?', ';' => ':', '=' => '+',
                _ => ch,
            }
        } else { ch };
        io.add_input_character(ch);
    }
    for (mk, ik) in [
        (Key::Backspace, imgui::Key::Backspace), (Key::Enter, imgui::Key::Enter),
        (Key::Delete, imgui::Key::Delete), (Key::Left, imgui::Key::LeftArrow),
        (Key::Right, imgui::Key::RightArrow), (Key::Home, imgui::Key::Home), (Key::End, imgui::Key::End),
    ] {
        io.add_key_event(ik, w.is_key_down(mk));
    }
}

fn make_window(c: &Config) -> Window {
    let saved = std::env::var("WAYLAND_DISPLAY").ok();
    if c.backend == "x11" { std::env::remove_var("WAYLAND_DISPLAY"); }
    let opts = WindowOptions { resize: true, ..WindowOptions::default() };
    let w = c.win_w.max(320.0) as usize;
    let h = c.win_h.max(240.0) as usize;
    match Window::new("asciieye", w, h, opts) {
        Ok(win) => win,
        Err(_) => {
            if let Some(v) = saved { std::env::set_var("WAYLAND_DISPLAY", v); }
            Window::new("asciieye", w, h, WindowOptions { resize: true, ..WindowOptions::default() })
                .expect("cannot create window")
        }
    }
}

fn main() {
    let cfg_path = config::path();
    let mut cfg = config::load(&cfg_path);
    if cfg.threads < 1.0 { cfg.threads = 2.0; }
    if cfg.fps < 10.0 { cfg.fps = 30.0; }
    if cfg.idle_fps < 1.0 { cfg.idle_fps = 6.0; }
    if cfg.cpu_target < 5.0 { cfg.cpu_target = 25.0; }
    if !cfg_path.exists() { let _ = config::save(&cfg, &cfg_path); }

    let (fp, bytes) = main_font(&cfg).expect(
        "no usable font found.\nPut any .ttf into an 'assets' folder next to the program:\n  mkdir -p assets && cp /usr/share/fonts/noto/NotoSansMono-Bold.ttf assets/"
    );
    eprintln!("[asciieye] font: {fp}");
    let mut font = Font::from_bytes(bytes.clone(), FontSettings::default()).expect("bad font");
    let (sfp, mut sfont) = seal_font(&cfg, &font);
    eprintln!("[asciieye] seal font: {sfp}");

    let mut ctx = imgui::Context::create();
    ctx.set_ini_filename(None);
    ctx.fonts().add_font(&[imgui::FontSource::TtfData {
        data: &bytes,
        size_pixels: cfg.ui_font_size.clamp(10.0, 28.0),
        config: Some(imgui::FontConfig { glyph_ranges: imgui::FontGlyphRanges::cyrillic(), ..Default::default() }),
    }]);
    style_theme(&mut ctx, cfg.theme);
    let atlas = imgui_sw::AtlasTex::from_ctx(&mut ctx);

    let mut window = make_window(&cfg);
    let (mut ww, mut wh) = window.get_size();
    ww = ww.max(1);
    wh = wh.max(1);

    let mut bufs = Bufs::from(&cfg);
    let mut act = Actions::default();
    let mut uis = UiState { tab: 0 };
    let mut status = String::from("ready");
    let mut cw = (cfg.cell_w.round() as usize).clamp(3, 20);
    let mut chh = (cfg.cell_h.round() as usize).clamp(5, 28);
    let mut glyphs = build_glyphs(&font, &cfg.ramp, cw, chh);
    let mut missing = 0usize;
    let mut cols = (ww / cw).max(16);
    let mut rows = (wh / chh).max(12);
    let mut engine = CrimsonEyeEngine::new(cols, rows, (cw as f32 / chh as f32) * 1.1117, &cfg);
    engine.set_transform(cfg.eye_scale, cfg.eye_off_x, cfg.eye_off_y);
    let mut fb = vec![0u32; ww * wh];
    let mut prev_ch: Vec<u8> = vec![0; cols * rows];
    let mut prev_q: Vec<u32> = vec![u32::MAX; cols * rows];
    let mut full_redraw = true;
    let mut prev_bg = u32::MAX;
    let mut panel_hash = 0u64;
    let mut panel_rect = (usize::MAX, usize::MAX, 0usize, 0usize);
    let mut last_present = Instant::now();

    let (mut s_mode, mut s_kan, mut s_res) = (usize::MAX, usize::MAX, usize::MAX);
    let (mut s_text, mut s_img) = (String::new(), String::new());
    let (mut s_inv, mut s_col, mut s_gain) = (false, false, -1.0f32);

    let mut last_theme = cfg.theme;
    let mut saved_cfg = cfg.clone();
    let mut dirty_at: Option<Instant> = None;

    let t0 = Instant::now();
    let mut last = t0;
    let mut last_input = t0;
    let mut last_mouse = (-1.0f32, -1.0f32);
    let (mut next_blink, mut blink_t) = (3.2f32, -1.0f32);
    let (mut click, mut glitch) = (0.0f32, 0.0f32);
    let mut prev_left = false;
    let mut fps = 30.0f32;
    let mut render_t = 0.0f32;
    let mut perf_str = String::from("starting");
    let mut sys_str = String::from("measuring...");
    let mut perf_at = t0;
    let (mut ms_shade, mut ms_ink, mut ms_ui, mut ms_present) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut meter = Meter::new();
    let mut eff_fps = cfg.fps;
    let mut dirty_pct = 0.0f32;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let frame_start = Instant::now();
        let dt = (frame_start - last).as_secs_f32().clamp(1e-4, 0.1);
        last = frame_start;
        let t = (frame_start - t0).as_secs_f32();

        let (w, h) = window.get_size();
        let (w, h) = (w.max(1), h.max(1));
        if w != ww || h != wh || fb.len() != w * h {
            ww = w; wh = h;
            fb = vec![0u32; ww * wh];
            full_redraw = true;
            last_input = frame_start;
        }

        let ncw = (cfg.cell_w.round() as usize).clamp(3, 20);
        let nch = (cfg.cell_h.round() as usize).clamp(5, 28);
        if ncw != cw || nch != chh || act.ramp {
            cw = ncw; chh = nch;
            glyphs = build_glyphs(&font, &cfg.ramp, cw, chh);
            missing = cfg.ramp.bytes().filter(|c| *c != b' ' && glyphs[*c as usize].is_none()).count();
            engine.set_ramp(&cfg.ramp);
            act.ramp = false;
            full_redraw = true;
        }
        let nc = (ww / cw).max(16);
        let nr = (wh / chh).max(12);
        if nc != cols || nr != rows {
            cols = nc; rows = nr;
            prev_ch = vec![0; cols * rows];
            prev_q = vec![u32::MAX; cols * rows];
            full_redraw = true;
        }
        engine.resize(cols, rows, (cw as f32 / chh as f32) * 1.1117);
        engine.set_transform(cfg.eye_scale, cfg.eye_off_x, cfg.eye_off_y);

        if act.eco {
            cfg.eco = true;
            cfg.auto_perf = true;
            cfg.cpu_target = 25.0;
            cfg.fps = 30.0;
            cfg.idle_fps = 6.0;
            cfg.idle_after = 2.0;
            cfg.threads = 2.0;
            cfg.tex_size = 384.0;
            cfg.seal_res = 128.0;
            eff_fps = 30.0;
            act.tex = true;
            act.seal = true;
            act.eco = false;
            status = "eco preset applied".into();
        }
        if act.tex { engine.set_texture(cfg.tex_size as usize); act.tex = false; full_redraw = true; }
        if act.font {
            if let Some((p, b)) = main_font(&cfg) {
                if let Ok(f) = Font::from_bytes(b, FontSettings::default()) {
                    font = f;
                    glyphs = build_glyphs(&font, &cfg.ramp, cw, chh);
                    missing = cfg.ramp.bytes().filter(|c| *c != b' ' && glyphs[*c as usize].is_none()).count();
                    status = format!("font: {p}");
                    full_redraw = true;
                }
            } else { status = "font not found".into(); }
            act.font = false;
        }
        if act.seal_font {
            let (_, f) = seal_font(&cfg, &font);
            sfont = f;
            act.seal_font = false;
            act.seal = true;
        }
        if (window.is_key_down(Key::LeftCtrl) || window.is_key_down(Key::RightCtrl))
            && window.is_key_pressed(Key::V, KeyRepeat::No)
        { act.paste = true; last_input = frame_start; }
        if act.paste {
            match clipboard() {
                Some(s) => {
                    if let Some(ch) = s.chars().find(|c| !c.is_whitespace()) {
                        cfg.seal_text = ch.to_string();
                        cfg.seal_code = format!("{:X}", ch as u32);
                        bufs.text = cfg.seal_text.clone();
                        bufs.code = cfg.seal_code.clone();
                        cfg.seal_mode = 1;
                        act.seal = true;
                        status = format!("pasted U+{:04X}", ch as u32);
                    }
                }
                None => status = "clipboard empty: install xclip / wl-clipboard".into(),
            }
            act.paste = false;
        }

        let res = (cfg.seal_res as usize).clamp(64, 512);
        if act.seal || cfg.seal_mode != s_mode || cfg.seal_kanji != s_kan || res != s_res
            || cfg.seal_text != s_text || cfg.seal_image != s_img
            || cfg.seal_img_invert != s_inv || cfg.seal_img_color != s_col
            || (cfg.seal_img_gain - s_gain).abs() > 1e-3
        {
            act.seal = false;
            s_mode = cfg.seal_mode; s_kan = cfg.seal_kanji; s_res = res;
            s_text = cfg.seal_text.clone(); s_img = cfg.seal_image.clone();
            s_inv = cfg.seal_img_invert; s_col = cfg.seal_img_color; s_gain = cfg.seal_img_gain;
            let s = match cfg.seal_mode {
                0 => {
                    status = format!("kanji: {}", seal::KANJI_NAMES[cfg.seal_kanji.min(seal::KANJI_NAMES.len() - 1)]);
                    seal::kanji(cfg.seal_kanji, res)
                }
                1 => {
                    let s = seal::text(&cfg.seal_text, &sfont, res);
                    status = if s.ink { format!("glyph ok: {}", cfg.seal_text) } else { "glyph missing in seal font".into() };
                    s
                }
                _ => match seal::image(&cfg.seal_image, res, cfg.seal_img_invert, cfg.seal_img_gain, cfg.seal_img_color) {
                    Ok(s) => { status = format!("image loaded {res}x{res}"); s }
                    Err(e) => { status = format!("image error: {e}"); seal::Seal::empty(res) }
                },
            };
            engine.set_seal(s);
            full_redraw = true;
        }

        if cfg.theme != last_theme { last_theme = cfg.theme; style_theme(&mut ctx, cfg.theme); full_redraw = true; }

        let pw = cfg.ui_width.clamp(220.0, (ww as f32 - 16.0).max(220.0));
        let ph = (wh as f32 - 24.0).max(200.0);
        let pxx = (ww as f32 - pw - 12.0).max(4.0);
        let panel = [pxx, 12.0, pw, ph];
        let prect = if cfg.ui_visible {
            ((pxx as usize).min(ww), (12usize).min(wh),
             ((pxx + pw) as usize).min(ww), ((12.0 + ph) as usize).min(wh))
        } else { (usize::MAX, usize::MAX, 0, 0) };
        if prect != panel_rect { panel_rect = prect; full_redraw = true; }

        let (mxp, myp) = window.get_mouse_pos(MouseMode::Clamp).unwrap_or((0.0, 0.0));
        if (mxp - last_mouse.0).abs() > 0.5 || (myp - last_mouse.1).abs() > 0.5 {
            last_mouse = (mxp, myp);
            last_input = frame_start;
        }
        {
            let io = ctx.io_mut();
            io.display_size = [ww as f32, wh as f32];
            io.delta_time = dt;
            io.mouse_pos = [mxp, myp];
            io.mouse_down = [
                window.get_mouse_down(MouseButton::Left),
                window.get_mouse_down(MouseButton::Right),
                window.get_mouse_down(MouseButton::Middle),
                false, false,
            ];
            if let Some((_, sy)) = window.get_scroll_wheel() {
                io.mouse_wheel = sy;
                if sy.abs() > 0.01 { last_input = frame_start; }
            }
            feed_keys(io, &window);
        }
        if window.is_key_pressed(Key::F1, KeyRepeat::No) { cfg.ui_visible = !cfg.ui_visible; last_input = frame_start; }

        let ui = ctx.new_frame();
        if cfg.ui_visible {
            draw_ui(ui, &mut cfg, &mut bufs, &mut act, &mut uis, &status, &perf_str, &sys_str,
                    missing, eff_fps, panel, &mut glitch, fps, cols, rows, &cfg_path);
        }
        let grab = ctx.io().want_capture_mouse;
        let typing = ctx.io().want_text_input;
        if grab { last_input = frame_start; }

        let left = window.get_mouse_down(MouseButton::Left);
        if left && !prev_left && !grab { blink_t = 0.0; click = 1.0; glitch = 0.85; last_input = frame_start; }
        prev_left = left;
        if window.is_key_pressed(Key::Space, KeyRepeat::No) { blink_t = 0.0; last_input = frame_start; }
        if window.is_key_pressed(Key::G, KeyRepeat::No) { glitch = 1.0; last_input = frame_start; }

        if cfg.auto_blink && t > next_blink && blink_t < 0.0 {
            blink_t = 0.0;
            next_blink = t + 3.4 + ((t * 2.1).sin() + 1.0) * 1.3;
        }
        let mut blink = (cfg.lid_close / 100.0).clamp(0.0, 1.0);
        if blink_t >= 0.0 {
            blink_t += dt;
            if blink_t < 0.24 { blink = blink.max((blink_t / 0.24 * std::f32::consts::PI).sin()); }
            else { blink_t = -1.0; }
        }
        click = (click - dt * 2.2).max(0.0);
        glitch = (glitch - dt * 3.5).max(0.0);

        let idle_now = cfg.eco
            && (frame_start - last_input).as_secs_f32() > cfg.idle_after.max(0.2)
            && blink_t < 0.0 && glitch <= 0.0 && click <= 0.0 && !typing;
        let target_fps = if idle_now { cfg.idle_fps.max(1.0) } else { eff_fps.clamp(24.0, cfg.fps.max(24.0)) };

        let mx = mxp / (cols * cw) as f32 * 2.0 - 1.0;
        let my = myp / (rows * chh) as f32 * 2.0 - 1.0;
        let sacc_backup = cfg.saccade;
        if idle_now { cfg.saccade = 0.0; }
        let gaze = engine.step_physics(dt, mx, my, t, click, blink, &cfg);
        cfg.saccade = sacc_backup;
        if !idle_now { render_t = t; }

        let s0 = Instant::now();
        let frame = engine.render_frame(render_t, &gaze, glitch, &cfg);
        ms_shade += (s0.elapsed().as_secs_f32() * 1000.0 - ms_shade) * 0.1;

        let s1 = Instant::now();
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u32;
        let bg = (q(cfg.bg[0]) << 16) | (q(cfg.bg[1]) << 8) | q(cfg.bg[2]);
        if bg != prev_bg { prev_bg = bg; full_redraw = true; }
        if full_redraw { fb.fill(bg); }

        let (rx0, ry0, rx1, ry1) = panel_rect;
        let panel_on = cfg.ui_visible && rx1 > rx0 && ry1 > ry0;
        let mut changed = 0usize;
        let total = cols * rows;
        for r in 0..rows {
            let y = r * chh;
            if y >= wh { break }
            let rowbase = r * cols;
            let in_panel_y = panel_on && y >= ry0 && y + chh <= ry1;
            for cc in 0..cols {
                let x = cc * cw;
                if x >= ww { break }
                let p = rowbase + cc;
                let ch = frame.chars[p];
                let col = frame.colors[p];
                let qc = (((col[0] & 0xF0) as u32) << 16)
                    | (((col[1] & 0xF0) as u32) << 8)
                    | (col[2] & 0xF0) as u32;
                if in_panel_y && x >= rx0 && x + cw <= rx1 {
                    prev_ch[p] = ch;
                    prev_q[p] = qc;
                    continue;
                }
                if !full_redraw && prev_ch[p] == ch && prev_q[p] == qc { continue }
                prev_ch[p] = ch;
                prev_q[p] = qc;
                changed += 1;
                fill_rect(&mut fb, ww, wh, x, y, cw, chh, bg);
                if ch == b' ' { continue }
                let Some(g) = glyphs[ch as usize].as_ref() else { continue };
                blit(&mut fb, ww, wh, x as i32, y as i32, g,
                     (qc >> 16) & 255, (qc >> 8) & 255, qc & 255);
            }
        }
        dirty_pct += ((changed as f32 / total.max(1) as f32 * 100.0) - dirty_pct) * 0.15;
        ms_ink += (s1.elapsed().as_secs_f32() * 1000.0 - ms_ink) * 0.1;

        let s2 = Instant::now();
        let dd = ctx.render();
        let mut panel_changed = false;
        if cfg.ui_visible {
            let h = dd_hash(dd);
            if h != panel_hash || full_redraw {
                panel_hash = h;
                imgui_sw::render(&mut fb, ww, wh, dd, &atlas);
                panel_changed = true;
            }
        }
        ms_ui += (s2.elapsed().as_secs_f32() * 1000.0 - ms_ui) * 0.1;

        let s3 = Instant::now();
        let heartbeat = frame_start.duration_since(last_present) > Duration::from_millis(400);
        if full_redraw || changed > 0 || panel_changed || heartbeat {
            if window.update_with_buffer(&fb, ww, wh).is_err() { break }
            last_present = frame_start;
            ms_present += (s3.elapsed().as_secs_f32() * 1000.0 - ms_present) * 0.1;
        } else {
            window.update();
            ms_present += (0.0 - ms_present) * 0.05;
        }
        full_redraw = false;
        fps += ((1.0 / dt) - fps) * 0.05;

        if frame_start - perf_at > Duration::from_millis(500) {
            perf_at = frame_start;
            meter.sample();
            if cfg.auto_perf && !idle_now && meter.cpu > 0.5 {
                if meter.cpu > cfg.cpu_target * 1.2 {
                    eff_fps = (eff_fps - 1.0).max(24.0);
                } else if meter.cpu < cfg.cpu_target * 0.7 {
                    eff_fps = (eff_fps + 1.0).min(cfg.fps);
                }
            }
            eff_fps = eff_fps.clamp(24.0, cfg.fps.max(24.0));
            sys_str = format!("CPU {:.0}%  RAM {:.0} MB  redraw {:.0}%  threads {:.0}",
                              meter.cpu, meter.rss, dirty_pct, cfg.threads);
            perf_str = format!("shade {ms_shade:.1}  ink {ms_ink:.1}  ui {ms_ui:.1}  out {ms_present:.1} ms");
        }

        if act.save {
            let _ = config::save(&cfg, &cfg_path);
            saved_cfg = cfg.clone();
            dirty_at = None;
            act.save = false;
            status = "config saved".into();
        }
        if act.load {
            cfg = config::load(&cfg_path);
            if cfg.threads < 1.0 { cfg.threads = 2.0; }
            bufs = Bufs::from(&cfg);
            saved_cfg = cfg.clone();
            eff_fps = cfg.fps;
            act.seal = true; act.tex = true; act.ramp = true; act.load = false;
            full_redraw = true;
            status = "config reloaded".into();
        }
        if cfg.autosave {
            if cfg != saved_cfg {
                if dirty_at.is_none() { dirty_at = Some(frame_start); }
                if let Some(d) = dirty_at {
                    if frame_start.duration_since(d).as_secs_f32() > 1.0 {
                        let _ = config::save(&cfg, &cfg_path);
                        saved_cfg = cfg.clone();
                        dirty_at = None;
                    }
                }
            } else { dirty_at = None; }
        }

        let spent = frame_start.elapsed().as_secs_f32();
        let want = 1.0 / target_fps;
        if spent < want { std::thread::sleep(Duration::from_secs_f32(want - spent)); }
    }
    if cfg.autosave { let _ = config::save(&cfg, &cfg_path); }
}
