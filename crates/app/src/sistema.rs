//! Lo que se pide al sistema: abrir un archivo o una carpeta, copiar al portapapeles y saber su idioma.

use std::path::Path;
#[cfg(not(target_os = "android"))]
use std::process::Command;

/// Lanza un programa sin esperarlo (un hilo recoge su final para no dejar procesos zombis).
#[cfg(not(target_os = "android"))]
fn lanzar(mut orden: Command) {
    match orden.spawn() {
        Ok(mut hijo) => {
            std::thread::spawn(move || {
                let _ = hijo.wait();
            });
        }
        Err(e) => eprintln!("no se puede abrir: {e}"),
    }
}

/// Abre un archivo con su programa (el lector de EPUB) o una carpeta en el explorador de archivos.
pub fn abrir(ruta: &Path) {
    #[cfg(windows)]
    {
        let mut o = Command::new("explorer.exe");
        o.arg(ruta);
        lanzar(o);
    }
    #[cfg(all(unix, not(target_os = "android")))]
    {
        let mut o = Command::new("xdg-open");
        o.arg(ruta);
        lanzar(o);
    }
    #[cfg(target_os = "android")]
    crate::android::abrir(&ruta.to_string_lossy());
}

/// Abre la carpeta de un archivo; en Windows, con el archivo seleccionado.
pub fn mostrar_en_carpeta(archivo: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut o = Command::new("explorer.exe");
        // explorer necesita «/select,"ruta"» como un solo argumento, con las comillas tal cual
        o.raw_arg(format!("/select,\"{}\"", archivo.display()));
        lanzar(o);
    }
    #[cfg(all(unix, not(target_os = "android")))]
    if let Some(carpeta) = archivo.parent() {
        abrir(carpeta);
    }
    #[cfg(target_os = "android")]
    crate::android::mostrar_carpeta(archivo);
}

/// Nombre del programa que abre los EPUB en este equipo («calibre», «Foliate»…), para decirlo en la ayuda de
/// «Abrir el EPUB». `None` si no hay ninguno asociado o no se sabe.
#[cfg(not(target_os = "android"))]
pub fn programa_epub() -> Option<String> {
    let nombre = programa_epub_sistema()?;
    let nombre = nombre.trim();
    (!nombre.is_empty()).then(|| nombre.to_string())
}

#[cfg(windows)]
fn programa_epub_sistema() -> Option<String> {
    use windows_sys::Win32::UI::Shell::{ASSOCF_NOTRUNCATE, ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW};
    let extension: Vec<u16> = ".epub".encode_utf16().chain(Some(0)).collect();
    let mut texto = vec![0u16; 512];
    let mut largo = texto.len() as u32;
    // SAFETY: las cadenas acaban en 0 y `largo` dice cuánto cabe en `texto`
    let r = unsafe {
        AssocQueryStringW(
            ASSOCF_NOTRUNCATE,
            ASSOCSTR_FRIENDLYAPPNAME,
            extension.as_ptr(),
            std::ptr::null(),
            texto.as_mut_ptr(),
            &mut largo,
        )
    };
    if r != 0 {
        return None;
    }
    let fin = texto.iter().position(|&c| c == 0).unwrap_or(texto.len());
    Some(String::from_utf16_lossy(&texto[..fin]))
}

/// En Linux: el .desktop que da `xdg-mime` para los EPUB, y su `Name` (en el idioma del sistema si lo tiene).
#[cfg(all(unix, not(target_os = "android")))]
fn programa_epub_sistema() -> Option<String> {
    let salida = Command::new("xdg-mime").args(["query", "default", "application/epub+zip"]).output().ok()?;
    let escritorio = String::from_utf8(salida.stdout).ok()?.trim().to_string();
    if escritorio.is_empty() || escritorio.contains('/') {
        return None;
    }
    let mut carpetas = vec![std::env::var("XDG_DATA_HOME").map(std::path::PathBuf::from).unwrap_or_else(|_| {
        std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
    })];
    let datos = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    carpetas.extend(datos.split(':').filter(|c| !c.is_empty()).map(std::path::PathBuf::from));
    let contenido = carpetas.iter().find_map(|c| std::fs::read_to_string(c.join("applications").join(&escritorio)).ok())?;
    let idioma = idioma_sistema();
    let (mut nombre, mut localizado) = (None, None);
    for linea in contenido.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1) {
        let linea = linea.trim();
        if linea.starts_with('[') {
            break;
        }
        if let Some(v) = linea.strip_prefix("Name=") {
            nombre = Some(v.to_string());
        } else if let Some(v) = linea.strip_prefix(&format!("Name[{idioma}]=")) {
            localizado = Some(v.to_string());
        }
    }
    localizado.or(nombre)
}

