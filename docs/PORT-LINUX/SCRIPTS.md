# PORT-LINUX / SCRIPTS - lo que cambia respecto a los de Windows

## Lo que ya existia (solo Windows, se queda como esta)

| Script | Funcion |
|---|---|
| scripts/audit-doc-comments.py | Revisa los comentarios de `src/` y señala los que siguen en jerga. |
| scripts/verify-ico.py | Comprueba que el icono `.ico` trae los tamaños esperados. |

## Scripts nuevos Linux (Parte 4)

### scripts/build-linux.sh

- Para qué: `cargo build --release` con whisper-rs de CPU (CUDA APAGADO, que es
  la configuración del Cargo.toml en Linux tal como el `cfg(windows)` la anula).
- Comprueba en orden cargo/rustc/cmake/cc y se para con un mensaje claro si falta
  algo (nunca intenta instalar: dentro del script no hay sudo).
- `--cuda` se para con exit 2: activar CUDA en Linux no entra en esta parte; ver
  DEPENDENCIAS.md [apartado 4](DEPENDENCIAS.html#4-cuda-no-activo-en-linux-por-defecto).
- COMPROBADO: la sintaxis pasa `bash -n`. NO se ha ejecutado entero (regla de la
  tarea: nada de `cargo build` en este portátil de 14 GiB).

### scripts/run-linux.sh

- Envuelve el binario `target/release/silb` con `WINIT_UNIX_BACKEND=wayland`
  exportado y `exec`.
- Se para con un mensaje claro si no hay binario ("Ejecuta antes
  build-linux.sh").

### scripts/linux-check.sh

- Comprueba todo de una pasada, pensado para lanzarlo por SSH en el portátil:
  `ssh omarchy 'bash ~/silb/scripts/linux-check.sh'`.
- Pasos: `cargo check` → `cargo check --tests` → `cargo test` →
  `cargo build --release` → medidas (tamaño del binario + `ldd`).
- Escribe `docs/VERIFICACION-LINUX-<fecha>.txt` y sale con el número de fallos.
  `SKIP_BUILD=1` se salta la compilación (para iterar solo con los tests).
- El `cargo test` es el dato que faltaba: en WSL con rustc 1.94 el compilador
  petaba (ICE); con el pin a 1.91 (ver [apartado Toolchain](SCRIPTS.html#toolchain-rust-toolchaintoml-191)) el portátil ya no depende de
  su stable.


### scripts/build-linux-docker-vulkan.sh

- Para qué: compilar el AppImage de Linux **con** el backend Vulkan de ggml
  (GPU AMD/Intel) dentro de Docker, en la máquina de trabajo. El AppImage de la
  0.9.1 salió de CPU porque `build-linux-docker.sh` compila sin
  `--features vulkan`.
- Usa la imagen de `packaging/docker/linux-vulkan.Dockerfile`: Ubuntu 22.04,
  Rust 1.91, glslc y cabeceras Vulkan 1.4.363 del SDK de LunarG, y CMake 3.31.
  Hacen falta las dos cosas: Ubuntu trae cabeceras 1.3.204 y este ggml pide la
  1.4 (`VK_KHR_cooperative_matrix`, `VkLayerSettingEXT`), y su CMake 3.22 no
  conoce el componente `glslc` que exige `find_package(Vulkan)`.
- Sale en `packaging/Output/` con el mismo nombre que el exe Vulkan de Windows:
  `silb-vulkan-0.9.1-x86_64.AppImage` (18,1 MB) y
  `silb-vulkan-0.9.1-linux-x86_64.tar.gz` (21,6 MB). El binario de dentro lleva
  el backend (26 referencias a `ggml_vulkan`) y pide glibc 2.35 como máximo.
- MEDIDO (13/12/2026, Windows + Docker): ~9 min con la imagen ya construida
  (baja crates y compila whisper.cpp con sus shaders); la primera vez, ~20 min
  por la descarga del SDK de Vulkan.
- En Git Bash hay que apagar la traducción de rutas de MSYS; el script ya lo
  hace solo (`cygpath` + `MSYS_NO_PATHCONV`) y pasa a Docker los caminos en
  formato Windows.


## Toolchain: rust-toolchain.toml (1.91)

- El repo lleva `rust-toolchain.toml` con `channel = "1.91"` y los componentes
  `rustfmt` + `clippy`. Rustup lo lee al entrar en el directorio: **no hace
  falta `cargo +1.91`** ni `rustup override`, y la primera vez baja solo la
  1.91 del host (en Windows, `1.91-x86_64-pc-windows-msvc`).
- Por qué existe: **rustc 1.94.0 panickea con un ICE en `check_mod_deathness`**
  al compilar el crate `whispr_open` en Linux (módulo tray); es el stable que
  traía el WSL, así que cualquier clon limpio rompía. Hacia abajo tampoco:
  con 1.88 falla `File::try_lock` (pide >= 1.89). **1.91.1 compila y enlaza**:
  binario de 24 MB que pide **glibc 2.39** (de ahí el build dentro de Ubuntu
  22.04 para el AppImage, ver `scripts/build-linux-docker.sh`, que ya usa 1.91).
- El pin es del compilador, no del proyecto: **Cargo.toml y el código no se
  tocan** para esquivar el ICE.
- Reproducirlo (sin el fichero, en un clon limpio):

  ```
  rustup default stable            # 1.94.0, sin el fichero en el cwd
  cargo build --release            # -> thread 'rustc' panicked at ... check_mod_deathness
  # con rust-toolchain.toml en el cwd (lo que ya hace el repo):
  cargo build --release            # -> rustc 1.91.x, compila
  ```
- Si algún día hay que compilar con otra versión a propósito, `cargo +stable
  build --release` (el fichero se ignora con `+toolchain`); **no** se edita el
  fichero para un build puntual.
- MEDIDO (WSL, 16 hilos): `cargo build --release` sin `+1.91` en un clon con el
  fichero usa rustc 1.91.1 y termina con `target/release/silb` de 24 MB
  (`ldd` pide glibc 2.39).


## Pendientes declarados

- Ejecutar los dos contra un cargo y un toolchain de Linux de verdad (hace falta
  instalar cargo/cmake, fuera de alcance: la regla de no usar sudo choca con el
  usuario del agente).
- Empaquetado nativo de Linux: **resuelto en la 0.9.1** con AppImage y tar.gz
  (`scripts/build-appimage.sh`), compilando dentro de Ubuntu 22.04 con
  `scripts/build-linux-docker.sh` para que el binario pida glibc 2.35 y no 2.39.
  El build **con Vulkan** va aparte, con `scripts/build-linux-docker-vulkan.sh`;
  el AppImage publicado de la 0.9.1 no lo lleva (ver `PRUEBA-AMD.md`).
  PKGBUILD de AUR y flatpak siguen sin hacer.
