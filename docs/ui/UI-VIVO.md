# Ver la UI en vivo (E8)

Recorrido hecho con la app real abierta, la build de GPU
(`target-cuda/release/silb.exe`, backend `cuda`, tarjeta RTX 4070) y el
corrector local Qwen3-4B. El dictado lo hizo el usuario con el atajo
`Ctrl+Shift+D`; el texto de la captura sale de la transcripción real y de la
reescritura de la IA, no se escribió a mano.

## Entregable: 3 de 3 capturas y el aviso de contraste

| Captura | Qué enseña |
|---|---|
| [`e8-turno-reescrito.png`](e8-turno-reescrito.png) | Un turno reescrito por la IA y su marca en el pie: "Último turno: Reescritura IA · Qwen3-4B-Instruct-2507-Q4_K_M". El usuario dictó "Eh, vamos a quedar el martes a las cuatro, digo a las cinco."; la app transcribió "Vamos a quedar el martes a las 4, digo a las 5.", el guard numérico quitó la rectificación y Qwen dejó "Vamos a quedar el martes a las 5.". |
| [`e8-boton-acento-FFD400.png`](e8-boton-acento-FFD400.png) | Acento claro `#FFD400`: el círculo del micrófono, la pestaña activa y el botón lleno "Copiar texto" se pintan en amarillo y llevan tinta oscura legible. |
| [`e8-boton-acento-1A1A2E.png`](e8-boton-acento-1A1A2E.png) | Acento oscuro `#1A1A2E`: los mismos elementos se pintan en azul noche y llevan tinta clara legible. |
| [`e8-marco-paleta-propia.png`](e8-marco-paleta-propia.png) | Marco y "piel" con la paleta propia del usuario (fondo `#161F18`, tarjetas `#1E2921`, acento verde `#6EC86B`), en la pantalla de Dictado. |
| [`e8-aviso-contraste-AA.png`](e8-aviso-contraste-AA.png) | En Ajustes → Apariencia, al escribir `#7A7A7A` en el campo Acento (sin aplicarlo) sale el aviso: "Texto sobre este acento 4.29:1 (mínimo AA 4.5:1). Se aplica igualmente; aclara u oscurece el hex o restaura el campo." |

Las dos capturas de acento (`FFD400` y `1A1A2E`) son la misma prueba en sus
dos extremos: el botón lleno sale legible con claro y con oscuro. El texto que
habilita "Copiar texto" es el turno dictado por el usuario, sin tocar el editor.

## Cómo se probó

- Se arrancó la build de GPU y se comprobó en el log
  `backend compilado: cuda (use_gpu=true; sin dispositivo GPU utilizable se usa CPU)`
  y el servidor local `llama-server` con `Qwen3-4B-Instruct-2507-Q4_K_M.gguf`.
- Para el turno con IA se puso el modo **Reescritura** en la configuración,
  se dictó la frase con `Ctrl+Shift+D` y se esperó a que el log registrara
  `in-turn aplicado (modo=reescritura)`. La captura se sacó con la ventana ya
  en reposo, con el texto reescrito y la marca visible en el pie.
- Para los acentos se abrió Ajustes → Apariencia, se escribió el hex en el
  campo Acento y se pulsó **Aplicar**, y se volvió a Dictado para ver el botón
  lleno con el texto real. Después se dejó el acento del usuario (`#6EC86B`).
- Para el aviso de contraste basta con escribir en el campo Acento un hex que
  no llegue a 4.5:1 sobre su tinta; con `#7A7A7A` el aviso aparece antes de
  pulsar Aplicar y el campo queda tal cual se escribió.
- Al terminar se restauró la configuración original del usuario
  (`ai_mode: off`, acento `#6EC86B`, paleta verde intacta). No se cambió
  código ni tema: solo se probó y se documentó.

## Observaciones

- La marca del pie y el botón lleno coinciden con lo descrito en
  [`UI-FUTURA.md`](../UI-FUTURA.md) [apartado 2](../UI-FUTURA.html#2-transparencia-con-la-ia) y [apartado 3](../UI-FUTURA.html#3-contraste-y-accesibilidad); no hizo falta retocar nada.
- El aviso de contraste sale en ámbar, en su propia línea bajo el campo, y
  desaparece al corregir el hex o restaurar el valor.
- La build de CPU (`target/release/silb.exe`) se descartó para estas pruebas:
  todo lo de este informe es de la build de GPU.
