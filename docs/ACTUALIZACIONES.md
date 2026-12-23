# Actualizaciones dentro de la app - diseño y contrato

Estado: contrato cerrado el 23/12/2026 (tarjeta E18). Este documento fija qué se
hace y la API exacta que usan el núcleo (`src/update.rs`, E19), Ajustes (E20),
la revisión (E21) y el resto de la documentación (E22).

Hasta la 0.9.1, actualizar era mirar GitHub Releases y bajarse el instalador a
mano. La 0.9.2 publica `silb-<v>-setup.exe` y su `silb-<v>-setup.exe.sha256` en
cada release, así que la app puede comprobar si hay versión nueva, bajar el
instalador verificado y lanzarlo. El límite conocido es que los binarios aún no
van firmados (ver [FIRMA.md](FIRMA.md)).

## La respuesta en una línea

**Botón manual en Ajustes → Avanzado → "Actualizaciones": pide la lista de
releases a GitHub, se queda la versión publicada más alta (semver, pre-release
incluidas si son mayores), baja `silb-<v>-setup.exe` y su `.sha256`, comprueba
el hash y, solo si cuadra, lanza el instalador en silencio y cierra la app; la
app no se reabre sola.**

Nada se instala sin que el usuario pulse "Descargar e instalar". No hay
comprobación de fondo, ni al arrancar, ni telemetría.

---

## 1. Fuente: la lista de releases

Una sola petición, solo al pulsar "Buscar actualizaciones":

```
GET https://api.github.com/repos/JuanFrancisco-Mateo/silb/releases?per_page=20
```

- **Se usa la lista, no `/releases/latest`.** `/releases/latest` ignora las
  pre-release y este proyecto publica pruebas como pre-release (la 0.9.1 lo
  era). Además elige la más reciente por fecha, no la mayor por versión.
- **Canal único:** todas las releases publicadas (`draft=false`) cuyo tag sea
  `v` seguido de una versión semver `X.Y.Z` o `X.Y.Z-pre` (por ejemplo
  `v0.9.2` o `v1.0.0-rc.1`). Cualquier otro tag no es una release de Silb y se
  ignora (por ejemplo `cuda-runtime-12`).
- **Una pre-release cuenta si su versión es mayor según semver.** Con la 0.9.2
  instalada, `1.0.0-rc.1` es una actualización (es mayor que `0.9.2`); con
  `1.0.0-rc.1` instalada, `1.0.0` también lo es (`1.0.0-rc.1` < `1.0.0`). Con
  `1.0.0` instalada, `1.0.0-rc.1` no lo es.
- **La release tiene que traer los dos assets**: `silb-<v>-setup.exe` y
  `silb-<v>-setup.exe.sha256`, con `<v>` sin la `v` del tag (0.9.2 →
  `silb-0.9.2-setup.exe`). Si falta uno, la release se ignora aunque sea más
  nueva (la 0.9.0 no tenía `.sha256`, así que no cuenta como actualización
  automática).
- **Ganadora:** la de versión más alta que cumpla lo anterior. Si dos releases
  publican la misma versión, se queda la primera que aparezca en la lista. Solo
  se avisa si esa versión es estrictamente mayor que la instalada; igual o
  menor es "al día".
- **Notas**: se muestran las notas de la release ganadora tal como las publica
  GitHub (el campo `body`).
- **Red**: `ureq`, con `User-Agent` (GitHub lo exige) y tope de 15 s. El JSON se
  parsea con `serde_json` (ya es dependencia). La API sin autenticar permite 60
  peticiones por hora e IP; como solo se pide al pulsar el botón, no es un
  problema. El resultado no se guarda en disco: es estado de la ventana.
- Un fallo de red, un HTTP distinto de 200 o un JSON que no es una lista de
  releases son `Err(mensaje)`: la interfaz lo enseña y no rompe nada.

## 2. Comparación de versiones (semver)

Formato `X.Y.Z[-pre]`, comparado sin dependencias nuevas (el parser vive en
`src/update.rs`):

1. Se comparan `X`, `Y` y `Z` como números (`0.9.10` > `0.9.2`; `0.10.0` >
   `0.9.2`), no como texto.
2. Con el mismo `X.Y.Z`, una versión sin `-pre` es mayor que cualquier
   pre-release suya: `1.0.0-rc.1` < `1.0.0`.
3. Entre dos pre-release con el mismo `X.Y.Z`, se comparan los identificadores
   separados por puntos, de izquierda a derecha: los numéricos por valor, los
   alfabéticos en orden ASCII, un numérico es menor que uno alfabético y, si
   todo lo anterior empata, gana el que tiene más identificadores
   (`1.0.0-rc.1` < `1.0.0-rc.2`, `1.0.0-rc` < `1.0.0-rc.1`).
