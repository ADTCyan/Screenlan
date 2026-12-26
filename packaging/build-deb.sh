#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="0.2.0"
ARCH="$(dpkg --print-architecture 2>/dev/null || echo amd64)"
BIN_PATH="${1:-$ROOT_DIR/sender/target/release/screenlan-sender}"
OUT_DIR="$ROOT_DIR/dist"
PKG_DIR="$OUT_DIR/deb-staging"
DEB_FILE="$OUT_DIR/screenlan_${VERSION}_${ARCH}.deb"

if [[ ! -f "$BIN_PATH" ]]; then
  echo "❌ Binaire introuvable : $BIN_PATH"
  echo "Compilez d'abord avec : cd sender && cargo build --release"
  exit 1
fi

rm -rf "$PKG_DIR"
mkdir -p "$PKG_DIR/DEBIAN"
mkdir -p "$PKG_DIR/usr/bin"
mkdir -p "$PKG_DIR/usr/share/applications"
mkdir -p "$PKG_DIR/usr/share/icons/hicolor/256x256/apps"

cp "$BIN_PATH" "$PKG_DIR/usr/bin/screenlan-sender"
chmod 755 "$PKG_DIR/usr/bin/screenlan-sender"

cp "$ROOT_DIR/packaging/screenlan.desktop" "$PKG_DIR/usr/share/applications/screenlan.desktop"
cp "$ROOT_DIR/sender/assets/icon.png" "$PKG_DIR/usr/share/icons/hicolor/256x256/apps/screenlan.png"

cat > "$PKG_DIR/DEBIAN/control" <<EOF
Package: screenlan
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Maintainer: ScreenLAN <contact@adt-app.fr>
Description: ScreenLAN — Écran supplémentaire en réseau local (LAN)
 Application graphique Rust permettant de diffuser votre écran sur votre
 réseau local vers le récepteur web http://screenlan.adt-app.fr/.
EOF

mkdir -p "$OUT_DIR"
dpkg-deb --root-owner-group --build "$PKG_DIR" "$DEB_FILE"
rm -rf "$PKG_DIR"

echo "✅ Paquet généré : $DEB_FILE"
echo "   Installation  : sudo apt install ./$(basename "$DEB_FILE")"
