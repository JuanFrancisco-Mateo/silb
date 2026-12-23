#!/usr/bin/env bash
# Empaquetado de la release de Silb: runtime CUDA (asset FIJO, se sube una sola
# vez), pack CUDA (solo el exe, ~30 MB por versión), binarios sueltos de CPU y
# Vulkan, instalador normal (lleva CPU y Vulkan dentro) e instalador ONLINE TOTAL
# (no lleva binarios: los baja al instalar).
# Desde la 1.0 el instalador offline NO se publica: el modo /DMyOffline sigue en
# silb.iss y se puede compilar a mano, pero este script no lo produce.
#
#   bash packaging/build-installers.sh [version]
#
# Requisitos (los produce el repo, no van a git):
#   packaging/build/silb-cpu.exe      cargo build --release
#   packaging/build/silb-vulkan.exe   cargo build --release --features vulkan
#   packaging/build/silb-cuda.exe     cargo build --release --features cuda
#   packaging/build/cuda12/           bash packaging/build-cuda-runtime.sh
#
# Sale en packaging/Output/:
#   silb-cuda-runtime-12.exe + .sha256  las 772 MB de DLL (asset fijo: solo se
#                                       recompila si falta; no cambia por versión)
#   silb-cuda-pack-<v>.exe + .sha256    solo el exe CUDA, lo que cambia por versión
#   silb-cpu-<v>.exe + .sha256          binario CPU suelto (lo baja el online total)
#   silb-vulkan-<v>.exe + .sha256       binario Vulkan suelto (idem)
#   silb-<v>-setup.exe                  el instalador normal (~21 MB: lleva CPU y
#                                       Vulkan dentro; CUDA llega como descarga)
#   silb-<v>-online-setup.exe           el online total (~2 MB: baja el binario que
#                                       toque, comprobando su SHA-256)
# PACKURL=... sobreescribe la URL que se incrusta (por defecto, la del release).
set -euo pipefail

VERSION="${1:-0.9.3}"
ISCC="${ISCC:-${LOCALAPPDATA:-$HOME/AppData/Local}/Programs/Inno Setup 6/ISCC.exe}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/packaging/Output"
PACK="silb-cuda-pack-$VERSION.exe"
PACKURL="${PACKURL:-https://github.com/JuanFrancisco-Mateo/silb/releases/download/v$VERSION/$PACK}"

cd "$ROOT"

# El .iss también lo comprueba, pero mejor decirlo aquí que a mitad de ISCC.
for f in build/silb-cpu.exe build/silb-vulkan.exe build/silb-cuda.exe \
         build/cuda12/cudart64_12.dll build/cuda12/cublas64_12.dll build/cuda12/cublasLt64_12.dll; do
  [[ -f "packaging/$f" ]] || { echo "falta packaging/$f (ver requisitos en la cabecera)" >&2; exit 1; }
done
echo "==> insumos: cpu $(stat -c '%s' packaging/build/silb-cpu.exe) B" \
  "· vulkan $(stat -c '%s' packaging/build/silb-vulkan.exe) B" \
  "· cuda $(stat -c '%s' packaging/build/silb-cuda.exe) B"

# El runtime va en su propio release (cuda-runtime-12) y se sube UNA vez: las DLL no
# cambian entre versiones de Silb. Si ya está compilado se reutiliza tal cual.
RT="$OUT/silb-cuda-runtime-12.exe"
if [[ -f "$RT" ]]; then
  echo "==> runtime CUDA ya compilado, se reutiliza ($(stat -c '%s' "$RT") B)"
else
  echo "==> runtime CUDA (tarda unos minutos: 772 MB con lzma2/ultra64)"
  "$ISCC" '/DMyRuntime' packaging/silb.iss
fi
sha256sum "$RT" > "$RT.sha256"
RTSHA="$(cut -d' ' -f1 "$RT.sha256")"

echo "==> pack CUDA (solo el exe: las DLL las pone el runtime)"
"$ISCC" '/DMyPack' "/DWHISPR_VERSION=$VERSION" packaging/silb.iss
sha256sum "$OUT/$PACK" > "$OUT/$PACK.sha256"
SHA="$(cut -d' ' -f1 "$OUT/$PACK.sha256")"

# Binarios sueltos que descarga el instalador online total: los mismos bytes que el
# instalador normal lleva dentro, pero publicados sin comprimir.
echo "==> binarios sueltos para el instalador online total"
cp -f packaging/build/silb-cpu.exe "$OUT/silb-cpu-$VERSION.exe"
cp -f packaging/build/silb-vulkan.exe "$OUT/silb-vulkan-$VERSION.exe"
sha256sum "$OUT/silb-cpu-$VERSION.exe" > "$OUT/silb-cpu-$VERSION.exe.sha256"
sha256sum "$OUT/silb-vulkan-$VERSION.exe" > "$OUT/silb-vulkan-$VERSION.exe.sha256"
CSHA="$(cut -d' ' -f1 "$OUT/silb-cpu-$VERSION.exe.sha256")"
VSHA="$(cut -d' ' -f1 "$OUT/silb-vulkan-$VERSION.exe.sha256")"

echo "==> instalador normal (CPU y Vulkan dentro) con los hashes de descarga"
"$ISCC" "/DWHISPR_VERSION=$VERSION" "/DPACKURL=$PACKURL" "/DPACKSHA256=$SHA" \
  "/DRUNTIMESHA256=$RTSHA" packaging/silb.iss

echo "==> instalador online total (no lleva ningún binario)"
"$ISCC" '/DMyThin' "/DWHISPR_VERSION=$VERSION" "/DPACKURL=$PACKURL" "/DPACKSHA256=$SHA" \
  "/DCPUSHA256=$CSHA" "/DVULKANSHA256=$VSHA" "/DRUNTIMESHA256=$RTSHA" packaging/silb.iss

echo
echo "==> 5 artefactos de la release (más el runtime fijo, que se reutiliza):"
echo "runtime:    $(stat -c '%s' "$RT") B  sha256 $RTSHA"
echo "pack:       $(stat -c '%s' "$OUT/$PACK") B  sha256 $SHA"
echo "cpu suelto: $(stat -c '%s' "$OUT/silb-cpu-$VERSION.exe") B  sha256 $CSHA"
echo "vulkan:     $(stat -c '%s' "$OUT/silb-vulkan-$VERSION.exe") B  sha256 $VSHA"
echo "normal:     $(stat -c '%s' "$OUT/silb-$VERSION-setup.exe") B"
echo "online:     $(stat -c '%s' "$OUT/silb-$VERSION-online-setup.exe") B"
