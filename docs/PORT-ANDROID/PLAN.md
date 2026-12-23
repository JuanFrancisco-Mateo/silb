# PLAN.md - Silb en Android (fase 1: dictar, burbuja y el mismo diseño)

Estado: **plan**, no hay nada hecho ni medido. Al escribir esto no había móvil
conectado (`adb devices` devolvía la lista vacía), así que **todas las cifras de
rendimiento de este documento son objetivos a cumplir, no medidas**. El móvil en
el que se medirán es el de pruebas de siempre.

Fecha: 13/12/2026 · Rama de trabajo prevista: `feature/port-android`

---

## 0. El punto de partida

**Móvil de pruebas:** POCO X4 Pro 5G (`veux`), Snapdragon 695 (2 núcleos
grandes a 2,2 GHz + 6 pequeños a 1,7 GHz, con Adreno 619), 6/8 GB de RAM,
5 000 mAh, pantalla AMOLED de 6,67" a 120 Hz, **Android 17, sin root**.

**Herramientas:** `adb` en `D:/Android/platform-tools/adb.exe`. Android Studio y
el NDK se instalan aparte; el plan no depende de que estén ya.

**Qué queremos en el móvil:** lo mismo que en el escritorio, en este orden:

1. Transcribir en local con whisper.cpp (sin nube, sin cuenta).
2. Poder dictar **en cualquier app** (WhatsApp, Gmail, Chrome...), no solo dentro
   de la app de Silb.
3. La burbuja flotante de 56 px, siempre encima, que se arrastra.
4. El mismo aspecto: un solo acento violeta `#7C6CFF`, rejilla de 8, tema oscuro.

