//! Linux + Vulkan: que un ICD roto no tumbe la app al arrancar.
//!
//! Con `--features vulkan`, ggml sondea TODOS los drivers que ve el cargador de
//! Vulkan nada más construir su registro (también con `use_gpu=false`), y un
//! ICD inservible — un `nvidia_icd.json` sin GPU NVIDIA, como el portátil AMD
//! de `docs/PORT-LINUX/PRUEBA-AMD.md` — hace segfault DENTRO del cargador
//! (`vkEnumerateInstanceExtensionProperties`) antes de que whisper.cpp pueda
//! caer a CPU.
//!
//! Arreglo: al arrancar se sondea cada manifiesto en un proceso hijo (si el
//! hijo se cae o se cuelga, el padre sigue); los que no dan ningún dispositivo
//! se le quitan al cargador con `VK_LOADER_DRIVERS_DISABLE` (globs sobre el
//! nombre del manifiesto; loader >= 1.3.234). Si no sirve ninguno, el cargador
//! ve cero drivers y whisper.cpp usa CPU. Si el usuario ya fijó
//! `VK_ICD_FILENAMES` o `VK_DRIVER_FILES`, manda su ajuste y no se toca nada.

use std::sync::atomic::{AtomicBool, Ordering};

/// El arranque descartó todos los ICD: no hay GPU con la que intentarlo.
static SIN_GPU: AtomicBool = AtomicBool::new(false);

/// ¿Se descartaron todos los ICD de Vulkan? `transcribe` lo usa para el
/// `use_gpu` del log y de whisper.cpp. Sin `sanear()` (o fuera de Linux) es
/// siempre `false`.
pub fn sin_gpu() -> bool {
    SIN_GPU.load(Ordering::Relaxed)
}

/// Globs para `VK_LOADER_DRIVERS_DISABLE` de los manifiestos que NO sirven
/// —lista de `(nombre_del_fichero, sirve)`—, separados por comas. `None` si no
/// hay nada que desactivar (sirven todos o la lista está vacía).
///
/// El cargador compara el glob con el NOMBRE del manifiesto entero, así que el
/// nombre tal cual vale sin comodines. El separador es la coma: un nombre con
/// coma no se puede expresar y ese ICD no se desactiva (no existe ninguno así).
#[cfg_attr(not(all(target_os = "linux", feature = "vulkan")), allow(dead_code))]
pub fn globs_desactivados(manifiestos: &[(String, bool)]) -> Option<String> {
    let malos: Vec<&str> = manifiestos
        .iter()
        .filter(|(_, sirve)| !sirve)
        .map(|(nombre, _)| nombre.as_str())
        .filter(|nombre| !nombre.contains(','))
        .collect();
    if malos.is_empty() {
        None
    } else {
        Some(malos.join(","))
    }
}

/// Al arranque. En Linux con la opción `vulkan` quita del cargador los ICD que
/// se caen; en el resto de casos (y sin esa opción) no hace nada.
pub fn sanear() {
    #[cfg(all(target_os = "linux", feature = "vulkan"))]
    linux::sanear();
}

#[cfg(all(target_os = "linux", feature = "vulkan"))]
mod linux {
    use super::*;
    use std::ffi::{c_char, c_int, c_void, CString};
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::ptr;

