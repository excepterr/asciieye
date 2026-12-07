# asciieye

Real-time procedural gothic ASCII eye. Every frame is raycast on a 3D sphere, quantized into ink density and printed as
~16 000 colored glyphs at 60 FPS.

![violet](screenshots/violet.png)

The eye tracks your cursor with spring-damped inertia and micro-saccades, dilates its
pupil, blinks, reacts to clicks with an ink-glitch tear, and lets you recolor every
layer live - including burning any glyph (kanji included) or your own image into the iris.

Two flavors in one repo:
- **Desktop app** - Rust, multithreaded software renderer (no GPU), live ImGui panel, hand-editable INI config
- **Wallpaper Engine wallpaper** - WebGL port with native WE settings panel (`wlp-ng/`)
- **KDE Plasma wallpaper** - WebGL port packaged as a native Plasma 6 wallpaper plugin (`plasma-wallpaper/`)

## Features

- True 3D spherical projection: the eye looks *exactly* at the cursor
- Spring-damped gaze, micro-saccades, pupil constriction, proximity "threat"
- Anatomical eyelids with blink curve, lid shadow, tangled ink lashes
- 10 procedural iris patterns: rays, rings, squiggles, craters, spiral, cells, cracks, waves, stipple, vortex
- 6 themes (blood / emerald / ice / ash / violet / rose), every layer recolorable
- Iris seal: procedural kanji strokes, any Unicode character, or your own image (color or mask)
- Click / `G` ink glitch: row tears + red-channel shift
- Xerox grain, gamma, vignette, invertible ASCII ramp
- Eye size / offset independent of window size

## Controls

| Input | Action |
|---|---|
| Mouse | gaze |
| Left click | blink + focus + glitch |
| `Space` | blink |
| `F1` | show / hide config panel |
| `Esc` | quit |

## Desktop app

Requires: Rust toolchain, a C++ compiler (for `imgui-sys`), and on Linux the windowing
dev packages (`libx11-dev libxkbcommon-dev libwayland-dev`).

```bash
cargo run --release
```

Fonts are auto-detected via fontconfig; override in config (`font.path`, `font.seal_path`).
Config path override: `CRIMSON_CONFIG=/path/to/file.ini`.

## Wallpaper Engine

`wlp-ng/` is a self-contained **web wallpaper** (WebGL fragment shader + WE property listener).

1. Copy the `wlp-ng/` folder to a Windows machine.
2. Wallpaper Engine → *Open wallpaper* → pick the folder (or `project.json`).
3. Enable **Mouse input** in WE playback settings so the eye tracks the cursor.
4. Everything is tweakable in the WE properties panel: eye size/offset, themes,
   iris patterns, seal (kanji / text / image), FPS cap…

Browser preview without WE: `cd wlp-ng && python3 -m http.server` → http://localhost:8080

## KDE Plasma wallpaper

`plasma-wallpaper/` packages a native Qt Quick scenegraph shader as a Plasma 6 wallpaper plugin.
It requires Plasma 6 and Qt Quick; it does not embed a browser or require QtWebEngine.

Install for the current user:

```bash
kpackagetool6 -t Plasma/Wallpaper -i plasma-wallpaper
```

Then open **Configure Desktop and Wallpaper**, choose **ASCII Eye**, and apply it.
The plugin is managed by Plasma directly, so it works on Wayland and does not require a floating window or a separate autostart entry.
The Plasma build uses a lower-power default profile (18 FPS, coarser glyphs, and 60% internal render scale) to avoid unnecessary laptop heat.
The wallpaper follows pointer movement when Plasma delivers hover events to the desktop. Its configuration panel provides Blood, Emerald, Ice, Ash, Violet, and Rose palette themes.

## Project layout

```
├── src/
│   ├── main.rs           # window, fonts, ImGui UI, main loop
│   ├── engine.rs         # sphere raycast, shading, iris patterns, ASCII mapping
│   ├── config.rs         # INI config, themes, save/load
│   ├── seal.rs           # kanji strokes / glyph / image -> iris seal mask
│   └── imgui_sw.rs       # software rasterizer for ImGui draw data
├── wlp-ng/
    ├── project.json      # WE manifest + property definitions
    ├── index.html        # GLSL fragment shader (1:1 port of engine math)
    └── wallpaper.js      # glyph atlas, seal builder, physics, WE listener
└── plasma-wallpaper/
    ├── metadata.json     # Plasma/Wallpaper package metadata
    └── contents/ui/      # QML host and precompiled Qt Quick shaders
```

## Tech stack

- Rust: `minifb`, `imgui-rs` (rendered in software), `fontdue`, `image`
- Web: WebGL1, canvas glyph atlas, Wallpaper Engine property API

## License

MIT 
