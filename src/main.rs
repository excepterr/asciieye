mod config;
mod engine;
mod imgui_sw;
mod seal;

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

use config::{Config, THEME_NAMES};
use engine::CrimsonEyeEngine;
use fontdue::{Font, FontSettings};
use imgui::{Condition, InputTextFlags, StyleColor, TreeNodeFlags};
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};

struct Glyph { w: usize, h: usize, dx: i32, dy: i32, cov: Vec<u8> }

#[derive(Default)]
struct Actions {
    font: bool, seal_font: bool, seal: bool, tex: bool, ramp: bool,
    save: bool, load: bool, paste: bool,
}

struct Bufs { text: String, code: String, image: String, font: String, sfont: String, ramp: String }

impl Bufs {
    fn from(c: &Config) -> Self {
        Bufs {
            text: c.seal_text.clone(), code: c.seal_code.clone(), image: c.seal_image.clone(),
            font: c.font_path.clone(), sfont: c.seal_font.clone(), ramp: c.ramp.clone(),
        }
    }
}

fn fc(q: &str) -> Option<String> {
    let o = Command::new("fc-match").args(["-f", "%{file}", q]).output().ok()?;
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn read_font(explicit: &str, queries: &[&str], extra: &[&str]) -> Option<(String, Vec<u8>)> {
    let mut c: Vec<String> = Vec::new();
    if !explicit.trim().is_empty() { c.push(explicit.trim().to_string()); }
    for q in queries { if let Some(p) = fc(q) { c.push(p); } }
    for p in extra { c.push(p.to_string()); }
    for p in c {
        if let Ok(b) = std::fs::read(&p) { return Some((p, b)); }
    }
    None
}

fn main_font(c: &Config) -> (String, Vec<u8>) {
    read_font(&c.font_path, &["monospace:weight=bold", "monospace"], &[
        "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
        "/usr/share/fonts/noto/NotoSansMono-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/usr/share/fonts/liberation-mono/LiberationMono-Regular.ttf",
    ]).expect("no TTF found: set font.path in config")
}

fn seal_font(c: &Config, fallback: &[u8]) -> (String, Vec<u8>) {
    read_font(&c.seal_font, &[":lang=ja", ":lang=zh", ":lang=ko"], &[
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/TTF/NotoSansCJK-Regular.ttc",
    ]).unwrap_or_else(|| ("fallback".into(), fallback.to_vec()))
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

fn build_glyphs(font: &Font, ramp: &str, cw: usize, ch: usize) -> HashMap<u8, Glyph> {
    let adv = font.metrics('M', 32.0).advance_width.max(0.1);
    let px = (32.0 * (cw as f32 / adv)).min(ch as f32 * 1.15).max(4.0);
    let (asc, desc) = font.horizontal_line_metrics(px)
        .map(|m| (m.ascent, m.descent)).unwrap_or((ch as f32 * 0.8, -(ch as f32 * 0.2)));
    let baseline = ((ch as f32 - (asc - desc)) * 0.5 + asc).round() as i32;
    let mut map = HashMap::new();
    for c in ramp.bytes() {
        if c == b' ' || map.contains_key(&c) { continue }
        let (m, cov) = font.rasterize(c as char, px);
        if m.width == 0 || m.height == 0 { continue }
        map.insert(c, Glyph { w: m.width, h: m.height, dx: m.xmin, dy: baseline - m.ymin - m.height as i32, cov });
    }
    map
}

#[inline]
fn blit(fb: &mut [u32], fw: usize, fh: usize, x0: i32, y0: i32, g: &Glyph, r: u32, gr: u32, b: u32) {
    for j in 0..g.h {
        let y = y0 + g.dy + j as i32;
        if y < 0 || y >= fh as i32 { continue }
        for i in 0..g.w {
            let x = x0 + g.dx + i as i32;
            if x < 0 || x >= fw as i32 { continue }
            let a = g.cov[j * g.w + i] as u32;
            if a == 0 { continue }
            let idx = y as usize * fw + x as usize;
            if idx >= fb.len() { continue }
            if a == 255 { fb[idx] = (r << 16) | (gr << 8) | b; continue }
            let d = fb[idx];
            let iv = 255 - a;
            fb[idx] = (((r * a + ((d >> 16) & 0xFF) * iv) / 255) << 16)
                | (((gr * a + ((d >> 8) & 0xFF) * iv) / 255) << 8)
                | ((b * a + (d & 0xFF) * iv) / 255);
        }
    }
}

fn style_theme(ctx: &mut imgui::Context, i: usize) {
    let a = config::accent(i);
    let m = |k: f32| [a[0] * k, a[1] * k, a[2] * k, 1.0];
    let st = ctx.style_mut();
    st.window_rounding = 7.0;
    st.frame_rounding = 4.0;
    st.grab_rounding = 3.0;
    st.window_padding = [12.0, 12.0];
    st.item_spacing = [8.0, 6.0];
    st[StyleColor::WindowBg] = [0.04, 0.035, 0.045, 0.95];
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

fn draw_ui(ui: &imgui::Ui, c: &mut Config, b: &mut Bufs, a: &mut Actions, status: &str,
           glitch: &mut f32, fps: f32, cols: usize, rows: usize, ww: usize, wh: usize, cfg_path: &PathBuf) {
    let pw = c.ui_width.clamp(240.0, (ww as f32 - 16.0).max(220.0));
    let ph = (wh as f32 - 24.0).max(160.0);
    let px = (ww as f32 - pw - 12.0).max(4.0);
    ui.window("asciieye")
        .position([px, 12.0], Condition::Always)
        .size([pw, ph], Condition::Always)
        .build(|| {
            ui.text(format!("{fps:.0} FPS   {cols}x{rows}   {} glyphs", cols * rows));
            ui.separator();

            if ui.collapsing_header("EYE", TreeNodeFlags::DEFAULT_OPEN) {
                ui.slider("Close eye %", 0.0, 100.0, &mut c.lid_close);
                ui.slider("Base open", 0.20, 1.00, &mut c.lid_base);
                ui.checkbox("Auto blink", &mut c.auto_blink);
                ui.slider("Spring", 10.0, 200.0, &mut c.stiffness);
                ui.slider("Damping", 2.0, 40.0, &mut c.damping);
                ui.slider("Saccades", 0.0, 3.0, &mut c.saccade);
                ui.slider("Pupil", 0.5, 1.8, &mut c.pupil);
                ui.slider("Threat", 0.0, 1.2, &mut c.threat);
                ui.slider("Eye size", 0.20, 2.0, &mut c.eye_scale);
                ui.slider("Offset X", -1.0, 1.0, &mut c.eye_off_x);
                ui.slider("Offset Y", -1.0, 1.0, &mut c.eye_off_y);
            }

            if ui.collapsing_header("COLORS", TreeNodeFlags::DEFAULT_OPEN) {
                ui.color_edit3("Background", &mut c.bg);
                ui.color_edit3("Environment", &mut c.env);
                ui.slider("Env mix", 0.0, 1.0, &mut c.env_mix);
                ui.color_edit3("Iris base", &mut c.iris);
                ui.slider("Iris depth", 0.0, 1.5, &mut c.iris_mix);
                ui.color_edit3("Sclera", &mut c.sclera);
                ui.color_edit3("Veins", &mut c.vein_col);
                ui.slider("Vein amount", 0.0, 1.5, &mut c.vein_amt);
            }

            if ui.collapsing_header("IRIS PATTERN", TreeNodeFlags::DEFAULT_OPEN) {
                let n = engine::PATTERN_NAMES.len();
                if ui.small_button("<") { c.pat_mode = (c.pat_mode + n - 1) % n; }
                ui.same_line();
                ui.text(engine::PATTERN_NAMES[c.pat_mode.min(n - 1)]);
                ui.same_line();
                if ui.small_button(">") { c.pat_mode = (c.pat_mode + 1) % n; }
                ui.slider("Scale", 0.3, 3.0, &mut c.pat_scale);
                ui.slider("Rotation", -180.0, 180.0, &mut c.pat_rot);
                ui.slider("Intensity", 0.0, 2.0, &mut c.pat_gain);
                ui.slider("Texture ink", 0.0, 1.5, &mut c.pat_tex);
                ui.slider("Rim ring", 0.0, 1.5, &mut c.pat_rim);
                ui.color_edit3("Pattern color", &mut c.pat_col);
            }

            if ui.collapsing_header("SEAL", TreeNodeFlags::DEFAULT_OPEN) {
                if ui.radio_button("Kanji", &mut c.seal_mode, 0) { a.seal = true; }
                ui.same_line();
                if ui.radio_button("Text", &mut c.seal_mode, 1) { a.seal = true; }
                ui.same_line();
                if ui.radio_button("Image", &mut c.seal_mode, 2) { a.seal = true; }

                if c.seal_mode == 0 {
                    let n = seal::KANJI_NAMES.len();
                    if ui.small_button("<") { c.seal_kanji = (c.seal_kanji + n - 1) % n; a.seal = true; }
                    ui.same_line();
                    ui.text(seal::KANJI_NAMES[c.seal_kanji.min(n - 1)]);
                    ui.same_line();
                    if ui.small_button(">") { c.seal_kanji = (c.seal_kanji + 1) % n; a.seal = true; }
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
                    ui.text("CJK needs font.seal_path");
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
                ui.slider("Rotation deg", -180.0, 180.0, &mut c.seal_rot);
                ui.slider("Opacity", 0.0, 1.0, &mut c.seal_op);
                ui.slider("Glow", 0.0, 1.5, &mut c.seal_glow);
                ui.color_edit3("Seal color", &mut c.seal_col);
            }

            if ui.collapsing_header("POST", TreeNodeFlags::empty()) {
                ui.slider("Grain", 0.0, 3.0, &mut c.grain);
                ui.slider("Gamma", 0.4, 2.2, &mut c.gamma);
                ui.slider("Vignette", 0.0, 1.0, &mut c.vignette);
                ui.checkbox("Invert ramp", &mut c.invert);
            }

            if ui.collapsing_header("GRID", TreeNodeFlags::empty()) {
                ui.slider("Cell width", 3.0, 16.0, &mut c.cell_w);
                ui.slider("Cell height", 5.0, 24.0, &mut c.cell_h);
                ui.slider("Threads", 1.0, 16.0, &mut c.threads);
                ui.slider("FPS cap", 15.0, 144.0, &mut c.fps);
            }

            if ui.collapsing_header("TECH", TreeNodeFlags::empty()) {
                if ui.input_text("Font path", &mut b.font).build() { c.font_path = b.font.clone(); }
                if ui.button("Reload font") { a.font = true; }
                ui.text("UI font: restart to apply");
                if ui.input_text("Seal font", &mut b.sfont).build() { c.seal_font = b.sfont.clone(); }
                if ui.button("Reload seal font") { a.seal_font = true; }
                if ui.input_text("Ramp", &mut b.ramp).build() { c.ramp = b.ramp.clone(); }
                if ui.button("Apply ramp") { a.ramp = true; }
                if ui.slider("Texture size", 128.0, 1024.0, &mut c.tex_size) { a.tex = true; }
                if ui.slider("Seal resolution", 64.0, 512.0, &mut c.seal_res) { a.seal = true; }
                ui.text(format!("backend: {} (restart)", c.backend));
                ui.text(format!("start size: {:.0}x{:.0} (restart)", c.win_w, c.win_h));
            }

            if ui.collapsing_header("CONFIG", TreeNodeFlags::DEFAULT_OPEN) {
                ui.text(cfg_path.display().to_string());
                if ui.button("Save") { a.save = true; }
                ui.same_line();
                if ui.button("Reload") { a.load = true; }
                ui.same_line();
                if ui.button("Reset") {
                    *c = Config::default();
                    *b = Bufs::from(c);
                    a.seal = true;
                    a.tex = true;
                    a.ramp = true;
                }
                ui.checkbox("Autosave", &mut c.autosave);
                ui.slider("Panel width", 240.0, 620.0, &mut c.ui_width);
            }

            ui.separator();
            if ui.button("GLITCH") { *glitch = 1.0; }
            ui.same_line();
            ui.text("F1 panel  G glitch  Space blink");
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
    match Window::new("Crimson Eye", w, h, opts) {
        Ok(win) => win,
        Err(_) => {
            if let Some(v) = saved { std::env::set_var("WAYLAND_DISPLAY", v); }
            Window::new("Crimson Eye", w, h, WindowOptions { resize: true, ..WindowOptions::default() })
                .expect("cannot create window")
        }
    }
}

fn main() {
    let cfg_path = config::path();
    let mut cfg = config::load(&cfg_path);
    if !cfg_path.exists() { let _ = config::save(&cfg, &cfg_path); }

    let (fp, bytes) = main_font(&cfg);
    eprintln!("[crimson_eye] font: {fp}");
    let mut font = Font::from_bytes(bytes.clone(), FontSettings::default()).expect("bad TTF");
    let (sfp, sbytes) = seal_font(&cfg, &bytes);
    eprintln!("[crimson_eye] seal font: {sfp}");
    let mut sfont = Font::from_bytes(sbytes, FontSettings::default()).unwrap_or_else(|_| font.clone());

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
    window.set_target_fps(cfg.fps as usize);
    let (mut ww, mut wh) = window.get_size();
    ww = ww.max(1);
    wh = wh.max(1);

    let mut bufs = Bufs::from(&cfg);
    let mut act = Actions::default();
    let mut status = String::from("ready");
    let mut cw = (cfg.cell_w.round() as usize).max(3);
    let mut chh = (cfg.cell_h.round() as usize).max(5);
    let mut glyphs = build_glyphs(&font, &cfg.ramp, cw, chh);
    let mut cols = (ww / cw).max(16);
    let mut rows = (wh / chh).max(12);
    let mut engine = CrimsonEyeEngine::new(cols, rows, (cw as f32 / chh as f32) * 1.1117, &cfg);
    let mut fb = vec![0u32; ww * wh];

    let mut seal_key = String::new();
    let mut last_theme = cfg.theme;
    let mut last_fps = cfg.fps;
    let mut saved_cfg = cfg.clone();
    let mut dirty_at: Option<Instant> = None;

    let t0 = Instant::now();
    let mut last = t0;
    let (mut next_blink, mut blink_t) = (3.2f32, -1.0f32);
    let (mut click, mut glitch) = (0.0f32, 0.0f32);
    let mut prev_left = false;
    let mut fps = 60.0f32;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().clamp(1e-4, 0.05);
        last = now;
        let t = (now - t0).as_secs_f32();
        fps += ((1.0 / dt) - fps) * 0.05;

        let (w, h) = window.get_size();
        let (w, h) = (w.max(1), h.max(1));
        if w != ww || h != wh || fb.len() != w * h {
            ww = w;
            wh = h;
            fb = vec![0u32; ww * wh];
        }
        let ncw = (cfg.cell_w.round() as usize).clamp(3, 20);
        let nch = (cfg.cell_h.round() as usize).clamp(5, 28);
        if ncw != cw || nch != chh || act.ramp {
            cw = ncw;
            chh = nch;
            glyphs = build_glyphs(&font, &cfg.ramp, cw, chh);
            engine.set_ramp(&cfg.ramp);
            act.ramp = false;
        }
        cols = (ww / cw).max(16);
        rows = (wh / chh).max(12);
        engine.resize(cols, rows, (cw as f32 / chh as f32) * 1.1117);
        engine.set_transform(cfg.eye_scale, cfg.eye_off_x, cfg.eye_off_y);

        if act.tex { engine.set_texture(cfg.tex_size as usize); act.tex = false; }
        if act.font {
            let (p, b) = main_font(&cfg);
            if let Ok(f) = Font::from_bytes(b, FontSettings::default()) {
                font = f;
                glyphs = build_glyphs(&font, &cfg.ramp, cw, chh);
                status = format!("font: {p}");
            }
            act.font = false;
        }
        if act.seal_font {
            let (_, b) = seal_font(&cfg, &bytes);
            if let Ok(f) = Font::from_bytes(b, FontSettings::default()) { sfont = f; }
            act.seal_font = false;
            act.seal = true;
        }
        if act.paste {
            if let Some(s) = clipboard() {
                if let Some(ch) = s.chars().next() {
                    cfg.seal_text = ch.to_string();
                    cfg.seal_code = format!("{:X}", ch as u32);
                    bufs.text = cfg.seal_text.clone();
                    bufs.code = cfg.seal_code.clone();
                    cfg.seal_mode = 1;
                    act.seal = true;
                }
            }
            act.paste = false;
        }

        let key = format!("{}|{}|{}|{}|{}|{:.2}|{}|{}", cfg.seal_mode, cfg.seal_kanji, cfg.seal_text,
            cfg.seal_image, cfg.seal_img_invert, cfg.seal_img_gain, cfg.seal_img_color, cfg.seal_res as i32);
        if key != seal_key || act.seal {
            seal_key = key;
            act.seal = false;
            let res = (cfg.seal_res as usize).clamp(64, 512);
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
        }

        if cfg.theme != last_theme { last_theme = cfg.theme; style_theme(&mut ctx, cfg.theme); }
        if (cfg.fps - last_fps).abs() > 0.5 { last_fps = cfg.fps; window.set_target_fps(cfg.fps as usize); }

        let (mxp, myp) = window.get_mouse_pos(MouseMode::Clamp).unwrap_or((0.0, 0.0));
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
            if let Some((_, sy)) = window.get_scroll_wheel() { io.mouse_wheel = sy; }
            feed_keys(io, &window);
        }
        if window.is_key_pressed(Key::F1, KeyRepeat::No) { cfg.ui_visible = !cfg.ui_visible; }

        let ui = ctx.new_frame();
        if cfg.ui_visible {
            draw_ui(ui, &mut cfg, &mut bufs, &mut act, &status, &mut glitch, fps, cols, rows, ww, wh, &cfg_path);
        }
        let grab = ctx.io().want_capture_mouse;

        let left = window.get_mouse_down(MouseButton::Left);
        if left && !prev_left && !grab { blink_t = 0.0; click = 1.0; glitch = 0.85; }
        prev_left = left;
        if window.is_key_pressed(Key::Space, KeyRepeat::No) { blink_t = 0.0; }
        if window.is_key_pressed(Key::G, KeyRepeat::No) { glitch = 1.0; }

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

        let mx = mxp / (cols * cw) as f32 * 2.0 - 1.0;
        let my = myp / (rows * chh) as f32 * 2.0 - 1.0;
        let gaze = engine.step_physics(dt, mx, my, t, click, blink, &cfg);
        let frame = engine.render_frame(t, &gaze, glitch, &cfg);

        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u32;
        let bg = (q(cfg.bg[0]) << 16) | (q(cfg.bg[1]) << 8) | q(cfg.bg[2]);
        fb.fill(bg);
        for r in 0..rows {
            for cc in 0..cols {
                let p = r * cols + cc;
                let ch = frame.chars[p];
                if ch == b' ' { continue }
                let Some(g) = glyphs.get(&ch) else { continue };
                let col = frame.colors[p];
                blit(&mut fb, ww, wh, (cc * cw) as i32, (r * chh) as i32, g,
                     (col[0] & 0xF0) as u32, (col[1] & 0xF0) as u32, (col[2] & 0xF0) as u32);
            }
        }

        let dd = ctx.render();
        imgui_sw::render(&mut fb, ww, wh, dd, &atlas);
        if window.update_with_buffer(&fb, ww, wh).is_err() { break }

        if act.save {
            let _ = config::save(&cfg, &cfg_path);
            saved_cfg = cfg.clone();
            dirty_at = None;
            act.save = false;
            status = "config saved".into();
        }
        if act.load {
            cfg = config::load(&cfg_path);
            bufs = Bufs::from(&cfg);
            saved_cfg = cfg.clone();
            act.seal = true;
            act.tex = true;
            act.ramp = true;
            act.load = false;
            status = "config reloaded".into();
        }
        if cfg.autosave {
            if cfg != saved_cfg {
                if dirty_at.is_none() { dirty_at = Some(now); }
                if let Some(d) = dirty_at {
                    if now.duration_since(d).as_secs_f32() > 1.0 {
                        let _ = config::save(&cfg, &cfg_path);
                        saved_cfg = cfg.clone();
                        dirty_at = None;
                    }
                }
            } else { dirty_at = None; }
        }
    }
    if cfg.autosave { let _ = config::save(&cfg, &cfg_path); }
}
