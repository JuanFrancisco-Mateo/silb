//! Actualizaciones: mirar si hay versión nueva en GitHub, bajar el instalador
//! y comprobar su SHA-256 antes de lanzarlo. El diseño está en
//! `docs/ACTUALIZACIONES.md` (E18); la UI que lo usa vive en `app`/`ui` (E20).

use std::cmp::Ordering;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

/// Repo de GitHub donde se publican las releases.
pub const REPO: &str = "JuanFrancisco-Mateo/silb";

/// Datos de una release publicada que trae instalador y su `.sha256`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    /// Versión sin la `v` del tag (p. ej. `0.9.2`).
    pub version: String,
    /// Tag de la release (p. ej. `v0.9.2`).
    pub tag: String,
    /// Notas de la release (el `body` de GitHub).
    pub notes: String,
    /// Marca `prerelease` de GitHub.
    pub prerelease: bool,
    /// URL de `silb-<v>-setup.exe`.
    pub setup_url: String,
    /// URL de `silb-<v>-setup.exe.sha256`.
    pub setup_sha_url: String,
}

/// Versión de esta compilación (la de `Cargo.toml`).
pub fn version_actual() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Compara dos versiones semver `X.Y.Z[-pre]` (con o sin `v` delante). Una
/// pre-release es menor que su versión final: `1.0.0-rc.1` < `1.0.0`.
pub fn comparar_versiones(a: &str, b: &str) -> Ordering {
    let (nucleo_a, pre_a) = partir_version(a);
    let (nucleo_b, pre_b) = partir_version(b);
    let n = nucleo_a.len().max(nucleo_b.len());
    for i in 0..n {
        let x = nucleo_a.get(i).copied().unwrap_or(0);
        let y = nucleo_b.get(i).copied().unwrap_or(0);
        if x != y {
            return x.cmp(&y);
        }
    }
    match (pre_a, pre_b) {
        (None, None) => Ordering::Equal,
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (Some(x), Some(y)) => comparar_pre(x, y),
    }
}

/// `X.Y.Z[-pre]` -> números del núcleo y la parte `pre` (sin ella, `None`).
fn partir_version(v: &str) -> (Vec<u64>, Option<&str>) {
    let v = v.strip_prefix('v').unwrap_or(v).trim();
    let (nucleo, pre) = match v.split_once('-') {
        Some((n, p)) => (n, Some(p)),
        None => (v, None),
    };
    let nums = nucleo
        .split('.')
        .map(|s| s.trim().parse::<u64>().unwrap_or(0))
        .collect();
    (nums, pre)
}