4. Igualdad exacta (ignorando una `v` delante, si la hay) devuelve igual.

Fuera de esto no se inventa nada: la metadata de compilación (`+...`) no se usa.

## 3. Qué se descarga y cómo se comprueba

- **Instalador**: `silb-<v>-setup.exe`, el instalador normal (~21 MB). Lleva
  CPU y Vulkan dentro y, si el equipo es NVIDIA, baja y aplica el pack CUDA en
  su propia instalación. No se usa el instalador online total
  (`silb-<v>-online-setup.exe`).
- **Hash**: `silb-<v>-setup.exe.sha256` de la misma release. Formato de
  `sha256sum`: el hash de 64 caracteres hexadecimales y el nombre del fichero.
  `sha256_esperado` toma la primera palabra y exige que sean 64 hex; si no,
  error.
- **Destino**: `%LOCALAPPDATA%\whispr-open\updates\`. La app crea la carpeta si
  falta y sobrescribe lo que hubiera de un intento anterior. No hay reanudación
  ni caché entre intentos.
- **Verificación siempre antes de ejecutar**: se calcula el SHA-256 del
  instalador bajado y se compara con el esperado (en minúsculas). Si no cuadra,
  se borra el instalador (y no se lanza nada), se devuelve error y la interfaz
  lo dice. Tampoco se devuelve la ruta del instalador si la descarga falla a
  medias: se borra el fichero a medias.
- **Progreso**: la descarga del instalador avisa por `progreso(bytes_bajados,
  Option<total>)`. El total sale de `Content-Length`; si GitHub no lo manda es
  `None` y la interfaz enseña solo los MB bajados. Los avisos no son por cada
  byte: basta con unos cuantos al segundo (por ejemplo cada 1 %).
- **HTTPS**: tanto `api.github.com` como los assets de `github.com` van por
  HTTPS; la descarga del asset sigue la redirección de GitHub a su servidor de
  ficheros. Solo se aceptan las URLs `https` que devuelve la propia API en
  `browser_download_url`.
- **Lo que no se comprueba**: no hay verificación Authenticode ni de firma. Los
  binarios no están firmados todavía; el SHA-256 publicado en la misma release
  y servido por HTTPS es la comprobación de integridad disponible. El plan de
  firma es el de [FIRMA.md](FIRMA.md).

## 4. Cómo se aplica la actualización

1. El usuario pulsa "Descargar e instalar" con una versión nueva ya encontrada.
2. La descarga y la verificación van en un hilo aparte (la ventana sigue
   respondiendo). Al terminar bien, se llama a `lanzar_instalador` con la ruta
   del instalador verificado.
3. `lanzar_instalador` en Windows ejecuta el setup con
   `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART` y no espera a que termine
   (`spawn`); fuera de Windows devuelve `ErrorKind::Unsupported`. Justo
   después la app se cierra por su camino normal. Si `spawn` falla, la app
   sigue abierta y enseña el error (el instalador verificado se queda en la
   carpeta de descargas para reintentar).
4. En silencioso, Inno Setup cierra Silb si aún estuviera abierta (el mismo
   efecto que `/CLOSEAPPLICATIONS`), sin enseñar preguntas. Instala sobre la
   misma carpeta (`%LOCALAPPDATA%\Programs\Silb`, por usuario, sin UAC) sin
   desinstalar antes: no borra los ficheros que no son suyos (por ejemplo
   `vendor\llama\cuda\` de una instalación CUDA anterior) y vuelve a detectar la
   GPU para dejar el binario que toque (CUDA, Vulkan o CPU).
5. **La app no se relanza sola.** El paso final del instalador lleva
   `skipifsilent`, así que en silencioso no arranca nada; y Silb no está
   registrado en `RegisterApplicationRestart`, así que Windows tampoco lo
   reabre al cerrarse por la instalación. La abre el usuario cuando quiere
   (menú Inicio o acceso directo).
6. **No se lanza con un dictado en marcha.** Si se está grabando o hay un turno
   a medias, el botón no descarga ni lanza: se avisa "termina el dictado antes
   de actualizar". La interfaz avisa antes de empezar de que la app se cerrará
   para instalar.

Límites de este camino:

- Los binarios no van firmados (ver [FIRMA.md](FIRMA.md)); SmartScreen puede
  pedir confirmación la primera vez, igual que al instalar a mano.
- Solo actualiza hacia adelante. No hay vuelta atrás ni reinstalar una versión
  anterior desde la app.
- No hay botón de cancelar durante la descarga; si se cierra la app, la
  descarga se corta y el siguiente intento vuelve a empezar.
- Solo en Windows. El instalador online total, el AppImage de Linux y el
  portable no se actualizan por aquí.

## 5. Interfaz: Ajustes → Avanzado → "Actualizaciones"

La sección nueva vive en Ajustes → Avanzado, junto a "Dónde queda todo" y el
registro. Lo que enseña:

- **Versión actual**: la de `Cargo.toml` (`update::version_actual`).
- **Botón "Buscar actualizaciones"**. Deshabilitado mientras se comprueba (o se
  descarga). Estados del resultado:
  - comprobando;
  - al día (no hay release mayor con los dos assets);
  - hay versión nueva X.Y.Z: versión, notas de la release y botón "Descargar e
    instalar";
  - error: el mensaje de `update.rs` (red, HTTP, JSON, hash que no cuadra).
- **Botón "Descargar e instalar"**: descarga y verifica en un hilo (con el
  patrón de trabajos en segundo plano que ya tiene la app: `std::thread::spawn`
  + canal `mpsc`); muestra progreso en MB (y total si se conoce). Al verificar
  bien, avisa de que la app se va a cerrar, lanza el instalador y cierra. Si la
  verificación o la descarga fallan, enseña el error y el botón vuelve a estar
  disponible.
- **En Linux** la sección muestra la versión actual y un enlace a la página de
  Releases (`https://github.com/JuanFrancisco-Mateo/silb/releases`); no se
  descarga ni se instala nada y no se llama a `lanzar_instalador`.
