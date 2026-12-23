# PLAN-ACCESIBILIDAD.md - que Silb se pueda usar con poca vista, poca mano y sin ver

Estado: **plan**. Nada de lo que hay en las fases está implementado. Lo que dice
"ya está" se ha comprobado leyendo el código, no de memoria.

Fecha: 13/12/2026 · Rama de trabajo prevista: `feature/accesibilidad`

Alcance: **la app de escritorio** (Iced 0.13). El móvil tiene su propio documento
(`PORT-ANDROID/PLAN.md`) y allí la accesibilidad es mucho más barata porque
Compose la trae hecha; aquí se hace lo que Iced permite y se declara lo que no.

---

## 0. Qué hay ya (no se rehace)

| Pieza | Dónde | Estado |
|---|---|---|
| Escala de letra, 4 pasos (0,85 · 1,0 · 1,15 · 1,3) | `config.rs::font_size` → `theme::font_sizes` y `theme::design_type` | Funciona. Se aplica a las dos escalas tipográficas (la de Ajustes y la del diseño) |
| Filas de Ajustes que crecen con la letra | `ui/settings.rs::preference_row_height` y `model_row_height` | Hecho (antes la ayuda de 12 px se recortaba a partir de 1,15) |
| Contraste WCAG medido por código | `theme.rs::relative_luminance` / `contrast_ratio` | AA real en los dos modos. Acento de texto separado del de marca, `ink_on` elige la tinta de los botones llenos |
| Paleta propia, con aviso si baja de 3:1 | Ajustes → Apariencia | Hecho |
| Atajo global configurable | `hotkey.rs`, `ui/settings_handlers.rs` | Hecho, pero se escribe a mano y no detecta conflictos |
| Anillo de foco | Solo `text_input` y el editor | Parcial: iced 0.13 no expone el foco de botones, casillas ni desplegables |

## 1. Los cuatro agujeros

1. **No hay ni un atajo dentro de la app.** `grep -rn "keyboard::" src/` no
   devuelve nada: fuera del dictado, todo exige ratón (abrir Ajustes, copiar,
   cancelar, cambiar el tamaño de letra).
2. **No hay ningún sonido.** `grep -rni "beep\|MessageBeep" src/` no devuelve
   nada. Un usuario ciego puede dictar (atajo → habla → el texto aparece en su
   app), pero no sabe si está grabando, si terminó o si falló.
3. **La letra llega a 1,3× como mucho.** WCAG 2.2 (1.4.4) pide poder ampliar al
   200 % sin perder contenido. Además, la ventana está clavada en
   `main.rs` (1200 × 820, mínimo 1200 × 700, sin decoraciones) y el contenido usa
   anchos en píxeles fijos, así que no hay reflujo: a 2× el texto se sale.
