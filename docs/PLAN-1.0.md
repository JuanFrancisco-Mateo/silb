# Plan 1.0: fechas objetivo y criterios de aceptación

Fecha de hoy: **2026-12-20**. Versión que se prepara: **1.0**, que parte de la
`0.9.1` (rama `release/0.9.1`, `Cargo.toml` → `version = "0.9.3"`).

Esta tabla es el plan corto de la 1.0: una fila por cada ticket abierto, con su
fecha objetivo y el criterio que decide si está hecho. La fecha la fija el
usuario; mientras no la dé, la columna queda en `PENDIENTE`. Cuando la dé, se
sustituye el marcador por una fecha `YYYY-MM-DD`.

| Ticket | Qué falta para 1.0 | Fecha objetivo | Criterio de aceptación |
|---|---|---|---|
| E6 | Transcripción casi-tiempo-real (prototipo tras flag; ver abajo) | PENDIENTE | Con 30 s de habla, el texto final difiere <=2% del de por turnos (diff palabra a palabra) y el retardo percibido es < 2 s; RTF medido con Small. Si el flag no se puede encender por defecto, se dice con la medida que lo impide. |
| E10 | Automatizar el saneado de la documentación (`scripts/publish-doc.sh`) | PENDIENTE | Una ejecución en seco produce un diff sin marcas de sección ni ids, y el recuento de marcas de sección en el clon da 0. |
| E11 | Instalador: mensaje de fallo real, sin remitir al offline retirado | PENDIENTE | `grep -n "offline-setup" packaging/silb.iss` no sale en los mensajes OnlineFail ni en `[Code]`; una compilación con las URLs de prueba apuntando a un puerto muerto muestra el mensaje nuevo; los dos binarios sueltos y su SHA-256 están en los assets de la release; la guía explica el camino alternativo. |
| E12 | Activar la firma en el pipeline (fuera de esta ola: requiere compra) | PENDIENTE | Una build de prueba deja el setup y el exe con firma Authenticode válida (`Get-AuthenticodeSignature` = Valid); sin credenciales la build construye igual y avisa; el repo no contiene la clave. |
| E13 | Probar el AppImage Vulkan y decidir su publicación | PENDIENTE | Log con `backend compilado: vulkan`, una frase dictada correcta y RTF anotado en el Omarchy; la decisión y la matriz mínima de soporte (hardware, distro/glibc, backend) escritas en `docs/PORT-LINUX/PRUEBA-AMD.md`. |
| E14 | Vulkan: un ICD roto no tumba la app; hotkey de Hyprland | PENDIENTE | Con un `nvidia_icd.json` sin GPU NVIDIA (o simulado con `VK_ICD_FILENAMES`) Silb arranca y dicta en CPU con `backend compilado: cpu`, sin segfault; `HOTKEY-HYPR.md` lleva el comando que de verdad funciona. |
| E15 | Aviso visible cuando el backend es CPU | PENDIENTE | Con `/FORCECPU` (o sin GPU) el aviso se ve y con GPU no aparece; la app sigue dictando sin bloquearse; la guía explica qué pasa sin GPU y cómo saber el backend. |
| E16 | Privacidad: documento + default de IA Off con test | PENDIENTE | Un test de config falla si el default vuelve a Corrección; `docs/PRIVACIDAD.md` coincide con el código (`ai_mode`, `dictionary`); `Cargo.toml` sin dependencias de analítica. |
| E17 | Este documento: fechas y criterios del plan 1.0 | 2026-12-20 | Cada ticket abierto tiene fila con fecha y criterio (14 de 14); el documento dice la fecha de hoy y la versión que se prepara; enlazado desde README y ROADMAP. |
| E18 | Actualizaciones dentro de la app: diseño y contrato (`docs/ACTUALIZACIONES.md`) | PENDIENTE | El documento existe con las decisiones cerradas (fuente en la API de GitHub, comparación semver, assets y SHA-256, instalación silenciosa, UI y privacidad), la API de `src/update.rs` copiada literal y una fila por ticket E19-E22; `docs/ACTUALIZACIONES.md` sin marcas de sección; no toca `src/` ni otros docs. |
| E19 | Núcleo de actualizaciones: versión nueva, descarga y SHA-256 (`src/update.rs`) | PENDIENTE | `cargo check` limpio y `cargo test update` en verde con los tests de `comparar_versiones` (`0.9.10 > 0.9.2`, `1.0.0 > 1.0.0-rc.1`), `elegir_release` con un JSON de ejemplo y el vector SHA-256 de `abc`; el diff solo toca `src/update.rs`, `src/lib.rs`, `Cargo.toml` y `Cargo.lock`. |
| E20 | Ajustes: sección "Actualizaciones" (buscar, descargar e instalar) | PENDIENTE | `cargo check` y `cargo test --lib` en verde; en `src/ui/settings.rs` existe la sección "Actualizaciones" y el botón llama a `update::buscar_actualizacion`, `update::descargar_instalador` y `update::lanzar_instalador`; la prueba en vivo (ventana y release de verdad) queda como PENDIENTE en el summary. |
| E21 | QA de la ola de actualizaciones | PENDIENTE | El summary lleva el veredicto (apto / apto con arreglos / no apto), el resultado literal de `cargo test --lib` con passed/failed, la lista de firmas comprobadas, los hallazgos numerados con `fichero:linea` y los pendientes manuales. |
| E22 | Documentación de las actualizaciones (privacidad, guía, empaquetado, plan) | PENDIENTE | Sin marcas de sección en los cinco documentos (`PRIVACIDAD`, `GUIA-USUARIO`, `EMPAQUETADO`, `PLAN-1.0`, `index`); no quedan ids internos `t_...`; los enlaces `.html` apuntan a documentos que se publican (incluido `ACTUALIZACIONES`); no toca `src/`, `tickets/` ni `docs/ACTUALIZACIONES.md`. |
| A5 | Android fase 4: remates | PENDIENTE | Pega desde la burbuja sin teclado en 5 de 8 apps; el diccionario entra y sale por el selector sin perder acentos. |
| A6 | Android fase 5: beta | PENDIENTE | 7 días de uso real: sin cuelgues, >=99% de sesiones sin cierre, RTF no empeora más del doble tras 20 turnos, <=45 C y <=8% de batería en un día normal. |
| A7 | Accesibilidad TalkBack | PENDIENTE | Recorrido completo con TalkBack sin callejones; contraste medido en los tres fondos (4,5:1 texto, 3:1 gráficos). |
| A8 | Distribución de APK firmado | PENDIENTE | APK firmado instala en un móvil sin root y arranca; su sha256 publicado junto al APK; la keystore fuera del repo. |
| A9 | Android: cerrar la puerta de las apps nombradas de A3 | PENDIENTE | Tabla de las 10 apps nombradas en `docs/PORT-ANDROID/FASE-2.md` con resultado (8/10 o mejor) y fecha; coincide con lo instalado en el móvil; 0 duplicados y 0 turnos perdidos en la tanda. |

Recuento: **19 tickets abiertos, 19 filas (100%)**.

Hechos y publicados en la 0.9.3 (23/12/2026): E18, E19, E20, E21 y E22 (actualizaciones dentro de la app).

## Qué NO entra en 1.0

No cuentan para la fecha de la 1.0 y no se anuncian como hechos:

- **Transcripción casi-tiempo-real (E6):** solo hay prototipo detrás de un flag.
  Si la medida no permite encenderlo por defecto, sale con el flag apagado y se
  dice qué la impide. No es una función de la 1.0.
- **Notetaker / hablantes:** solo hay diseño (`docs/NOTETAKER.md`). No se
  implementa, no cuenta para la fecha y no se presenta como algo que la 1.0
  trae.
- **Firma de código (E12):** fuera de esta ola; depende de una compra que no se
  ha hecho. Se hará cuando el usuario la compre y no condiciona la fecha.