    /// Punto de entrada de Linux: sondea los manifiestos y le dice al cargador
    /// cuáles no debe abrir.
    pub fn sanear() {
        // El rodeo a mano manda: si el usuario ya fijó el ICD, no se toca.
        if ["VK_ICD_FILENAMES", "VK_DRIVER_FILES"]
            .iter()
            .any(|v| std::env::var_os(v).is_some())
        {
            return;
        }
        let diagnostico: Vec<(String, bool)> = manifiestos()
            .into_iter()
            .map(|m| {
                let nombre = m
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let sirve = sirve(&m);
                (nombre, sirve)
            })
            .collect();
        if diagnostico.is_empty() {
            return; // sin manifiestos no hay nada que filtrar (ni con qué comparar)
        }
        let malos: Vec<&str> = diagnostico
            .iter()
            .filter(|(_, sirve)| !sirve)
            .map(|(n, _)| n.as_str())
            .collect();
        let Some(globs) = globs_desactivados(&diagnostico) else {
            return; // sirven todos: se deja el entorno como estaba
        };
        crate::log!(
            "vulkan",
            "ICD que no da dispositivo (o que tumba al cargador al sondearlo): {}",
            malos.join(", ")
        );
        // Si el usuario ya tenía su propia lista, se suma a la nuestra.
        let globs = match std::env::var("VK_LOADER_DRIVERS_DISABLE") {
            Ok(previo) if !previo.trim().is_empty() => format!("{previo},{globs}"),
            _ => globs,
        };
        std::env::set_var("VK_LOADER_DRIVERS_DISABLE", &globs);
        crate::log!("vulkan", "VK_LOADER_DRIVERS_DISABLE={globs}");
        // Ninguno sirve: el cargador ve cero drivers y ggml se queda en CPU
        // («No devices found», el mismo camino que un equipo sin Vulkan).
        if diagnostico.iter().all(|(_, sirve)| !sirve) {
            SIN_GPU.store(true, Ordering::Relaxed);
            crate::log!(
                "vulkan",
                "ningún ICD de Vulkan utilizable: la transcripción va en CPU"
            );
        }
    }