**Qué NO es este documento:** la corrección con IA (llama.cpp + GGUF) queda para
una fase posterior ([apartado 6](PLAN.html#6-qué-no-entra-en-la-fase-1)). Tampoco es un port de la ventana de escritorio: en el
móvil la app principal es un teclado y una burbuja, no una ventana con barra
lateral.

### Lo que Android hace distinto (y explica casi todo el resto)

| En el escritorio | En Android | Consecuencia |
|---|---|---|
| La app simula Ctrl+V con `enigo` y usa el portapapeles con `arboard`. | Una app normal **no puede pulsar teclas en otra app**. | Escribir en otras apps exige ser el **teclado del sistema** (un `InputMethodService` propio) o usar el servicio de accesibilidad. `inject.rs` no se puede reutilizar. |
| La burbuja es una segunda ventana de Iced con "no activar". | Una ventana normal tapa pero no flota sobre otras apps. | Hace falta un **overlay** (`SYSTEM_ALERT_WINDOW`, permiso que el usuario concede a mano) más un **servicio en primer plano** para que el micrófono siga vivo. |
| El atajo global lo registra Windows (`global-hotkey`). | No existe "atajo global" para apps de usuario. | Los disparadores son el **teclado de Silb**, la **burbuja** y, más adelante, un azulejo de Ajustes rápidos. |
| El micro se abre con cpal y ya está. | El micro es un recurso con permisos, foco de audio y dueño único. | Se pide `RECORD_AUDIO` y se captura con `AudioRecord`, que además maneja bien los cascos Bluetooth. |

---

## 1. Qué código se reutiliza tal cual y qué no

Regla de la casa: **reutilizar lo que ya está probado y no tocar el escritorio**.
Todo lo que se mueve a un sitio común se mueve sin cambiar su comportamiento, y
los tests del escritorio tienen que seguir en verde.

| Módulo | Se reutiliza | Cambios necesarios | Por qué |
|---|---|---|---|
| `src/domain/` (cleanup, dictionary, correction, corrective) | **Tal cual, sin una línea de cambio.** | Ninguno. | Es lógica pura: recibe texto y devuelve texto. No toca ficheros, ni red, ni sistema operativo. Sus tests corren en el ordenador sin móvil. |
| `src/transcribe.rs` | **Casi tal cual**: modelo, descarga con `.part`, comprobación de fichero truncado, parámetros de inferencia, caché del motor, prompt inicial con el diccionario. | Tres retoques: (1) la carpeta de modelos se la dice la app al arrancar, en vez de `dirs::data_dir`; (2) el registro (`log!`) apunta al fichero de Android; (3) no se compilan las opciones de GPU (CUDA/Vulkan no existen aquí; se usa la CPU con NEON y 4 hilos). | Es el corazón de la app y ya funciona. Reescribirlo sería tirar trabajo probado. |
| `src/audio.rs` | **La lógica, sí**: normalizar el volumen (`normalize_gain`), remuestrear a 16 kHz, el tope de 2 h, los mensajes en español. | **La captura, no**: `AudioCapture` (cpal) se sustituye por una captura con `AudioRecord` en Kotlin que entrega las muestras ya en `FloatArray`. | cpal 0.15 **sí** tiene backend de Android (host `oboe`), pero arrastra una segunda compilación de C++ y no resuelve lo que Android pide a mano: permiso, foco de audio, qué pasa si el micro lo coge una llamada. `AudioRecord` son 20 líneas de Kotlin. Si diera problemas, se puede volver a cpal sin cambiar el resto. |
| `src/config.rs` | **Tal cual** en la parte de leer/escribir el JSON: un fichero corrupto no rompe el arranque, campo a campo. | La carpeta base la pone la app (en Android, la carpeta privada de la app). La clave del LLM ya está detrás de `#[cfg(windows)]`, así que en Android simplemente no hace nada. | Los ajustes son los mismos (modelo, muletillas, diccionario, tamaño de burbuja...). Cambiar el sitio del fichero no cambia la lógica. |
| `src/log.rs` | El criterio: un fichero de texto que rota, en la carpeta de la app. | La ruta, inyectada. | Sin registro, un fallo en el móvil es invisible: `adb logcat` se llena y se pierde. |
| `src/theme.rs` | **Los valores sí, el código no.** Se copian a un solo fichero de Kotlin (`SilbTheme.kt`) con los mismos nombres: `ACCENT` = `#7C6CFF`, rejilla de 8, radios 8/10/12, burbuja 56. | Un test de paridad: un script compara los colores escritos en `theme.rs` y en `SilbTheme.kt` y falla si dejan de coincidir. | Compartir código de pintado entre Iced y Compose no es posible sin inventar una capa de traducción que no aporta nada. Lo que no puede pasar es que el violeta se vuelva otro violeta. |

**Lo que no se reutiliza, y no pasa nada:**

- `src/inject.rs` - `arboard` y `enigo` no existen en Android. Lo sustituyen el
  teclado propio (que escribe en el campo activo con `commitText`) y el
  portapapeles del sistema.
- `src/hotkey.rs` - no hay atajos globales de usuario. Lo sustituyen el teclado,
  la burbuja y (fase 4) un azulejo de Ajustes rápidos.
- `src/tray.rs` - en Android la bandeja es la notificación del servicio, con dos
  acciones: "dictar" y "abrir ajustes".
- `src/bubble.rs` y `src/app.rs` + `src/ui/` - son Iced y winit. La burbuja se
  vuelve a dibujar en Compose (mismo tamaño, mismos estados, mismo
  comportamiento); la ventana principal se convierte en una pantalla de ajustes
  normal.
- `src/single_instance.rs` - en Android una app ya es una sola instancia.
- `src/llm.rs`, `src/fonts.rs`, `src/custom_image.rs`, `build.rs`, `packaging/` -
  fuera de la fase 1 ([apartado 6](PLAN.html#6-qué-no-entra-en-la-fase-1)).
- `Cargo.toml` del escritorio tal como está: `winapi`, `tray-icon`, `rfd`,
  `enigo`... siguen siendo solo de escritorio.

**Cómo se comparte el código sin romper el escritorio:** el repositorio pasa a
tener dos piezas: `core/` (una librería Rust con `domain/`, `transcribe`,
`config` y las funciones puras de `audio`, sin nada de ventanas ni de sistema
operativo) y `src/` (el escritorio, que usa `core/` con un `pub use`). El
escritorio se sigue compilando y sus tests se siguen pasando; si un cambio en
`core/` rompe un test del escritorio, se ve en el mismo `cargo test`.

---

## 2. Arquitectura

### 2.1 Las tres opciones, comparadas

| Criterio | Iced 0.13 (lo de ahora) | Slint | Compose + Rust por JNI |
|---|---|---|---|
| ¿Pinta la burbuja flotante? | Solo si Iced corre dentro de Android, cosa que no es oficial. | Sí, dentro de una actividad. El overlay flotante hay que envolverlo igualmente en una vista de Android. | Sí: la burbuja es una vista de Compose en un overlay. |
| ¿Pinta el teclado del IME? | No. Un `InputMethodService` exige una vista de Android; habría que meter Iced dentro de un `SurfaceView` y resolver el foco a mano. | No está soportado ni documentado dentro de un teclado. | Sí. Es el camino normal de Android. |
| Estado del soporte Android | **No oficial.** La petición de soporte móvil en el repositorio de Iced está marcada como *out of scope* y la respuesta de 2021 fue "planificado para un futuro lejano". Hay un ejemplo de la comunidad (`android-iced-example`) que demuestra que winit arranca, pero eso no es un backend. | **Oficial**, documentado, con backend `android-activity`. | Oficial por definición: es la vía de Android. |
| Coste para nosotros | Alto y con riesgo alto (pelearse con winit + vista del IME). | Medio: habría **dos sistemas de interfaz** en la misma app (Slint para lo bonito, vistas de Android para el teclado). | Medio-bajo: una sola forma de pintar; el cerebro ya está escrito en Rust. |
| Fidelidad al diseño | Total (es el mismo código). | Alta, reescribiendo las vistas. | Alta, reescribiendo las vistas con los mismos tokens. |

**Decisión: Compose (Kotlin) para todo lo que se ve + Rust compilado como una
biblioteca `.so` para todo lo que piensa.** Dos fuentes para la decisión: la
petición de soporte móvil de Iced, cerrada como fuera de alcance
(`iced-rs/iced#302`, y la respuesta de `iced-rs/iced#741`), y la documentación
oficial de Slint para Android, que confirma que Slint va dentro de una actividad
y no resuelve el teclado del sistema.

El motivo de fondo no es de gusto: **el teclado del IME es obligatorio y es una
vista de Android**. Elegir Slint o Iced obligaría a tener dos formas de pintar y
aun así escribir el teclado en vistas normales. Con Compose hay una sola.

Lo que se pierde: la burbuja se reescribe (unas 300 líneas, no las 1 400 de
`bubble.rs`, porque aquí no hay `winapi` ni arrastre por captura del ratón) y los
tokens de color se copian una vez. Lo que se gana: no se toca ni una línea del
escritorio que hoy funciona.

### 2.2 Cómo queda montado

```
APK (Kotlin + Compose)                     un solo proceso
├─ SilbActivity        ajustes + guía de permisos
├─ SilbImeService      teclado de dictado (InputMethodService)
├─ BubbleOverlay       56 dp, WindowManager, siempre encima
├─ MicService          servicio en primer plano, tipo=microphone
│   └─ AudioRecord 16 kHz mono → FloatArray
└─ SilbTheme.kt        los tokens copiados de theme.rs
                    │
                    │  6 llamadas JNI (una sola biblioteca)
                    ▼
libsilb_core.so (Rust, arm64-v8a)
├─ audio: normalizar, remuestrear
├─ transcribe: modelos, descarga, motor
├─ domain: limpieza, diccionario
├─ config y log
└─ whisper.cpp (ggml cuantizado, NEON, 4 hilos)
```

Un solo proceso, una sola biblioteca nativa. El teclado y la burbuja comparten
el mismo motor ya cargado: si el modelo está en memoria, el segundo dictado no
paga la carga.

### 2.3 Las tres piezas de Android, en llano

**El teclado (IME).** Silb se registra como un teclado más. Cuando el usuario lo
elige, en lugar de letras muestra una barra con un botón de micrófono, espacio,
borrar y enter. Al parar de hablar, el texto se escribe en el campo activo con
`commitText`, que es la forma oficial de que un teclado escriba. No es un
teclado completo a propósito: quien quiera escribir a mano cambia al teclado de
Google, y eso es un gesto que ya sabe hacer.

**La burbuja (overlay).** Es una vista de 56 dp colocada por encima de todas las
apps con permiso `SYSTEM_ALERT_WINDOW` (se pide una vez, con una pantalla del
sistema; si el usuario dice que no, la app sigue funcionando con el teclado). No
roba el foco, se arrastra y se pega a los bordes, y se esconde sola tras unos
segundos igual que en el escritorio.

**El micrófono de fondo (servicio en primer plano).** Android mata lo que no
está en primer plano. Para grabar mientras se usa WhatsApp hace falta un
servicio en primer plano con tipo `microphone`, que exige el permiso
`RECORD_AUDIO` concedido y una notificación visible mientras graba. Esto no es
opcional: sin él, el sistema corta la grabación en cuanto el usuario cambia de
app.

### 2.4 Cómo llega el texto a la app donde se escribe

Tres caminos, en este orden. El primero es el bueno; el tercero es el que hace
que **nunca se pierda texto**:

1. **Teclado de Silb abierto** → `commitText` en el campo. Funciona en casi todo
   (WhatsApp, Gmail, Chrome, Telegram, Notion...). Es el camino de la fase 2.
2. **Burbuja sin teclado** → el texto se copia al portapapeles y se avisa con un
   aviso flotante ("copiado; mantén pulsado para pegar"). Siempre funciona.
3. **Burbuja + servicio de accesibilidad** (fase 4, opcional y apagado por
   defecto) → se copia y se pide al campo activo que se pegue solo
   (`ACTION_PASTE`). Es lo único que puede "pegar" sin teclado, y por eso pide un
   permiso que el usuario concede a mano.

### 2.5 Las llamadas entre Kotlin y Rust

Seis, ni una más. Todo lo demás (limpiar muletillas, aplicar el diccionario,
elegir parámetros) pasa dentro de Rust, que es donde ya está probado.

| Llamada | Qué hace |
|---|---|
| `iniciar(carpetaDatos, rutaLog)` | Una vez al arrancar: dice dónde van los ajustes, los modelos y el registro. |
| `cargarModelo(id)` | Deja el modelo listo en memoria (adelanto, como el `preload` de escritorio). |
| `transcribir(muestras, idModelo)` | Audio a texto, ya limpio y con el diccionario aplicado. Devuelve el texto o un error en español. |
| `descargarModelo(id, avisoDeProgreso)` | Baja el modelo con el mismo sistema de `.part` y reanudación del escritorio. |
| `estadoDescarga` | Bytes y total, para la barra de progreso. |
| `cerrar` | Libera el modelo y el motor. |

Reglas de la frontera: ninguna llamada de Rust puede tumbar la app (se envuelven
para que un fallo interno devuelva un error, no un cierre), y todas se ejecutan
en **un solo hilo de trabajo** en Kotlin (`Executor` de un hilo), nunca en el
hilo que pinta. Así el motor (que ya tiene su propio candado) no bloquea la
interfaz.

### 2.6 Dónde viven los datos

| Qué | Escritorio | Android |
|---|---|---|
| Ajustes | `%APPDATA%\whispr-open\config.json` | `filesDir/config.json` (carpeta privada de la app; nadie más la lee, y no hace falta pedir permiso de almacenamiento) |
| Diccionario | junto al config | `filesDir/dictionary.json`, con importar/exportar por el selector de ficheros del sistema |
| Modelos | `%APPDATA%\whispr-open\models` | `filesDir/models` |
| Registro | `whispr-open.log` | `filesDir/logs/silb.log`, rotado igual |

Del `config.json` se conservan los campos que tienen sentido (modelo, idioma,
muletillas, diccionario, hilos, tamaño y esquina de la burbuja, tema, tamaño de
letra). Se ignoran en Android los de inyección (`inject_*`), el atajo
(`shortcut`) y toda la familia `llm_*` (fase 2). El fichero se lee con las mismas
reglas que en el escritorio: si está roto, se arranca con lo de por defecto.

### 2.7 Los modelos: cuantizados, y con números reales

El escritorio baja los modelos `f16` (tiny 74,1 MiB · base 141,1 MiB · small
465,0 MiB, medido con una petición `HEAD` al repositorio de Hugging Face). En el
móvil eso es demasiado: se usan los **cuantizados q5_1 del mismo repositorio**
(mismo nombre con `-q5_1`), que ya existen y se descargan igual:

| Modelo | Tamaño q5_1 | Papel en el móvil |
|---|---|---|
| tiny | 30,7 MiB | el que va por defecto si el móvil va justo |
| base | 56,9 MiB | el equilibrio que se quiere por defecto |
| small | 181,3 MiB | opcional, para quien prefiera precisión y no le importe esperar |

La descarga es la misma que ya está escrita: fichero temporal `.part`, se
renombra solo al terminar, y un modelo truncado (se comprueba la cabecera) se
vuelve a bajar. Se pide confirmación si no hay Wi-Fi y se puede reanudar.

El detector de voz (VAD) del escritorio es opcional y se queda fuera de la fase
1: el dictado va por turnos (pulsar, hablar, soltar), que es justo el caso en el
que el VAD no aporta nada.

### 2.8 Compilar

- **Gradle** con un módulo `app` (Kotlin + Compose) y `minSdk 26` (el mismo
  mínimo que usa el ejemplo oficial de whisper.cpp para Android), `targetSdk`
  el de Android 17 - a confirmar con `getprop ro.build.version.sdk`, porque al
  escribir esto no había móvil conectado.
- **Un solo ABI: `arm64-v8a`.** El Snapdragon 695 es de 64 bits; meter 32 bits
  duplica el tamaño del APK para nada.
- **Rust**: `cargo-ndk` para `aarch64-linux-android`, con el NDK instalado por
  Android Studio. Se genera `libsilb_core.so` y Gradle lo empaqueta.
- **whisper.cpp**: se compila con su CMake, como hace el ejemplo oficial
  (`examples/whisper.android`, que usa CMake y NDK 25.2 y solo trae arm64 entre
  otras). Sin CUDA y sin Vulkan: CPU con NEON.
- **Firma**: APK firmado en local y distribuido fuera de Google Play en la fase
  1 (ver riesgos).

---

## 3. Fases y criterios de aceptación

Cada fase termina con algo que se puede instalar y usar en el POCO. Los números
son **puertas**: si no se cumplen, no se pasa a la siguiente; se ajusta (bajar de
modelo, bajar hilos, recortar) y se vuelve a medir.

### Fase 0 - Andamiaje y prueba de fuego (2-3 días)

**Qué se hace:** crear `core/` y dejar el escritorio compilando contra él; crear
el proyecto Android con una pantalla de Compose; compilar Rust a `arm64-v8a`;
compilar whisper.cpp; transcribir un WAV de prueba metido en la app y escribir el
tiempo en el registro.

**Por qué esta fase existe:** es la única duda técnica de verdad (si Rust +
whisper.cpp compilan y corren en este móvil). Se responde antes de escribir una
sola pantalla.

**Se acepta cuando:**

| Criterio | Puerta |
|---|---|
| El escritorio sigue igual | `cargo test` en verde con los mismos tests que hoy, y `cargo build --release` sin avisos nuevos |
| La biblioteca nativa carga | La app arranca y `iniciar` responde; el log dice la versión de whisper.cpp |
| Transcribe de verdad | Un WAV de 11 s (el `jfk.wav` del repositorio) sale a texto con base y con tiny |
| Velocidad inicial | RTF (tiempo de transcripción ÷ duración del audio) anotado para tiny, base y small; **tiny y base por debajo de 1,5** para poder seguir |
| Tamaño | APK de esta fase ≤ 25 MB (sin modelos) |
| Arranque | De icono a pantalla usable ≤ 2,5 s en frío |

**Si falla:** si `cargo-ndk` + whisper-rs no compilan juntos, se compila
whisper.cpp con el CMake del ejemplo oficial (que ya está probado en Android) y
Rust llama a su API de C con un enlace fino. El resto del plan no cambia: la
frontera sigue siendo la misma biblioteca y las mismas seis llamadas.

### Fase 1 - Dictar dentro de la app (3-5 días)

**Qué se hace:** captura con `AudioRecord` (16 kHz, mono) y permiso de
micrófono; descarga de modelos con barra de progreso; limpieza de muletillas y
diccionario; pantalla de ajustes mínima (modelo, idioma, hilos, diccionario);
registro a fichero; botón de dictar y caja de texto donde cae el resultado.

**Se acepta cuando:**

| Criterio | Puerta |
|---|---|
| Transcribe bien | 10 frases de prueba (con nombres propios y muletillas) dan texto correcto y sin muletillas en 9 de 10 |
| Velocidad con base | Turno de 15 s → texto en **≤ 18 s** (RTF ≤ 1,2) con 4 hilos |
| Velocidad con tiny | Turno de 15 s → texto en **≤ 9 s** (RTF ≤ 0,6) |
| Latencia percibida | Pulsar "grabar" → la interfaz cambia de estado en ≤ 100 ms. Soltar → texto visible en ≤ 300 ms + el tiempo de transcripción |
| Consumo | 10 minutos dictando seguidos: **≤ 4 % de batería** (medido con `dumpsys batterystats` sobre 5 000 mAh) |
| Memoria | Pico con base ≤ 400 MB; con small ≤ 800 MB (`dumpsys meminfo`) |
| Tamaño | APK ≤ 25 MB sin modelos |
| Estabilidad | 30 turnos seguidos sin cerrarse y sin que el RTF empeore más del doble (prueba de calor) |
| Letra del sistema al 200 % | La pantalla de dictado y la de ajustes se leen enteras, sin recortes (A1) |
| TalkBack | Recorre las dos pantallas sin leer un solo "botón sin nombre" (A2) |

**Si falla la velocidad:** el modelo por defecto pasa a tiny y base queda como
opción; si aun así no llega, se baja a 3 hilos y se mide otra vez antes de
tocar nada más.

### Fase 2 - El teclado (1 semana)

**Qué se hace:** `InputMethodService` con barra de dictado (micrófono, espacio,
borrar, enter, ajustes), escritura con `commitText`, aviso de que el texto queda
copiado si el campo no acepta escritura, y guía para activar el teclado (Android
esconde el selector de teclados: hay que llevar al usuario a Ajustes → Idioma y
entrada).

**Se acepta cuando:**

| Criterio | Puerta |
|---|---|
| Funciona en apps reales | Escribe en **8 de 10** de esta lista: WhatsApp, Gmail, Chrome, Telegram, Notion, Slack, Mensajes, Instagram, X, Google Keep |
| No duplica ni pierde | 30 dictados seguidos: 0 textos duplicados, 0 turnos perdidos (si el campo rechaza, queda en el portapapeles y se avisa) |
| Latencia | Del toque en el micrófono al primer cambio visual ≤ 100 ms; del fin de la transcripción al texto en el campo ≤ 300 ms |
| Teclado usable | Escribir un mensaje corto (espacio, borrar, enter) sin cambiar de teclado |
| Sin micrófono abierto de más | Al cerrar el teclado, el micrófono se cierra en ≤ 1 s (se ve en el indicador del sistema) |
| Dictar sin ver | Con TalkBack activo, un dictado completo se hace oyendo el estado, sin mirar la pantalla (A4) |
| Sin mirar la pantalla | Con la pantalla apagada se distinguen grabar, listo y error por el sonido (A7) |

### Fase 3 - La burbuja (1 semana)

**Qué se hace:** overlay de 56 dp con el diseño del escritorio (círculo,
violeta `#7C6CFF`, estados reposo / grabando / transcribiendo / error), arrastre
con pegado a bordes y margen de 24 dp, esconderse sola, servicio en primer plano
con tipo `microphone` y su notificación, y el flujo de permiso de "dibujar sobre
otras apps".

**Se acepta cuando:**

| Criterio | Puerta |
|---|---|
| Flota de verdad | Visible y usable sobre 5 apps distintas, incluida una a pantalla completa (YouTube) |
| Responde | Toque → cambio de estado ≤ 100 ms; el arrastre no se queda "pegado" (10 arrastres, 10 correctos) |
| Sobrevive | 30 minutos con la pantalla apagada y el servicio vivo; al volver, la burbuja sigue donde se dejó |
| No estorba | No roba el foco (se puede seguir escribiendo en la app de debajo) |
| Sin permiso, no se rompe | Si el usuario niega "dibujar sobre otras apps", la app funciona con el teclado y lo explica |
| Batería en reposo | 1 hora con la burbuja puesta y pantalla apagada: **≤ 2 %** |
| Diseño | El círculo mide 56 dp, el color es el mismo `#7C6CFF` del escritorio y el texto usa la rejilla de 8 |
| Sin apuntar | Con la burbuja oculta, la tecla de volumen dicta y el texto cae en la app de debajo (A5) |

### Fase 4 - Remates (3-5 días)

**Qué se hace:** pegar desde la burbuja sin teclado con el servicio de
accesibilidad (opcional, apagado por defecto); importar/exportar el diccionario
con el selector del sistema; azulejo de Ajustes rápidos; pantalla de ajustes
completa; guía de arranque para MIUI (autostart y batería); aviso de primera
vez.

**Se acepta cuando:** los ajustes del escritorio que tienen sentido en el móvil
están todos (lista cerrada en el plan de la fase); pegar desde la burbuja
funciona en 5 de 8 apps de la lista anterior; el diccionario entra y sale sin
perder acentos; y la pantalla de ajustes pasa `Accessibility Scanner` sin avisos
y se recorre entera con TalkBack (A2, A3).

### Fase 5 - Beta en el bolsillo (2 semanas)

**Qué se hace:** usar el móvil como dictado principal, todos los días, y anotar
lo que falla.

**Se acepta cuando:**

| Criterio | Puerta |
|---|---|
| Sin cuelgues | 7 días seguidos de uso sin cierres ni micrófonos colgados |
| Sin cierres inesperados | ≥ 99 % de sesiones sin cierre (contadas en el registro) |
| Velocidad estable | Tras 20 turnos seguidos, el RTF no empeora más del doble (señal de que el móvil no se ahoga) |
| Calor | El móvil no pasa de 45 °C en la zona del procesador durante un turno largo |
| Batería real | Un día normal (30 dictados cortos): ≤ 8 % de batería atribuible a Silb |

---

## 4. Accesibilidad (transversal: entra en las fases 1-4)

No es una fase aparte: se escribe **con** las pantallas, porque añadirla después
obliga a tocar todas otra vez. Aquí sale barata -Compose y TalkBack la traen
hecha-, al revés que en el escritorio, donde Iced no expone ni un nodo (ver
`PLAN-ACCESIBILIDAD.md`). Por eso el móvil es el sitio donde Silb puede ser
accesible de verdad, no a medias.

| # | Qué | Entra en | Se acepta cuando |
|---|---|---|---|
| A1 | Letra en `sp` (nunca `dp` para texto) y ninguna fila con alto fijo | Fase 1 | Con el tamaño de letra del sistema al **200 %** no se recorta ni se sale nada, ni en la pantalla de dictado ni en la de ajustes |
| A2 | `contentDescription` en todo icono y botón, con nombres que se entiendan sueltos ("Grabar", no "Botón 3") | Fases 1 y 4 | TalkBack recorre las dos pantallas sin leer **ni una vez** "botón sin nombre" |
| A3 | Zonas táctiles ≥ 48 dp, separadas ≥ 8 dp | Fases 1, 3 y 4 | `Accessibility Scanner` de Android: 0 avisos de tamaño |
| A4 | El teclado anuncia el estado al abrirse y al cambiar (grabando · transcribiendo · listo) y sus botones tienen etiqueta | Fase 2 | Con TalkBack puesto se dicta entero sin mirar la pantalla: se oye qué pasa en cada paso |
| A5 | Un disparador que no exija apuntar: tecla de volumen como pulsador (mantener = grabar, soltar = transcribir), apagado por defecto | Fase 3 | Con la burbuja oculta y sin tocar la pantalla, se dicta y el texto cae en la app de debajo |
| A6 | Contraste medido también del lado Kotlin | Fase 1 | Un test de `SilbTheme.kt` mide los pares reales (texto sobre fondo y sobre tarjeta) y exige ≥ 4,5:1, **con los mismos números** que el test de `theme.rs` |
| A7 | Sonido al empezar y al terminar de grabar (el móvil se lleva en el bolsillo o se usa sin mirar) | Fase 2 | Con la pantalla apagada se distinguen grabar, listo y error |

Dos avisos para quien lo implemente:

- **TalkBack sobre un teclado propio hay que probarlo, no suponerlo.** Un
  `InputMethodService` es una ventana más y lo normal es que se lea, pero hay que
  sentarse con el lector y el teclado puestos antes de dar A4 por bueno.
- **`SilbTheme.kt` copia los tokens de `theme.rs` a mano.** Sin el test de A6, en
  tres cambios de paleta el móvil deja de cumplir AA y no se entera nadie.

---

## 5. Riesgos y mitigación

| # | Riesgo | Qué pasa si se ignora | Mitigación |
|---|---|---|---|
| 1 | **Empezar a grabar desde segundo plano está prohibido** (Android 12+ no deja arrancar un servicio en primer plano desde el fondo; Android 14 exige tipo `microphone` y `RECORD_AUDIO`). | Un toque en la burbuja con la app en segundo plano lanza una excepción y el usuario cree que la app está rota. | El servicio se arranca **siempre desde una pantalla visible** (la app o el teclado) y se mantiene vivo mientras el dictado está "armado". Si el sistema lo rechaza, se muestra "abre Silb para dictar" en vez de fallar en silencio. |
| 2 | **MIUI/HyperOS mata servicios** y recorta el micrófono. | La burbuja desaparece a los minutos. | Guía de arranque con los dos ajustes concretos (autostart y "sin restricciones de batería"), comprobación al arrancar y aviso si el ajuste está mal. Se mide en la fase 5. |
| 3 | **El usuario no activa el teclado** (Android esconde el selector). | El dictado en otras apps no existe y la app parece inútil. | Pantalla de bienvenida que lleva de la mano al ajuste, con una prueba de "dicta aquí" al final; la burbuja sirve de plan B. |
| 4 | **Google Play** pide declaración y vídeo para teclados, overlays y accesibilidad. | Rechazo de la ficha después de todo el trabajo. | Fase 1 distribuida como APK firmado fuera de Play. Si se quiere publicar, es un trámite aparte (declaración de IME + política de privacidad de que el audio no sale del móvil). |
| 5 | **Rust + whisper.cpp no compilan para Android** (cargo-ndk, CMake, versión del NDK). | Se descubre tarde, con media app escrita y sin plan B. | Es la fase 0 entera, antes de una sola pantalla. Si falla: whisper.cpp se compila con el CMake oficial del ejemplo de Android y Rust lo llama por su API de C. |
| 6 | **El móvil se calienta y baja el rendimiento** (Snapdragon 695 sin refrigeración). | El segundo dictado tarda el doble y el usuario lo nota. | 4 hilos (no 8), modelo base por defecto, límite de 2 h por turno, y una prueba explícita de 30 turnos seguidos que mide el empeoramiento. |
| 7 | **Descargar 57-181 MB con datos móviles** y a mitad se corta. | Modelo a medias y app inservible sin conexión. | Aviso si no hay Wi-Fi, descarga con `.part` y reanudación (ya escrito), comprobación de fichero truncado y borrado de restos al arrancar. |
| 8 | **Precisión del español con modelos pequeños.** tiny y base ya se equivocan en el escritorio ("buscar" → "boscar"). | El usuario prueba, ve errores y no vuelve. | base por defecto, small disponible con aviso de que tarda más, y una lista de 20 frases para comparar antes de elegir el valor por defecto. |
| 9 | **El permiso de overlay se revoca solo** (algunas capas lo quitan al actualizar). | La burbuja deja de aparecer sin explicación. | Se comprueba `canDrawOverlays` cada vez que se muestra; si falta, se avisa y se lleva al ajuste. |
| 10 | **Los tokens de diseño se separan** (alguien cambia el violeta solo en un sitio). | La app deja de parecer la misma app. | Script de paridad que compara los colores de `theme.rs` y `SilbTheme.kt`; se ejecuta en la tarea de tests. |
| 11 | **Un fallo interno de Rust cierra la app** (un pánico a través de JNI no se puede capturar). | Cierre inesperado en mitad de un dictado. | Toda la frontera envuelta: un fallo devuelve un mensaje de error y libera el motor; el turno se pierde, la app no. |
| 12 | **Campos que no aceptan texto de un teclado** (banca, algún juego). | Texto perdido. | Regla heredada del escritorio: **primero se copia**, luego se intenta escribir. Siempre hay salida manual. |
| 13 | **El ejemplo de whisper.cpp y el nuestro se separan** con el tiempo. | Compilación rota tras un `git pull`. | whisper.cpp se fija por versión (submódulo o carpeta con versión anotada), no se sigue la rama principal. |

Riesgo que no se puede mitigar, solo aceptar: el micro **solo graba cuando el
sistema quiere** (una llamada, el asistente, otra app con el micro). Cuando pasa,
se avisa y no se pierde lo ya grabado.

---

## 6. Qué NO entra en la fase 1

- **Corrección y reescritura con IA.** Queda para una fase posterior, y no será
  llama.cpp dentro del móvil: un GGUF de 1-3 GB no cabe con holgura ni corre a
  velocidad útil en este procesador. Las opciones a evaluar entonces son un
  modelo pequeño cuantizado (0,5-1 B) para frases cortas, medido con el mismo
  criterio de RTF, o un servicio externo opcional (el `llm_base_url` que ya
  existe en el config). El resto de la app no cambia: la corrección entra
  después del texto limpio, como en el escritorio.
- **Teclado completo (QWERTY).** El teclado de Silb es solo de dictado, con
  espacio, borrar y enter. Un teclado completo es otro producto.
- **Tema claro y cambio automático.** Fase 1 solo oscuro, que es lo que pide el
  diseño. El claro llega cuando lo oscuro esté asentado. (Pendiente, no
descartado: para baja visión el claro ayuda - ver [apartado 4](PLAN.html#4-accesibilidad-transversal-entra-en-las-fases-1-4).)
- **La bandeja del sistema** tal cual: en Android es la notificación del
  servicio.
- **Animaciones, GIF y foto de fondo de la burbuja** (`custom_image.rs`): son un
  adorno de escritorio.
- **VAD** (detector de voz) y el modelo extra que descarga.
- **Idiomas de la interfaz distintos del español.**
- **Tablet, horizontal y ventanas divididas.** Fase 1 es un móvil en vertical.
  (Pendiente, no descartado: el horizontal con targets grandes ayuda a quien
  tiene poca movilidad - ver [apartado 4](PLAN.html#4-accesibilidad-transversal-entra-en-las-fases-1-4).)
- **Sincronización del diccionario y los ajustes entre dispositivos.**
- **Actualización automática del APK.**
- **Tocar el escritorio:** ni `src/`, ni `packaging/`, ni `docs/EMPAQUETADO.md`.
  El único cambio de escritorio previsto es que use `core/` en vez de tener el
  código dentro, y eso se hace en la fase 0 con los tests como red.

---

## Anexo A - Cómo se miden las cosas (comandos reales)

Con el móvil enchufado y la depuración por USB activada:

```bash
ADB="D:/Android/platform-tools/adb.exe"
PKG=com.silb.app          # nombre definitivo al crear el proyecto

# Qué Android trae de verdad (API, ABI, densidad, núcleos)
$ADB shell getprop ro.build.version.sdk
$ADB shell getprop ro.product.cpu.abi
$ADB shell getprop ro.sf.lcd_density
$ADB shell nproc

# Instalar y arrancar
$ADB install -r app-arm64-release.apk
$ADB shell am start -n $PKG/.SilbActivity

# Ver el registro de la app en vivo (el nuestro, no todo el sistema)
$ADB logcat -s Silb:V AndroidRuntime:E

# RTF: se lee del registro. Cada transcripción anota duración del audio y
# milisegundos empleados; RTF = ms / (duración * 1000).
# Puerta: tiny ≤ 0,6 · base ≤ 1,2 en un turno de 15 s.

# Batería (reiniciar la medida antes de la prueba)
$ADB shell dumpsys batterystats --reset
# ...10 minutos dictando...
$ADB shell dumpsys batterystats | grep -A3 "$PKG"

# Memoria
$ADB shell dumpsys meminfo $PKG | head -20

# Temperatura durante un turno largo
$ADB shell cat /sys/class/thermal/thermal_zone0/temp   # milésimas de grado

# Tamaño del APK por dentro (qué pesa: nativo, Compose, recursos)
unzip -l app-arm64-release.apk | sort -k1 -n -r | head -20
```

Todo esto se ejecuta en la fase 0 y se repite al final de cada fase. Las cifras
se apuntan en este mismo documento, en una tabla de resultados, para que la
siguiente persona no tenga que adivinarlas.

## Anexo B - Fuentes consultadas

- Iced no tiene backend Android: `iced-rs/iced#302` ("Mobile support", etiqueta
  *out of scope*) y `iced-rs/iced#741` ("Mobile is planned in the far future").
  Existe un ejemplo de la comunidad, `ibaryshnikov/android-iced-example`, basado
  en el soporte de winit, no en un backend de Iced.
- Slint sí tiene Android oficial: documentación de Slint, "Android" y módulo
  `slint::android` (`backend-android-activity`).
- whisper.cpp trae ejemplo de Android: `examples/whisper.android` (README y
  `lib/build.gradle`: `minSdk 26`, NDK 25.2, CMake).
- cpal 0.15.3 incluye un host `oboe` para Android (listado de
  `src/host/` en la etiqueta `v0.15.3`); a partir de 0.16 pasa a `ndk::audio`.
- Servicio en primer plano de tipo micrófono: documentación de Android,
  "Foreground service types" (`FOREGROUND_SERVICE_MICROPHONE` + `RECORD_AUDIO`).
- Prohibición de arrancar servicios en primer plano desde segundo plano:
  "Restrictions on starting a foreground service from the background".
- Permiso de overlay: `Settings.ACTION_MANAGE_OVERLAY_PERMISSION` y
  `Settings.canDrawOverlays` (documentación de Android).
- Tamaños de modelo: peticiones `HEAD` a
  `huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-*-q5_1.bin` (13/12/2026).
- Ficha del móvil: POCO X4 Pro 5G, Snapdragon 695, 5 000 mAh (po.co / GSMArena).
