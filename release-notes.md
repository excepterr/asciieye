## crimson_eye v0.4.0

Real-time procedural ASCII eye that tracks your cursor.

### New in this release
- **Dirty-cell rendering** — only changed glyphs are redrawn, ~6% of the grid per frame. CPU dropped from ~40% to ~18% on a Celeron N4000.
- **Power governor** — auto-throttles FPS to a CPU budget instead of freezing the picture.
- **Glyph ramp editor** — change the character set live, with 6 presets (Classic, Dots, Blocks, Tech, Minimal, Binary).
- **Packaging** — one-click builds for every platform:
  - Linux: `.deb` (Debian/Ubuntu/Mint), `.rpm` (Fedora/openSUSE), `.pkg.tar.zst` (Arch/Manjaro), `.AppImage`, portable `.tar.gz`
  - Windows: installer `.exe` and portable `.zip`
- **Performance fixes** — removed deprecated `limit_update_rate`, eliminated double CJK font copies (~20 MB saved).

### Install
**Linux (Debian/Ubuntu):** `sudo dpkg -i asciieye-linux-x86_64.deb`
**Linux (Arch):** `sudo pacman -U asciieye-linux-x86_64.pkg.tar.zst`
**Linux (any):** `chmod +x asciieye-linux-x86_64.AppImage && ./asciieye-linux-x86_64.AppImage`
**Windows:** run `asciieye-windows-x64-setup.exe` or unzip the portable build.

### Controls
- `F1` — toggle config panel
- `G` — glitch pulse
- `Space` — blink
- `Esc` — quit
- Mouse — the eye follows

### Credits
- Core engine, rendering, packaging — excepterr
- KDE Plasma 6 wallpaper plugin — @numbpill3d
- Wallpaper Engine version — wlp-ng
- Fonts: Noto Sans Mono (OFL), Noto Sans CJK (OFL)
