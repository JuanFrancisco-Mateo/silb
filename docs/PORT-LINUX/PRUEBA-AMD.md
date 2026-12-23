# Prueba del AppImage en el portátil AMD (ticket E3)

Estado: probado en la máquina real (Omarchy, Radeon Vega). El AppImage abre y
transcribe, pero **el binario que lleva dentro es de CPU**: el criterio
"backend = vulkan" NO se cumple con el artefacto publicado de la 0.9.1. Abajo
está el registro literal y la prueba aparte de que la GPU sí funciona con una
compilación Vulkan.

Fecha de la prueba: 13/12/2026.

## La máquina

| Dato | Valor |
|---|---|
| Equipo | portátil Omarchy |
| Sistema | Omarchy sobre Arch, kernel 7.2.15-4-omarchy, glibc 2.44 |
| Escritorio | Hyprland sobre Wayland + PipeWire 1.6.9 |
| GPU | AMD ATI Cezanne, Radeon Vega Series / Radeon Vega Mobile (rev d2) |
| Driver Vulkan | `vulkan-radeon` 1:26.2.5-1, `vulkan-icd-loader` 1.4.363.0-1 |
| Micrófono | Razer Seiren Mini (USB), por PipeWire; el micro interno estaba silenciado |
| CPU | 12 hilos, 14 GiB de RAM |

## El artefacto

- Fichero: `silb-0.9.1-x86_64.AppImage`, 10.303.992 B.
- SHA-256 comprobado con `sha256sum -c` en el portátil:
  `683e599b048ce1ff4ddbdd2f5d39f2db14dee20bd1ab5f4d094f7d4103e07d31`. Es el
  mismo que publica el release `v0.9.1` de GitHub (mismo nombre y mismo tamaño
  en los assets), así que lo probado es el artefacto publicado.
- Copiado con `scp` a `~/` y marcado con `chmod +x`.
- **Doble clic:** desde Nautilus (`nautilus --select
  ~/silb-0.9.1-x86_64.AppImage`) se abrió Silb con doble clic, sin
  instalar nada ni abrir una terminal.
- La ventana "Silb - Dictado local" salió a 1256×672 y pintó la pantalla de
  Dictado con versión 0.9.1.

## Resultado de los tres criterios

| Criterio | Resultado |
|---|---|
| 1. Arranca | Sí: ventana e interfaz completas, sin fallo. |
| 2. Transcribe una frase | Sí: el turno de dictado con el Razer Seiren Mini pasó por Whisper y dejó texto procesado (ver registro). |
| 3. Backend = vulkan | **No**: `backend compilado: cpu (use_gpu=false)`. |

El AppImage de la 0.9.1 se empaquetó con un binario compilado **sin** la opción
`vulkan` (el `cargo build --release` de `scripts/build-linux-docker.sh` no la
activa), así que whisper.cpp corre en CPU aunque el equipo tenga Vulkan listo.

## Registro literal

Ruta del registro en el portátil:
`~/.local/share/whispr-open/whispr-open.log`.

Arranque y backend (turno del 13/12/2026 a las 22:23):

```
[2026-12-13 22:23:09.576] [main] Silb 0.9.1 iniciando
[2026-12-13 22:23:09.757] [transcribe] WHISPER : COREML = 0 | OPENVINO = 0 | CPU : SSE3 = 1 | SSSE3 = 1 | AVX = 1 | AVX2 = 1 | F16C = 1 | FMA = 1 | BMI2 = 1 | REPACK = 1 |
[2026-12-13 22:23:09.757] [transcribe] backend compilado: cpu (use_gpu=false; sin dispositivo GPU utilizable se usa CPU)
```

Dictado (el turno que sí llevó voz):

```
[2026-12-13 22:28:26.971] [audio] dispositivo de entrada: «pipewire»
[2026-12-13 22:28:26.971] [audio] config de entrada nativa: 44100 Hz, 2 canales, F32 (host cpal ALSA→PipeWire/ALSA); buffer cpal = Default (el driver/elige)
[2026-12-13 22:28:33.873] [transcribe] ParamsDecision { strategy: "beam_search", beam_size: 6, temperature: 0.0, n_threads: 6, no_timestamps: true, language: "es", initial_prompt: None, vad: false }
[2026-12-13 22:28:35.261] [llm] no se enruta: modo=off in_turn=false classifier=Plain threshold=50 enabled=false llm_ready=false rule_corrected=false llm_busy=false last_turn_empty=true processed="Hola, bienvenidos al servicio de prueba del Juan. Después de la señal, hablé al micrófono y tirése un peo."
```

