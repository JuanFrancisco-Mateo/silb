//! Solo puede haber una copia abierta: una segunda ejecución de `silb.exe`
//! no debe quitar ni duplicar el atajo global. Sin esto, el `RegisterHotKey`
//! de la segunda fallaría sin avisar (Windows no deja dos registros del mismo
//! atajo), la segunda bandeja se acumularía y el usuario vería dos burbujas.
//!
//! Cómo: un mutex con nombre de Windows (`CreateMutexW`). El nombre vive en
//! `Local\` (por sesión de usuario): dos sesiones de escritorio distintas
//! pueden tener su copia —que es lo correcto para una app de usuario— pero
//! dentro de la misma sesión solo pasa la primera.

#[cfg(target_os = "windows")]
use std::sync::OnceLock;

/// `Local\` = por sesión de usuario (no para toda la máquina). Nombre fijo de
/// la app: cualquier proceso que lo sepa ve el mismo mutex.
pub const MUTEX_NAME: &str = "Local\\WhisprOpen-SingleInstance";

/// `GetLastError` de un `CreateMutexW` sobre un mutex que ya existía.
#[cfg(target_os = "windows")]
const ERROR_ALREADY_EXISTS: u32 = 183;

/// Handle del mutex, vivo mientras viva el proceso (si se cerrara, otra
/// copia podría colarse). Se guarda como `usize` porque un HANDLE (puntero
/// crudo) no se puede compartir entre hilos y los statics lo exigen.
#[cfg(target_os = "windows")]
static MUTEX: OnceLock<usize> = OnceLock::new();

/// Intenta coger el turno. `true` = esta ejecución es la primera (se queda con
/// el mutex); `false` = ya hay otra copia y esta debe salir sin registrar
/// atajo, bandeja ni burbuja.
///
/// Si el mutex no se pudiera crear (memoria agotada…), se devuelve `true`:
/// mejor una app sin esta protección que una app que no arranca por su propio
/// mecanismo anti-duplicados (el atajo ya se queda en modo sin atajo solo si
/// el registro falla).
#[cfg(target_os = "windows")]
pub fn acquire() -> bool {
    if *MUTEX.get_or_init(|| 0) != 0 {
        // Ya lo tiene este mismo proceso (llamada repetida).
        return true;
    }
    match acquire_named(MUTEX_NAME) {
        // La otra copia es la dueña.
        None => false,
        // `0` = sin guard (no se pudo crear el mutex), pero se arranca igual.
        Some(handle) => {
            if handle != 0 {
                let _ = MUTEX.set(handle);
            }
            true
        }
    }
}

/// Crea el mutex con nombre. `None` = ya existía y lo tiene otro proceso;
/// `Some(handle)` = somos los dueños (`0` si ni siquiera se pudo crear, que
/// cuenta como arrancar sin guard). Separado de [`acquire`] para poder
/// probarlo con un nombre libre: un test que depende de que el usuario haya
/// cerrado la app no es un test.
#[cfg(target_os = "windows")]
fn acquire_named(mutex_name: &str) -> Option<usize> {
    let mut name: Vec<u16> = mutex_name.encode_utf16().collect();
    name.push(0);
    unsafe {
        let handle = winapi::um::synchapi::CreateMutexW(
            std::ptr::null_mut(),
            0,
            name.as_ptr(),
        );
        if handle.is_null() {
            crate::log!(
                "single-instance",
                "no se pudo crear el mutex {mutex_name} (GetLastError={}); \
                 se continúa sin guard",
                winapi::um::errhandlingapi::GetLastError()
            );
            return Some(0);
        }
        if winapi::um::errhandlingapi::GetLastError() == ERROR_ALREADY_EXISTS {
            // La otra copia es la dueña: se suelta nuestro handle de más.
            winapi::um::handleapi::CloseHandle(handle);
            None
        } else {
            Some(handle as usize)
        }
    }
}

/// [Linux/macOS] Protección con un fichero bloqueado (`flock`) en
/// `$XDG_RUNTIME_DIR/whispr-open/instance.lock` (`$TMPDIR` si no está).
/// flock lo suelta el sistema al morir el proceso, así que un cierre brusco
/// no deja el candado pegado. `true` = esta copia es la dueña.
///
/// ponytail: el bloqueo se mantiene con `mem::forget` (dura lo que dura el
/// proceso, que es justo lo que queremos); si algún día hacen falta
/// «segundas copias que avisan a la primera», guardar el File en un OnceLock
/// y usar el socket de aviso.
#[cfg(not(target_os = "windows"))]
pub fn acquire() -> bool {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("whispr-open");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("instance.lock");
    match std::fs::File::create(&path) {
        Ok(file) => match file.try_lock() {
            Ok(()) => {
                let _ = std::fs::write(dir.join("instance.pid"), std::process::id().to_string());
                std::mem::forget(file);
                true
            }
            Err(_) => false,
        },
        // Si no se puede crear el fichero (disco raro), no se bloquea el arranque.
        Err(_) => true,
    }
}

/// Aviso del sistema para quien abrió la segunda copia con doble clic y no ve
/// nada: la app que ya corría sigue en la bandeja.
#[cfg(target_os = "windows")]
pub fn notify_second_instance() {
    // MessageBoxW pide texto UTF-16: se cierra con NUL.
    let mut texto: Vec<u16> =
        "Ya hay otra instancia de Silb abierta.\n\nMira la bandeja del sistema (junto al reloj) para usarla."
            .encode_utf16()
            .collect();
    texto.push(0);
    let mut titulo: Vec<u16> = "Silb".encode_utf16().collect();
    titulo.push(0);
    unsafe {
        winapi::um::winuser::MessageBoxW(
            std::ptr::null_mut(),
            texto.as_ptr(),
            titulo.as_ptr(),
            winapi::um::winuser::MB_OK | winapi::um::winuser::MB_ICONINFORMATION,
        );
    }
}

/// Versión para otros sistemas (ahí el aviso de verdad es un `MessageBoxW`).
#[cfg(not(target_os = "windows"))]
pub fn notify_second_instance() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "windows")]
    #[test]
    fn la_segunda_adquisicion_ve_el_mutex_ocupado() {
        // Nombre único por ejecución de los tests: el mutex real de la app lo
        // puede tener abierto Silb (y entonces el test fallaría por algo que
        // no está probando). Lo que se prueba es el mecanismo: la segunda
        // creación del MISMO nombre da ERROR_ALREADY_EXISTS, que es justo lo
        // que ve la segunda copia de la app.
        let name = format!("Local\\WhisprOpen-Test-{}", std::process::id());
        assert!(
            acquire_named(&name).is_some(),
            "la primera adquisición de un nombre libre pasa"
        );
        assert!(
            acquire_named(&name).is_none(),
            "una segunda creación del mismo nombre ve ERROR_ALREADY_EXISTS"
        );
    }

    #[test]
    fn el_nombre_del_mutex_es_local_a_la_sesion() {
        // `Local\`: dos sesiones de usuario distintas no se pisan, pero dentro
        // de la misma sesión solo pasa una copia.
        assert!(MUTEX_NAME.starts_with("Local\\"));
        assert!(MUTEX_NAME.contains("WhisprOpen"));
    }
}
