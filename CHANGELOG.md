# Historial de versiones

Formato inspirado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/).
Las fechas son de la sesión de cierre correspondiente (rama `native-iced` salvo
indicación).

## [0.9.3] - 2026-12-23

Versión de las **actualizaciones dentro de la app**: Ajustes → Avanzado →
"Actualizaciones" comprueba si hay una release nueva, baja el instalador y lo
verifica por SHA-256 antes de lanzarlo. Sin cambios en el formato de
`config.json`.

### Añadido

- **Actualizaciones dentro de la app** (Ajustes → Avanzado → "Actualizaciones"):
  botón "Buscar actualizaciones" (lee la lista de releases de GitHub; no usa
  `/releases/latest` porque ignora las pre-releases), compara versiones semver,
  enseña las notas de la release, y "Descargar e instalar" baja
  `silb-<v>-setup.exe` y su `.sha256` a `%LOCALAPPDATA%\whispr-open\updates\`,
  comprueba el SHA-256 y lanza el instalador en silencio (`/VERYSILENT
  /SUPPRESSMSGBOXES /NORESTART`). La app se cierra antes de instalar y se vuelve
  a abrir a mano; con un dictado en marcha no se lanza. En Linux solo hay enlace
  a la página de Releases.
- **`docs/ACTUALIZACIONES.md`**: diseño y contrato (fuente, reglas, API de
  `src/update.rs`, límites).

### Cambiado

- `src/update.rs` (`REPO`, `ReleaseInfo`, `comparar_versiones`, `elegir_release`,
  `buscar_actualizacion`, `descargar_instalador`, `lanzar_instalador`...) con la
  dependencia `sha2` para verificar el hash.
- `docs/PRIVACIDAD.md` y `docs/GUIA-USUARIO.md` cuentan la única petición de red
  nueva (lista de releases y descarga del instalador, solo al pulsar).

### Corregido (QA de la ola)

- Se descartan las releases cuyas URLs de assets no sean `https://` (el `.sha256`
  del mismo origen no protegería en claro).
- El instalador descargado va a `%LOCALAPPDATA%` (no a Roaming).
- La interfaz vacía todo el canal de avisos de progreso en cada vuelta (antes
  atendía uno por tick y retrasaba hasta ~10 s el resto del `Poll`).

## [0.9.2] - 2026-12-23 (prerelease)

Versión de correcciones sobre la 0.9.1. El formato de `config.json` no cambia
(salvo que la IA viene apagada por defecto si no había nada guardado). Deja de
publicarse el instalador offline, adelanto del camino único de la 1.0.

### Añadido

- **Aviso de backend CPU** (`src/ui/shell.rs`, `src/ui/settings.rs`). Con el
  binario de CPU (equipo sin GPU o `/FORCECPU`) la ventana principal avisa de
  que el dictado puede no seguir el tiempo real, sin bloquear nada, y Ajustes →
  Avanzado tiene la fila "Backend de transcripción" (cpu / cuda / vulkan). Con
  CUDA o Vulkan el aviso no aparece. Test que cubre las tres ramas.
- **`docs/PRIVACIDAD.md`**: qué hace cada modo de IA, que nada sale del equipo
  salvo que se elija proveedor en la nube, y que no hay telemetría, cuentas ni
  actualizaciones automáticas.
- **`docs/NOTETAKER.md`**: diseño del notetaker de reuniones (etapa 6 del
  ROADMAP): qué se guarda, cómo se trocea una reunión larga y comparativa de
  separar hablantes en local. Solo documento, ni una línea de código.
- **`docs/FIRMA.md`**: decisión sobre firmar los binarios (Azure Artifact
  Signing o un IV de SSL.com) con el orden de firma para cuando se compre. No
  se ha comprado nada ni se ha firmado ningún binario.
- **`docs/PLAN-1.0.md`**: fecha objetivo y criterio de aceptación por cada
  ticket abierto hasta la 1.0.
- **`scripts/publish-doc.sh`**: copia el árbol al clon público y sanea la
  documentación (marcas de sección, ids internos, tipografía) antes de
  publicar; no borra el workflow de CI ni publica `tickets/`.

### Cambiado

- **La IA viene apagada por defecto**: `Config::default.ai_mode` es `Off`.
  Un `config.json` ya guardado se respeta (sin `ai_mode`, se deriva de
  `ai_correction_enabled` como antes). Test nuevo que falla si el default
  vuelve a `Correccion`.
