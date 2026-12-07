#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
OUT="$PWD/dist-test"
rm -rf "$OUT"; mkdir -p "$OUT"

cargo build --release
BIN=target/release/asciieye
[ -f "$BIN" ] || { echo "НЕТ БИНАРНИКА $BIN — проверь [[bin]] name в Cargo.toml"; exit 1; }
[ -f packaging/asciieye.png ] || { echo "НЕТ packaging/asciieye.png"; exit 1; }
[ -f packaging/asciieye.desktop ] || { echo "НЕТ packaging/asciieye.desktop"; exit 1; }

echo "== tar.gz =="
mkdir -p "$OUT/stage/asciieye"
cp "$BIN" "$OUT/stage/asciieye/"
cp -r assets "$OUT/stage/asciieye/"
tar -czf "$OUT/asciieye-linux-x86_64.tar.gz" -C "$OUT/stage" asciieye

echo "== deb =="
command -v cargo-deb >/dev/null || cargo install cargo-deb --locked
cargo deb --no-build
cp target/debian/*.deb "$OUT/asciieye-linux-x86_64.deb"

echo "== rpm =="
command -v cargo-generate-rpm >/dev/null || cargo install cargo-generate-rpm --locked
cargo generate-rpm
cp target/generate-rpm/*.rpm "$OUT/asciieye-linux-x86_64.rpm"

echo "== AppImage =="
A="$OUT/AppDir"
mkdir -p "$A/usr/bin"
cp "$BIN" "$A/usr/bin/"
cp -r assets "$A/usr/bin/assets"
cp packaging/asciieye.desktop "$A/"
cp packaging/asciieye.png "$A/asciieye.png"
printf '#!/bin/sh\nHERE="$(dirname "$(readlink -f "$0")")"\nexec "$HERE/usr/bin/asciieye" "$@"\n' > "$A/AppRun"
chmod +x "$A/AppRun"
[ -x "$OUT/appimagetool" ] || {
  curl -L -o "$OUT/appimagetool" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$OUT/appimagetool"
}
ARCH=x86_64 "$OUT/appimagetool" --appimage-extract-and-run "$A" "$OUT/asciieye-linux-x86_64.AppImage"

echo "== Arch pkg =="
P="$OUT/arch"; mkdir -p "$P"
cp packaging/PKGBUILD packaging/asciieye.desktop packaging/asciieye.png "$P/"
cp "$BIN" "$P/asciieye"
cp -r assets "$P/"
(cd "$P" && makepkg -f --nodeps --noconfirm)
cp "$P"/*.pkg.tar.zst "$OUT/asciieye-linux-x86_64.pkg.tar.zst"

echo
echo "== ГОТОВО =="
ls -lh "$OUT"
