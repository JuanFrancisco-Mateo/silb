# Privacidad de Silb

Resumen corto y comprobable de qué hace Silb con tu voz y tu texto. Todo lo que
se afirma aquí se puede mirar en el código y en `Cargo.toml`.

## Por defecto no sale nada de tu equipo

La transcripción la hace whisper.cpp en tu ordenador. La corrección con IA viene
**apagada de serie** (modo *Desactivada*) y el limpiado de muletillas y el
diccionario son reglas locales: no llaman a nadie. Una instalación nueva no
manda ni una letra a ningún modelo hasta que tú enciendas un modo de IA.

## Los tres modos de IA y qué envía cada uno

Se eligen en Ajustes → Corrección IA.

| Modo | Qué hace | Qué sale del equipo |
|------|----------|---------------------|
| **Desactivada** (por defecto) | El dictado se escribe tal cual. | Nada. |
| **Corrección** | La IA arregla las auto-correcciones que dices en voz alta ("digo X"). | Solo los turnos que el clasificador local marca como corrección, al servidor que tengas elegido (por defecto `127.0.0.1`, llama.cpp en tu equipo). |
| **Reescritura** | La IA reescribe el turno entero, limpio y puntuado. | Todos los turnos, al servidor elegido. |

Con el proveedor *Local* (el de serie) el servidor es llama.cpp en tu propia
máquina: no hay internet de por medio. Solo si eliges *Custom* (un servidor
tuyo) o *Cloud* (OpenAI) el texto viaja fuera, y lo eliges tú a mano. El pie de
la ventana lo recuerda: "Transcripción local · nada sale de tu PC", y cambia a
"la corrección IA usa la nube" cuando de verdad se está usando.

## Tus datos se quedan en tu equipo

- Ajustes (`config.json`), diccionario (`dictionary.json`) y el registro
  (`whispr-open.log`) viven en `%APPDATA%\whispr-open`. No hay base de datos
  remota.
- El diccionario y la configuración de la interfaz se exportan e importan a
  JSON desde Ajustes, para copia de seguridad o para llevar tus ajustes a otro
  PC. El fichero lo escribes tú donde quieras: nada se sube a un servicio.

## Lo que Silb no tiene

- **Sin telemetría, sin analytics**: ninguna dependencia de analítica en
  `Cargo.toml` y ningún envío de uso.
- **Sin cuentas ni inicio de sesión**: la app no pregunta quién eres.
- **Sin comprobación de fondo**: no mira versiones al arrancar, ni mientras
  dictas, ni cada cierto tiempo. Solo cuando pulsas el botón (ver abajo).

## Actualizaciones

Desde Ajustes → Actualizaciones puedes buscar una versión nueva e instalarla, y
nada de eso ocurre si no lo pides:

- **"Buscar actualizaciones"**: pide la lista de releases a `api.github.com` una
  vez y la compara con tu versión. Ni telemetría ni comprobaciones periódicas.
- **"Descargar e instalar"**: baja el instalador (`silb-<v>-setup.exe` y su
  `.sha256`) de `github.com` a una carpeta local de la app, comprueba el SHA-256
  publicado contra el del fichero descargado **antes** de ejecutarlo y, si no
  cuadra, lo borra y te avisa: no se ejecuta.
- Eso es todo lo que sale del equipo por esta vía: la lista de releases y los dos
  ficheros. No se envía nada tuyo (ni voz, ni texto, ni identificador).

El diseño completo está en [`ACTUALIZACIONES.md`](ACTUALIZACIONES.html) y la guía
de uso en [`GUIA-USUARIO.md`](GUIA-USUARIO.html).

## Lo único que usa internet, y solo si lo pides

- Descargar modelos (whisper.cpp y GGUF de llama.cpp, desde HuggingFace) cuando
  pulsas descargar en Ajustes, o descargar `llama-server.exe` del proyecto
  llama.cpp.
- Hablar con el servidor de corrección, si eliges *Custom* o *Cloud*.
- Buscar e instalar una actualización, cuando pulsas los botones de Ajustes →
  Actualizaciones (arriba).
- Nada más: ni latidos ni comprobaciones de fondo.