- **Fuera el instalador offline** (`silb-<v>-offline-setup.exe`) de la release:
  `packaging/build-installers.sh` produce los cinco artefactos (pack CUDA,
  binarios sueltos de CPU y Vulkan, instalador normal y online total) y el
  offline no se sube. El modo `/DMyOffline` sigue en `packaging/silb.iss` para
  quien se lo compile a mano. README y `docs/EMPAQUETADO.md` lo pasan a
  histórico.
- Toolchain fijado en 1.91 (`rust-toolchain.toml`): 1.94 provoca un ICE en
  Linux y 1.88 no tiene `File::try_lock`.

### Corregido

- **Un ICD de Vulkan roto ya no tumba la app** (`src/vulkan_icd.rs`): al
  arrancar se sondea cada manifiesto en un proceso hijo y los que no dan
  dispositivo se le quitan al cargador con `VK_LOADER_DRIVERS_DISABLE`; sin
  ninguno utilizable, whisper va en CPU. Si el usuario fijó `VK_ICD_FILENAMES`
  o `VK_DRIVER_FILES`, manda su ajuste.
- **Hotkey de Hyprland**: `docs/PORT-LINUX/HOTKEY-HYPR.md` cambia el camino que
  no podía funcionar (`echo toggle > socket`) por un guion con `python3` y
  `connect`.
- **Mensaje de fallo del instalador online** (`packaging/silb.iss`): ya no
  remite al instalador offline retirado; manda al instalador normal o a los
  binarios sueltos con su `.sha256`. Nota en `docs/GUIA-USUARIO.md`.
- **El test de instancia única** ya puede pasar sin la app cerrada.

### Notas

- Prerelease de prueba: los binarios no van firmados (ver `docs/FIRMA.md`).
- Linux: el AppImage de esta versión es el de CPU; el AppImage Vulkan está
  compilado pero aún sin probar en una Radeon y no se publica.

## [0.9.1] - 2026-12-13

Versión de prueba del camino "todo se descarga": un instalador de 9,73 MiB que
**no lleva ningún binario de la app dentro**. El instalador normal y el offline
siguen existiendo y funcionando igual; esto es un cuarto artefacto para probar
el modelo de la 1.0 sin quitarle la red de seguridad a nadie.

### Añadido

- **Instalador online total** (`silb-<v>-online-setup.exe`, 9,73 MiB). Al
  instalar detecta la GPU con la misma lógica de siempre y baja de los assets
  del release el binario que toque, comprobando su SHA-256 antes de usarlo:

  | Equipo | Descarga | Queda instalado |
  |---|---|---|
  | GPU NVIDIA | pack CUDA (30 MB) + runtime fijo (421 MB la primera vez) | `silb.exe` CUDA + 3 DLL |
  | GPU AMD o Intel | `silb-vulkan-<v>.exe` (79,9 MB) | `silb.exe` Vulkan |
  | sin GPU / `/FORCECPU` | `silb-cpu-<v>.exe` (23,7 MB) | `silb.exe` CPU |

  Aquí la descarga **no es opcional**: sin binario no hay app, así que un 404,
  un hash que no cuadra o una cancelación paran la instalación con un aviso que
  manda al instalador sin conexión. El normal sigue siendo el que no aborta
  nunca y se queda en CPU.
- Los binarios sueltos (`silb-cpu-<v>.exe`, `silb-vulkan-<v>.exe`) viajan como
  assets del release y los genera `bash packaging/build-installers.sh`, que ahora
  produce cinco ficheros más el online.
- Parámetros de prueba del modo nuevo, para poder probarlo contra un servidor
  local sin publicar nada: `/CPUURL`, `/VULKANURL`, `/PACKURL`, `/RUNTIMEURL` y
  sus `...SHA256`; `/FORCECPU`, `/FORCECUDA`, `/FORCEVULKAN` y
  `WHISPR_GPU_OVERRIDE` valen igual que en el instalador normal.

### Notas

- **El instalador offline no desaparece.** Se sigue compilando con `/DMyOffline`
  y es el que se lleva a un equipo sin red. Retirarlo es una decisión de la 1.0,
  no de esta versión.
- Probado con los tres caminos (CPU, Vulkan y CUDA con runtime) instalando en
  silencio contra un servidor local y comprobando `backend.txt`.

