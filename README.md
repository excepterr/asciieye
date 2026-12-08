<div align="center">

<img src="./screenshots/violet.png" alt="violet theme" width="64%" />

<p>
    <a href="https://github.com/excepterr/asciieye/releases"><img src="https://img.shields.io/github/v/release/excepterr/asciieye?style=flat-square&color=b52626&labelColor=0d1117" alt="Release" /></a>
    <img src="https://img.shields.io/badge/rust-stable-eceef2?style=flat-square&logo=rust&logoColor=eceef2&labelColor=0d1117" alt="Rust" />
    <img src="https://img.shields.io/badge/made%20with-%E2%9D%A4-b52626?style=flat-square&labelColor=0d1117&logo=heart&logoColor=b52626" alt="Made with love" />
    <img src="https://img.shields.io/badge/platform-linux_%26_windows-94a3b8?style=flat-square&labelColor=0d1117" alt="Platform" />
    <img src="https://img.shields.io/badge/license-MIT-7c5fa6?style=flat-square&labelColor=0d1117&logo=opensourceinitiative&logoColor=eceef2" alt="License" />
</p>

Real-time <b>procedural</b> gothic ASCII eye

The eye tracks your cursor with spring-damped inertia and micro-saccades, dilates its
pupil, blinks, reacts to clicks with an ink-glitch tear, and lets you recolor every
layer live - including burning any glyph (kanji included) or your own image into the iris.

<ul align="left">
  <b>Desktop app</b> — Rust, multithreaded software renderer (no GPU), live ImGui panel, hand-editable INI config<br />
  <b>Wallpaper Engine wallpaper</b> — WebGL port with native WE settings panel (<code>wlp-ng/</code>)<br />
  <b>KDE Plasma wallpaper</b> — WebGL port packaged as a native Plasma 6 wallpaper plugin (<code>plasma-wallpaper/</code>)<br />
</ul>

</div>

## Installation
> [!NOTE]
> The prebuilt binaries are currently in beta. While they are fully functional and no critical bugs have been observed so far, they may still be unstable. Use them at your own risk, or build from source for the most reliable experience.

#### Option 1 (Desktop App): Download prebuilt binaries (Recommended)
The easiest way to get started is to grab the latest release for your platform.

**[Download the latest release (v0.4.0)](https://github.com/excepterr/asciieye/releases)**

<details>
<summary><b>What's included in v0.4.0?</b></summary>

- Real-time ASCII rendering with cursor tracking
- Live ImGui configuration panel (themes, iris, seal, effects)
- Multiple color themes
- Kanji seal in the iris
- Auto-blink and click reactions

**Packaging for all major platforms:**
- **Linux:** `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, portable `.tar.gz`
- **Windows:** installer `.exe` and portable `.zip`
</details>

#### Option 2 (Desktop App): Build from source
If you prefer to build it yourself, you will need:
- Rust toolchain
- A C++ compiler (for `imgui-sys`)
- On Linux: windowing dev packages (`libx11-dev libxkbcommon-dev libwayland-dev`)

```bash
cargo run --release

## Desktop app

Requires: Rust toolchain, a C++ compiler (for `imgui-sys`), and on Linux the windowing
dev packages (`libx11-dev libxkbcommon-dev libwayland-dev`).
```

Fonts are auto-detected via fontconfig; override in config (`font.path`, `font.seal_path`).
Config path override: `CRIMSON_CONFIG=/path/to/file.ini`.

### Wallpaper Engine

`wlp-ng/` is a self-contained **web wallpaper** (WebGL fragment shader + WE property listener).

1. Copy the `wlp-ng/` folder to a Windows machine.
2. Wallpaper Engine → *Open wallpaper* → pick the folder (or `project.json`).
3. Enable **Mouse input** in WE playback settings so the eye tracks the cursor.
4. Everything is tweakable in the WE properties panel: eye size/offset, themes,
   iris patterns, seal (kanji / text / image), FPS cap…

Browser preview without WE: `cd wlp-ng && python3 -m http.server` → http://localhost:8080

### KDE Plasma wallpaper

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

## Controls & Screenshots

<div align="center">
   
| Input | Action |
|---|---|
| Mouse | gaze |
| Left click | blink + focus + glitch |
| `Space` | blink |
| `F1` | show / hide config panel |
| `Esc` | quit |

</div>

<table align="center" border="0">
  <tr>
    <td align="center" width="33%">
      <img src="./screenshots/blood_theme.png" width="100%" /><br>
      <b>Blood</b>
    </td>
    <td align="center" width="33%">
      <img src="./screenshots/emerald_theme.png" width="100%" /><br>
      <b>Emerald</b>
    </td>
    <td align="center" width="33%">
      <img src="./screenshots/ice_theme.png" width="100%" /><br>
      <b>Ice</b>
    </td>
  </tr>
  <tr>
    <td align="center" width="33%">
      <img src="./screenshots/ash_theme.png" width="100%" /><br>
      <b>Ash</b>
    </td>
    <td align="center" width="33%">
      <img src="./screenshots/violet_theme.png" width="100%" /><br>
      <b>Violet</b>
    </td>
    <td align="center" width="33%">
      <img src="./screenshots/rose_theme.png" width="100%" /><br>
      <b>Rose</b>
    </td>
  </tr>
</table>

## Project layout & Tech stack
- Rust: `minifb`, `imgui-rs` (rendered in software), `fontdue`, `image`
- Web: WebGL1, canvas glyph atlas, Wallpaper Engine property API

```
asciieye/
├── src/
│   ├── main.rs                 # entry point, window, loop, input
│   ├── engine.rs               # eye simulation: gaze, blinking, reactions
│   ├── config.rs               # settings, reading/writing config.ini
│   └── imgui_sw.rs             # software renderer for the ImGui panel
├── assets/
├── packaging/
│   ├── PKGBUILD                # Arch / Manjaro
│   ├── installer.iss           # Windows, Inno Setup (local)
│   ├── asciieye.desktop        # .desktop for deb/rpm/arch/AppImage
│   ├── installer-dynamic.iss   
│   ├── asciieye.png            
│   └── local-test.sh           # local build of all Linux packages
├── plasma-wallpaper/
    ├── metadata.json           # Plasma/Wallpaper package metadata
    └── contents/ui/            # QML host and precompiled Qt Quick shaders
├── wlp-ng/                     # Wallpaper Engine version
├── screenshots/                
├── .github/
├── .cargo/
├── Cargo.toml
├── Cargo.lock
├── release-notes.md            
├── README.md
├── LICENSE
└── .gitignore
```

## License

MIT 
