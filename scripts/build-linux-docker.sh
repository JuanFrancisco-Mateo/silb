#!/usr/bin/env bash
# Compila el binario de Linux dentro de un contenedor Ubuntu 22.04 y saca el
# AppImage + tar.gz en packaging/Output.
#
# Para qué: un binario compilado en Ubuntu 24.04 pide glibc 2.39 y no arranca en
# Debian 12 (2.36) ni en Ubuntu 22.04 (2.35). Compilado en 22.04 arranca en
# todas las distros con glibc >= 2.35.
#
#   bash scripts/build-linux-docker.sh [version]
#
# Requisitos: Docker con el motor encendido. Tarda ~15 min la primera vez (baja
# la imagen, el toolchain y compila); después reutiliza la caché de layers.
set -euo pipefail

VERSION="${1:-0.9.3}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/packaging/Output"
# Sin esto, docker en Windows busca sus credenciales con docker-credential-desktop
# y falla si no está en el PATH. El build no necesita credenciales: config vacía.
export DOCKER_CONFIG="${DOCKER_CONFIG:-$(mktemp -d)}"
printf '{"auths":{}}' > "$DOCKER_CONFIG/config.json"
mkdir -p "$OUT"

docker run --rm \
  -v "$ROOT":/src:ro \
  -v "$OUT":/out \
  -e VERSION="$VERSION" \
  ubuntu:22.04 bash -lc '
set -e
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq curl ca-certificates build-essential cmake clang libclang-dev \
  pkg-config libxkbcommon-dev libwayland-dev libfontconfig1-dev libasound2-dev \
  libdbus-1-dev libglib2.0-dev libgtk-3-dev libayatana-appindicator3-dev libxdo-dev \
  file >/dev/null
curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs \
  | sh -s -- -y --profile minimal --default-toolchain 1.91 >/dev/null
. "$HOME/.cargo/env"
mkdir -p /work
tar -C /src --exclude=target --exclude=target-cuda --exclude=.git --exclude=vendor -cf - . \
  | tar -C /work -xf -
cd /work
cargo build --release
bash scripts/build-appimage.sh "$VERSION"
cp packaging/Output/silb-"$VERSION"-x86_64.AppImage \
   packaging/Output/silb-"$VERSION"-linux-x86_64.tar.gz /out/
'
