# Guía de usuario - Silb

Versión: 0.7.1 · Última revisión: 23/12/2026 (actualizar Silb desde Ajustes,
sección 11; antes: 29/10/2026, tres modos de IA y modo
Reescritura, sección 3.4; antes: 24/09/2026, secciones de la ventana principal,
imágenes propias que ya no se pierden al vaciar Descargas y dónde está el
registro; antes: 11/09/2026, colores editables) y la especificación
`docs/CORRECCION-VOZ.md`.

Silb es un dictado por voz local: hablas, la app transcribe y escribe el texto
donde tengas el cursor. Además, **corrige lo que dices mientras dictas**: si te
equivocas, lo arreglas hablando. Y si prefieres tocar el texto con el teclado,
**la nota se puede editar a mano** antes de mandarla.

---

## 1. Empezar

1. Arranca `silb.exe` (`target\release\silb.exe`).
2. Espera a la pantalla de carga: la primera vez descarga el modelo de voz
   (~75 MB tiny / ~142 MB base / ~466 MB small) y, si la corrección con IA está
   activada, arranca el servidor de IA local (la primera carga tarda unos
   segundos).
3. Mira el aviso de estado bajo la cabecera:
   - `● Corrección IA: activa · <modelo>` (verde) → listo para corregir. En modo
     Reescritura la etiqueta dice `● Reescritura IA: activa · <modelo>`.
   - `○ … inactiva — <motivo>` (ámbar) → dicta igual, sin corregir.
   - `○ Corrección IA: apagada — actívala en Ajustes` (gris) → elige
     Desactivada / Corrección / Reescritura en Ajustes → Corrección IA.
4. La ventana tiene **dos secciones** en la barra de arriba: **Dictado** (el día
   a día: micrófono, medidor y tu nota) y **Ajustes** (todo lo demás). La sección
   activa va marcada con `●`. Cambiar de sección no pierde nada de lo que hayas
   escrito.

## 2. Dictar

1. Pulsa **Ctrl+Shift+D** (o el botón ● Grabar). Suena un "clic".
2. Habla con naturalidad. La barra del micrófono dibuja el **pico** del turno
   (`pico N%`) y te avisa ahí mismo si algo va mal: "pico al máximo: el micrófono
   puede estar saturando" o "sin señal del micrófono: ¿está silenciado?".
3. Vuelve a pulsar **Ctrl+Shift+D** (o suelta). La app transcribe y escribe el
   texto en la app que tenga el foco (Slack, Notion, VS Code...).

Si "Autoinyectar" está desactivado, el texto se queda en la ventana de Silb y
puedes usar "Escribir en app" o "Copiar".

## 3. Corregir hablando (lo importante)

La app entiende dos maneras de corregirte, y las dos funcionan sin tocar nada
más: sigues dictando y te corriges en voz alta.

### 3.1 Corregirte sobre la marcha (mismo chorro de voz)

Dices algo y te arreglas en la misma frase - lo que sobra es el error:

> "que calor que hace en murcia **digo cartagena**"
> → escribe: *que calor que hace en cartagena*

Frases que reconoce:
- **digo X / diga X / dime X**: "el cliente es Acme **quiero decir** Microsoft"
- **quiero decir X / quise decir X / mejor dicho X**: "quedamos a las tres,
  **mejor dicho** a las cuatro"
- **en vez de / en lugar de**: "voy a las tres **en vez de** las cuatro"
- **mejor X que Y / no X sino Y**: "no el martes **sino** el jueves"

Regla mental: di la versión mala, di la palabra con la que te corriges, di la
versión buena. La app quita esa palabra y lo que la rodea.

### 3.2 Corregir el turno anterior (cross-turn)

Te refieres a lo que acabas de dictar:

> "la reunión es a las **4** en punto" → al siguiente turno: "**no no lo
> último está mal, es 2 en vez de 4**"
> → el texto queda: *la reunión es a las 2 en punto*

Frases que reconoce:
- **no / mal / me equivoqué** + referencia al texto: "no, eso no, era 5"
- **referencias** a lo anterior: "lo último", "ese número", "la última frase"
- **verbos de corrección**: "corrige", "cambia", "pon", "quita", "borra"
- **número + en vez de**: "es 2 en vez de 4"

### 3.3 Si la corrección no se aplica