- Nada se descarga ni se instala sin pulsar: no hay comprobación al arrancar ni
  en segundo plano, ni notificaciones push de versión nueva.

## 6. Privacidad

La ola añade una única salida de red nueva, y solo cuando el usuario pulsa:

1. `GET` a `api.github.com` para pedir la lista de releases (20 últimas).
2. `GET` a `github.com` para bajar `silb-<v>-setup.exe` y su `.sha256` cuando
   se pulsa "Descargar e instalar".

No se envía ningún dato nuestro (son `GET` sin cuerpo; el servidor ve la IP y
el `User-Agent`, como en cualquier descarga). No hay telemetría, ni cuentas, ni
comprobación periódica o de fondo en esta ola. El documento público de
privacidad y la guía de usuario se actualizan en E22.

## 7. API pública de `src/update.rs` (contrato)

Se copia literal; E19 la implementa sin cambiarla y E20 la llama así:

```rust
pub const REPO: &str = "JuanFrancisco-Mateo/silb";
pub struct ReleaseInfo {
    pub version: String, pub tag: String, pub notes: String,
    pub prerelease: bool, pub setup_url: String, pub setup_sha_url: String,
}
pub fn comparar_versiones(a: &str, b: &str) -> std::cmp::Ordering;
pub fn elegir_release(releases_json: &str, version_actual: &str) -> Result<Option<ReleaseInfo>, String>;
pub fn version_actual() -> &'static str;
pub fn sha256_esperado(sha_txt: &str) -> Option<String>;
pub fn sha256_de_fichero(ruta: &std::path::Path) -> std::io::Result<String>;
pub fn buscar_actualizacion(version_actual: &str) -> Result<Option<ReleaseInfo>, String>;
pub fn descargar_instalador(release: &ReleaseInfo, destino_dir: &std::path::Path,
    progreso: &mut dyn FnMut(u64, Option<u64>)) -> Result<std::path::PathBuf, String>;
pub fn lanzar_instalador(setup: &std::path::Path) -> std::io::Result<()>;
```

Qué hace cada pieza:

- `REPO`: el repositorio de GitHub, sin barras iniciales; todas las URLs se
  construyen desde aquí.
- `ReleaseInfo`: `version` sin la `v` del tag (`0.9.2`), `tag` con ella
  (`v0.9.2`), `notes` las notas de la release, `prerelease` la marca de GitHub,
  y `setup_url` / `setup_sha_url` los `browser_download_url` de los dos assets.
- `comparar_versiones(a, b)`: `Ordering` con las reglas del apartado 2. Acepta
  una `v` delante en cualquiera de las dos.
- `elegir_release(releases_json, version_actual)`: parsea la lista y aplica el
  apartado 1. `Ok(None)` si no hay versión mayor; `Err` solo si el JSON no se
  entiende o no es una lista de releases.
