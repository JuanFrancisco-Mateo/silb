#!/usr/bin/env bash
# Empaqueta el binario de Linux en un AppImage (y un tar.gz al lado, por si el
# AppImage no arranca en algún equipo).
#
#   bash scripts/build-appimage.sh [version]
#
# Requisitos:
#   target/release/silb        cargo build --release   (en Linux)
#   packaging/build/silb.png   icono de 256x256 (se saca del .ico con PIL)
# Sale en packaging/Output/:
#   silb-<v>-x86_64.AppImage   se ejecuta con doble clic, sin instalar nada
#   silb-<v>-linux-x86_64.tar.gz  el binario suelto, para quien prefiera copiarlo
set -euo pipefail

VERSION="${1:-0.9.1}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/packaging/Output"
BIN="$ROOT/target/release/silb"
ICON="$ROOT/packaging/build/silb.png"
TOOL="${APPIMAGETOOL:-$HOME/.local/bin/appimagetool}"

cd "$ROOT"
[[ -x "$BIN" ]] || { echo "falta target/release/silb: cargo build --release" >&2; exit 1; }
[[ -f "$ICON" ]] || { echo "falta packaging/build/silb.png (icono 256x256)" >&2; exit 1; }
mkdir -p "$OUT"

# tar.gz primero: sirve aunque el AppImage falle, y no necesita nada más.
STAGE="$(mktemp -d)"
mkdir -p "$STAGE/silb-$VERSION"
cp "$BIN" "$STAGE/silb-$VERSION/silb"
cp "$ROOT/packaging/silb.desktop" "$ICON" "$STAGE/silb-$VERSION/"
tar -C "$STAGE" -czf "$OUT/silb-$VERSION-linux-x86_64.tar.gz" "silb-$VERSION"

# AppDir: la estructura que espera el AppImage (usr/bin + .desktop + icono + AppRun).
APPDIR="$STAGE/AppDir"
mkdir -p "$APPDIR/usr/bin"
cp "$BIN" "$APPDIR/usr/bin/silb"
cp "$ICON" "$APPDIR/silb.png"
cp "$ROOT/packaging/silb.desktop" "$APPDIR/silb.desktop"
cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
# Arranca el binario que viaja dentro del AppImage, con el mismo nombre de
# proceso que en una instalación normal (el atajo y el WM_CLASS lo esperan).
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/silb" "$@"
EOF
chmod +x "$APPDIR/AppRun" "$APPDIR/usr/bin/silb"

if [[ ! -x "$TOOL" ]]; then
  echo "==> descargando appimagetool en $TOOL"
  mkdir -p "$(dirname "$TOOL")"
  curl -fsSL -o "$TOOL" \
    https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$TOOL"
fi

# --appimage-extract-and-run evita necesitar FUSE, que en un contenedor o en un
# servidor sin escritorio no suele estar.
ARCH=x86_64 "$TOOL" --appimage-extract-and-run "$APPDIR" \
  "$OUT/silb-$VERSION-x86_64.AppImage"

rm -rf "$STAGE"
echo
ls -lh "$OUT/silb-$VERSION-x86_64.AppImage" "$OUT/silb-$VERSION-linux-x86_64.tar.gz"