Es una transcripción real de voz (no silencio): el texto es lo que Whisper base
entendió de la frase dictada. El micrófono que usó PipeWire fue el Razer Seiren
Mini (`pactl get-default-source` →
`alsa_input.usb-Razer_Inc_Razer_Seiren_Mini_...-mono-fallback`).

## Fallos y rarezas observadas

- **Turnos de 30 ms.** Al pulsar dos veces seguidas (botón de la app o burbuja)
  el turno se abre y se cierra antes de hablar, y Whisper recibe 30 ms. La app
  enseña entonces "No se oyó nada...". Es literal en stderr del AppImage:

  ```
  whisper_full_with_state: input is too short - 30 ms < 100 ms. consider padding the input audio with silence
  ```

  No es un fallo del micrófono: con un turno de 3 s controlado desde el socket
  del atajo, la captura y la transcripción funcionan.
- **Atajo.** La interfaz anuncia Ctrl+Shift+D, pero en Hyprland el bind real es
  **SUPER+SHIFT+D** (`~/.config/hypr/bindings.lua` escribe `toggle` en
  `hotkey.sock`). Pulsar Ctrl+Shift+D no hace nada. Ya está contado en
  `docs/PORT-LINUX/HOTKEY-HYPR.md`; aquí se confirma en la máquina real.
- **El socket del atajo no acepta la redirección simple de `bash`.** `echo
  toggle > $XDG_RUNTIME_DIR/whispr-open/hotkey.sock` falla con "No such device
  or address"; conectando con Python (`socket.connect` + `sendall`) sí llega el
  toggle. Conviene revisarlo: el bind de Hyprland usa justo esa redirección de
  shell, así que el atajo puede fallar en esta configuración.
- **Burbuja flotante.** El usuario reporta que la burbuja va "un poco rara" al
  pulsarla y que no se comporta como flotante con el reparto en mosaico. La
  regla de Hyprland (`o.window({ class = "whispr-open-bubble" }, { float = true,
  pin = true })`) sí está puesta y `hyprctl clients` la ve flotante y fijada;
  el problema está en la interacción con la burbuja, no en la regla. Dentro de
  la ventana principal el clic funciona.

## Prueba aparte: la GPU sí hace Vulkan

Para separar "Vulkan roto en la Radeon" de "el AppImage no lleva Vulkan", se
compiló en el propio portátil el mismo código de la 0.9.1
con `--features vulkan` (sin tocar código):

```
cargo build --release --features vulkan     # rustc 1.91, shaderc/glslc y vulkan-headers de Arch
```

La compilación termina en 6m57s y deja un binario de 62.698.328 B que sí lleva
el backend de ggml-vulkan (25 referencias a `ggml_vulkan` en las cadenas del
binario; el AppImage publicado no tiene ninguna).

### El primer intento peta por el ICD de NVIDIA

Lanzado tal cual, el binario Vulkan **aborta con segfault (código 139)** al
cargar el modelo. La pila lo deja claro:

```
Thread 1 "silb":
#0  0x0000000000000000 in ?? ()
#1  0x00007ffff7f06223 in ?? () from /usr/lib/libvulkan.so.1
#2  0x00007ffff7f0a9bc in ?? () from /usr/lib/libvulkan.so.1
#3  0x00007ffff7f15827 in ?? () from /usr/lib/libvulkan.so.1
#4  0x00007ffff7f35621 in vkEnumerateInstanceExtensionProperties () from /usr/lib/libvulkan.so.1
```

La causa no es la Radeon: este portátil tiene restos del driver **NVIDIA**
(`/usr/share/vulkan/icd.d/nvidia_icd.json` → `libGLX_nvidia.so.0`, versión
615.78.08) aunque `lspci` no ve ninguna GPU NVIDIA. El cargador de Vulkan peta
al sondear ese ICD. Forzando el ICD de RADV:

```
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/radeon_icd.json ./silb
```