## [0.9.0] - 2026-11-08

La 0.9 abre la app a la **GPU de AMD e Intel**: hasta ahora el instalador solo
sabía de NVIDIA y quien tenía una Radeon acababa en CPU. Sin cambios en el
formato del `config.json`.

### Añadido

- **Backend Vulkan de whisper.cpp** (`cargo build --release --features vulkan`).
  Un mismo `silb.exe` acelera con cualquier GPU que hable Vulkan (AMD, Intel y
  también NVIDIA); es autónomo -solo necesita la `vulkan-1.dll` que instala el
  driver- y no exige toolkit de ningún fabricante. Comprobado en una RTX 4070:
  RTF 0,077 en caliente, y caída limpia a CPU si el ICD de Vulkan falla.
- **El instalador detecta AMD/Intel y pone el binario Vulkan**
  (`packaging/silb.iss`). Tres caminos, un solo `silb.exe` instalado:

  | Equipo | Binario | Descarga |
  |---|---|---|
  | GPU NVIDIA | `silb-cuda.exe` + runtime CUDA 12 | 50 MB + 415 MB de runtime la primera vez |
  | GPU AMD o Intel | `silb-vulkan.exe` | ninguna |
  | sin GPU / renuncia | `silb-cpu.exe` | ninguna |

  El exe Vulkan viaja **dentro** del instalador, así que el normal sube de ~15 MB
  a ~21 MB (20,73 MiB medidos): es el precio de que AMD funcione sin red y sin
  elegir nada. La oferta del CUDA sigue siendo solo para NVIDIA y su texto
  aclara que AMD e Intel no descargan nada. `backend.txt` escribe
  `backend=vulkan` + `gpu=<nombre>` cuando toca.
- **El runtime CUDA ya no viaja en cada release.** Las tres DLL (772 MB, ~421 MB
  comprimidas) no cambian entre versiones: van en un asset fijo aparte
  (`silb-cuda-runtime-12.exe`, release `cuda-runtime-12`) que el instalador
  descarga **una sola vez**. El pack de cada versión queda en el `silb-cuda.exe`
  (30 MB en vez de 465), así que una actualización se baja 30 MB y no 465. La
  0.9.0 sigue llevando su instalador **offline** completo (la última que lo
  tendrá: a partir de la 1.0 todo se descarga al instalar).
- **Ganchos de prueba del instalador**: `/FORCEVULKAN` (fuerza el camino Vulkan)
  y `WHISPR_GPU_OVERRIDE` (variable de entorno que sustituye el nombre de GPU
  detectado por WMI: permite probar la rama AMD en un equipo sin AMD).

## [0.8.1] - 2026-11-04

Arregla dos fallos de la descarga de la 0.8.0. No cambia el formato del
`config.json`.

### Corregido

- **La app se presentaba como 0.7.2.** Los instaladores de la 0.8.0 se
  empaquetaron con un `silb.exe` compilado antes del cambio de versión, así que
  dentro del instalador viajaba un binario que decía 0.7.2. Recompilado: la
  versión que enseña la app es la que declara `Cargo.toml`.
- **"No se encuentra el punto de entrada del procedimiento
  `__kmpc_dispatch_deinit` en `ggml-base.dll`" al encender la corrección con
  IA.** El servidor embarcado heredaba el `PATH` del usuario y el cargador de
  backends de ggml recogía el primer `ggml-*.dll` que encontraba -el llama.cpp
  de winget, el de Ollama o cualquier otra instalación-, mezclando dos builds.
  Ahora el proceso hijo sólo ve sus propias carpetas: `vendor/llama` y, si
  existe, `vendor/llama/cuda`.

## [0.8.0] - 2026-11-04

Primera versión **publicada** con el instalador que se adapta al equipo. Agrupa
lo que quedó sin publicar de la 0.7.1 y la 0.7.2 (modo Reescritura, instrucción
propia para la IA, paleta arreglada) y cambia cómo se reparte: **dos descargas
para el usuario, una sola app**. Sin cambios en el formato del `config.json`.

### Añadido

