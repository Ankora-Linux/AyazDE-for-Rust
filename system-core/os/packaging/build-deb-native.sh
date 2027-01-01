#!/bin/bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
VERSION="${AYAZ_RUST_VERSION:-0.2.0}"
ARCH="${DEB_ARCH:-amd64}"
OUT_DIR="${OUT_DIR:-$ROOT_DIR/dist}"
STAGE_DIR="$(mktemp -d)"
trap 'rm -rf "$STAGE_DIR"' EXIT

BIN_SHELL="$ROOT_DIR/target/release/ayaz-de-native"
BIN_CTL="$ROOT_DIR/target/release/ayaz-sys-ctl"

if [ ! -x "$BIN_SHELL" ] || [ ! -x "$BIN_CTL" ]; then
    echo "Release ikili dosyaları eksik; önce cargo build --release --workspace çalıştırın" >&2
    exit 1
fi

mkdir -p \
    "$STAGE_DIR/DEBIAN" \
    "$STAGE_DIR/usr/bin" \
    "$STAGE_DIR/usr/share/xsessions" \
    "$STAGE_DIR/usr/share/ayaz-rust/assets/icons/linux" \
    "$STAGE_DIR/usr/share/ayaz-rust/assets/wallpapers" \
    "$STAGE_DIR/usr/lib/systemd/user" \
    "$OUT_DIR"

install -m 0755 "$BIN_SHELL" "$STAGE_DIR/usr/bin/ayaz-de-native"
install -m 0755 "$BIN_CTL" "$STAGE_DIR/usr/bin/ayaz-sys-ctl"
install -m 0755 "$ROOT_DIR/os/session/ayaz-rust-session" "$STAGE_DIR/usr/bin/ayaz-rust-session"
install -m 0644 "$ROOT_DIR/os/desktop/ayaz-rust.desktop" "$STAGE_DIR/usr/share/xsessions/ayaz-rust.desktop"
install -m 0644 "$ROOT_DIR/os/openbox/rc.xml" "$STAGE_DIR/usr/share/ayaz-rust/openbox-rc.xml"
install -m 0644 "$ROOT_DIR/os/systemd/ayaz-de-native.service" "$STAGE_DIR/usr/lib/systemd/user/ayaz-de-native.service"

if [ -d "$ROOT_DIR/crates/ayaz-native-shell/assets/icons/linux" ]; then
    cp -r "$ROOT_DIR/crates/ayaz-native-shell/assets/icons/." "$STAGE_DIR/usr/share/ayaz-rust/assets/icons/"
fi
if [ -d "$ROOT_DIR/crates/ayaz-native-shell/assets/wallpapers" ]; then
    cp -r "$ROOT_DIR/crates/ayaz-native-shell/assets/wallpapers/." "$STAGE_DIR/usr/share/ayaz-rust/assets/wallpapers/"
fi
if [ -d "$ROOT_DIR/assets/runtime" ]; then
    cp -r "$ROOT_DIR/assets/runtime/." "$STAGE_DIR/usr/share/ayaz-rust/assets/"
fi

cat << EOF > "$STAGE_DIR/DEBIAN/control"
Package: ayaz-de-rust
Version: ${VERSION}
Section: x11
Priority: optional
Architecture: ${ARCH}
Maintainer: Ankora Linux Team <team@ankora-linux.org>
Depends: libc6, libx11-6, libxkbcommon0, libxkbcommon-x11-0, libxcb1, libfontconfig1
Recommends: openbox, xrandr, wmctrl, pulseaudio-utils, udisks2, network-manager
Description: AyazDE pure native Rust desktop shell for Ankora Linux
 Pure-Rust desktop environment built with iced and tiny-skia.
 Includes all 5 AyazDE faces, original icons, wallpapers, overlays, and tools.
 Contains no WebKitGTK, Node.js, or Tauri runtime dependency.
EOF

chmod 0644 "$STAGE_DIR/DEBIAN/control"
DEB_PATH="$OUT_DIR/ayaz-de-rust_${VERSION}_${ARCH}.deb"
dpkg-deb --build --root-owner-group "$STAGE_DIR" "$DEB_PATH"
echo "PAKET_HAZIR=$DEB_PATH"