    /// Directorios por defecto donde busca el cargador (LoaderDriverInterface:
    /// XDG y las rutas del sistema).
    fn manifiestos() -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = Vec::new();
        match std::env::var_os("XDG_DATA_HOME") {
            Some(d) => dirs.push(PathBuf::from(d).join("vulkan/icd.d")),
            None => {
                if let Some(h) = std::env::var_os("HOME") {
                    dirs.push(PathBuf::from(h).join(".local/share/vulkan/icd.d"));
                }
            }
        }
        let datos = std::env::var("XDG_DATA_DIRS")
            .unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
        for d in datos.split(':').filter(|d| !d.is_empty()) {
            dirs.push(Path::new(d).join("vulkan/icd.d"));
        }
        for d in [
            "/etc/vulkan/icd.d",
            "/usr/local/etc/vulkan/icd.d",
            "/etc/xdg/vulkan/icd.d",
            "/run/vulkan/icd.d",
        ] {
            dirs.push(PathBuf::from(d));
        }
        let mut fuera = Vec::new();
        for d in dirs {
            let Ok(ls) = std::fs::read_dir(&d) else { continue };
            for e in ls.flatten() {
                let p = e.path();
                if p.extension().is_some_and(|x| x == "json") {
                    fuera.push(p);
                }
            }
        }
        fuera
    }

    #[repr(C)]
    struct VkApplicationInfo {
        s_type: i32,
        p_next: *const c_void,
        p_application_name: *const c_char,
        application_version: u32,
        p_engine_name: *const c_char,
        engine_version: u32,
        api_version: u32,
    }
    #[repr(C)]
    struct VkInstanceCreateInfo {
        s_type: i32,
        p_next: *const c_void,
        flags: u32,
        p_application_info: *const VkApplicationInfo,
        enabled_layer_count: u32,
        pp_enabled_layer_names: *const *const c_char,
        enabled_extension_count: u32,
        pp_enabled_extension_names: *const *const c_char,
    }
    type VkCreateInstance =
        unsafe extern "C" fn(*const VkInstanceCreateInfo, *const c_void, *mut *mut c_void) -> i32;
    type VkEnumeratePhysicalDevices =
        unsafe extern "C" fn(*mut c_void, *mut u32, *mut *mut c_void) -> i32;

    /// Símbolo de `libvulkan.so.1` ya abierta (`nombre` con su `\0`).
    unsafe fn simbolo<T: Copy>(lib: *mut c_void, nombre: &[u8]) -> Option<T> {
        let p = libc::dlsym(lib, nombre.as_ptr() as *const c_char);
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute_copy(&p))
        }
    }

    /// Hijo: sondea un manifiesto por el mismo camino que usa ggml (el cargador
    /// de Vulkan, con ese único ICD). `true` = crea la instancia y ve algún
    /// dispositivo. Un segfault del cargador o del driver aquí solo mata al hijo.
    unsafe fn sondea(manifiesto: &Path) -> bool {
        let Ok(ruta) = CString::new(manifiesto.as_os_str().as_bytes()) else {
            return false;
        };
        libc::alarm(5); // un ICD que se cuelga no puede frenar el arranque
        // Los avisos del cargador y del driver van a stderr: a la basura, para
        // que no ensucien el log de la app.
        let null = libc::open(b"/dev/null\0".as_ptr() as *const c_char, libc::O_WRONLY);
        if null >= 0 {
            libc::dup2(null, 1);
            libc::dup2(null, 2);
        }
        libc::setenv(
            b"VK_ICD_FILENAMES\0".as_ptr() as *const c_char,
            ruta.as_ptr(),
            1,
        );
        libc::unsetenv(b"VK_DRIVER_FILES\0".as_ptr() as *const c_char);
        let lib = libc::dlopen(
            b"libvulkan.so.1\0".as_ptr() as *const c_char,
            libc::RTLD_NOW | libc::RTLD_LOCAL,
        );
        if lib.is_null() {
            return false;
        }
        let Some(crear) = simbolo::<VkCreateInstance>(lib, b"vkCreateInstance\0") else {
            return false;
        };
        let Some(enumerar) = simbolo::<VkEnumeratePhysicalDevices>(lib, b"vkEnumeratePhysicalDevices\0")
        else {
            return false;
        };
        let app = VkApplicationInfo {
            s_type: 0,
            p_next: ptr::null(),
            p_application_name: b"silb-sondeo\0".as_ptr() as *const c_char,
            application_version: 1,
            p_engine_name: ptr::null(),
            engine_version: 0,
            api_version: (1 << 22) | (1 << 12), // 1.1
        };
        let info = VkInstanceCreateInfo {
            s_type: 1,
            p_next: ptr::null(),
            flags: 0,
            p_application_info: &app,
            enabled_layer_count: 0,
            pp_enabled_layer_names: ptr::null(),
            enabled_extension_count: 0,
            pp_enabled_extension_names: ptr::null(),
        };
        let mut inst: *mut c_void = ptr::null_mut();
        if crear(&info, ptr::null(), &mut inst) != 0 || inst.is_null() {
            return false;
        }
        let mut n: u32 = 0;
        enumerar(inst, &mut n, ptr::null_mut()) == 0 && n > 0
    }

    /// Padre: sondea en un proceso hijo. Sin `fork` (o si falla el `waitpid`) no
    /// hay diagnóstico: ante la duda el ICD se deja como estaba.
    fn sirve(manifiesto: &Path) -> bool {
        let pid = unsafe { libc::fork() };
        if pid < 0 {
            return true;
        }
        if pid == 0 {
            let ok = unsafe { sondea(manifiesto) };
            unsafe { libc::_exit(if ok { 0 } else { 1 }) };
        }
        let mut estado: c_int = 0;
        unsafe {
            libc::waitpid(pid, &mut estado, 0) == pid
                && libc::WIFEXITED(estado)
                && libc::WEXITSTATUS(estado) == 0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs_desactivados_solo_los_inservibles() {
        let diag = vec![
            ("radeon_icd.x86_64.json".to_string(), true),
            ("nvidia_icd.json".to_string(), false),
        ];
        assert_eq!(globs_desactivados(&diag).as_deref(), Some("nvidia_icd.json"));
    }

    #[test]
    fn globs_desactivados_nada_si_sirven_todos_o_no_hay_lista() {
        let todos_buenos = vec![("radeon_icd.x86_64.json".to_string(), true)];
        assert_eq!(globs_desactivados(&todos_buenos), None);
        assert_eq!(globs_desactivados(&[]), None);
        let todos_malos = vec![
            ("nvidia_icd.json".to_string(), false),
            ("intel_icd.x86_64.json".to_string(), false),
        ];
        assert_eq!(
            globs_desactivados(&todos_malos).as_deref(),
            Some("nvidia_icd.json,intel_icd.x86_64.json")
        );
    }
}