La corrección con IA antepone no perder texto: ante la duda, **escribe lo que has
dictado sin corregir** (con las palabras de la corrección incluidas). Motivos
habituales:

| Síntoma | Causa probable | Qué hacer |
|---|---|---|
| Inserta "digo X" literalmente | El clasificador no vio señal clara, o el LLM no llegó a tiempo | Repite la corrección más explícita ("no, quería decir X") o revisa el chip de estado |
| El chip dice "inactiva - ..." | Server LLM no disponible | Ajustes → Corrección IA → Server LLM (o activa la corrección) |
| Corrige a veces, otras no | Sensibilidad del clasificador (default 50) | Sube **Sensibilidad** en Ajustes avanzados para que enrute más casos al LLM |
| Se inserta sin corregir tras esperar | Se agotó el tiempo de espera (25 s por defecto) | Sube **Espera máx. (s)** en Ajustes avanzados |
| El modelo devolvió un resumen | La protección contra respuestas recortadas lo descartó | Nada: se mantiene tu texto original (nunca se pierde) |

Si prefieres decidir tú antes de aplicar nada: Ajustes → Corrección IA →
"Confirmar antes de aplicar" (enseña "Aplicar / Descartar"). Hay "Deshacer ↩" de
1 nivel por si una corrección se aplicó mal.

### 3.4 Modo Reescritura: la IA escribe el turno entero

Hasta la 0.7.0 la IA solo entraba cuando veía una corrección. Desde la **0.7.1**
hay **tres modos** en Ajustes → Corrección IA:

| Modo | Qué hace |
|---|---|
| **Desactivada** | El dictado se escribe tal cual. |
| **Corrección** | Solo arregla las auto-correcciones ("digo X"). Es lo de las secciones 3.1 y 3.2. |
| **Reescritura** | Reescribe el turno entero: limpio, puntuado, sin muletillas ni auto-correcciones. |

Con **Reescritura** puedes hablar de corrido y sin cuidado:

> "La verdad es que me duele mucho la cabeza y bueno el otro día allá por el 84
> me comí una pizza y la verdad que fue una experiencia totalmente increíble
> digo una experiencia totalmente asombrosa"
> → escribe: *Me duele mucho la cabeza. El otro día, allá por el 84, me comí una
> pizza y fue una experiencia totalmente increíble, una experiencia totalmente
> asombrosa.*

Lo que necesitas saber:

- **Modelo recomendado: Qwen3-4B-Instruct-2507** (~2,4 GB), que ya sale en la
  lista de modelos de Ajustes. Se descarga con el mismo botón **Descargar**. Los
  modelos pequeños (Qwen2.5-0.5B, Llama 3.2 1B, Qwen2.5-1.5B) valen para
  Corregir, pero al reescribir devuelven el texto sin tocar o una lista de
  reglas: si pones Reescritura con uno de ellos, Ajustes te lo avisa.
- **Tarda un poco en cada turno** (0,37-0,53 s medidos con Qwen3-4B en una RTX
  4070). Es el precio de que el modelo lea siempre el turno entero.
- **No resume**: si la respuesta se queda a menos de la mitad de las palabras del
  dictado, se descarta y se escribe lo que dijiste. El panel dirá que se mantuvo
  el texto original.
- **Los números dichos con palabras** ("tres mil", "cuarenta y ocho") no los
  vigila la protección numérica: ahí el modelo puede escribir "X o Y" con una
  disyuntiva que no dijiste. Con cifras en dígitos ("83 digo 84") la protección
  se aplica antes del modelo y el resultado es el bueno.
- El cambio de modo **no rompe tu configuración**: quien venía con la corrección
  encendida se queda en *Corrección*, y quien la tenía apagada, en *Desactivada*.

## 4. Corregir a mano (la nota es editable)

El panel central de la ventana es un **editor de texto**: haz clic y corrige lo
que quieras con el teclado, como en cualquier nota.

- **Editar y seguir dictando no se pisan**: cada turno nuevo se añade al final de
  lo que ya hayas corregido a mano.
- **Copiar** confirma con un "✓ Copiado" breve en el propio botón. Si el
  portapapeles falla, verás el error en el panel superior.
- **Limpiar** pide confirmación ("¿Borrar la nota? Sí / No") y el borrado se
  puede deshacer con "↩ Deshacer borrado" durante el turno siguiente.