- **Instalador único que detecta la GPU** (`packaging/silb.iss`). Se
  publican dos ficheros y los dos instalan lo mismo:
  - `silb-0.8.0-setup.exe` (**14,71 MiB**): el normal. Si el equipo tiene GPU
    NVIDIA se baja el pack de CUDA del release (**442,71 MiB**, verificado con
    SHA-256) y lo aplica; si no hay GPU, no hay red, el hash no cuadra o el
    usuario dice que no, instala en CPU, escribe `backend.txt` con
    `backend=cpu` y avisa "Sin aceleración por GPU: se puede añadir después.".
    Nunca aborta la instalación.
  - `silb-0.8.0-offline-setup.exe` (**444,54 MiB**): las dos versiones dentro
    (CPU y CUDA con su runtime). Para equipos sin red; decide al instalar.
  - `silb-cuda-pack-0.8.0.exe` (**442,71 MiB**) + `.sha256`: **no se elige**,
    es el asset que baja el instalador normal.
- **Detección de GPU real** (`UseCuda`): `nvidia-smi` (con `{sysnative}`) y, si
  no está, WMI `Win32_VideoController`. No exige VRAM ni el runtime CUDA
  instalado; `/FORCECPU` y `/FORCECUDA` fuerzan los dos caminos para probar.
- **El runtime de CUDA 12 viaja con el binario CUDA**: `build-cuda-runtime.sh`
  copia las tres DLL que de verdad enlazan (`cudart64_12`, `cublas64_12` y
  `cublasLt64_12`, que la segunda importa estáticamente). Sin ellas el binario
  CUDA no arrancaba en un equipo sin kit CUDA.
- **Selector de color con muestras**: una fila de muestras clicables en cada
  campo de la paleta (fondo, acento, textos...) aplica y guarda el color al
  instante. El campo hexadecimal se queda como opción avanzada.

### Corregido

- **La paleta de colores no se aplicaba.** Iced evalúa los estilos de los
  widgets **al dibujar**, después de que `view` devuelva; el override de la
  paleta se soltaba al salir de la vista, así que al pintar se volvían los
  colores de serie y cambiar un hex no se notaba en nada (tarjetas, botones,
  campos) salvo en los textos que la vista calcula por su cuenta. Ahora
  `WhisprApp::view` deja la paleta puesta y el `Theme` de la ventana principal
  sale de la paleta resuelta.
- **El desinstalador deja limpio `{app}`** cuando se instaló el pack: las tres
  DLL del runtime se borran con `[UninstallDelete]` (antes quedaban 772 MB en
  disco tras desinstalar).

### Cambiado

- Fuera el segundo instalador que el usuario tenía que elegir (el "de CUDA") y
  el define que lo generaba: el usuario ya no tiene que saber si su equipo "es
  CPU o CUDA".

## [0.7.2] - 2026-10-29

La instrucción que se le manda a la IA deja de estar cerrada en el código: en
Ajustes → Corrección IA se puede escribir la que quieras. Sin cambios en el
formato de la config (un `config.json` antiguo se lee igual).

### Añadido

- **Instrucción propia para la IA** (Ajustes → Corrección IA): un editor de
  varias líneas, debajo del bloque del modelo. Lo que escribas sustituye a la
  instrucción de serie del modo elegido (`Corrección` o `Reescritura`); si el
  campo está vacío, se usa la de serie. Es un solo campo para los dos modos:
  cambiarlo cambia el del modo que tengas puesto.
- **"Poner la de serie"**: rellena el editor con la instrucción de serie del
  modo activo, para editarla desde ahí en vez de copiarla a mano. **"Vaciar"**
  lo deja vacío, que es volver a la de serie.
- El texto se guarda en el `config.json` como `ai_custom_prompt`; vacío no se
  escribe, así que el fichero queda igual que antes.

### Límite (importante)

- **La instrucción propia no desactiva las comprobaciones del dictado.** El
  guard numérico (aplicar "83 digo 84" antes de llamar al modelo), el de
  meta-lengua y el anti-truncación (si la respuesta se queda por debajo del
  50 % de las palabras en Reescritura, se descarta) siguen igual: son la red de
  seguridad del texto que dictas. Solo cambia el texto que se manda al modelo.

## [0.7.1] - 2026-10-29

Versión del **modo Reescritura**: la IA deja de limitarse a arreglar los "digo X"
y pasa a devolver el turno entero bien escrito, si se le pide. Sin cambios en el
formato de la config: un `config.json` antiguo se lee tal cual (ver "Cambiado").

### Añadido