/// Compara la parte `pre` identificador a identificador (regla semver:
/// numérico por valor, numérico < alfabético, alfabético en ASCII).
fn comparar_pre(a: &str, b: &str) -> Ordering {
    let mut ia = a.split('.');
    let mut ib = b.split('.');
    loop {
        match (ia.next(), ib.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => {
                let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(nx), Ok(ny)) => nx.cmp(&ny),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => x.cmp(y),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

/// Tag `vX.Y.Z[-pre]` -> versión `X.Y.Z[-pre]`. Cualquier otro tag (sin `v`,
/// con letras en el núcleo, con cuatro números) no es una release de Silb.
fn version_de_tag(tag: &str) -> Option<&str> {
    let resto = tag.strip_prefix('v')?;
    let (nucleo, pre) = match resto.split_once('-') {
        Some((n, p)) => (n, Some(p)),
        None => (resto, None),
    };
    let mut partes = nucleo.split('.');
    let (x, y, z) = (partes.next()?, partes.next()?, partes.next()?);
    if partes.next().is_some() {
        return None;
    }
    let es_numero = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !es_numero(x) || !es_numero(y) || !es_numero(z) {
        return None;
    }
    if matches!(pre, Some(p) if p.is_empty()) {
        return None;
    }
    Some(resto)
}

/// Recorre el JSON de `GET /repos/REPO/releases` y devuelve la release más
/// alta que tenga los DOS assets (`silb-<v>-setup.exe` y su `.sha256`), solo
/// si es mayor que `version_actual`. Los borradores (`draft`) se ignoran; las
/// pre-release valen si son más nuevas que la actual.
pub fn elegir_release(
    releases_json: &str,
    version_actual: &str,
) -> Result<Option<ReleaseInfo>, String> {
    let json: serde_json::Value = serde_json::from_str(releases_json)
        .map_err(|e| format!("respuesta de GitHub que no se entiende: {e}"))?;
    let lista = json
        .as_array()
        .ok_or_else(|| "la respuesta de GitHub no es una lista de releases".to_string())?;
    let mut mejor: Option<ReleaseInfo> = None;
    for r in lista {
        if r["draft"].as_bool().unwrap_or(false) {
            continue;
        }
        let Some(tag) = r["tag_name"].as_str() else {
            continue;
        };
        let Some(version) = version_de_tag(tag) else {
            continue;
        };
        let nombre_setup = format!("silb-{version}-setup.exe");
        let nombre_sha = format!("{nombre_setup}.sha256");
        let url_de = |nombre: &str| -> Option<String> {
            r["assets"]
                .as_array()?
                .iter()
                .find(|a| a["name"].as_str() == Some(nombre))
                .and_then(|a| a["browser_download_url"].as_str())
                .map(str::to_string)
        };
        let (Some(setup_url), Some(setup_sha_url)) = (url_de(&nombre_setup), url_de(&nombre_sha))
        else {
            continue;
        };
        // El .sha256 se baja del mismo origen que el instalador: en `http` se
        // podría sustituir el fichero y su hash a la vez.
        if !setup_url.starts_with("https://") || !setup_sha_url.starts_with("https://") {
            continue;
        }
        let info = ReleaseInfo {
            version: version.to_string(),
            tag: tag.to_string(),
            notes: r["body"].as_str().unwrap_or("").to_string(),
            prerelease: r["prerelease"].as_bool().unwrap_or(false),
            setup_url,
            setup_sha_url,
        };
        let mas_nueva = match &mejor {
            Some(m) => comparar_versiones(&info.version, &m.version) == Ordering::Greater,
            None => true,
        };
        if mas_nueva {
            mejor = Some(info);
        }
    }
    Ok(mejor.filter(|r| comparar_versiones(&r.version, version_actual) == Ordering::Greater))
}

/// Saca el hash del texto de un `.sha256` (formato `sha256sum`: primera
/// palabra de 64 hex). `None` si la primera palabra no es un hash.
pub fn sha256_esperado(sha_txt: &str) -> Option<String> {
    let primera = sha_txt.split_whitespace().next()?;
    (primera.len() == 64 && primera.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| primera.to_ascii_lowercase())
}

/// SHA-256 en hex (minúsculas) del contenido de un fichero.
pub fn sha256_de_fichero(ruta: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(ruta)?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Agente de red con tope al conectar y a cada trozo, sin tope global: una
/// descarga lenta pero viva tiene que poder terminar (igual que los modelos).
fn download_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .build()
}

/// Pregunta a la API de GitHub por las últimas releases (tope de 15 s) y
/// devuelve la que toque instalar, si la hay.
pub fn buscar_actualizacion(actual: &str) -> Result<Option<ReleaseInfo>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases?per_page=20");
    let resp = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .user_agent(&format!("silb/{}", version_actual()))
        .build()
        .get(&url)
        .call()
        .map_err(|e| format!("no se pudo consultar GitHub: {e}"))?;
    let json = resp
        .into_string()
        .map_err(|e| format!("respuesta ilegible de GitHub: {e}"))?;
    elegir_release(&json, actual)
}

/// Baja el `.sha256` y el instalador a `destino_dir`, avisa del progreso y
/// devuelve la ruta del setup solo si el SHA-256 cuadra; si algo falla, borra
/// el instalador y no lo deja a medias en disco.
pub fn descargar_instalador(
    release: &ReleaseInfo,
    destino_dir: &Path,
    progreso: &mut dyn FnMut(u64, Option<u64>),
) -> Result<PathBuf, String> {
    for (que, url) in [("instalador", &release.setup_url), (".sha256", &release.setup_sha_url)] {
        if !url.starts_with("https://") {
            return Err(format!("la URL del {que} no es https: {url}"));
        }
    }
    std::fs::create_dir_all(destino_dir)
        .map_err(|e| format!("no se pudo crear {destino_dir:?}: {e}"))?;
    let nombre = release
        .setup_url
        .rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .ok_or_else(|| format!("URL del instalador rara: {}", release.setup_url))?;
    let setup = destino_dir.join(nombre);
    let agent = download_agent();
    // El `.sha256` pesa nada y se lee a memoria: si no trae un hash válido no
    // se gasta la descarga del instalador.
    let sha_txt = agent
        .get(&release.setup_sha_url)
        .call()
        .map_err(|e| format!("no se pudo descargar el .sha256: {e}"))?
        .into_string()
        .map_err(|e| format!("respuesta ilegible del .sha256: {e}"))?;
    let esperado = sha256_esperado(&sha_txt)
        .ok_or_else(|| format!("el .sha256 de {} no trae un hash válido", release.tag))?;
    let resp = agent
        .get(&release.setup_url)
        .call()
        .map_err(|e| format!("no se pudo descargar el instalador: {e}"))?;
    let total = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());
    // El bloque aparte deja un solo sitio que borra el fichero si falla la
    // descarga o el hash.
    let outcome = (|| -> Result<(), String> {
        let mut f = std::fs::File::create(&setup)
            .map_err(|e| format!("no se pudo crear {setup:?}: {e}"))?;
        let mut reader = resp.into_reader();
        let mut buf = [0u8; 64 * 1024];
        let mut bajado = 0u64;
        let mut ultimo_aviso = 0u64;
        // Aviso como mucho una vez por 1 % (o por MB sin tamaño conocido).
        let paso = match total {
            Some(t) if t > 0 => (t / 100).max(1),
            _ => 1 << 20,
        };
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| format!("error de descarga: {e}"))?;
            if n == 0 {
                break;
            }
            f.write_all(&buf[..n])
                .map_err(|e| format!("error escribiendo el instalador: {e}"))?;
            bajado += n as u64;
            if bajado - ultimo_aviso >= paso {
                ultimo_aviso = bajado;
                progreso(bajado, total);
            }
        }
        drop(f);
        progreso(bajado, total.map(|t| t.max(bajado)));
        let real = sha256_de_fichero(&setup)
            .map_err(|e| format!("no se pudo leer el instalador descargado: {e}"))?;
        if real != esperado {
            return Err(format!(
                "el SHA-256 del instalador no cuadra (esperado {esperado}, bajado {real})"
            ));
        }
        Ok(())
    })();
    if let Err(e) = outcome {
        let _ = std::fs::remove_file(&setup);
        return Err(e);
    }
    Ok(setup)
}