- La corrección por voz ("no, era X") sigue funcionando sobre lo último de la
  nota, incluido lo que hayas editado a mano.

Si "Autoinyectar" está desactivado, el texto se queda en la ventana de Silb y
puedes usar "Escribir en app" o "Copiar".

## 5. Diccionario personal

Para jerga, siglas y nombres propios (nombres de la empresa, palabras en inglés...):
Ajustes → Diccionario. Cada entrada es una palabra que Whisper no transcribe bien
y que la app intenta respetar al dictar.

## 6. Personalizar la apariencia (paleta)

Ajustes → Apariencia → Paleta te da control total sobre los colores de la app.
Cada campo se puede editar por separado o puedes usar un preset de un clic.

### 6.1 Presets

Cinco combinaciones listas para los dos modos:

- **Violeta (oscuro por defecto)**: el aspecto de Silb tal como se
  distribuye.
- **Grafito (cian sobrio)**: tono grafito con acento cian; para leer mucho rato,
  poco llamativo.
- **Claro (violeta)**: el modo claro con acento violeta.
- **Bosque (verde sobre crema)**: verde sobre fondo crema; ambiente cálido,
  lectura sin reflejos.
- **Oceánico (azul sobre tinta)**: azul profundo sobre tinta oscura; alternativa
  al grafito en oscuro, o azul sobre blanco en claro.

Cada preset reemplaza los 12 campos. Si después afinas uno o dos, el resto del
preset se mantiene.

### 6.2 Campos editables (12)

Cada fila tiene un campo hex (`#RRGGBB` o `#RGB`, en mayúsculas o minúsculas, con
o sin `#`), una muestra del color actual y un botón "Restaurar" que devuelve ese
campo al valor por defecto del modo activo. Los 12 campos:

| Etiqueta              | Qué controla                                            |
|-----------------------|---------------------------------------------------------|
| Fondo de ventana      | Color de fondo de la ventana principal.                 |
| Tarjetas / inputs     | Color de las tarjetas y de los campos de texto.         |
| Hover / superficies 2 | Fondo al pasar el cursor sobre elementos.               |
| Texto principal       | Color principal del texto. Mide ≥ 4.5:1 sobre fondo.   |
| Texto atenuado        | Texto secundario (labels, pistas). Mide ≥ 4.5:1.        |
| Acento                | Color de marca (botones primarios, foco, Checks).       |
| Acento (hover)        | Acento al pasar el cursor sobre el botón primario.      |
| Acento (texto)        | Acento usado como texto normal (≥ 4.5:1 sobre fondo).   |
| Ok                    | Estados correctos (verde).                              |
| Aviso                 | Estados de aviso (ámbar).                               |
| Error                 | Estados de error (rojo).                                |
| Bordes                | Bordes sutiles de tarjetas y separadores.               |

Si el hex que escribes no vale, la app **lo ignora y usa el valor por defecto**
(no rompe la interfaz, no saca una ventana de error). Al pulsar "Aplicar" el
valor se guarda en `config.json`.

### 6.3 Aviso de contraste

Al editar Texto principal o Texto atenuado, la fila enseña en ámbar la relación
de contraste WCAG medida contra el fondo activo. Si baja de 3:1, sale un aviso
"⚠ Contraste X.XX:1 (texto sobre fondo, mínimo WCAG 3:1). Se aplica
igualmente; ajusta hex o restaura el campo". **No te bloquea**: solo avisa,
porque hay casos legítimos (modo claro experimental, demostraciones).

### 6.4 Importar / Exportar JSON

- **Exportar JSON...**: escribe un fichero `.json` con los colores actuales ya
  resueltos (los 12 campos con su valor por defecto aplicado si los habías dejado
  en blanco). Pensado para compartir.
- **Importar JSON...**: lee un fichero y **mezcla** sus campos con tus colores
  actuales: un campo que venga en el JSON pisa el tuyo, uno que no venga se
  mantiene. Así puedes compartir una paleta parcial (por ejemplo, solo el acento)
  sin perder tus ajustes.

Formato del JSON (los 12 campos; los que falten se mantienen al importar):