- **Modo "Reescritura"** (`AiMode::Reescritura`). La IA recibe el turno completo
  y devuelve ese mismo texto limpio y puntuado: sin muletillas, sin
  repeticiones y sin las auto-correcciones que dijiste en voz alta ("me duele la
  cabeza y bueno el otro día allá por el 84... digo una experiencia asombrosa" →
  una sola frase bien escrita, con el 84 y sin "digo"). Antes la IA solo actuaba
  cuando veía una corrección; ahora, en este modo, actúa en cada turno.
- **Tres modos en Ajustes → Corrección IA**: `Desactivada` / `Corrección` /
  `Reescritura` (`AiMode::ALL`). Cada uno con su explicación de una línea. Con
  el modo `Corrección` todo funciona como en la 0.7.0.
- **Qwen3-4B-Instruct-2507 en la lista de modelos descargables** (~2,4 GB,
  `Qwen3-4B-Instruct-2507-Q4_K_M.gguf`), marcado como **el mejor para
  reescribir**. Los tres pequeños siguen ahí igual. Si eliges Reescritura con
  uno de los pequeños, Ajustes lo avisa: devuelven el texto sin tocar o una
  lista de reglas.
- **Aviso al reescribir**: el panel de la corrección dice "Reescrito IA: "antes"
  → "después"" en vez de presentarlo como una auto-corrección, y la fila de
  estado nombra el modo (`Reescritura IA`).

### Cambiado

- **El guard de números se aplica ANTES del modelo** (`precondition_numeric`).
  Era el fallo de fondo: si el turno llegaba con "83 digo 84", el modelo escribía
  "83 o el 84" (se inventa la disyuntiva) y se perdía una corrección que el
  código sabía hacer bien. Ahora el guard determinista deja el turno en "84" y
  al modelo solo le llega el texto ya arreglado: sale limpio, sin "digo" y algo
  más rápido (0,43 s → 0,37 s).
- **Listón de recorte por modo** (`min_words_ratio`): la protección contra
  resúmenes exige el 60 % de las palabras en `Corrección` y baja al **50 %** en
  `Reescritura`, porque quitar muletillas recorta de verdad. Por debajo sigue
  oliendo a resumen y se tira.
- **`config.json` compatible**: el campo nuevo `ai_mode` se deriva del antiguo
  `ai_correction_enabled` (`true` → `Correccion`, `false` → `Off`), y
  `ai_correction_enabled` pasa a significar "modo distinto de Off". Quien
  venga de la 0.7.0 no nota nada.

### Corregido

- **Se tiraba la corrección numérica buena** cuando la respuesta del modelo
  traía meta-lengua. Ahora el texto que se escribe es el mejor de los dos (el
  dictado pasado por el guard o la respuesta limpia del modelo) y los fallbacks
  vuelven a ese texto, no al bruto: un "83 digo 84" ya no se queda con las dos
  cifras ni con la marca.

### Verificado

- `cargo test`: **352 correctos, 0 fallos, 1 ignorado** (eran 345 en la 0.7.0).
  `cargo check` sin errores, con los dos avisos conocidos de `src/hotkey.rs`.
- Prueba real contra `llama-server` con Qwen3-4B-Instruct-2507 (RTX 4070): la
  frase del ejemplo sale sin "digo", con el "84" y en **0,37-0,53 s por turno**.
  Con el guard delante, "83 digo 84" → "allá por el 84" en 166 ms; sin el guard,
  el 4B escribe "83 o el 84" y el fallo se reproduce.