arranca sin problema. En un equipo AMD sin restos de NVIDIA no debería pasar,
pero apunta un fallo del port: en Windows, si el ICD de Vulkan falla, la app cae
a CPU; aquí el cargador se lleva por delante el proceso antes de poder elegir.

### Resultado en la Radeon Vega

Con el ICD de RADV, el registro y el stderr del binario dicen:

```
[2026-12-13 22:48:24.183] [transcribe] backend compilado: vulkan (use_gpu=true; sin dispositivo GPU utilizable se usa CPU)

ggml_vulkan: Found 1 Vulkan devices:
ggml_vulkan: 0 = AMD Radeon Graphics (RADV RENOIR) (radv) | uma: 1 | fp16: 1 | bf16: 0 | warp size: 64 | shared memory: 65536 | int dot: 0 | matrix cores: none
whisper_model_load:      Vulkan0 total size =   147.37 MB
whisper_backend_init_gpu: using Vulkan0 backend
```

Y una frase dictada con el Razer Seiren Mini:

```
[2026-12-13 22:50:14.627] [transcribe] ParamsDecision { strategy: "beam_search", beam_size: 6, temperature: 0.0, n_threads: 6, no_timestamps: true, language: "es", initial_prompt: None, vad: false }
[2026-12-13 22:50:15.188] [llm] no se enruta: modo=off in_turn=false classifier=Plain threshold=50 enabled=false llm_ready=false rule_corrected=false llm_busy=false last_turn_empty=false processed="prueba de transcripción con vulcan en rade 1b7."
```

O sea: **el camino Vulkan funciona en esta GPU**; lo que falla es que el
AppImage publicado no lo trae compilado.

## El AppImage con Vulkan, compilado fuera del portátil

Para no volver a compilar en el portátil, el AppImage con Vulkan se compila en
la máquina de trabajo (Windows) dentro de Docker:

```
bash scripts/build-linux-docker-vulkan.sh 0.9.1
```

La receta está en `packaging/docker/linux-vulkan.Dockerfile` (Ubuntu 22.04,
Rust 1.91, `glslc` y cabeceras Vulkan 1.4.363 del SDK de LunarG, CMake 3.31).
Con las cabeceras de Ubuntu (1.3.204) la compilación **falla** en
`ggml-vulkan.cpp` porque este ggml usa `VK_KHR_cooperative_matrix`,
`VkLayerSettingEXT` y `vk::DriverId::eMesaDozen`, que son de la 1.4; por eso se
copian las del SDK.

Resultado (13/12/2026):

| Dato | Valor |
|---|---|
| `silb-vulkan-0.9.1-x86_64.AppImage` | 18.123.256 B |
| SHA-256 | `65a5369308a0ddd3f62afec2fd86b37ee7afd2b6d23ba1cf2c8d306beb1af512` |
| `silb-vulkan-0.9.1-linux-x86_64.tar.gz` | 21.619.859 B |
| Backend dentro | 26 referencias a `ggml_vulkan`, enlaza `libvulkan.so.1` |
| glibc máxima | 2.35 (arranca en Ubuntu 22.04 / Debian 12 en adelante) |
| Binario dentro del AppImage | mismo SHA-256 que el compilado (se comprobó) |

El SHA-256 cambia en cada compilación porque el AppImage guarda la fecha del
empaquetado; lo estable es el contenido del binario (las 26 referencias a
`ggml_vulkan` y la glibc 2.35).

El artefacto se queda en `packaging/Output/` con el mismo nombre que el exe
Vulkan de Windows (`silb-vulkan-0.9.1.exe`). **No se ha vuelto a probar en el
portátil**: se dejó limpio a petición del usuario y el mismo código con
`--features vulkan` ya se probó allí (apartado anterior). Queda pendiente
abrir este fichero concreto en la Radeon y decidir si se publica.

## E13 - prueba del AppImage Vulkan en la Radeon (pendiente de la mano del usuario)

Estado a 20/12/2026: **el artefacto está listo y verificado en disco; falta
abrirlo en el portátil**. El portátil se dejó limpio a petición del usuario y
el ticket pide doble clic en su escritorio (no lanzarlo por SSH sin display),
así que esta prueba la hace el usuario.

### El artefacto que se prueba