/// Lanza el instalador en silencio. No espera a que acabe: el instalador
/// cierra la app para reemplazarla.
#[cfg(windows)]
pub fn lanzar_instalador(setup: &Path) -> std::io::Result<()> {
    std::process::Command::new(setup)
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"])
        .spawn()
        .map(|_| ())
}

/// Fuera de Windows no hay instalador que lanzar.
#[cfg(not(windows))]
pub fn lanzar_instalador(_setup: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "la actualización automática solo existe en Windows",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compara_versiones_bien() {
        assert_eq!(comparar_versiones("0.9.10", "0.9.2"), Ordering::Greater);
        assert_eq!(comparar_versiones("1.0.0", "1.0.0-rc.1"), Ordering::Greater);
        assert_eq!(comparar_versiones("0.9.2", "0.9.2"), Ordering::Equal);
        assert_eq!(comparar_versiones("v0.9.2", "0.9.2"), Ordering::Equal);
        assert_eq!(comparar_versiones("1.0.0-rc.1", "1.0.0-rc.2"), Ordering::Less);
        assert_eq!(comparar_versiones("0.9.2", "0.10.0"), Ordering::Less);
    }

    fn asset(nombre: &str) -> String {
        format!(
            r#"{{"name":"{nombre}","browser_download_url":"https://example.com/{nombre}"}}"#
        )
    }

    fn release(tag: &str, draft: bool, pre: bool, assets: &[&str]) -> String {
        let lista: Vec<String> = assets.iter().map(|a| asset(a)).collect();
        format!(
            r#"{{"tag_name":"{tag}","draft":{draft},"prerelease":{pre},"body":"notas de {tag}","assets":[{}]}}"#,
            lista.join(",")
        )
    }

    fn json(releases: Vec<String>) -> String {
        format!("[{}]", releases.join(","))
    }

    #[test]
    fn elige_la_mas_alta_con_assets() {
        let j = json(vec![
            // borrador más alto: fuera
            release("v9.9.9", true, false, &["silb-9.9.9-setup.exe", "silb-9.9.9-setup.exe.sha256"]),
            // release válida
            release("v0.9.2", false, false, &["silb-0.9.2-setup.exe", "silb-0.9.2-setup.exe.sha256"]),
            // pre-release más nueva: gana
            release("v1.0.0-rc.1", false, true, &["silb-1.0.0-rc.1-setup.exe", "silb-1.0.0-rc.1-setup.exe.sha256"]),
            // sin el .sha256: fuera aunque sea más nueva
            release("v2.0.0", false, false, &["silb-2.0.0-setup.exe"]),
            // tag que no es vX.Y.Z: fuera
            release("nightly", false, false, &["silb-nightly-setup.exe", "silb-nightly-setup.exe.sha256"]),
        ]);
        let r = elegir_release(&j, "0.9.2").unwrap().expect("debería haber actualización");
        assert_eq!(r.version, "1.0.0-rc.1");
        assert_eq!(r.tag, "v1.0.0-rc.1");
        assert!(r.prerelease);
        assert_eq!(r.notes, "notas de v1.0.0-rc.1");
        assert_eq!(r.setup_url, "https://example.com/silb-1.0.0-rc.1-setup.exe");
        assert_eq!(
            r.setup_sha_url,
            "https://example.com/silb-1.0.0-rc.1-setup.exe.sha256"
        );
    }

    #[test]
    fn misma_version_no_avisa() {
        let j = json(vec![release(
            "v0.9.2",
            false,
            false,
            &["silb-0.9.2-setup.exe", "silb-0.9.2-setup.exe.sha256"],
        )]);
        assert_eq!(elegir_release(&j, "0.9.2").unwrap(), None);
        // y una más vieja tampoco
        assert_eq!(elegir_release(&j, "0.10.0").unwrap(), None);
    }

    #[test]
    fn url_que_no_es_https_se_descarta() {
        let http = r#"{"tag_name":"v3.0.0","draft":false,"prerelease":false,"body":"x","assets":[
            {"name":"silb-3.0.0-setup.exe","browser_download_url":"http://example.com/silb-3.0.0-setup.exe"},
            {"name":"silb-3.0.0-setup.exe.sha256","browser_download_url":"http://example.com/silb-3.0.0-setup.exe.sha256"}]}"#;
        assert_eq!(elegir_release(&json(vec![http.to_string()]), "0.9.2").unwrap(), None);
    }

    #[test]
    fn sin_assets_no_hay_actualizacion() {
        let j = json(vec![release("v3.0.0", false, false, &["silb-3.0.0-setup.exe"])]);
        assert_eq!(elegir_release(&j, "0.9.2").unwrap(), None);
    }

    #[test]
    fn sha256_esperado_lee_primera_palabra() {
        let h = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(
            sha256_esperado(&format!("{h}  silb-0.9.2-setup.exe\n")),
            Some(h.to_string())
        );
        assert_eq!(sha256_esperado("no es un hash"), None);
        assert_eq!(sha256_esperado(""), None);
    }

    #[test]
    fn sha256_de_fichero_vector_abc() {
        let ruta = std::env::temp_dir().join(format!("silb-update-test-{}.txt", std::process::id()));
        std::fs::write(&ruta, b"abc").unwrap();
        let real = sha256_de_fichero(&ruta).unwrap();
        let _ = std::fs::remove_file(&ruta);
        assert_eq!(real, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