#[cfg(not(target_os = "android"))]
thread_local! {
    // En Linux (X11), lo copiado solo está disponible mientras vive el portapapeles: se guarda para toda la sesión.
    static PORTAPAPELES: std::cell::RefCell<Option<arboard::Clipboard>> = const { std::cell::RefCell::new(None) };
}

/// Copia un texto al portapapeles.
#[cfg(target_os = "android")]
pub fn copiar(texto: &str) {
    crate::android::copiar(texto);
}

/// Copia un texto al portapapeles.
#[cfg(not(target_os = "android"))]
pub fn copiar(texto: &str) {
    PORTAPAPELES.with(|p| {
        let mut p = p.borrow_mut();
        if p.is_none() {
            *p = arboard::Clipboard::new().ok();
        }
        match p.as_mut().map(|c| c.set_text(texto)) {
            Some(Ok(())) => {}
            Some(Err(e)) => eprintln!("no se puede copiar: {e}"),
            None => eprintln!("no hay portapapeles"),
        }
    });
}

/// Idioma de la interfaz según el sistema: «es», «ca» o «en». Si el sistema usa otro idioma, inglés (como el
/// instalador de Windows).
pub fn idioma_sistema() -> &'static str {
    idioma_de_locale(&sys_locale::get_locale().unwrap_or_default())
}

fn idioma_de_locale(locale: &str) -> &'static str {
    let idioma = locale.split(['-', '_', '.', '@']).next().unwrap_or_default().to_ascii_lowercase();
    match idioma.as_str() {
        "es" => "es",
        "ca" => "ca",
        _ => "en",
    }
}

/// Idioma de la app según la configuración (0: el del sistema; 1: español; 2: català; 3: English).
pub fn idioma_elegido(idioma_app: i32) -> &'static str {
    match idioma_app {
        1 => "es",
        2 => "ca",
        3 => "en",
        _ => idioma_sistema(),
    }
}

/// Pone la interfaz en el idioma de la configuración.
pub fn aplicar_idioma(idioma_app: i32) {
    let idioma = idioma_elegido(idioma_app);
    // El castellano es el idioma original: su .po está vacío y solo sirve para la coma decimal
    if let Err(e) = slint::select_bundled_translation(idioma) {
        eprintln!("no se puede poner el idioma {idioma}: {e}");
    }
}

/// Tamaño del texto del sistema, en %.
pub struct TamanoTexto {
    /// El que ha elegido la persona en el sistema (80-225; 100 si no se sabe).
    pub porcentaje: i32,
    /// La parte que ya aplica el sistema al escalar toda la ventana, y que la app no debe aplicar otra vez.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    pub ya_aplicado: i32,
}

/// Lee el tamaño del texto del sistema. Es rápido (en Linux, como mucho un `gsettings get`), así que se puede
/// llamar cada vez que la ventana vuelve a estar delante.
pub fn tamano_texto() -> TamanoTexto {
    let (porcentaje, ya_aplicado) = tamano_texto_sistema();
    let ajustar = |p: i32| p.clamp(80, 225);
    TamanoTexto { porcentaje: ajustar(porcentaje), ya_aplicado: ajustar(ya_aplicado) }
}

/// Windows: Configuración › Accesibilidad › Tamaño del texto (`TextScaleFactor`, 100-225), lo mismo que usan el
/// Explorador y las apps de Windows. Solo agranda la letra: la escala de la pantalla va aparte.
#[cfg(windows)]
fn tamano_texto_sistema() -> (i32, i32) {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let clave: Vec<u16> = "Software\\Microsoft\\Accessibility".encode_utf16().chain(Some(0)).collect();
    let valor: Vec<u16> = "TextScaleFactor".encode_utf16().chain(Some(0)).collect();
    let mut dato: u32 = 0;
    let mut largo = std::mem::size_of::<u32>() as u32;
    // SAFETY: las cadenas acaban en 0 y `dato` tiene el tamaño que dice `largo`
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            clave.as_ptr(),
            valor.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut dato as *mut u32).cast(),
            &mut largo,
        )
    };
    (if r == 0 { dato as i32 } else { 100 }, 100)
}

