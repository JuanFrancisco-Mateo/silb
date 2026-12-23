# Notetaker de reuniones - diseño (E7)

Estado: hecho (14/12/2026) · ticket `07-E7` · id kanban ``.

Este documento diseña el notetaker: grabar una reunión, transcribirla, separar
**quién habla cuándo** y dejar un acta. No escribe ni una línea de código y no
toca `src/`, el instalador ni `packaging/silb.iss`. Deja decidido qué se guarda,
cómo se trocea una reunión, qué opciones hay para separar voces en local, cuánto
cuesta cada una y qué **no** se puede hacer sin un modelo más.

## La respuesta en una línea

**Sí se puede hacer entero en local y sin Python: whisper.cpp (que ya está) más
la diarización nativa de sherpa-onnx con dos modelos de ~35 MB (segmentación
pyannote 6,6 MB + huella de voz CAM++ 28,2 MB), descargados aparte para que el
instalador base siga en ~15 MB.**

Motivo: es la única opción que no mete un segundo motor de voz, ni Python, ni
PyTorch, ni un proceso aparte; funciona igual en Windows y en Linux, y no pide
tarjeta gráfica (va en CPU). Las otras dos tienen calidad publicada (entre 11 y
27 % de error al atribuir voces), pero obligan a repartir la app con un entorno
Python de varios cientos de MB; WhisperX además transcribe dos veces, porque
trae su propio motor de voz. La opción C no tiene todavía ninguna medición
publicada en español, y por eso [apartado 5](NOTETAKER.html#5-recomendación) no promete ninguna.

---

## 0. Qué cubre y qué no

Cubre: qué se guarda en disco, cómo se parte una reunión larga, tres opciones
reales de separar hablantes en local con sus pesos y requisitos, coste de
memoria y disco, recomendación y límites.

No cubre: código, pantallas, ni mediciones con reuniones reales. **No hay ni una
sola cifra de calidad en español medida en este proyecto**, y el documento lo
dice donde toca. Todo lo que sea estimación va marcada como tal y con la cuenta
a la vista.

---

## 1. Qué guarda el notetaker

### 1.1 Una carpeta por reunión

Todo dentro de la carpeta de datos que ya usa la app (`%APPDATA%\whispr-open\`
en Windows, `~/.local/share/whispr-open/` en Linux, `src/paths.rs`):

```
meetings\
  2026-12-14-1530-sprint\
    meeting.json      metadatos: fecha, título, duración, modelos usados
    audio-mic.wav     tu micrófono, 16 kHz mono
    audio-loop.wav    lo que sonó en el equipo (los demás), 16 kHz mono
    turns.jsonl       transcripción con marcas de tiempo y hablante
    speakers.json     los nombres que pones tú: speaker_00 -> "Ana"
    note.md           el acta: resumen, decisiones y tareas
```

La carpeta se llama con fecha y hora (`2026-12-14-1530`) más un título corto
que el usuario puede cambiar. Si hay dos reuniones a la misma hora, se añade
`-2`.

### 1.2 `meeting.json`

JSON plano, el mismo estilo que `config.json`, para poder leerlo a mano:

```json
{
  "schema": 1,
  "titulo": "Sprint 42",
  "inicio": "2026-12-14T15:30:04+01:00",
  "duracion_s": 2874.5,
  "fuentes": ["mic", "loopback"],
  "modelo_asr": "small",
  "idioma": "es",
  "diarizacion": { "motor": "sherpa-onnx", "segmentacion": "pyannote-3.0",
                   "huella": "campplus-en-voxceleb", "hablantes": 4 },
  "audio": "wav",
  "hecho_hasta_s": 2874.5,
  "version_app": "1.0.0"
}
```

`schema` existe para poder cambiar el formato más adelante sin romper las
reuniones viejas. `audio` vale `wav`, `opus` o `borrado`: deja claro si los WAV
siguen en disco, si se comprimieron o si se borraron, porque el acta tiene que
poder abrirse aunque el audio ya no esté. `hecho_hasta_s` es hasta dónde se
procesó: si la app se cerró a mitad, con ese número se reanuda sin repetir
([apartado 2.5](NOTETAKER.html#25-reuniones-largas-de-disco-a-disco)).

### 1.3 `turns.jsonl`

Una línea por intervención, sin comas raras y fácil de añadir por partes (si la
app se cierra a mitad, lo escrito se queda):

```json
{"t0": 12.4, "t1": 18.9, "hablante": "speaker_00", "texto": "Vamos a ver el estado del sprint."}
{"t0": 19.2, "t1": 22.0, "hablante": "speaker_01", "texto": "Yo tengo dos cosas pendientes."}
```

- `t0` y `t1` en segundos desde el inicio de la reunión (número decimal).
- `hablante` es un identificador estable dentro de la reunión (`speaker_00`,
  `speaker_01`...). Los nombres de verdad viven en `speakers.json`, para poder
  renombrar sin reescribir toda la transcripción.
- `texto` va ya limpio: sin muletillas ni rectificaciones habladas, usando el
  mismo trabajo de `src/domain/` que el dictado.

### 1.4 `speakers.json`

```json
{ "speaker_00": { "nombre": "Ana", "voz": null },
  "speaker_01": { "nombre": "Luis", "voz": null } }
```

`voz` queda a `null` hasta que el usuario quiera guardar una huella de esa
persona para reconocerla en reuniones futuras. Esa huella es un fichero aparte
(`voices/ana.bin`) y es opcional: sin ella el notetaker sigue funcionando, solo
que cada reunión empieza numerando voces de cero.

### 1.5 `note.md`

Acta en Markdown, hecha con el modelo de corrección que ya usa la app
(`llama-server` local, o el proveedor de nube si el usuario lo tiene puesto).
Se genera **desde `turns.jsonl`**, nunca desde el audio: así se puede rehacer el
acta sin volver a transcribir. Estructura fija:

```markdown
# Sprint 42 — 14/12/2026

## Resumen
(5–10 líneas)

## Decisiones
- ...

## Tareas
- [ ] Ana: revisar el instalador antes del viernes.

## Transcripción
(plegada por defecto en la interfaz)
```

### 1.6 Qué NO se guarda

- **Vídeo.** Solo audio.
- **Audio del sistema por defecto si el usuario no lo pide.** Se pide permiso
  explícito la primera vez (ver [apartado 7](NOTETAKER.html#7-privacidad-y-consentimiento)).
- **Nada fuera del equipo.** Ni resumen ni huellas salen a internet salvo que el
  usuario tenga configurado un proveedor de nube y lo elija para el acta.

---

## 2. Cómo se trocea una reunión

Una reunión no es un dictado largo: dura una hora, tiene varias voces y no se
puede tener entera en memoria ni procesar de golpe. Se parte en cinco pasos.

### 2.1 Captura: dos pistas, no una

`src/audio.rs` hoy captura **solo el micrófono** y por turnos (empieza y para en
cada dictado, con `MAX_RECORDING_SECS` de 2 horas como tope). Una reunión
necesita además **el sonido del equipo**, que es donde están los demás si es
una videollamada. Eso no lo da `cpal`: en Windows hace falta el bucle de
retorno de WASAPI (*loopback recording*), que graba lo que se reproduce por la
tarjeta; en Linux, el monitor de PipeWire/PulseAudio.

Se graban **dos pistas separadas** a propósito:

1. Si el notetaker se equivoca separando voces, tener tu voz aparte resuelve la
   mitad del problema: tú eres el micro.
2. Permite bajar el volumen de los demás sin tocar tu voz.
3. Sirve para saber si alguien habló por el altavoz o entró por la llamada.

Las dos se guardan a 16 kHz mono (lo que pide whisper), remuestreando desde la
frecuencia del dispositivo, igual que se hace hoy.

**Esto es un hueco de capacidad, no de modelo.** Sin bucle de retorno no hay
reunión remota grabable, por muy bueno que sea el separador de voces.

### 2.2 Troceo por voz (VAD)

La app ya descarga el detector de voz de Silero (`ggml-vad-q8.bin`, 864 KB) para
que whisper no invente texto en los silencios. Ese mismo detector parte la
reunión en tramos de voz:

- Tramo de voz: desde que el detector dice "hay voz" hasta que dice "ya no".
- Silencios de menos de 0,3 s se ignoran (una pausa para respirar no corta
  frase); los de más de 0,5 s sí cortan (`min_duration_on` y `min_duration_off`
  de la configuración de sherpa-onnx, que usa esos mismos valores por defecto).

Los tramos de menos de 0,3 s se descartan: toses, "eh", ruido de teclado.

### 2.3 Ventanas para whisper

whisper.cpp trabaja mejor con trozos de 30 s: más largo, se pierde; más corto,
corta palabras. La app pide los tramos así:

- Se acumulan tramos de voz hasta 30 s y se corta **en el silencio más cercano**
  a esos 30 s, no a ciegas.
- Cada ventana se solapa 5 s con la siguiente para no perder la palabra que cae
  justo en el corte; al unir, se descarta el texto repetido del solape.
- Cada ventana se transcribe con marcas de tiempo.

**Cambio necesario en el código actual:** `src/transcribe.rs` pide a whisper
`set_no_timestamps(true)` (línea 447). Para el notetaker hay que ponerlo en
`false` y leer los tiempos de cada segmento. Es un parámetro, no una obra.

### 2.4 Quién habla: diarización sobre la reunión entera

La diarización se pasa **una vez, al final**, sobre las pistas completas (o
sobre la mezcla, si solo hay una). Devuelve una lista de tramos:

```
0.318 -- 6.865  speaker_00
7.017 -- 10.747 speaker_01
...
```

Después se cruzan las dos listas (ventanas de whisper y tramos de hablante) por
intersección temporal: cada frase se queda con el hablante que ocupa **más
tiempo** dentro de su intervalo. Si la frase cae a caballo entre dos (alguien
interrumpe), se parte en dos intervenciones.

Orden elegido y por qué:

| Orden | Ventaja | Problema |
|---|---|---|
| Diarizar primero, transcribir cada tramo | Cada frase nace con su hablante | Los tramos cortos dan transcripciones malas (whisper necesita contexto) |
| **Transcribir primero, diarizar y cruzar** (elegido) | whisper trabaja con ventanas de 30 s, que es donde rinde | Hay que cruzar dos listas y repartir frases partidas |

### 2.5 Reuniones largas: de disco a disco

- El audio se escribe **según llega** (un fichero que crece, no un vector en
  memoria). Una hora en `f32` a 16 kHz ocupa 230 MB por pista; dos pistas, 460 MB
  que no hacen falta tener en RAM.
- Al terminar la captura, se procesa ventana a ventana y se va escribiendo
  `turns.jsonl` línea a línea. Si la app se cierra, la reunión queda a medias
  pero **legible** hasta la última ventana hecha.
- Se apunta hasta dónde se llegó en `meeting.json` (`hecho_hasta_s`, [apartado 1.2](NOTETAKER.html#12-meetingjson)) para
  poder reanudar sin empezar de cero.

### 2.6 Cuánto ocupa una reunión

| Cosa | Cálculo | Una hora |
|---|---|---|
| WAV 16 kHz, 16 bits, mono | 16 000 × 2 B × 3 600 s | 115,2 MB |
| Lo mismo, dos pistas ([apartado 2.1](NOTETAKER.html#21-captura-dos-pistas-no-una)) | × 2 | 230,4 MB |
| Opus a 24 kbps (opción de comprimir) | 3 000 B/s × 3 600 s | 10,8 MB |
| Opus a 32 kbps | 4 000 B/s × 3 600 s | 14,4 MB |
| `turns.jsonl` | ~40 líneas/min × ~120 B | ~300 KB |

O sea: una reunión de una hora con dos pistas son **230 MB de WAV** o **~22 MB
en Opus**. La app puede ofrecer "borrar el audio al terminar" (por defecto, sí;
ver [apartado 7](NOTETAKER.html#7-privacidad-y-consentimiento)) y entonces solo quedan `turns.jsonl` y `note.md`, unos pocos cientos de
KB.

---

## 3. Las tres opciones de diarización local

### 3.1 Opción A - pyannote.audio (Python, el estándar de facto)

**Qué es.** La biblioteca de referencia para separar hablantes. Se usa como
programa aparte: la app le pasa un WAV y recibe los tramos.

**Pesos y requisitos.**

| Pieza | Tamaño | Licencia | Nota |
|---|---|---|---|
| `pyannote.audio` 4.2.0 (rueda) | 0,9 MB | MIT | necesita Python y PyTorch |
| `torch` 2.15.0, rueda Windows x64 | 120,9 MB | BSD-3 | comprimida; en disco queda mucho más |
| `torchaudio` 2.11.1 | 0,3 MB | BSD-2 | |
| `pyannote/speaker-diarization-community-1` | ~33 MB | CC-BY-4.0 | segmentación 5 906 507 B + huella 26 646 242 B + PLDA ~134 KB |
| `pyannote/speaker-diarization-3.1` | ~33 MB | MIT | segmentación-3.0 (5 905 440 B) + wespeaker resnet34 (26 645 418 B) |

Dos avisos que afectan al producto:

1. **Los modelos están cerrados con verja** (`gated: auto` en Hugging Face): hay
   que aceptar las condiciones de la cuenta de pyannote y usar un token. No se
   pueden bajar solos desde el instalador sin que el usuario haga ese trámite.
2. El pipeline 3.1 **no lleva los pesos dentro del repo**: el repositorio solo
   tiene la configuración. Los pesos se descargan de los otros dos repos.
3. `pyannote.audio` manda estadísticas de uso salvo que se ponga
   `PYANNOTE_METRICS_ENABLED=0`. En una app que promete "nada sale de tu PC"
   hay que desactivarlo sí o sí.

**Calidad publicada** (banco de pruebas de pyannote, septiembre de 2025, modelo
community-1; DER = porcentaje de audio mal atribuido, **menos es mejor**):

| Corpus | DER |
|---|---|
| VoxConverse | 11,2 % |
| AMI (micro individual) | 17,0 % |
| AMI (una sola pista) | 19,9 % |
| DIHARD 3 | 20,2 % |
| CALLHOME (conversación telefónica) | 26,7 % |

Medido en automático, sin collar de gracia y sin saltarse el habla solapada, que
es la forma dura de medir (la ficha del modelo lo detalla).

**Velocidad publicada** (tabla del README de `pyannote.audio`, medida en una
NVIDIA H100 de 80 GB): 31 s por hora de audio en AMI y 37 s en DIHARD 3, es
decir un RTF de 0,009-0,01. En CPU funciona (se puede forzar
`pipeline.to(torch.device("cpu"))`) pero no hay cifra publicada de cuánto tarda
ahí.

**Encaje con Silb:** malo para repartir. Mete Python, PyTorch y un proceso
aparte; en el instalador eso son cientos de MB y una segunda cosa que puede
fallar. Además hay que empaquetar un intérprete de Python en Windows, que es
justo el tipo de dependencia que este proyecto evita.

### 3.2 Opción B - WhisperX

**Qué es.** Un envoltorio que junta tres cosas: `faster-whisper` (whisper en
CTranslate2, más rápido que whisper.cpp en GPU), `pyannote` community-1 para los
hablantes y un modelo `wav2vec2` para alinear palabra por palabra.

**Pesos y requisitos.**

| Pieza | Tamaño | Licencia |
|---|---|---|
| `whisperx` 3.8.6 (rueda) | 15,7 MB | BSD-2 |
| `faster-whisper` 1.2.1 | 1,1 MB | MIT |
| `ctranslate2` 4.9.3 (Windows x64) | 22,3 MB | MIT |
| `torch` + `torchaudio` | 121,2 MB | BSD |
| Modelo de alineado por idioma | (no medido aquí) | depende del modelo |
| + pyannote community-1 | ~33 MB | CC-BY-4.0 |

**Lo que promete su documentación:** 70 veces más rápido que el tiempo real con
`large-v2`, y menos de 8 GB de VRAM con `beam_size=5`. Para GPU pide *toolkit*
CUDA 12.8 y `ffmpeg` aparte.

**Límites que declara el propio proyecto:** la voz solapada se separa mal, la
diarización "está lejos de ser perfecta" y el modelo de alineado es distinto por
idioma (si no hay para el tuyo, no hay tiempos por palabra).

**Encaje con Silb:** el peor de los tres. **Duplica el motor de voz**: la app ya
transcribe con whisper.cpp y aquí habría un segundo motor (CTranslate2) que hace
lo mismo con otro formato de modelo. Y arrastra todo lo de la opción A (Python,
PyTorch, modelos con verja). Solo tendría sentido si algún día se quisiera
GPU con `large-v2` a toda velocidad, que no es el caso hoy.

### 3.3 Opción C - huellas de voz con sherpa-onnx (Rust nativo)

**Qué es.** La misma idea que pyannote, pero con un motor en C++ con API oficial
de Rust: **segmentar** el audio en trozos de "una voz" con el modelo pyannote
pasado a ONNX, sacar una **huella** (un vector de números que resume cómo suena
esa voz) de cada trozo y **agrupar** las huellas parecidas. Es lo que hace el
ejemplo `offline_speaker_diarization.rs` del propio repositorio.

Está verificado que existe y hace falta solo esto:

```rust
OfflineSpeakerDiarizationConfig {
    segmentation: /* pyannote ONNX */,
    embedding:    /* modelo de huella */,
    clustering:   FastClusteringConfig { num_clusters, threshold, .. },
    min_duration_on, min_duration_off,
}
```

**Pesos** (ficheros publicados en las releases del proyecto):

| Pieza | Tamaño | Para qué |
|---|---|---|
| `sherpa-onnx-pyannote-segmentation-3-0` | 6,6 MB (comprimido; `model.onnx` 5,7 MB, `int8` 1,5 MB) | cortar en trozos de una voz |
| `3dspeaker_speech_eres2net_base` (huella) | 37,8 MB | huella de voz (entrenado en chino) |
| `3dspeaker_speech_campplus_sv_en_voxceleb` | 28,2 MB | huella de voz (entrenado en inglés) |
| `nemo_en_titanet_small` | 38,4 MB | huella de voz (NVIDIA) |
| `wespeaker_en_voxceleb_resnet34` | 25,3 MB | huella de voz (la más pequeña) |

Combinación propuesta: **segmentación (6,6 MB) + CAM++ (28,2 MB) = 34,8 MB**, o
con la versión `int8` de la segmentación, 1,5 MB menos.

**Velocidad publicada** (documentación de sherpa-onnx, fichero de 56,861 s,
**un solo hilo de CPU**):

| Segmentación | Huella | Tiempo | RTF |
|---|---|---|---|
| float | 3D-Speaker ERes2Net | 16,870 s | 0,297 |
| int8 | 3D-Speaker ERes2Net | 13,679 s | 0,241 |
| float | NeMo Titanet small | 6,756 s | 0,119 |
| int8 | NeMo Titanet small | 6,231 s | 0,110 |

Traducido: **una reunión de una hora tarda entre 7 y 18 minutos en CPU con un
hilo**. Con más hilos debería bajar; cuánto, no está publicado y **este
documento no lo promete**: se mide en el ticket de implementación.

**Licencias:** el crate y el proyecto son Apache-2.0; los tres proyectos de
origen de las huellas (3D-Speaker, NeMo, WeSpeaker) también son Apache-2.0 y la
segmentación viene de pyannote segmentation-3.0 (MIT). **La release de
sherpa-onnx no declara licencia aparte para los ONNX convertidos**: antes de
empaquetarlos hay que confirmarlo por escrito con el proyecto (ticket de
implementación, no este).

**Cómo se enlaza:** el crate `sherpa-onnx` 2.0.4 trae tres modos (`default`,
`shared`, `static`). En `static` el `build.rs` **se descarga la librería ya
compilada** (no compila onnxruntime ni hace falta cmake), y en `shared` copia las
DLL al lado del exe:

| Enlace | Qué se descarga al compilar | Qué acaba en el instalador |
|---|---|---|
| `static` (recomendado) | archivo de ~124 MB comprimido | todo dentro de `silb.exe` |
| `shared` | archivo de ~7-8 MB comprimido | `sherpa-onnx.dll` + `onnxruntime.dll` al lado |

Con `static` el binario crece; **cuánto exactamente no se ha medido aquí**. Es
una de las primeras cosas que hay que medir antes de aceptar el diseño, porque
el objetivo del instalador base son ~15 MB.

**GPU:** el crate **no expone** funciones para CUDA ni DirectML (sus modos son
solo de enlace). El proyecto sí publica compilaciones CUDA (467,3 y 578,9 MB
comprimidas en la 2.0.4) y se pueden enlazar a mano con la variable
`SHERPA_ONNX_LIB_DIR`, pero eso es una decisión aparte y **no entra** en el
plan. Para diarizar no hace falta: 7-18 min por hora en CPU es asumible para un
acta.

---

## 4. Comparación, con el coste a la vista

| | A · pyannote.audio | B · WhisperX | **C · sherpa-onnx** |
|---|---|---|---|
| Lenguaje del motor | Python + C++ | Python + C++ | **Rust/C++ (un crate)** |
| Peso de los modelos | ~33 MB | ~33 MB + alineado por idioma | **34,8 MB** |
| Peso del entorno | Python + torch + ffmpeg (cientos de MB) | ídem + CTranslate2 + CUDA 12.8 | **nada extra** |
| Instalador base afectado | sí, mucho | sí, mucho | **0 si los modelos se descargan aparte** |
| Modelos con verja / token | **sí** | **sí** | no |
| VRAM | GPU recomendada; sin cifra publicada | **< 8 GB con `large-v2`** | **0** (CPU) |
| RAM (pico) | no medido | no medido | no medido; techo = 35 MB de pesos + onnxruntime |
| Velocidad (publicada) | 31 s/h en H100 (AMI) | 70× tiempo real con `large-v2` (GPU) | **0,11-0,30 RTF en CPU, 1 hilo** |
| Calidad publicada | DER 11-27 % | hereda pyannote | sin DER publicado en español |
| Duplica el motor de voz | no | **sí** (CTranslate2) | **no** (usa el mismo WAV) |
| Windows + Linux con el mismo código | sí, con un intérprete por sistema | sí, ídem | **sí, el mismo crate** |
| Licencia | MIT / CC-BY-4.0 según modelo | BSD-2 | Apache-2.0 (+ MIT de la segmentación) |
| Encaje con Silb | bajo | muy bajo | **alto** |

Para situar la RAM: con el modelo `small`, la app medida en `docs/EMPAQUETADO.md`
apartado 11 da **484,6 MiB de WorkingSet y 1.243,9 MiB de memoria privada**. Un
notetaker en CPU añade los dos modelos (35 MB) y lo que pida onnxruntime; el
pico real hay que medirlo con `Get-Process` como ya se hace en ese apartado. No
se pone una cifra inventada.

---

## 5. Recomendación

**Opción C, y con los modelos descargados aparte, no dentro del instalador.**

Tres razones, en orden de peso:

1. **No rompe lo que la app ya es.** Silb es un `.exe` nativo, sin webview, sin
   Python, con un solo motor de voz. La opción C añade una biblioteca al
   binario; A y B meten un intérprete de Python con su ecosistema dentro de la
   app.
2. **Es la única que va bien en los dos sistemas que se mantienen.** El mismo
   crate compila en Windows y en Linux (y ya se usa en Android, iOS y en el
   navegador). Las opciones A y B obligan a empaquetar y actualizar un Python
   por sistema y por arquitectura.
3. **No pide GPU.** La diarización es la parte lenta de un notetaker y en CPU va
   a 0,11-0,30 RTF. La transcripción ya tiene su camino CUDA/Vulkan; separar
   voces no necesita nada de eso.

Cómo se descarga: igual que hoy se bajan los modelos de whisper
(`src/transcribe.rs`, con progreso, comprobación de tamaño y ficheros `.part`).
El instalador base no cambia de tamaño; el notetaker se activa la primera vez
que el usuario graba una reunión, con un aviso del peso (~35 MB).

**Qué haría cambiar la decisión**, escrito para que se pueda comprobar:

- Si al medir con reuniones reales en español la separación es mala (intercambia
  hablantes a menudo), se puede **subir de modelo de huella** (ERes2Net large,
  110,7 MB) antes de cambiar de motor. Si aun así no llega, la salida no es
  meter Python: es dejar el notetaker como **módulo externo opcional** que llame
  a un pyannote instalado por el usuario, fuera del instalador y sin prometer
  que funcione.
- Si algún día se quiere GPU para diarizar, el camino es `SHERPA_ONNX_LIB_DIR`
  con la compilación CUDA, no reescribir nada.

**Lo que no se promete:** ningún porcentaje de acierto en español, ni un tiempo
exacto por hora de reunión en esta máquina. Ambas cosas se miden en el ticket de
implementación, con audios de verdad.

---

## 6. Qué NO se puede hacer sin un modelo extra

Esta es la parte que evita vender humo:

| Quiero... | ¿Con whisper.cpp solo? | Qué hace falta |
|---|---|---|
| Transcribir con marcas de tiempo | **Sí** (`set_no_timestamps(false)`) | nada |
| Cortar por silencios | **Sí** (VAD de Silero, ya descargado) | nada |
| Saber cuántas personas hablan y cuándo | **No** | segmentación + huella (6,6 + 28,2 MB) |
| Poner nombre a cada voz | **No** | huella de referencia por persona (opcional) |
| Reconocer a alguien entre reuniones | **No** | huella guardada + misma huella al agrupar |
| Separar dos personas que hablan a la vez | **No**, y con modelo tampoco bien | ver abajo |
| Resumen, decisiones y tareas | **No** | un modelo de lenguaje (`llama-server` o nube) |
| Grabar lo que suena en el equipo | **No** (no es un modelo) | bucle de retorno de WASAPI / monitor de PipeWire |

Sobre el atajo que suele aparecer en las búsquedas: whisper.cpp tiene un modo
llamado *tinydiarize* que marca cambios de turno, pero **solo existe el modelo
`small.en-tdrz`, solo en inglés, y marca `[SPEAKER_TURN]` sin decir quién es
quién**. No sirve para esto en español: no identifica personas, solo señala que
"aquí cambia la voz".

Sobre la voz solapada: incluso el mejor número publicado (VoxConverse 11,2 % de
error con pyannote) empeora mucho en conversaciones donde la gente se pisa
(CALLHOME 26,7 %). Un notetaker honesto tiene que **decir en la interfaz** que
dos personas hablando a la vez se pueden mezclar; no hay modelo local hoy que lo
resuelva bien.

---

## 7. Privacidad y consentimiento

Esto no es un adorno: una huella de voz identifica a una persona.

1. **La huella de voz es dato biométrico.** El Reglamento General de Protección
   de Datos define dato biométrico (art. 4.14) como el que sale de un
   tratamiento técnico relativo a características físicas o conductuales que
   permita **identificar de forma única** a alguien. Un vector de voz usado para
   reconocer a una persona encaja. Eso lo mete en la categoría especial del
   art. 9: hace falta consentimiento explícito u otra base legal.
   Consecuencias prácticas: guardar huellas es **opt-in**, se pueden borrar de
   una en una, y la app dice para qué sirven.
2. **Aviso a los participantes.** Antes de la primera grabación, un aviso claro
   ("se va a grabar y transcribir esta reunión") y un botón. Grabar sin avisar
   puede ser legal entre particulares en España y seguir siendo una mala idea:
   el diseño pide aviso siempre.
3. **El audio se borra por defecto al terminar.** Quedan `turns.jsonl` y
   `note.md`. Si el usuario quiere conservar el audio, se le dice cuánto ocupa
   ([apartado 2.6](NOTETAKER.html#26-cuánto-ocupa-una-reunión)).
4. **Nada sale del equipo.** Ni el audio, ni las huellas, ni las actas. Si el
   acta se hace con un proveedor de nube, se avisa en el mismo sitio donde se
   elige el proveedor, como ya hace `docs/CORRECCION-VOZ.md`.
5. **Sin telemetría.** Si en algún momento se prueba pyannote como módulo
   externo (opción A/B), hay que exportar `PYANNOTE_METRICS_ENABLED=0` antes de
   arrancarlo.

No se promete cifrado del disco: si el usuario quiere eso, ya lo tiene en el
sistema de ficheros (BitLocker, LUKS). Decirlo es más honesto que un cifrado
casero.

---

## 8. Cómo encajaría en el código (sin escribir código)

Para que el ticket de implementación no tenga que rediseñar nada:

| Fichero | Qué haría |
|---|---|
| `src/capture/mod.rs` (nuevo) | captura larga: escribir a disco según llega, dos pistas, tope de duración |
| `src/capture/loopback.rs` (nuevo) | bucle de retorno de WASAPI (Windows) y monitor de PipeWire (Linux) |
| `src/diarize.rs` (nuevo) | envolver `sherpa-onnx`: cargar los dos ONNX, diarizar un WAV, devolver tramos |
| `src/meeting.rs` (nuevo) | troceo por VAD, ventanas de 30 s, cruce con los tramos, escribir `turns.jsonl`, reanudar |
| `src/notetaker.rs` (nuevo) | orquestar: capturar → transcribir → diarizar → acta |
| `src/transcribe.rs` | parámetro para pedir marcas de tiempo; reutilizar la descarga de modelos para los ONNX |
| `src/domain/` | limpiar cada intervención con lo que ya hay (muletillas, rectificaciones) |
| `src/llm.rs` | acta desde `turns.jsonl` con el proveedor ya configurado |
| `src/paths.rs` | carpeta `meetings/` y `voices/` |
| `src/config.rs` | ajustes: aviso de grabación, borrar audio, pista del sistema sí/no |
| `src/ui/notetaker.rs` (nuevo) | lista de reuniones, transcripción con hablantes, renombrar, acta |
| `Cargo.toml` | dependencia `sherpa-onnx` con `features = ["static"]`, y una función `diarize` para poder compilar sin ella |
| `packaging/silb.iss` | **nada**: los modelos se descargan, no se empaquetan |

Orden de trabajo propuesto (cada uno un commit):

1. Captura larga + bucle de retorno, con un WAV de prueba. Sin diarizar.
2. Troceo por VAD y transcripción con marcas de tiempo → `turns.jsonl` sin
   hablantes (un solo `speaker_00`).
3. Diarización con sherpa-onnx y cruce → hablantes numerados.
4. Interfaz: lista, renombrar voces, borrar audio.
5. Acta con el modelo de lenguaje.
6. Huellas guardadas entre reuniones (opt-in, [apartado 7](NOTETAKER.html#7-privacidad-y-consentimiento)).

Los pasos 1 y 2 son la mitad del trabajo y no necesitan ningún modelo nuevo;
el 3 es el que añade los 35 MB.

---

## 9. Lo que este documento deja abierto

Cosas que hay que medir o decidir en el ticket de implementación, no aquí:

1. **Cuánto crece `silb.exe` con `static`.** Es lo primero: si se come el
   presupuesto del instalador, hay que pasar a `shared` (DLL al lado).
2. **RAM en reposo con los dos modelos cargados**, medida con `Get-Process` como
   en `docs/EMPAQUETADO.md` apartado 11.
3. **Tiempo real por hora de reunión en esta máquina**, con 2 y con 4 hilos.
4. **Calidad en español**, con al menos tres reuniones de verdad y hablantes
   distintos. Sin eso no se puede decir "funciona".
5. **Qué modelo de huella** (CAM++ 28,2 MB, WeSpeaker resnet34 25,3 MB o NeMo
   Titanet 38,4 MB): se elige midiendo, no por catálogo.
6. **Licencia de los ONNX convertidos** ([apartado 3.3](NOTETAKER.html#33-opción-c---huellas-de-voz-con-sherpa-onnx-rust-nativo)): confirmarla antes de empaquetar.
7. **Relación con E6** (transcripción casi en tiempo real): comparten la captura
   larga, así que conviene hacer E6 primero y reutilizar. Este documento no
   cambia el estado de E6.

---

## 10. Fuentes

Consultadas el 14/12/2026.

1. pyannote, `speaker-diarization-3.1` (Hugging Face): licencia MIT, `gated:
   auto`, pesos en repos aparte - <https://huggingface.co/pyannote/speaker-diarization-3.1>
2. pyannote, `speaker-diarization-community-1` (Hugging Face): CC-BY-4.0, banco
   de pruebas de septiembre de 2025 con el DER por corpus (AMI, DIHARD 3,
   VoxConverse, CALLHOME) y tamaños de los tres ficheros -
   <https://huggingface.co/pyannote/speaker-diarization-community-1>
3. `pyannote.audio`, README del repositorio: tabla de velocidad real (31 s/h en
   AMI y 37 s/h en DIHARD 3, en una H100 de 80 GB) y sección de telemetría -
   <https://github.com/pyannote/pyannote-audio>
4. `pyannote/segmentation-3.0` (5 905 440 B) y
   `pyannote/wespeaker-voxceleb-resnet34-LM` (26 645 418 B): API de Hugging Face
   (`/api/models/...`, campo `siblings`).
5. Tamaños de ruedas de Python: PyPI JSON de `torch` 2.15.0, `torchaudio`
   2.11.1, `pyannote.audio` 4.2.0, `whisperx` 3.8.6, `faster-whisper` 1.2.1,
   `ctranslate2` 4.9.3, `sherpa-onnx` 2.0.4 - <https://pypi.org/pypi/torch/json>
6. WhisperX, README: 70× tiempo real con `large-v2`, menos de 8 GB de VRAM,
   límites declarados - <https://github.com/m-bain/whisperX>
7. whisper.cpp, README: tabla de memoria por modelo y VAD de Silero (864 KB) -
   <https://github.com/ggml-org/whisper.cpp>
8. sherpa-onnx, diarización: configuración y tiempos por fichero con 1 hilo -
   <https://k2-fsa.github.io/sherpa/onnx/speaker-diarization/models.html>
9. sherpa-onnx, ejemplo oficial en Rust:
   `rust-api-examples/examples/offline_speaker_diarization.rs` -
   <https://github.com/k2-fsa/sherpa-onnx>
10. sherpa-onnx, releases `speaker-segmentation-models` (6,6 MB) y
    `speaker-recongition-models` (huellas, 25,3-110,7 MB): API de GitHub, campo
    `size` de cada asset.
11. sherpa-onnx 2.0.4 en crates.io: modos `default`/`shared`/`static` y
    `build.rs` que descarga la librería nativa -
    <https://crates.io/crates/sherpa-onnx>
12. Licencias de los proyectos de origen: `k2-fsa/sherpa-onnx`,
    `modelscope/3D-Speaker`, `wenet-e2e/wespeaker`, `NVIDIA/NeMo` (todas
    Apache-2.0), API de GitHub.
13. Microsoft, *Loopback Recording* (WASAPI) -
    <https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording>
14. Reglamento (UE) 2016/679 (RGPD), art. 4.14 y art. 9 -
    <https://eur-lex.europa.eu/eli/reg/2016/679/oj>
15. Medición de memoria de la app con el modelo `small`: `docs/EMPAQUETADO.md`
    apartado 11 (484,6 MiB WorkingSet, 1.243,9 MiB privada).