```json
{
  "bg": "#17181C",
  "surface": "#1F2026",
  "surface_alt": "#272830",
  "text": "#F7F6F3",
  "dim": "#9A9AA3",
  "accent": "#7C6CFF",
  "accent_hover": "#8F82FF",
  "accent_text": "#8F82FF",
  "ok": "#3FB95F",
  "warn": "#F5A623",
  "err": "#EB5757",
  "border": "#2E3038"
}
```

### 6.5 Imágenes propias (fondo y burbuja)

Ajustes → Apariencia → Imágenes te deja poner tu propio material visual. Tres
controles, todos opcionales e independientes:

- **Fondo de la ventana**: una imagen fija (PNG/JPG/BMP/GIF/WebP/TIFF). Se estira
  para cubrir la ventana. Si la ruta no existe o el formato no se puede leer, la
  app vuelve al fondo del tema (no se queda en negro).
- **Sprite de la burbuja**: una imagen fija que sustituye el círculo violeta de la
  burbuja flotante. La grabación (punto blanco) y la corrección con IA (etiqueta
  "IA") se siguen viendo encima del sprite.
- **Frames de animación**: una carpeta con PNGs (u otro formato admitido) que se
  van cambiando como animación de la burbuja. Orden alfabético; al llegar a la
  última vuelve a la primera. La velocidad (FPS) la eliges tú con un control
  (1-30, por defecto 12). Si la carpeta está vacía, la animación pasa al sprite
  fijo o al dibujo normal.

