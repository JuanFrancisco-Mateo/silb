# Documentación de Silb

Silb convierte tu voz en texto sin salir de tu ordenador. Aquí está todo lo que
hay escrito sobre cómo se usa, cómo está hecho por dentro y cómo se empaqueta.

## Para usarlo

- [Guía de usuario](GUIA-USUARIO.md) - instalar, dictar, atajo global, ajustes y
  problemas frecuentes.
- [SETUP](SETUP.md) - elegir y configurar el corrector con IA (local, propio o
  en la nube).
- [Privacidad](PRIVACIDAD.md) - qué hace cada modo de IA y qué sale de tu PC.
- [Actualizaciones](ACTUALIZACIONES.html) - cómo busca, descarga e instala una
  versión nueva la sección Actualizaciones de Ajustes: fuente, SHA-256 y límites.

## Para entenderlo

- [Arquitectura](ARQUITECTURA.md) - recorrido del código para quien no ha tocado
  Rust: micrófono → whisper → limpieza → inyección.
- [Corrección por voz](CORRECCION-VOZ.md) - los tres modos de IA, los guards del
  texto dictado y las latencias medidas.
- [Diseño e ideas](UI-FUTURA.md) - lo que ya está y lo que queda en la interfaz.
- [Ver la UI en vivo](ui/UI-VIVO.md) - capturas reales de la marca de IA, la
  tinta sobre acentos claros y oscuros, la paleta propia y el aviso de contraste.
- [Notetaker de reuniones](NOTETAKER.md) - diseño de la transcripción con
  hablantes: qué se guarda, cómo se trocea una reunión, qué modelos harían falta
  y qué no se puede hacer sin ellos.

## Para empaquetarlo

- [Empaquetado](EMPAQUETADO.md) - instalador normal y online total, detección de
  la GPU, pack de CUDA y cómo se publica una release.
- [Firma de código](FIRMA.md) - si merece la pena pagar por firmar, con precios
  de 2026 y el plan del pipeline.
- [Roadmap](ROADMAP.md) - qué está hecho y qué viene después.

## Port a Linux

- [Dependencias](PORT-LINUX/DEPENDENCIAS.md)
- [Código: núcleo](PORT-LINUX/CODIGO-CORE.md) · [Código: interfaz](PORT-LINUX/CODIGO-UI.md)
- [Audio y runtime](PORT-LINUX/AUDIO-RUNTIME.md)
- [Scripts](PORT-LINUX/SCRIPTS.md)
- [Atajo global en Hyprland](PORT-LINUX/HOTKEY-HYPR.md)

## Port a Android

- [Plan del port](PORT-ANDROID/PLAN.md) - fases, arquitectura (Compose + Rust por
  JNI) y criterios de aceptación.

## Accesibilidad

- [Plan de accesibilidad](PLAN-ACCESIBILIDAD.md) - atajos de teclado, letra
  hasta el 200 %, sonidos de estado y lo que Iced no permite hacer.

---

El código está en [github.com/JuanFrancisco-Mateo/silb](https://github.com/JuanFrancisco-Mateo/silb)
y las descargas en [Releases](https://github.com/JuanFrancisco-Mateo/silb/releases).
