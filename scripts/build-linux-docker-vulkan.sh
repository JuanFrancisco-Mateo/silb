#!/usr/bin/env bash
# Compila el AppImage de Linux CON el backend Vulkan (GPU AMD/Intel) dentro de
# un contenedor Ubuntu 22.04, en la máquina de trabajo (Docker). Nada se
# compila en el equipo de pruebas.
#
#   bash scripts/build-linux-docker-vulkan.sh [version]
#
# Sale en packaging/Output/:
#   silb-vulkan-<v>-x86_64.AppImage       AppImage con ggml-vulkan dentro
#   silb-vulkan-<v>-linux-x86_64.tar.gz   el binario suelto, por si no hay FUSE
#
# Por qué una imagen aparte: scripts/build-linux-docker.sh compila sin
# `--features vulkan`, así que whisper.cpp corre en CPU. El backend Vulkan
# necesita glslc y las cabeceras Vulkan 1.4, que Ubuntu 22.04 no trae; la
# receta está en packaging/docker/linux-vulkan.Dockerfile.
#
# Medido en esta máquina (13/12/2026): ~9 min de reloj con la imagen ya hecha
# (incluye bajar los crates y compilar whisper.cpp con Vulkan). La primera vez
# hay que construir la imagen (baja el SDK de Vulkan, ~366 MB): cuenta ~20 min.
set -euo pipefail

VERSION="${1:-0.9.2}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/packaging/Output"
IMAGE="${IMAGE:-silb-linux-vulkan:22.04}"
DOCKERFILE="$ROOT/packaging/docker/linux-vulkan.Dockerfile"
# Sin esto, docker en Windows busca sus credenciales con docker-credential-desktop
# y falla si no está en el PATH. El build no necesita credenciales: config vacía.
export DOCKER_CONFIG="${DOCKER_CONFIG:-$(mktemp -d)}"
printf '{"auths":{}}' > "$DOCKER_CONFIG/config.json"
mkdir -p "$OUT"

# Git Bash (MSYS) “traduce” los caminos del contenedor (/src, /out) a rutas de
# Windows. Se apaga esa traducción y se le pasan a Docker los caminos del host
# ya en formato Windows, que es lo que entiende Docker Desktop.
ROOT_DOCKER="$ROOT"
OUT_DOCKER="$OUT"
DOCKERFILE_DOCKER="$DOCKERFILE"
if command -v cygpath >/dev/null 2>&1; then
  export MSYS_NO_PATHCONV=1
  ROOT_DOCKER="$(cygpath -w "$ROOT")"
  OUT_DOCKER="$(cygpath -w "$OUT")"
  DOCKERFILE_DOCKER="$(cygpath -w "$DOCKERFILE")"
fi

if ! docker image inspect "$IMAGE" >/dev/null 2>&1; then
  echo "==> construyendo la imagen $IMAGE (solo la primera vez, ~20 min)"
  docker build -f "$DOCKERFILE_DOCKER" -t "$IMAGE" "$ROOT_DOCKER/packaging/docker"
fi

docker run --rm \
  -v "$ROOT_DOCKER":/src:ro \
  -v "$OUT_DOCKER":/out \
  -e VERSION="$VERSION" \
  "$IMAGE" bash -lc '
set -e
mkdir -p /work
# Se copia el código sin target/ (caché de Windows) ni packaging/Output (varios
# GB de instaladores que no hacen falta). El icono de packaging/build sí viaja.
tar -C /src --exclude=target --exclude=target-cuda --exclude=.git --exclude=vendor \
    --exclude=packaging/Output --exclude="packaging/build/*.exe" \
    -cf - . | tar -C /work -xf -
cd /work
cargo build --release --features vulkan
echo "=== backend Vulkan dentro del binario: $(strings -a target/release/silb | grep -c ggml_vulkan) referencias a ggml_vulkan ==="
bash scripts/build-appimage.sh "vulkan-$VERSION"
cp packaging/Output/silb-vulkan-"$VERSION"-x86_64.AppImage \
   packaging/Output/silb-vulkan-"$VERSION"-linux-x86_64.tar.gz /out/
'

echo
echo "==> hecho"
ls -lh "$OUT/silb-vulkan-$VERSION-x86_64.AppImage" "$OUT/silb-vulkan-$VERSION-linux-x86_64.tar.gz"
