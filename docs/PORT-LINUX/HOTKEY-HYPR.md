# Atajo global en Hyprland (backend "hyprland")

Estado: el socket y el sondeo con Python están **probados en el portátil**
(Omarchy sobre Hyprland, 13/12/2026: `socket.connect` + `sendall` sí dispara el
toggle; ver `docs/PORT-LINUX/PRUEBA-AMD.md`). El bind de teclado con el guion de
abajo está **NO VERIFICADO en la máquina real** (el portátil no estaba
accesible al escribir esto, 20/12/2026): el comando que se documenta es el que
funciona con el socket, pero el bind exacto hay que probarlo en el Hyprland.

> Antes este documento decía `echo toggle > $XDG_RUNTIME_DIR/whispr-open/hotkey.sock`.
> **Eso no puede funcionar nunca**: `>` es `open(2)` y `open(2)` no abre un
> socket (devuelve "No such device or address" / ENXIO). Para escribir en un
> socket hay que `connect(2)`; abajo está el comando que sí conecta.

## Por qué no hay atajo global nativo

En Windows, Silb registra su atajo con `global-hotkey` (registro global del
sistema: funciona sobre cualquier app que tenga el foco). En Linux con Wayland ese
mecanismo no existe y no puede existir: el protocolo no permite que una app capture
teclas de otras ventanas (es una decisión de seguridad de Wayland, no un fallo de
Hyprland ni de cpal/winit).

`global-hotkey` 0.6 en Linux solo soporta X11 (docs del crate: "Linux (X11
Only)"); en una sesión Hyprland/Wayland pura el registro no hace nada. No se usa.

## Solución del port: socket UNIX + bind de Hyprland

La app, al arrancar (parte "hyprland"), crea un socket UNIX a la escucha en:

    $XDG_RUNTIME_DIR/whispr-open/hotkey.sock

y un hilo propio hace `accept` en bucle. Cualquier texto que se escriba
en el socket se convierte en un evento de atajo interno:

- `toggle` → enciende o apaga el dictado (como pulsar el atajo).
- `off` → palabra reservada: no hace nada (útil para probar el socket sin
  disparar el dictado).
- cualquier otra línea no vacía → se trata como toggle (y se apunta en el registro
  como comando desconocido: el socket aguanta lo que le llegue, no se rompe por
  basura).

El hilo lee hasta que el cliente cierra la conexión y saca un toggle por cada
línea no vacía; no hace falta el salto de línea final (`toggle` a secas vale).

El atajo configurado en la interfaz o en la configuración (`shortcut`, por
defecto "Ctrl+Shift+D") se queda como etiqueta informativa; en Wayland ES el bind de
Hyprland el que decide qué tecla dispara el toggle (la referencia de verdad del
bind es el `hyprland.conf` del usuario).

## El comando que conecta al socket

`echo … > socket` falla (ENXIO: `open(2)` no abre un socket). Hace falta algo que
haga `connect(2)`. Vale cualquiera de estas tres, con `python3` como la probada:

    # python3 (probado en el portátil: así llega el toggle)
    python3 -c "import socket,os; s=socket.socket(socket.AF_UNIX); s.connect(os.environ['XDG_RUNTIME_DIR']+'/whispr-open/hotkey.sock'); s.sendall(b'toggle')"

    # socat (si está instalado; NO VERIFICADO en el portátil)
    printf toggle | socat - UNIX-CONNECT:$XDG_RUNTIME_DIR/whispr-open/hotkey.sock

    # netcat de OpenBSD (si está instalado; NO VERIFICADO en el portátil)
    printf toggle | nc -U -N $XDG_RUNTIME_DIR/whispr-open/hotkey.sock

Sin salto de línea: sobra (el hilo lee hasta el cierre y parte por líneas).

## Bind recomendado en hyprland.conf

**Con un guion** (lo recomendable: el bind no lleva comas ni comillas y la
variable de entorno la expande el propio `sh`, no Hyprlang):

1. Crear `~/.local/bin/silb-toggle` y darle permiso de ejecución
   (`chmod +x ~/.local/bin/silb-toggle`):

       #!/bin/sh
       # Silb: un toggle de dictado por el socket del atajo (para el bind de Hyprland).
       exec python3 -c "import socket,os; s=socket.socket(socket.AF_UNIX); s.connect(os.environ['XDG_RUNTIME_DIR']+'/whispr-open/hotkey.sock'); s.sendall(b'toggle')"

2. En `~/.config/hypr/hyprland.conf` (o donde tu configuración ponga los binds;
   en Omarchy los genera `~/.config/hypr/bindings.lua`):

       # Silb - toggle de dictado (SUPER+SHIFT+D)
       bind = SUPER SHIFT, D, exec, ~/.local/bin/silb-toggle

   Con `$mainMod` (si tu configuración lo define, que es lo habitual:
   `$mainMod = SUPER`):

       bind = $mainMod SHIFT, D, exec, ~/.local/bin/silb-toggle

   Después: `hyprctl reload` y pulsar SUPER+SHIFT+D.