4. **Lector de pantalla: hoy imposible.** iced 0.13 no tiene árbol de
   accesibilidad y winit 0.30.13 está sin la feature `accesskit` (no hay ningún
   crate `accesskit` en `Cargo.lock`). Narrator/NVDA verían una ventana vacía.
   Esto no se arregla con configuración; ver [apartado 6](PLAN-ACCESIBILIDAD.html#6-lo-que-no-se-hace-y-por-qué).

## 2. Atajos

**La regla que resuelve "que no interfieran":** un solo atajo **global** (el de
dictado, que ya existe y es configurable) y todo lo demás con **alcance de
ventana**: solo actúa si Silb tiene el foco. Así no puede chocar con ninguna otra
app.

| Acción | Atajo por defecto | Por qué ese |
|---|---|---|
| Grabar / parar | `Ctrl+R` | *Record*. En una app nativa no choca con nada (recargar es cosa del navegador) |
| Copiar la nota entera | `Ctrl+Shift+C` | `Ctrl+C` se queda para la selección del editor |
| Cancelar grabación / cerrar diálogo | `Esc` | Universal |
| Ajustes | `Ctrl+,` | Estándar (macOS, VS Code, Chrome) |
| Sección siguiente / anterior | `Ctrl+Tab` / `Ctrl+Shift+Tab` | Estándar de pestañas |
| Letra más / menos / normal | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Estándar de zoom; `0` es el reset |
| Ayuda de atajos | `F1` o `Ctrl+/` | F1 ya es "ayuda" en la cabeza de todo el mundo |
| Repegar el último dictado | `Ctrl+Shift+V` | Estándar de "pegar especial" |
| Salir | - (sin atajo, a propósito) | El tray ya lo tiene; evita cierres accidentales |

Se guardan en `config.json` y se pueden cambiar en Ajustes → General (fase P4).
La sintaxis es **la misma** que la del atajo global, porque el parser es el mismo:

```json
"atajos": {
  "grabar": "Ctrl+R",
  "copiar": "Ctrl+Shift+C",
  "ajustes": "Ctrl+,",
  "seccion_siguiente": "Ctrl+Tab",
  "letra_mas": "Ctrl+=",
  "letra_normal": "Ctrl+0",
  "ayuda": "F1"
}
```

### 2.1 Qué se valida (hoy no se valida nada de esto)

1. Dos acciones nuestras con el mismo atajo → se queda la primera y se avisa en
   Ajustes, sin romper el arranque.
2. Un atajo de ventana igual al global → se avisa y se ignora el de ventana.
3. Una combinación que Windows no cede (`Win+L`, `Ctrl+Alt+Del`) → mensaje
   claro, no un fallo silencioso.
4. Un atajo del sistema que ya tiene otra app → se detecta por el error de
   registro (el módulo `hotkey.rs` ya lo devuelve) y se enseña **qué** app no se
   puede saber, pero sí **que** está ocupado, con dos alternativas sugeridas.

## 3. Letra grande sin romper la interfaz

A 2× los tamaños del diseño quedan así (`theme::design_type(2.0)`): `chrome` 22,
`body` 24, `control` 26, `nav` 28, `brand` 36, `transcript` 38, `hero` 44,
`title` 56. Lo que hoy está en píxeles fijos y **no** escala:

| Constante | Valor | Qué pasa a 2× |
|---|---|---|
| `WINDOW_BAR_HEIGHT` | 40 | El título de 22 px no cabe con márgenes |
| `SIDEBAR_WIDTH` | 204 | "Corrección IA" a 28 px se parte en dos líneas |
| `GRID_CONTENT_WIDTH` / `GRID_LABEL_WIDTH` / `GRID_CONTROL_WIDTH` | 916 / 606 / 250 | Los desplegables con nombres de modelo se recortan en 250 px |
| `GRID_ROW_HEIGHT` / `GRID_MODEL_ROW_HEIGHT` / `GRID_ROW_PAD_V` | 68 / 82 / 15 | El alto ya se rescata con `max(...)`, pero el margen no crece |
| `GRID_TAB_HEIGHT` / `GRID_TAB_GAP` / `GRID_TOGGLE_SIZE` | 43 / 28 / 22 | Pestañas y casillas pequeñas para el dedo y para el texto |
| `RECORD_BUTTON_SIZE` | 80 | Aguanta, pero deja de ser el elemento dominante |
| `KEYCAP_PADDING` | [4, 7] | Las teclas del atajo se ven apretadas |
| Alturas sueltas en `ui/shell.rs` | 62 / 64 / 42 / 17 | Filas de la barra superior que recortan el texto |

**Cómo se arregla, en un solo sitio:** una función
`theme::chrome_metrics(factor)` que devuelva esas medidas ya multiplicadas (con
mínimos y redondeo a entero), y que `ui/shell.rs` y `ui/settings.rs` la usen en
vez de las constantes. La ventana pasa a tener tamaño inicial y mínimo
proporcionales al factor (`main.rs`), y el factor se puede subir hasta 2,0.

Pasos nuevos del enum: `Huge` (1,6) y `Max` (2,0). Valores viejos del
`config.json` siguen valiendo tal cual (el enum se guarda por nombre).

**Multiplicador inicial del sistema:** en Windows, `TextScaleFactor`
(`HKCU\Software\Microsoft\Accessibility`) y el indicador de contraste alto se
leen al arrancar. Si el usuario ya subió el texto en Windows, Silb arranca
grande sin que tenga que buscarlo.

## 4. Sonido de estado

Un tono al empezar a grabar (agudo y corto) y otro al terminar (grave), más uno
distinto si falla. Es la pieza que de verdad abre la app a quien no ve: el texto
acaba en su app y lo lee su lector, pero el estado de Silb solo se puede saber
por oído.

- `src/feedback.rs` (nuevo): `MessageBeep`/`Beep` de la crate `windows`, que ya
  está en el árbol. Sin dependencias nuevas.
- `"beeps": true` en `config.json`, apagable desde Ajustes → General.
- No hay TTS propio: el texto lo lee el lector del destino. Dos voces peleándose
  es peor que ninguna.

## 5. Fases

Cada fase se sostiene sola y deja la app mejor. El orden es por beneficio por
línea escrita.

| Fase | Qué se hace | Ficheros | Coste | Se acepta cuando |
|---|---|---|---|---|
| **P0 - Medir** | Auditoría en tabla: pares de contraste reales, tamaños a cada factor, qué se recorta a 1,6 y a 2,0; lista cerrada de lo que no escala | solo `docs/` | 0,5 d | La tabla de [apartado 3](PLAN-ACCESIBILIDAD.html#3-letra-grande-sin-romper-la-interfaz) tiene números medidos, no estimados, y cada fila dice qué se rompe |
| **P1 - Atajos** | `src/atajos.rs` (enum de acciones, defaults, parser compartido con `hotkey.rs`, `subscription`), un `Message::Accion(_)` en `app.rs`, hoja de ayuda con `F1`, campos en `config.rs` | `atajos.rs` (nuevo) + `app.rs` + `config.rs` | 1,5 d | Todo lo de la tabla de [apartado 2](PLAN-ACCESIBILIDAD.html#2-atajos) funciona con el foco en Silb y **ninguno** actúa con el foco en otra app. Tests: sin atajos repetidos, sin choque con el global, `Esc` cierra cualquier diálogo |
| **P2 - Letra hasta 2×** | `Huge`/`Max` en `FontSize`; `theme::chrome_metrics(factor)`; ventana proporcional en `main.rs`; arreglo de los recortes de [apartado 3](PLAN-ACCESIBILIDAD.html#3-letra-grande-sin-romper-la-interfaz) | `config.rs`, `theme.rs`, `ui/shell.rs`, `ui/settings.rs`, `main.rs` | 1,5 d | A 2,0 no se recorta ni se sale **nada**: se recorre Ajustes entero y la pantalla de dictado con la ventana en su tamaño mínimo. Test de que cada constante de [apartado 3](PLAN-ACCESIBILIDAD.html#3-letra-grande-sin-romper-la-interfaz) tiene su versión escalada |
| **P3 - Sonido** | `src/feedback.rs` + `"beeps"` + interruptor en Ajustes | `feedback.rs` (nuevo) + `config.rs` + `ui/settings.rs` | 0,5 d | Con el monitor apagado se distinguen los tres estados (grabando, listo, error) |
| **P4 - Capturar el atajo** | En vez de escribir `Ctrl+Shift+D` a mano: se pulsa la combinación y se guarda, con detección de conflictos y alternativas | `ui/settings.rs`, `ui/settings_handlers.rs` | 1 d | Cambiar el atajo global se hace sin teclear una sola letra, y si está ocupado se dicen dos alternativas |
| **P5 - Declaración** | `docs/ACCESIBILIDAD.md`: qué cumple WCAG 2.2 AA, qué no, y una tabla de lo medido | solo `docs/` | 0,5 d | Se puede enseñar a una institución sin prometer nada que no esté en la tabla |

Total ≈ 5,5 días. **P1 sola ya vale la mitad del plan.**

## 6. Lo que NO se hace (y por qué)

- **Un fork de accesskit** para que Narrator y NVDA vean la interfaz. No es
  configuración: es integrar `accesskit_winit` y poblar un nodo por widget, en
  una crate que no lo soporta. Si alguna institución lo pide, el primer paso es
  un día de prueba que demuestre con `Accessibility.getFullAXTree` que hoy la
  ventana está vacía; después se decide.
- **Escalar la ventana entera como "zoom"**: en Iced reescala la superficie y
  emborrona el texto. Se escalan tamaños y medidas, que es lo que pide WCAG.
- **TTS propio** (ver [apartado 4](PLAN-ACCESIBILIDAD.html#4-sonido-de-estado)).
- **Lectura de la preferencia de "menos movimiento"**: hoy no hay animaciones de
  adorno que apagar (solo el latido de estado y la animación de la burbuja, que
  es material del usuario). Cuando se añada un fundido, se mira antes.

## 7. Riesgos

| # | Riesgo | Mitigación |
|---|---|---|
| 1 | `config.rs` lo tocan P1, P2 y P3 | Los campos nuevos entran en **un solo commit**, antes de empezar las tres fases |
| 2 | El anillo de foco de botones hay que dibujarlo a mano (índice propio + borde de acento) porque iced 0.13 no expone ese estado | Va dentro de P1, con el índice en el estado de la app. Antes de escribirlo, comprobar si iced 0.14 ya lo expone |
| 3 | Los atajos de ventana no sirven a quien dicta desde otra app | Por eso P3 (sonido) no es opcional: es lo único que llega ahí |
| 4 | A 2× el reflujo no existe: si una cadena no cabe, se recorta | P2 cierra con la pantalla de Ajustes recorrida entera a 2,0; si algo no cabe, se acorta el texto, no se baja la letra |

## Anexo - Cómo se comprueba

```bash
# La base sigue verde (352 tests con los de contraste)
cargo test 2>&1 | tail -5

# Lo que hoy no existe (debe devolver vacío AHORA, y algo después de P1/P3)
grep -rn "keyboard::" src/            # atajos de ventana
grep -rni "beep\|MessageBeep" src/    # sonido de estado

# Lo que hoy no escala (debe estar vacío después de P2)
grep -n "pub const GRID_\|pub const WINDOW_BAR_HEIGHT\|pub const SIDEBAR_WIDTH\|pub const RECORD_BUTTON_SIZE" src/theme.rs
grep -n "\.height(62.0)\|\.height(64.0)\|\.height(42.0)" src/ui/shell.rs

# Medida del contraste de un par nuevo (el test ya la calcula)
cargo test --lib theme::tests::contraste -- --nocapture
```