| Dato | Valor |
|---|---|
| Fichero | `packaging/Output/silb-vulkan-0.9.1-x86_64.AppImage` |
| Tamaño | 18.123.256 B (13/12/2026 23:41) |
| SHA-256 | `65a5369308a0ddd3f62afec2fd86b37ee7afd2b6d23ba1cf2c8d306beb1af512` |
| Comprobado el 20/12/2026 | `sha256sum -c` contra su `.sha256` en el árbol de trabajo: OK |
| Tar.gz de al lado | `silb-vulkan-0.9.1-linux-x86_64.tar.gz`, 21.619.859 B, SHA-256 `e4e56670…c617` |
| Binario dentro (del tar.gz) | 62.349.128 B, 26 apariciones de `ggml_vulkan`, enlaza `libvulkan.so.1` |

### Pasos exactos para la prueba (una vez)

1. Desde el sobremesa, copiar el AppImage y su comprobante al portátil (sin
   instalar nada; se deja en `~/` y se borra al terminar):

   ```
   scp packaging/Output/silb-vulkan-0.9.1-x86_64.AppImage* omarchy:~/
   ```

2. En el portátil, comprobar la suma y marcar ejecutable:

   ```
   cd ~ && sha256sum -c silb-vulkan-0.9.1-x86_64.AppImage.sha256 && chmod +x silb-vulkan-0.9.1-x86_64.AppImage
   ```

3. **Doble clic** en el AppImage desde Nautilus (`nautilus --select
   ~/silb-vulkan-0.9.1-x86_64.AppImage` y doble clic). Si no arranca con un
   segfault inmediato, probar con el ICD de RADV forzado antes de darlo por
   roto (es el `nvidia_icd.json` huérfano del portátil, ver arriba):

   ```
   VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/radeon_icd.json ~/silb-vulkan-0.9.1-x86_64.AppImage
   ```

   Anotar si hizo falta el atajo.

4. En Ajustes de Silb, elegir el modelo **Small** para que el RTF sea
   comparable con el de la prueba de CPU.
5. Dictar una frase conocida de unos 4-5 s (por ejemplo la del registro
   anterior: "prueba de transcripción con vulkan en la Radeon"), apuntando la
   duración real del turno.
6. Leer el registro `~/.local/share/whispr-open/whispr-open.log` y
   copiar tres líneas: `backend compilado: …`, la línea `ParamsDecision {…}` y
   la `[llm] … processed="…"`.
7. RTF = segundos de transcripción ÷ segundos de audio. Los segundos de
   transcripción son la resta de las marcas de tiempo entre la línea
   `ParamsDecision` y la línea `[llm]` (en la prueba de Vulkan con el binario
   suelto del portátil: 22:50:14.627 → 22:50:15.188 = 0,56 s).
8. Pegar aquí las líneas, el RTF y la foto (o captura) de la ventana.
9. Borrar del portátil el AppImage y su `.sha256` al terminar.

### Qué se anota en esta sección al terminar

Un apartado con fecha y las tres líneas del registro, la frase transcrita, el
RTF, si hizo falta `VK_ICD_FILENAMES` y la decisión tomada (ver más abajo).

## Qué significa "soportado"

"Soportado" aquí es una afirmación falsable: **una combinación concreta de
hardware, sistema y backend que se ha arrancado y dictado en la máquina real,
con una fecha**. Todo lo que no esté en la tabla de abajo está **sin probar**,
y no se puede decir "Linux con AMD está soportado" ni "Vulkan está soportado"
a secas.

### Matriz mínima probada

| Hardware | Distro / glibc | Backend de Silb | Artefacto | Fecha | Resultado |
|---|---|---|---|---|---|
| Portátil Omarchy: AMD Cezanne Radeon Vega (RADV RENOIR), PipeWire, Wayland/Hyprland, 14 GiB RAM | Omarchy sobre Arch, kernel 7.2.15-4-omarchy, glibc 2.44 | CPU | `silb-0.9.1-x86_64.AppImage` (publicado) | 13/12/2026 | Arranca con doble clic, transcribe con Razer Seiren Mini; `backend compilado: cpu` |
| La misma máquina | La misma | **Vulkan** | `silb-vulkan-0.9.1-x86_64.AppImage` | 13/12/2026 | Binario suelto del mismo código (`--features vulkan`): `backend compilado: vulkan`, frase dictada correcta. **El AppImage concreto: pendiente (E13)** |