Si no quieres guion, el comando de Python también se puede poner en el bind,
pero **NO VERIFICADO** y con un riesgo: un `bind =` son 4 campos separados por
comas y la línea de Python lleva comas dentro (`socket.socket(...)`,
`os.environ[...]`), así que Hyprland puede partirla por la mitad. Por eso el
guion es lo recomendado.

Notas:

- En `hyprland.conf`, `$loquesea` es una variable **de Hyprland** (Hyprlang): un
  `$XDG_RUNTIME_DIR` suelto se queda vacío y el bind apunta a una ruta que no
  existe. Si escribes la ruta en el conf a mano, usa la forma `${XDG_RUNTIME_DIR}`
  (Hyprlang la busca en el entorno cuando no es una variable suya; issue
  hyprwm/Hyprland#1884) o la ruta literal (`/run/user/<tu-uid>/...`). Este punto
  NO VERIFICADO en el portátil; el guion lo evita porque `sh` sí expande
  `$XDG_RUNTIME_DIR`.
- La app tiene que estar corriendo ANTES de la primera pulsación; si el socket no
  existe, el comando falla con "No such file or directory" y no pasa nada (el bind
  falla en silencio, no rompe Hyprland).
- Ruta alternativa si no existe `$XDG_RUNTIME_DIR` (no debería pasar en una sesión
  Wayland normal): la app usa `~/.cache/whispr-open/hotkey.sock` y lo apunta al
  arrancar. El comando debería apuntar a esa misma ruta.

## Cómo probar (checklist del usuario, sin tocar código)

1. Arrancar la app en un terminal: `cargo run` (o el binario release).
2. Comprobar que el socket existe:

       ls -l $XDG_RUNTIME_DIR/whispr-open/hotkey.sock

3. Probar el toggle sin teclado:

       python3 -c "import socket,os; s=socket.socket(socket.AF_UNIX); s.connect(os.environ['XDG_RUNTIME_DIR']+'/whispr-open/hotkey.sock'); s.sendall(b'toggle')"

   → la ventana de la app debe pasar a estado "Grabando" (o el editor abre el turno
   de dictado, según cómo esté ahora).

   (Con `echo toggle > $XDG_RUNTIME_DIR/whispr-open/hotkey.sock` NO: sale "No such
   device or address". Es el error esperado, no un problema de permisos.)

4. Añadir el bind de arriba (con `~/.local/bin/silb-toggle`) al `hyprland.conf`
   y recargar (`hyprctl reload`). Pulsar `SUPER+SHIFT+D` → toggle.

5. Palabra reservada (no cambia nada): igual que el paso 3 con `b'off'` en vez de
   `b'toggle'` → en el registro de la app aparece "socket recibió "off"
   (reservado; sin efecto)". Sirve para verificar que está todo conectado sin
   disparar el dictado.

## Permisos y seguridad

- El socket vive en `$XDG_RUNTIME_DIR` (memoria temporal del usuario, 0700): otro
  usuario del sistema no puede ni verlo ni escribir en él.
- Los procesos del MISMO usuario sí pueden: es cómo funciona el bind de Hyprland
  (se ejecuta como tu usuario). Es el mismo nivel de confianza que un atajo
  registrado en el sistema.
- El hilo del socket NO ejecuta nada de lo que recibe: solo cuenta líneas y emite
  "toggle" (cualquier otra cosa va al registro, nunca a un shell).

## Detalles de implementación (para quien mantenga esto)

- Código: `src/hotkey.rs` - parte `hyprland` (módulo `hyprland`), listener
  `HotkeySocketListener` en `HotkeyManager::register` bajo
  `#[cfg(target_os = "linux")]`.
- Eventos: el hilo emite `GlobalHotKeyEvent { id: <hash del atajo canónico>,
  state: Pressed }` al canal que entrega `HotkeyManager::listen`; el Poll de la
  app (100 ms) filtra por `hotkey.id` y hace toggle. El mismo contrato que la
  parte de Windows (app.rs/ui/poll.rs no distinguen uno de otro).
- Id del evento: FNV-1a de 32 bits del texto canónico del atajo ("Ctrl+Shift+D"),
  el mismo análisis que se usa al normalizar la configuración común a los dos
  sistemas (hay tests que lo fijan).
- Limpieza: al morir la app el socket se borra (y en cada arranque se hace un
  unlink previo de un socket abandonado por una ejecución anterior).
- Palabra reservada "off" y aguante ante líneas desconocidas: ver arriba.