/// Linux: el tamaño de la letra del escritorio.
/// - GNOME, Budgie, Pantheon, Unity y Cinnamon: el factor de escala del texto (`text-scaling-factor`). En X11 ese
///   factor ya va dentro de `Xft.dpi`, que winit usa como escala de toda la ventana: entonces ya está aplicado.
/// - KDE Plasma: el tamaño de la letra general (`font` de `kdeglobals`), comparado con los 10 puntos de serie.
/// - Los demás escritorios: 100 %.
#[cfg(all(unix, not(target_os = "android")))]
fn tamano_texto_sistema() -> (i32, i32) {
    let escritorio = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_uppercase();
    let es = |nombre: &str| escritorio.split(':').any(|e| e == nombre);
    let en_x11 = std::env::var_os("WAYLAND_DISPLAY").is_none_or(|w| w.is_empty());
    if es("KDE") {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")));
        let texto = base.and_then(|b| std::fs::read_to_string(b.join("kdeglobals")).ok()).unwrap_or_default();
        return (letra_kde(&texto).unwrap_or(100), 100);
    }
    let esquema = if es("X-CINNAMON") || es("CINNAMON") {
        "org.cinnamon.desktop.interface"
    } else if ["GNOME", "UBUNTU", "BUDGIE", "BUDGIE-DESKTOP", "PANTHEON", "UNITY"].iter().any(|e| es(e)) {
        "org.gnome.desktop.interface"
    } else {
        return (100, 100);
    };
    let factor = Command::new("gsettings")
        .args(["get", esquema, "text-scaling-factor"])
        .output()
        .ok()
        .filter(|s| s.status.success())
        .and_then(|s| String::from_utf8(s.stdout).ok())
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|f| f.is_finite() && *f > 0.0);
    let porcentaje = factor.map_or(100, |f| (f * 100.0).round() as i32);
    (porcentaje, if en_x11 { porcentaje } else { 100 })
}

/// Tamaño de la letra general de KDE en %, de la línea `font=Noto Sans,10,…` de `[General]` en `kdeglobals`.
#[cfg(all(unix, not(target_os = "android")))]
fn letra_kde(kdeglobals: &str) -> Option<i32> {
    let mut en_general = false;
    for linea in kdeglobals.lines() {
        let linea = linea.trim();
        if linea.starts_with('[') {
            en_general = linea == "[General]";
        } else if en_general && let Some(valor) = linea.strip_prefix("font=") {
            let puntos: f64 = valor.split(',').nth(1)?.trim().parse().ok()?;
            return (puntos > 0.0).then(|| (puntos * 10.0).round() as i32);
        }
    }
    None
}

/// Android: Ajustes › Pantalla › Tamaño de la fuente.
#[cfg(target_os = "android")]
fn tamano_texto_sistema() -> (i32, i32) {
    (crate::android::tamano_letra(), 100)
}

#[cfg(all(test, unix, not(target_os = "android")))]
mod tests {
    use super::letra_kde;

    #[test]
    fn letra_de_kde() {
        let kde = "[Colors:View]\nfont=Otra,20\n[General]\nColorScheme=Breeze\nfont=Noto Sans,12,-1,5,400,0,0,0,0,0\n";
        assert_eq!(letra_kde(kde), Some(120));
        assert_eq!(letra_kde("[General]\nfont=Noto Sans,10.5,-1,5,50,0,0,0,0,0\n"), Some(105));
        assert_eq!(letra_kde("[General]\nColorScheme=Breeze\n"), None);
    }
}

#[cfg(test)]
mod tests_idioma {
    use super::idioma_de_locale;

    #[test]
    fn idioma_del_sistema() {
        for (locale, idioma) in [
            ("es-ES", "es"),
            ("es_MX.UTF-8", "es"),
            ("ca-ES-valencia", "ca"),
            ("ca_ES.UTF-8@valencia", "ca"),
            ("en-GB", "en"),
            ("fr-FR", "en"),
            ("de_DE.UTF-8", "en"),
            ("eu-ES", "en"),
            ("C", "en"),
            ("", "en"),
        ] {
            assert_eq!(idioma_de_locale(locale), idioma, "{locale}");
        }
    }
}