- `version_actual`: `env!("CARGO_PKG_VERSION")`, la versión de `Cargo.toml`.
- `sha256_esperado(sha_txt)`: primera palabra de 64 hexadecimales del `.sha256`,
  en minúsculas; `None` si no la hay.
- `sha256_de_fichero(ruta)`: SHA-256 del fichero en hexadecimal minúscula,
  leyendo a trozos; error de E/S si no se puede abrir o leer.
- `buscar_actualizacion(version_actual)`: hace el `GET` del apartado 1 (15 s,
  `User-Agent`) y devuelve el resultado de `elegir_release`; los fallos de red,
  HTTP o JSON son `Err` con un mensaje en español listo para enseñar.
- `descargar_instalador(release, destino_dir, progreso)`: baja el `.sha256` y
  el instalador a `destino_dir`, avisa del progreso y devuelve la ruta del
  instalador solo si el SHA-256 cuadra; si algo falla, borra el instalador y
  devuelve `Err`.
- `lanzar_instalador(setup)`: lanza el setup con
  `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART` y no espera; fuera de Windows,
  `ErrorKind::Unsupported`.

Dependencias: `ureq` y `serde_json` ya estaban; E19 añade `sha2 = "0.10"` (o
una implementación propia si el crate no se puede bajar), sin ninguna otra
dependencia nueva.

## 8. Reparto de tickets

| Ticket | Qué hace | Cómo se da por hecho |
|---|---|---|
| E19 | Núcleo: `src/update.rs` con la API de arriba, `pub mod update;` en `src/lib.rs`, `sha2` en `Cargo.toml` + `Cargo.lock` y tests sin red (comparación de versiones, elección de release con JSON de ejemplo, SHA-256 del vector de `"abc"`). | `cargo check` limpio; `cargo test update` en verde; el diff solo toca `src/update.rs`, `src/lib.rs`, `Cargo.toml` y `Cargo.lock`. |
| E20 | Interfaz: sección "Actualizaciones" en Ajustes → Avanzado, botones "Buscar actualizaciones" y "Descargar e instalar", estados y progreso; descarga en un hilo; cierre de la app y lanzamiento del instalador; en Linux solo el enlace a Releases. | `cargo check` y `cargo test --lib` en verde; `src/ui/settings.rs` tiene la sección y llama a `buscar_actualizacion`, `descargar_instalador` y `lanzar_instalador`; prueba con ventana y release real declarada PENDIENTE en el summary. |
| E21 | QA de la ola: diff completo de E19 + E20, firmas de `src/update.rs` comparadas con este contrato, `cargo test --lib`, repaso de los riesgos (borrador fuera, assets exigidos, hash que borra el fichero, argumentos del instalador, descarga fuera del hilo principal, nada con dictado en marcha) y lista de pruebas manuales pendientes. | Informe en el summary y comentario en la tarjeta si hay fallos; no toca `src/`. |
| E22 | Documentación: sección "Actualizaciones" en `docs/PRIVACIDAD.md`, "Actualizar Silb" en `docs/GUIA-USUARIO.md`, sección 5 de `docs/EMPAQUETADO.md` marcada como hecha, filas E18-E22 en `docs/PLAN-1.0.md` y enlace en `docs/index.md`. | cero marcas de sección en los cinco; sin ids internos; enlaces `.html` a documentos que se publican. |

## 9. Fuera de alcance

- Auto-actualización del AppImage Linux (en Linux queda el enlace a Releases).
- MSIX.
- Parches delta o descargas parciales.
- Firma de código (va en E12 / [FIRMA.md](FIRMA.md)).
- Aviso o notificación en segundo plano; comprobación al arrancar o periódica.
- Actualizar el portable o el instalador online total.

## Comprobación del ticket

- [x] Fuente decidida: lista de releases de GitHub, sin `/latest`, canal único,
      pre-release si es semver mayor, ambos assets exigidos.
- [x] Comparación semver `X.Y.Z[-pre]` sin dependencias nuevas.
- [x] Qué se descarga (`silb-<v>-setup.exe` + `.sha256`) y SHA-256 siempre
      comprobado antes de ejecutar, borrando el fichero si no cuadra.
- [x] Cómo se aplica: `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`, la app se
      cierra antes, no se relanza sola, binarios sin firmar.
- [x] UI en Ajustes → Avanzado → "Actualizaciones" con estados, notas, progreso
      y enlace a Releases en Linux; nada sin pulsar.
- [x] Privacidad: única salida nueva (lista y assets), solo al pulsar.
- [x] API pública de `src/update.rs` copiada literal.
- [x] Una fila por ticket E19, E20, E21 y E22.
- [x] Fuera de alcance cerrado.