- Límites conocidos: en Reescritura el modelo **no debe resumir** (el prompt lo
  prohíbe y el listón del 50 % lo vigila) y **puede inventar disyuntivas** con
  los números que no vienen del guard (dichos con palabras: "tres mil", "cuarenta
  y ocho"), porque la protección numérica solo entiende dígitos y la lista corta.

## [0.7.0] - 2026-10-29

Versión de **comodidad**: el modelo que corrige ya no se busca a mano. Se elige
en un desplegable dentro de Ajustes y la app lo baja de Hugging Face sola. Sin
cambios en el formato de datos ni en la config: quien venga de la 0.6.0 conserva
todo lo suyo.

### Añadido

- **El modelo de IA se elige en un desplegable.** El campo de texto "Modelo IA
  local" pasa a ser una lista con tres modelos pequeños probados: Qwen2.5-0.5B
  (~491 MB, el recomendado), Llama 3.2 1B (~808 MB) y Qwen2.5-1.5B (~1,1 GB,
  el más fiel). Al lado está **"Otro (repo o URL de Hugging Face)..."**, que abre
  un campo para pegar `owner/repo` o la dirección de un `.gguf`.
- **Botón "Descargar".** Si el modelo elegido no está en el disco, el bloque
  enseña el botón con lo que ocupa y lo baja a
  `%APPDATA%\whispr-open\models-llm\` con progreso ("Descargando... 123 MB de
  491 MB (25 %)"); si el servidor no dice el tamaño, lo dice tal cual en vez de
  inventarse un total. Al terminar avisa ("Listo: ... ya está en models-llm.") y
  vuelve a arrancar el servidor de IA por el camino de siempre. Si el fichero
  ya estaba, no ofrece descargarlo.
- `src/llm.rs`: entender una referencia de Hugging Face (`parse_hf_ref`), mirar
  los ficheros del repo y quedarse con el **GGUF** (`pick_gguf`: prefiere
  `q4_k_m` y descarta lo que no es GGUF) y bajar el fichero comprobando su marca
  GGUF (`ensure_llm_model`). Cuatro pruebas nuevas cubren esas piezas.

### Cambiado

- **Escribir a mano es la excepción.** El campo libre solo aparece detrás de
  "Otro"; el camino normal es elegir de la lista.
- **La descarga no toca el dictado.** El progreso y los fallos viven en el
  bloque de Ajustes: una red caída deja un aviso ahí y el dictado sigue igual.
- **Limpieza del repo**: fuera el cuaderno de trabajo y los informes sueltos que
  no eran documentación del producto, y enlaces arreglados (`AGENTS.md` al día).

### Corregido

- **GGUF dentro de una subcarpeta del repo.** Se apuntaba la ruta del fichero
  dentro del repo, y la app busca por nombre de fichero: el modelo recién
  bajado no se habría encontrado. Ahora se guarda el nombre real del fichero que
  queda en `models-llm/`.

### Verificado

- `cargo test`: 345 correctos, 0 fallos, 1 ignorado (eran 341 antes de esta
  versión). `cargo check` sin errores, con los dos avisos conocidos de
  `src/hotkey.rs`.
- Llamada real a Hugging Face: `Qwen/Qwen2.5-0.5B-Instruct-GGUF` resuelve a
  `…/resolve/main/qwen2.5-0.5b-instruct-q4_k_m.gguf`, y con ese mismo código se
  bajó un GGUF de prueba (progreso, redirección del servidor y marca GGUF
  comprobada).
- Límites conocidos, dichos claros en la interfaz: **no se reanudan descargas a
  medias** (cada intento empieza de cero) y **solo se aceptan GGUF públicos**;
  si el repo no trae ninguno, se avisa y no se baja nada.

## [0.6.0] - 2026-10-29

Versión de **peso y port**: el instalador pasa de 549 MB a 15 MB y el port a
Linux se puede probar de verdad. Sin cambios en el formato de datos ni en la
config: actualizar por encima de una 0.5.0 no pide reconfigurar nada.

### Cambiado

- **El instalador ya no pesa medio giga.** El base es **CPU-only** y pesa
  ~15,4 MB: lleva el exe de CPU y deja fuera `vendor\llama\cuda\` (656 MB de
  DLLs de NVIDIA). La GPU se sirve en un **pack CUDA aparte** (~522 MB) que se
  instala encima del base y añade `silb-cuda.exe`.
- **El pack CUDA comprueba el runtime antes de copiar.** `silb-cuda.exe` importa
  `cudart64_12.dll` y `cublas64_12.dll`: si el equipo no los tiene, el
  instalador del pack se para, no toca nada y remite al instalador CPU. Antes
  se podía dejar instalado un exe que Windows no llegaba a arrancar.
- **Actualizar del pack al base conserva `cuda\`** (el servidor LLM sigue
  usando la GPU aunque el dictado pase a CPU); el desinstalador sí borra esos
  ficheros, así que no queda basura permanente.

### Añadido

- `scripts/linux-check.sh`: comprobación completa en Linux (`cargo check`,
  tests, build release, tamaño y dependencias del binario) que deja informe en
  `docs/VERIFICACION-LINUX-<fecha>.txt`. Si no hay binario, ahora cuenta como
  fallo en vez de cerrar en verde.
- Guía de prueba del port en `docs/PORT-LINUX/`: qué hay que comprobar en cada
  apartado y qué se considera correcto.

### Corregido

- **Selector de micrófono en Linux**: el host de audio lista todo el zoo de
  plugins de ALSA (`null`, `lavrate`, `speexrate`, `jack`, `oss`, `upmix`,
  `vdownmix`, `usbstream`...) como si fueran micrófonos. Ahora solo aparecen la
  entrada por defecto (`default`, `pipewire`, `pulse`) y los PCM de tarjeta
  (`hw:`, `plughw:`, `sysdefault:`, `front:`).
- **El log dice qué micrófono se abre** (`dispositivo de entrada: «…»`): antes
  no había forma de saber si dictabas con el micro interno o con el USB.
- **Los scripts de Linux apuntaban a un binario inexistente**
  (`target/release/whispr-open`); el binario real es `silb`.
- **Rutas de modelos de llama.cpp en Linux**: ya no se listan `C:/` y `D:/`
  como si fueran carpetas locales.
- **Burbuja de dictado en Wayland**: se queda en el workspace donde arranca. No
  se puede fijar desde la app; queda documentada la regla del compositor
  (Hyprland: `float` + `pin`) en `docs/PORT-LINUX/CODIGO-UI.md`.

### Verificado

- `cargo test`: 341 correctos en Windows, 0 fallos (1 ignorado); suite completa
  también en verde en Linux (Ryzen 5 PRO 5650U, Arch).
- Rendimiento con el modelo `small` y `beam=5`: en CPU (6 hilos) 0,21-0,63 de
  tiempo real según la duración del audio; en GPU (RTX 4070) 0,06-0,21, es
  decir **3-4× más rápido**.

## [0.5.0] - 2026-10-26

Primera versión que **compila y arranca en Linux** además de Windows. Sin
cambios de formato de datos: la config y los modelos siguen en
`%APPDATA%\whispr-open` (Windows) / `~/.local/share/whispr-open` (Linux).

### Añadido

- **Port a Linux integrado** (venía de las ramas `feature/port-linux-*` del
  3-4 de octubre, nunca mergeadas). Lo que se comporta distinto por plataforma:
  - **Atajo global**: en Windows sigue `global-hotkey`; en Wayland/Hyprland se
    usa el socket de `hyprctl` (`docs/PORT-LINUX/HOTKEY-HYPR.md`).
  - **Inyección en la app activa**: Windows con `enigo` + portapapeles; en
    Linux con `wl-copy`/`wtype`/`ydotool` según `inject_backend`.
  - **Instancia única**: mutex con nombre en Windows, `flock` en
    `$XDG_RUNTIME_DIR/whispr-open/instance.lock` en Linux.
  - **Server LLM local**: `llama-server.exe` en Windows, `llama-server` en
    Linux; en ambos casos el proceso se termina al salir (SIGTERM + SIGKILL de
    rescate en Linux, `TerminateProcess` verificado por imagen en Windows).
  - **Bandeja**: el tray es de Windows; en Linux la app funciona sin bandeja
    (ventana + atajo + Salir en la UI) porque Hyprland no trae host
    StatusNotifier.
  - **Burbuja flotante**: sin `WS_EX_NOACTIVATE` en Linux; el resto del
    comportamiento es el mismo.

### Notas

- En Linux no hay instalador: se compila con `scripts/build-linux.sh` y se
  lanza con `scripts/run-linux.sh`.
- El runtime de Linux está verificado a nivel de compilación (`cargo check` y
  `cargo test` en Ubuntu), **no** todavía en una sesión Wayland real: la
  primera prueba de micrófono + inyección en Hyprland queda pendiente.

## [0.4.0] - 2026-10-19

`%APPDATA%\whispr-open`.

### Añadido

- **Rediseño de UI desde Figma** (fase 1: tokens y frame Dictado; fase 2:
  frame Ajustes) y retícula única en las cinco pestañas.
- **GIF animado en la burbuja flotante** (codec gif, sin arrastrar
  rav1e/avif al binario).
- **Catálogo local de modelos LLM** y rename de proveedor en Ajustes.
- **Server LLM integrado en el paquete** (`vendor/llama`): la app lo lanza y
  lo cierra sola, sin rutas manuales.
- **Secciones en la ventana principal**, pestañas compartidas y avisos.
- **Build CUDA opcional**: `cargo build --release --features cuda`. Por
  defecto compila en CPU (MSVC + CMake), sin toolkit CUDA ni GPU.

### Cambiado

- `Cargo.lock` trackeado: builds reproducibles.
- Conteo de tests corregido con medición real sobre el tip: **336 passed,
  0 failed, 3 ignored**.
- Documentación sin rutas ni informes internos de sesión.

### Corregido

- El guard numérico caza el numeral viejo en frases naturales, y la
  reconstrucción es el texto que se inyecta.
- Los assets de personalización se copian al directorio de datos.
- El log rota por tamaño y deja de registrar el ruido del arrastre.
- Fallback al micrófono por defecto si el configurado desaparece.
- Se conserva el modelo local cuando falla su carga (bucle DNS).
- Eliminado el `expect` frágil de la imagen de fondo.

### Notas de empaquetado

- El instalador incluye el server LLM (`vendor/llama`, ~44 MB en CPU; el pack
  CUDA opcional añade ~656 MB). Los binarios no viajan en el repo: se copian
  con `packaging/vendor-llama.sh`.

## [0.3.0] - 2026-09-11

Primera release pensada para gente de fuera: instalador, icono de producto y
personalización completa dentro del binario.

### Añadido

- **Instalador Inno Setup** (`packaging/whispr-open.iss`): instala en
  `%LOCALAPPDATA%\Programs\WhisprOpen` **sin administrador**, con acceso
  directo (menú Inicio + escritorio opcional), entrada correcta en "Agregar o
  quitar programas" y desinstalador que pregunta si borrar config y modelos.
  Salida: `whispr-open-0.3.0-setup.exe` (~23 MiB con LZMA2/ultra64).
- **Icono multirresolución** (16/24/32/48/64/128/256, `#7C6CFF`) generado por
  código (`assets/build_icon.py`, invocado desde `build.rs`) e incrustado en
  el `.exe` y en los accesos directos.
- **Personalización completa** (Ajustes): imagen de fondo propia, sprite o
  animación por frames en la burbuja, paleta editable con presets y por campo,
  y Ajustes reorganizados por secciones con pestañas.
- **Variante portable**: el propio `target\release\whispr-open.exe`
  autocontenido, sin instalación.

### Cambiado

- Versión 0.2.0 → 0.3.0 (cierre de las fases R6+R7 del roadmap).
- La documentación de cierre queda en `INFORME-CIERRE.md` y
  `docs/EMPAQUETADO.md` (medidas reales de tamaño y RAM).

## [0.2.0] - 2026-09-11

Reescritura a **escritorio nativo** (Rust + Iced + whisper.cpp). Adiós web.

### Añadido

- Corrección IA completa: server LLM nativo autogestionado (la app lo lanza y
  lo cierra), guard anti-truncación, proveedores **Local** (llama.cpp) /
  **Custom** (endpoint OpenAI-compatible) / **Cloud** (OpenAI), API key en el
  Credential Manager de Windows, chip de estado y opciones explicadas.
- Nota editable antes de inyección, con confirmación de copiado y borrado
  deshace-able.
- Robustez a prueba de fallos: descarga de modelos con reintentos y reanudación,
  micrófono que muere a mitad de grabación, inyección sin ventana con foco
  (queda en portapapeles, nunca se pierde), guard de instancia única.
- Contraste AA medido (`src/theme.rs`), pie de confianza y descarga con MB y
  tiempo restante.
- Licencia MIT, `docs/ARQUITECTURA.md` para quien llega nuevo, guía de
  usuario ampliada y doc-comments en español en funciones y tipos públicos.

## [0.1.0] - 2026-09-02 (rama `main`)

Prototipo web (React + Tauri v2 + Whisper WASM): 40 tests. Queda archivado en
el repo privado `whispr-open`, fuera de este.

[0.4.0]: https://github.com/JuanFrancisco-Mateo/silb/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/JuanFrancisco-Mateo/silb/releases/tag/v0.3.0
[0.2.0]: https://github.com/JuanFrancisco-Mateo/silb/compare/v0.1.0...v0.3.0
[0.1.0]: https://github.com/JuanFrancisco-Mateo/silb/releases/tag/v0.1.0