**Cómo se eligen**: "Elegir..." abre el diálogo nativo de Windows. Al elegir, la
app **copia** tu material a su carpeta de datos
(`%APPDATA%\whispr-open\assets\`) y guarda ESA copia en `config.json`: puedes
vaciar Descargas sin perder la personalización (antes se guardaba la ruta al
fichero original y la personalización desaparecía sin avisar). Se aplica al
momento. "Quitar" limpia la ruta y vuelve al aspecto original. Si la ruta
guardada ya no existe (por ejemplo, porque borraste la copia a mano), la app lo
apunta en el registro ("asset desaparecido, cayendo al tema"), vuelve al aspecto
del tema sin romperse y no deja la ruta muerta en la configuración.

**GIF/WebP animado nativo**: iced 0.13 no lo admite (comprobado en
`docs/UI-FUTURA.md`, apartado 7). Por eso la animación aquí se hace cambiando frames PNG:
pierdes la comodidad de un único fichero, pero ganas control fino sobre la
velocidad y el orden. Cuando la app pase a iced 0.14+, este control se sustituirá
por el del propio framework.

## 7. Si algo va mal

- **El texto no se escribe en la otra app**: comprueba que "Autoinyectar" está
  activo y que la app de destino tiene el foco. Si tienes un filtro por título de
  ventana (`inject_window_filter`), el título debe contenerlo. Si no había
  NINGUNA ventana con el foco, el texto se queda copiado en el portapapeles con
  un aviso: pégalo tú donde quieras.
- **El micrófono se desconecta a mitad de una nota**: la app corta el turno sola,
  transcribe lo que oyó hasta ese momento y te avisa. Vuelve a conectar el micro y
  sigue dictando: no hace falta reiniciar.
- **Quieres ver qué ha decidido la app**: el registro está en
  `%APPDATA%\whispr-open\whispr-open.log` (apunta cómo se clasificó y por dónde
  fue cada turno) y **Ajustes → Avanzado** te enseña su ruta exacta con un botón
  "Abrir carpeta del registro". El fichero **va rotando solo**: al pasar de 1 MB
  pasa a `.1` y el `.1` a `.2`, así que nunca crece sin freno. Los detalles muy
  finos (cada movimiento al arrastrar la burbuja) solo se escriben si arrancas la
  app con la variable de entorno `WHISPR_DEBUG=1`.
- **La corrección consume memoria**: si apagas la corrección con IA, el modelo se
  descarga de la RAM/VRAM. Al salir de la app, el servidor de IA se cierra solo
  (no queda ningún `llama-server.exe` suelto).
- **Doble clic en el exe con la app ya abierta**: sale un aviso ("Ya hay otra
  instancia...") y la segunda copia se cierra sola: el atajo global no se duplica
  ni se roba.
- **Informes de fallo útiles**: versión del binario, aviso de estado y el trozo
  del registro del turno que falló.

El pie de la ventana recuerda siempre dónde está tu voz: "Transcripción
local · nada sale de tu PC". Si activas la corrección en la nube, el pie lo dice
("la corrección IA usa la nube") - nunca te promete una privacidad que no estás
usando.

## 8. Referencias

- Configuración de Local/Custom/Cloud: `docs/SETUP.md`.
- Diseño del corrector: `docs/CORRECCION-VOZ.md`.
- Configuración avanzada (`config.json`): README → Configuración avanzada.
- Qué sale de tu PC y qué no: `docs/PRIVACIDAD.md`.

## 9. La IA viene apagada de serie

Desde esta versión, una instalación nueva arranca con la corrección con IA
**Desactivada** y no envía nada a ningún modelo hasta que la enciendes en
Ajustes → Corrección IA. Si ya tenías la corrección o la reescritura
seleccionadas en tu `config.json`, se respetan tal cual: este cambio no toca lo
guardado. Si tenías un `config.json` tan viejo que no traía ningún ajuste de IA,
ahora se queda como Desactivada; activa el modo que quieras en Ajustes →
Corrección IA.

## 10. Sin GPU: Silb usa CPU

El instalador elige entre tres binarios (CUDA, Vulkan y CPU) según la GPU del
equipo. Si no hay GPU utilizable -o si se instala a propósito con
`/FORCECPU`-, la app funciona igual, pero dicta con la CPU: la transcripción
puede no seguir el tiempo real (tarda más de lo que dura el habla).

- En la pantalla **Dictado** sale el aviso "Sin GPU: Silb usa CPU y puede no
  seguir el tiempo real. En Ajustes → Avanzado se ve el backend.". Es solo un
  aviso: no bloquea el dictado. Con CUDA o Vulkan no aparece.
- Para saber qué backend usa el binario instalado: **Ajustes → Avanzado**, fila
  "Backend de transcripción" (`cpu`, `cuda` o `vulkan`). El registro también lo
  anota al cargar el modelo ("backend compilado: cpu").
- Si el equipo tiene GPU NVIDIA o AMD/Intel y sale `cpu`, seguramente se
  instaló el binario de CPU o faltan los controladores: reinstalar con el
  instalador normal y reiniciar suele resolverlo (ver `docs/EMPAQUETADO.md`).

## 11. Actualizar Silb

Ajustes → **Actualizaciones** te dice qué versión tienes y si hay otra más nueva
publicada en GitHub.

1. Pulsa **"Buscar actualizaciones"**. La app pide la lista de releases a GitHub
   una sola vez y contesta: al día, qué versión nueva hay (con sus notas) o el
   error si no hay conexión. No comprueba versiones por su cuenta: solo cuando
   pulsas tú el botón.
2. Si hay versión nueva, pulsa **"Descargar e instalar"**. Verás el progreso en
   MB (descargado sobre el total) y la ventana sigue respondiendo mientras baja:
   la descarga va en segundo plano.
3. Al acabar la descarga, la app comprueba que el SHA-256 del instalador coincide
   con el publicado en la release. Si no coincide, borra el fichero y te avisa:
   el instalador no se ejecuta.
4. Si coincide, **Silb se cierra** para que el instalador pueda reemplazar el
   programa; la instalación va en silencio, sin ventanas ni preguntas. Cuando
   termina, **vuelve a abrir Silb** desde su acceso directo o el menú Inicio (el
   instalador en silencio no relanza la app por su cuenta).

Avisos:

- **Dictado en marcha**: si estás grabando o en medio de un turno, la app no
  lanza el instalador y te pide que termines el dictado antes de actualizar.
- **Binarios sin firmar**: la 1.0 aún no va firmada, así que Windows puede pedir
  confirmación al ejecutar el instalador (ver `docs/FIRMA.md`).
- **Linux**: desde la app no se instala nada. La sección de Actualizaciones solo
  lleva a la página de Releases y te bajas el AppImage a mano.
- **Instalación con CUDA**: si tienes el pack CUDA (el que baja el instalador
  online), el instalador normal **conserva la carpeta `cuda\`** y su runtime: el
  servidor de IA la sigue usando con la GPU, así que ni la actualización ni una
  reinstalación normal la borran (ver `docs/EMPAQUETADO.md`).
- **Sin GPU o con el exe portable**: el `.exe` suelto no se actualiza desde
  Ajustes; se sigue bajando a mano como siempre.