### Qué queda probado y qué no

Probado (una sola máquina, un solo usuario):

- La familia gráfica AMD Vega "Renoir" en Linux con el driver RADV hace
  Vulkan y whisper.cpp lo usa (`Vulkan0 backend`, 147,37 MB de modelo en GPU).
- El AppImage de CPU arranca con doble clic en Hyprland/Wayland y transcribe
  con micrófono USB por PipeWire.
- Lo que enlaza el binario: glibc 2.35, `libvulkan.so.1` y 26 referencias a
  `ggml_vulkan` (comprobado en el árbol de trabajo, no en un portátil).

No probado (no se puede afirmar que funcione):

- **Intel** (iGPU o Arc), **AMD discreta** (RX 6000/7000/9000) y **NVIDIA**
  con el backend Vulkan.
- Otras distros (Debian 12, Ubuntu 22.04, Fedora, Mint) y otras versiones de
  glibc por encima de 2.35.
- Otros escritorios: solo Hyprland sobre Wayland; X11, GNOME y KDE sin probar.
- Sistemas sin Fusermount/FUSE (AppImage) o sin `vulkan-radeon` instalado:
  no se sabe si el binario Vulkan cae a CPU o se cae entero.
- **Un ICD de Vulkan roto mata la app** (segfault en `vkEnumerateInstanceExtensionProperties`
  antes de poder caer a CPU): pasa con un `nvidia_icd.json` sin GPU NVIDIA. El
  AppImage Vulkan heredará este fallo en cualquier equipo con restos de otro
  driver Vulkan; la solución es código aparte, no está en este artefacto.
- Duración y consumo: no se ha medido la temperatura, la VRAM ni el RTF del
  AppImage Vulkan (solo el del binario suelto, 0,56 s de transcripción).
- La función de corrección por IA y el modelo Large: fuera de esta prueba.

### Decisión de publicación (pendiente del usuario)

Dos opciones, y el artefacto ya compilado sirve para las dos:

- **Un solo AppImage con Vulkan** (como el exe de Windows): una descarga, y si
  un equipo no tiene GPU utilizable, cae a CPU (salvo el ICD roto de arriba).
  Es lo que se hizo en Windows.
- **Dos AppImage (CPU y Vulkan)**: el de CPU queda garantizado en cualquier
  máquina sin Vulkan; el de Vulkan es aparte, como `silb-vulkan-0.9.1.exe`.

Mientras no se pruebe en el portátil, el release 0.9.1 se queda como está: un
AppImage de CPU y un exe Vulkan aparte. Publicar el AppImage Vulkan exige
además actualizar `README.md` (tabla de descargas), `CHANGELOG.md` y, si toca,
la landing.

## Qué queda pendiente

1. Probar en el portátil este AppImage concreto (o uno nuevo) y decidir su
   publicación: hoy el release 0.9.1 solo tiene el AppImage de CPU. Pasos
   exactos y matriz de soporte en los apartados de arriba (E13).
2. Decidir si el AppImage debe ser un binario Vulkan único (como el exe de
   Windows) o publicar dos versiones, CPU y Vulkan.
3. Que un ICD de Vulkan roto no mate la app. **Hecho (E14)**: al arrancar,
   `src/vulkan_icd.rs` sondea cada manifiesto `*.json` en un proceso hijo y los
   que no dan ningún dispositivo se le quitan al cargador con
   `VK_LOADER_DRIVERS_DISABLE`; sin ninguno utilizable, whisper va en CPU con
   `use_gpu=false`. Falta probarlo en un binario con `--features vulkan` en el
   portátil (con su `nvidia_icd.json` y sin GPU NVIDIA).
4. El bind de Hyprland y el socket: **comando corregido** en
   `docs/PORT-LINUX/HOTKEY-HYPR.md` (`echo toggle > …` no puede funcionar:
   `open` no abre un socket; ahora va por un guion con `python3` +
   `connect`). Falta probar el bind en el Hyprland del portátil.
5. La parte "online" del título del ticket no se prueba aquí: el instalador
   online es de Windows y este banco de pruebas es Linux. Este informe cubre el
   AppImage, que es lo que pide el entregable.
